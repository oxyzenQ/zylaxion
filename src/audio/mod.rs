// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! Real-time audio output via cpal with lock-free ring buffer bridging.
//!
//! This module connects the [`crate::engine::VoicePool`] to the OS audio
//! server (PipeWire / PulseAudio / ALSA) through a zero-lock, zero-allocation
//! audio callback.
//!
//! # Architecture
//!
//! ```text
//!  Main/VoicePool thread          Audio callback thread (real-time)
//!  ───────────────────            ─────────────────────────────────
//!  VoicePool::process_sample()
//!         │
//!         ▼
//!  CpalSink::write_sample()
//!         │
//!         ▼
//!  Producer::try_push  ──►  Ring Buffer  ──►  Consumer::try_pop
//!                                                     │
//!                                                     ▼
//!                                              cpal output buffer
//! ```
//!
//! The [`ringbuf`] SPSC ring buffer is the only shared data structure
//! between the two threads — no Mutex, no blocking.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::HeapRb;
use ringbuf::traits::{Consumer, Observer, Producer, Split};

/// Concrete producer type for the heap ring buffer.
type HeapProd = <HeapRb<[f32; 2]> as Split>::Prod;

/// Ring buffer capacity in stereo frames (~185 ms at 44.1 kHz).
///
/// Sized to absorb Linux non-RT scheduler jitter spikes (30–50 ms)
/// several times over without the audio callback ever seeing an empty
/// buffer — 3.7× the documented worst case. The extra latency
/// (~185 ms worst-case) is inaudible for a keyboard sound effect that
/// plays for hundreds of milliseconds anyway. night-cyber-blade-4:
/// the former 16384 frames (~370 ms) spent 64 kB of resident heap on
/// headroom no jitter profile asks for — the realtime resource
/// contract's precision bar measured that heap, and the budget went
/// to the bar (the LTS documents carry the new number).
pub(crate) const RING_BUFFER_FRAMES: usize = 8192;

// ── Error type ─────────────────────────────────────────────────────────

/// Errors that can occur when setting up the audio output.
#[derive(Debug)]
pub enum AudioError {
    /// No audio output device was found on the system.
    NoDeviceAvailable,
    /// Querying the device's default stream configuration failed.
    DefaultStreamConfigError(String),
    /// Building the cpal output stream failed.
    BuildStreamError(String),
    /// Starting the cpal output stream failed.
    PlayStreamError(String),
    /// The device's sample format is not supported (only f32 and i16).
    UnsupportedSampleFormat(cpal::SampleFormat),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDeviceAvailable => write!(f, "no audio output device available"),
            Self::DefaultStreamConfigError(e) => {
                write!(f, "failed to query default stream config: {e}")
            }
            Self::BuildStreamError(e) => write!(f, "failed to build audio stream: {e}"),
            Self::PlayStreamError(e) => write!(f, "failed to start audio stream: {e}"),
            Self::UnsupportedSampleFormat(fmt) => {
                write!(f, "unsupported sample format: {fmt:?}")
            }
        }
    }
}

impl std::error::Error for AudioError {}

// ── AudioSink trait ────────────────────────────────────────────────────

/// Trait for pushing stereo samples into an audio output.
///
/// All methods take `&mut self` because the producer side of an SPSC ring
/// buffer is single-threaded by design.
///
/// # v10.2.0+ (dragonzen audit P8): testability
///
/// `producer_vacancy` and `sample_rate` were previously inherent methods
/// on `CpalSink` only. They're now part of the trait so that `Orchestrator`
/// can be generic over `S: AudioSink`, enabling integration tests with a
/// `MockSink` that records samples without opening a real audio device.
/// Default implementations return safe values for sinks that don't need
/// back-pressure (e.g., a MockSink that accepts everything).
pub trait AudioSink {
    /// Push a single interleaved stereo sample `[left, right]`.
    ///
    /// If the internal buffer is full, the sample is silently dropped.
    fn write_sample(&mut self, sample: [f32; 2]);

    /// Push a batch of stereo samples.
    fn write_batch(&mut self, samples: &[[f32; 2]]) {
        for &sample in samples {
            self.write_sample(sample);
        }
    }

    /// Number of stereo frames that can be pushed before the internal
    /// buffer is full and samples start being dropped. Used by the
    /// orchestrator to pace rendering against the audio callback's
    /// consumption rate.
    ///
    /// Default: `usize::MAX` — effectively unbounded. Real audio sinks
    /// (CpalSink) override this with the actual ring-buffer vacancy.
    fn producer_vacancy(&self) -> usize {
        usize::MAX
    }

    /// Actual sample rate of the audio device (Hz). Used by the
    /// orchestrator for DSP coefficient calculation and fade-out
    /// duration timing.
    ///
    /// Default: 44100. Real audio sinks override this with the
    /// negotiated device rate.
    fn sample_rate(&self) -> u32 {
        44_100
    }
}

// ── CpalSink ───────────────────────────────────────────────────────────

/// Lock-free audio output backed by cpal and a ring buffer.
///
/// # Lifecycle
///
/// 1. [`CpalSink::new`] creates the ring buffer, opens the default audio
///    device, builds the cpal stream (which captures the consumer), and
///    starts playback.
/// 2. The caller owns the `CpalSink` and its producer. Call
///    [`write_sample`](AudioSink::write_sample) or
///    [`write_batch`](AudioSink::write_batch) to feed audio.
/// 3. Dropping the `CpalSink` stops the cpal stream and silences output.
pub struct CpalSink {
    producer: HeapProd,
    /// The active cpal output stream. Kept alive to prevent the audio
    /// callback from being dropped (which would silence output).
    _stream: cpal::Stream,
    sample_rate: u32,
    /// Set to `true` by the cpal error callback when the audio device
    /// disconnects or the stream encounters an unrecoverable error.
    /// When `true`, the audio callback outputs silence instead of
    /// reading from the ring buffer — preventing a crash and keeping
    /// the player alive. The player stays running so `zylaxion off`
    /// remains available and nothing panics. Honesty note (the
    /// DEPTHBORE audit): the flag never clears on its own — cpal gives
    /// no reliable "device is back" signal — so a device error silences
    /// this player until the next `zylaxion on`; with PipeWire the
    /// usual case is a sink move rather than a disconnect, so the
    /// stream survives a hardware unplug without this path firing.
    _paused: Arc<AtomicBool>,
}

impl CpalSink {
    /// Create a new audio output, open the default device, and start
    /// the real-time audio callback.
    ///
    /// # Errors
    ///
    /// Returns [`AudioError`] if no device is available, the config cannot
    /// be queried, or the stream cannot be built/started.
    pub fn new() -> Result<Self, AudioError> {
        let host = cpal::default_host();
        // v10.2.0 (dragonzen audit B12): fall back to enumerating
        // output devices if `default_output_device()` returns None.
        // PipeWire/PulseAudio's "default device" can be unset (e.g.
        // after `pactl unset-default-sink`) — without this fallback,
        // the player would exit with a generic "no device" error even
        // when audio devices are present and available. We log the
        // fallback so the user knows the default wasn't picked.
        let device = match host.default_output_device() {
            Some(d) => d,
            None => {
                log::warn!(
                    "no default audio output device — falling back to first available device"
                );
                // `output_devices()` returns Result in cpal 0.15; flatten
                // the error case into NoDeviceAvailable since either way we
                // can't enumerate.
                host.output_devices()
                    .map_err(|e| {
                        log::warn!("failed to enumerate output devices: {e}");
                        AudioError::NoDeviceAvailable
                    })?
                    .next()
                    .ok_or(AudioError::NoDeviceAvailable)?
            }
        };

        let default_config = device
            .default_output_config()
            .map_err(|e| AudioError::DefaultStreamConfigError(e.to_string()))?;

        // ── Sample rate negotiation ────────────────────────────────
        // cpal's ALSA backend often reports 44100 as the "default"
        // even when PipeWire is configured system-wide for 48000.
        // This causes a resampling layer in PipeWire (visible as a
        // non-power-of-2 quantum in `pw-top`). To avoid that, we
        // iterate the device's supported configs and prefer 48000 if
        // available — this matches the most common PipeWire/PulseAudio
        // default and eliminates the resampler.
        let preferred_rates = [48000_u32, 96000, 192000];
        let default_rate = default_config.sample_rate();

        // The default config's own family (both Copy reads, taken
        // before any consumption below). night-cafe-mclaren-2: the
        // negotiation must pick a rate THIS family actually lists — the
        // former any-family match could take 48000 from a foreign
        // (channels, format) range and apply it to the default config,
        // naming a combo the device never offered. The mismatch fails
        // closed at build_output_stream, but fail-closed is not
        // correct-by-construction: an exotic device paid a startup
        // failure for nothing. A family-listed fallback rate stays
        // honest — the preferred ladder only ever narrows the choice.
        let default_channels = default_config.channels();
        let default_format = default_config.sample_format();

        let chosen_rate = device
            .supported_output_configs()
            .ok()
            .and_then(|configs| {
                // Find the first preferred rate that the device supports
                // within the default config's family.
                // supported_output_configs() returns an iterator of
                // SupportedStreamConfigRange, each covering a range of
                // sample rates for one (channels, sample_format) combo.
                let collected: Vec<_> = configs.collect();
                preferred_rates
                    .iter()
                    .find(|&&preferred| {
                        collected.iter().any(|c| {
                            c.channels() == default_channels
                                && c.sample_format() == default_format
                                && c.min_sample_rate() <= preferred
                                && c.max_sample_rate() >= preferred
                        })
                    })
                    .copied()
            })
            .unwrap_or(default_rate)
            .max(44100); // Never go below 44100 — DSP math breaks.

        log::info!("negotiated sample rate: {} Hz", chosen_rate);

        // Extract channels and sample format BEFORE consuming
        // default_config via .into() below.
        let channels = default_config.channels() as usize;
        let sample_format = default_config.sample_format();

        // v10.2.0 (dragonzen audit B15): warn if the device reports
        // more than 2 channels. zylaxion is stereo-only — the cpal
        // callback writes frame[0] (L) and frame[1] (R), leaving the
        // remaining channels silent. For a 5.1/7.1 user this means
        // stereo + N silent channels with no warning. The log line
        // explains the silence and suggests workarounds.
        if channels > 2 {
            log::warn!(
                "audio device reports {channels} channels — zylaxion outputs stereo (L+R) only. \
                 Extra channels will be silent. To fix: configure the device to stereo mode \
                 via pavucontrol or your desktop's sound settings."
            );
        }

        // Build a StreamConfig with the chosen sample rate. Buffer size
        // is left at Default so ALSA/PipeWire negotiates a safe, stable
        // quantum (typically 1024 frames on a standard non-RT kernel).
        //
        // We previously tried Fixed(256) for extreme low latency but it
        // caused ALSA underruns on standard desktop kernels that can't
        // guarantee scheduler wakeups every 5 ms. BufferSize::Default
        // trades a few ms of latency for rock-solid stability under
        // normal desktop load — the right tradeoff for daily-driver use.
        let mut stream_config: cpal::StreamConfig = default_config.into();
        // night-dinner-10: SampleRate is a u32 type alias since cpal 0.17
        // — the old tuple constructor cpal::SampleRate(chosen_rate) died
        // with the struct.
        stream_config.sample_rate = chosen_rate;

        let sample_rate = chosen_rate;
        log::info!("negotiated buffer size: Default (OS negotiated)");

        let rb = HeapRb::<[f32; 2]>::new(RING_BUFFER_FRAMES);
        let (producer, consumer) = rb.split();

        // Shared "paused" flag — set to true by the error callback when
        // the audio device disconnects. The audio callback checks this
        // flag and outputs silence when true, preventing a crash.
        let paused = Arc::new(AtomicBool::new(false));
        let paused_for_err = Arc::clone(&paused);
        let err_fn = move |err: cpal::Error| {
            // night-dragon-maintenance-4: the stream-error lane rides
            // the log lane (the journal surface env_logger renders with
            // its auto-color TTY tier), not a hand-rolled eprintln that
            // bypassed every palette. `log` is the one lane valid in
            // BOTH compilation contexts of this module — the binary
            // crate root and the examples' include harness, which wire
            // no `output` module — and uninitialized contexts (the
            // examples) drop the record silently, exactly what a demo
            // wants. Bytes stay plain wherever stderr is not a terminal.
            log::warn!("Audio stream error: {err}");
            log::warn!("Audio device disconnected. Pausing output.");
            paused_for_err.store(true, Ordering::Relaxed);
        };

        let stream = match sample_format {
            cpal::SampleFormat::F32 => {
                let mut cons = consumer;
                let paused_cb = Arc::clone(&paused);
                device
                    .build_output_stream(
                        stream_config,
                        move |data: &mut [f32], _info: &cpal::OutputCallbackInfo| {
                            // If the device disconnected, output silence
                            // and skip ring-buffer reads. This keeps the
                            // callback alive without crashing.
                            if paused_cb.load(Ordering::Relaxed) {
                                for s in data.iter_mut() {
                                    *s = 0.0;
                                }
                                return;
                            }
                            for frame in data.chunks_exact_mut(channels) {
                                match cons.try_pop() {
                                    Some([l, r]) => {
                                        // Defense-in-depth: replace
                                        // NaN/Infinity with 0.0 before
                                        // handing to ALSA. The
                                        // VoicePool already guards
                                        // against this, but a second
                                        // check here is cheap insurance.
                                        frame[0] = if l.is_finite() {
                                            l.clamp(-1.0, 1.0)
                                        } else {
                                            0.0
                                        };
                                        if channels > 1 {
                                            frame[1] = if r.is_finite() {
                                                r.clamp(-1.0, 1.0)
                                            } else {
                                                0.0
                                            };
                                        }
                                        // night-zen-lts-1 (the B15
                                        // follow-through): extra channels
                                        // must be SILENT, not stale — the
                                        // Some branch only writes L/R, and
                                        // a reused ALSA/PipeWire period
                                        // buffer can carry the previous
                                        // period's bytes on channels 2..N.
                                        // Zero the tail so the B15
                                        // silence contract holds
                                        // byte-for-byte.
                                        if channels > 2 {
                                            for s in frame[2..].iter_mut() {
                                                *s = 0.0;
                                            }
                                        }
                                    }
                                    None => {
                                        for s in frame.iter_mut() {
                                            *s = 0.0;
                                        }
                                    }
                                }
                            }
                        },
                        err_fn,
                        None,
                    )
                    .map_err(|e| AudioError::BuildStreamError(e.to_string()))?
            }
            cpal::SampleFormat::I16 => {
                let mut cons = consumer;
                let paused_cb = Arc::clone(&paused);
                device
                    .build_output_stream(
                        stream_config,
                        move |data: &mut [i16], _info: &cpal::OutputCallbackInfo| {
                            if paused_cb.load(Ordering::Relaxed) {
                                for s in data.iter_mut() {
                                    *s = 0;
                                }
                                return;
                            }
                            for frame in data.chunks_exact_mut(channels) {
                                match cons.try_pop() {
                                    Some([l, r]) => {
                                        // v10.2.0 (dragonzen audit B8): use
                                        // 32767.0 (not i16::MAX as f32) for
                                        // symmetric rounding. The previous
                                        // code used `* i16::MAX as f32`
                                        // which is 32767.0 — correct — but
                                        // did `(value * 32767.0) as i16`
                                        // which truncates toward zero,
                                        // introducing a small positive DC
                                        // offset for sustained negative
                                        // swing. `.round()` before the cast
                                        // gives correct nearest-integer
                                        // rounding, eliminating the offset.
                                        // Range stays symmetric: -1.0 →
                                        // -32767, +1.0 → +32767.
                                        frame[0] = if l.is_finite() {
                                            (l.clamp(-1.0, 1.0) * 32767.0).round() as i16
                                        } else {
                                            0
                                        };
                                        if channels > 1 {
                                            frame[1] = if r.is_finite() {
                                                (r.clamp(-1.0, 1.0) * 32767.0).round() as i16
                                            } else {
                                                0
                                            };
                                        }
                                        // night-zen-lts-1 (the B15
                                        // follow-through): same silence
                                        // law as the f32 path — channels
                                        // 2..N are zeroed, never stale.
                                        if channels > 2 {
                                            for s in frame[2..].iter_mut() {
                                                *s = 0;
                                            }
                                        }
                                    }
                                    None => {
                                        for s in frame.iter_mut() {
                                            *s = 0;
                                        }
                                    }
                                }
                            }
                        },
                        err_fn,
                        None,
                    )
                    .map_err(|e| AudioError::BuildStreamError(e.to_string()))?
            }
            other => return Err(AudioError::UnsupportedSampleFormat(other)),
        };

        stream
            .play()
            .map_err(|e| AudioError::PlayStreamError(e.to_string()))?;

        Ok(Self {
            producer,
            _stream: stream,
            sample_rate,
            _paused: paused,
        })
    }
}

impl AudioSink for CpalSink {
    #[inline]
    fn write_sample(&mut self, sample: [f32; 2]) {
        let _ = self.producer.try_push(sample);
    }

    #[inline]
    fn write_batch(&mut self, samples: &[[f32; 2]]) {
        for &sample in samples {
            let _ = self.producer.try_push(sample);
        }
    }

    /// Number of stereo frames that can be pushed before the ring buffer
    /// is full and samples start being dropped.
    #[inline]
    fn producer_vacancy(&self) -> usize {
        self.producer.vacant_len()
    }

    /// Actual sample rate reported by the audio device.
    #[inline]
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

// night-frontier-Z1: the SPSC ring's interleaving pins (the A2
// remainder — FIFO integrity, the accounting law, the drop contract
// under real threads) — their own file, the Pattern C split.
#[cfg(test)]
#[path = "../../test/audio/ring_lanes_tests.rs"]
mod ring_lanes_tests;
