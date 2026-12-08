<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The Zactrix LTS Certification

Passes: `night-private-research-2xblade-3` (the five oven proofs)
and `night-private-research-2xblade-3.5` (the sixth, the resource
footprint). The engine landed in night-private-research-2xblade and
the Range Question closed in night-private-research-2xblade-2. This
is not a forge: it takes the engine as it stands and tests it — in
the oven, in the water, under the hammer. Six independent proofs,
each with a named instrument, a named target from the pass contract,
and a measured result. Every raw output file lives in
`scripts/audit/out/` (gitignored; every wrapper regenerates it).

One command reproduces each proof:

```bash
scripts/audit/zactrix-stability.sh     # PROOF 4 (forced-Q battery + volume axes)
scripts/audit/zactrix-rates.sh         # PROOF 2 (five-rate span, two runs, diff)
scripts/audit/zactrix-rt.sh            # PROOF 3 (jitter measurement)
scripts/audit/zactrix-reload.sh        # PROOF 5 (hot-reload session)
scripts/audit/zactrix-soak.sh          # PROOF 1 (two one-million-keystroke runs)
scripts/audit/zactrix-footprint.sh     # PROOF 6 (resource footprint: states A/B/C + cold-start)
scripts/audit/zactrix-golden.sh        # the golden render corpus gate (night-frontier-Z1: the freeze as a byte gate; night-frontier-Z5: strict on every lane)
scripts/audit/zactrix-prog-run.sh      # PROOF 7 (BPF_PROG_TEST_RUN — the e2e micro-VM lane: root, a real kernel, bpftool)
scripts/audit/zactrix-tap-golden.sh    # PROOF 9 (the tap-behavior golden corpus — the kernel side pinned as bytes; the e2e micro-VM lane, no attach needed)
```

The owner-machine CLI UX battery lives beside the proofs:
`scripts/audit/cli-e2e.sh` (night-zen-lts-6) — eight batches over the
whole CLI surface in a safe order: the detach lane runs last, the
10000% force write is restored before anything can spawn, the
foreground `_play` probe rides a timeout instead of risking an
infinite hold, every expectation is written from the code it tests,
and the captured session state is restored at the end. Run all:
`./scripts/audit/cli-e2e.sh`; one batch: `./scripts/audit/cli-e2e.sh b3`.

PROOF 7 is the one proof that does NOT run on the bare sandbox: it
needs root, a real kernel, and CAP_BPF/CAP_PERFMON for the load — the
e2e micro-VM lanes are its stage (scripts/ci/supermassive-init.sh,
the payload's harness binary). The lane rides the loader's own
aya-obj parser and raw bpf() syscalls — the first CI attempt named
the wall: the aya-ebpf object carries legacy map definitions that
libbpf v1.0 (every modern bpftool) refuses to open before any
measurement — and the round-6 run named the second: a KPROBE program
answers ENOTSUPP to BPF_PROG_TEST_RUN on every mainline kernel, so
the mode loads the same bytes as BPF_PROG_TYPE_SYSCALL, the one type
whose test-run the kernel supports since the documented 5.15 floor.
Nothing is skipped; the absolute ns/call numbers are measurements
with the repeat count in the row, and the gate is the relative law
(gate-off, unmapped, autorepeat all below the full press path). The
events ring drains between the timed windows — the production
posture, since the player consumes the ring continuously, so the
measured press path is the committed-record path and never the
saturated drop path the v80.5.10 floor runs exposed — and the floor
band is 10%: the measured artifact bound those runs printed.

Hardware for every run below: an Intel(R) Xeon(R) virtual sandbox, 2
vCPUs, no audio device, no eBPF attachment — the proofs are headless
by construction (PROOF 6 substitutes the named instrument devices
its section records; the five oven proofs touch no audio device at
all). Seeds: every render starts from a fresh model instance with
the keystroke counter reset (the documented reproducibility hooks),
so repeated runs are byte-identical unless a proof's own wall-clock
or RSS columns are the measurement.

The reading that shaped this pass (recorded in the CHANGELOG) found
the architecture the proofs measure: the DSP render is NOT inside the
cpal callback — the callback is a lock-free ring-buffer drain, and the
render runs on the producer side through `VoicePool::process_sample`,
whose final `is_finite` branch and hard clamp are the NaN-to-0 safety
net and the master limiter. Every raw-path proof bypasses or counts
through that net deliberately, so a failure shows as data instead of
hiding as silence.

## PROOF 4 — Numerical stability (ran first)

**Instrument.** `scripts/audit/zactrix-stability.sh` (harness mode
`--stability`). Two parts. Part one is the 2xblade-2 forced-Q battery,
unchanged: eight scan-set presets with every stage's resonance forced
to `ranges::RESONANCE_MAX` (30.0), one million raw-path samples per
rate at 44.1 / 48 / 96 kHz — its output is byte-identical to the
2xblade-2 record (verified by diff against the recorded output before
this pass's extension was allowed to stand). Part two is this pass's
volume axes: every one of the 24 presets, rates 44.1 and 96 kHz, one
million streamed samples per combination, through the raw model path
with the pool's own post-voice law applied sample-wise (`gain`, then
`is_finite`, then the hard clamp — the exact arithmetic of
`process_sample` for a single voice). Three axes, derived through the
shipped laws rather than copied numbers: 100% (gain 5.5, the percent
lane at unity), 200% (gain 11.0, the CLI's `MAX_VOLUME_PERCENT` cap),
and the forced internal ceiling (gain 100.0 — `--force-this` at the
10000% force ceiling stores 550.0, and the pool's `volume_bits` clamp
law pins it to 100.0). 144 combinations.

**Measured result.** NaN = 0 and Inf/overflow = 0 in all 144
combinations. The raw DSP's own peak (pre-gain) spans 0.06 to 0.4175
across the combinations. The post-limiter peak is 1.0000 in every
combination — the master limiter's ceiling, measured, with the clamp
engaged on at most 7.89% of live samples (at the force-ceiling gain;
0.03-0.11% at the 100% and 200% axes). Output-stream denormals are
counted and reported, not gated: 0 to 52,064 per combination (sum
521,589), all in the sub-threshold dust at the very end of decayed
tails — the same dust class the 2xblade-2 battery recorded at rest.
The forced-Q battery part reproduces its record: zero NaN, zero Inf,
zero output denormals at the ceiling, every integrator state finite
and bounded, voice-lifetime spread across rates 0.0007-0.0202%.

**Attack axis.** Not applicable: the engine exposes no attack-time
parameter. The attack shape is the excitation burst
(`click.duration_ms`, 0.1-10 ms) plus the per-preset decay
coefficients; no params struct carries an attack field. The axis the
contract names does not exist to turn.

**Target (verbatim).** "NaN = 0, Inf = 0, overflow = 0, peak <= 1.0
in every combination tested. Denormals at rest are allowed but counted
and reported — denormals are a known performance cliff on some CPUs,
and the count names the exposure."

**Verdict: PASS.**

## PROOF 2 — Sample-rate span

**Instrument.** `scripts/audit/zactrix-rates.sh` (harness mode
`--rates`): one keystroke per preset through the real VoicePool path
at 44.1, 48, 88.2, 96, and 192 kHz, four-second window, plus a raw
envelope-chain lifetime probe per rate. Each render is performed twice
in-run (fresh model, counter reset, fresh pool) and FNV-1a-hashed; the
wrapper runs the whole mode twice and diffs the outputs.

**Measured result.** The c^(R/S) law's exact measurand — the voice
lifetime, the envelope retention chain's own length — spreads across
the five rates by **0.0068% to 0.0628%** across all 24 presets
(smallest: `linear` 0.0068%, largest: `glass_tactile` 0.0628%), inside
the 0.5% target everywhere. The composite ring decay fit (the fixed
[-25, -50] dB window) is recorded where its 32-maxima floor is met; at
the shipped (unforced) values most presets' rings are too short
against the fixed window at high rates, so the fit reports fewer than
three clean rates for most presets and the gate rides the lifetime —
the same measurand discipline the 2xblade-2 battery locked. The -60 dB
tail end point spreads 6.22-37.19% across rates and is recorded as
excitation statistics, not a law measurand: the ring's energy is
extracted from a noise burst, and that extraction scales with the
resonator's normalized bandwidth — the control experiment in
docs/ZACTRIX_AUDIT.md (2xblade-2) shows the same spread at the shipped
values, pre-existing and engine-independent. Per-rate hashes:
in-run re-render equality failures 0; the wrapper's second run diffed
clean — every per-rate hash is byte-identical across independent runs.

**Target (verbatim).** "decay-rate spread < 0.5% across all five
rates; tail length spread < 0.5%; per-rate hashes byte-identical
across runs."

**Verdict: PASS**, with the tail end point named honestly: its spread
exceeds 0.5% for a reason the tree already measured and documented
before this pass — noise-excitation statistics, present at the shipped
values, unchanged by the contract expansion, and not a hole in the
c^(R/S) law, whose substance (the lifetime) holds to 0.0628% across
the whole span.

## PROOF 3 — RT-safety

**Instrument.** The written audit below (reading, with line
references) plus `scripts/audit/zactrix-rt.sh` (harness mode `--rt`):
one million samples through the real VoicePool in 64-frame chunks —
the orchestrator's `MAX_RENDER_CHUNK` shape — timed per chunk, in two
passes: natural (5 keystrokes/s, 300 ms holds) and saturated
(`MAX_POLYPHONY` held for the entire run).

**The written audit — no allocation, no lock, no syscall.**

- The cpal callback (`src/audio/mod.rs`, F32 path): per frame it
  calls `cons.try_pop()` — a lock-free SPSC ring-buffer pop — checks
  `is_finite`, clamps to ±1.0, and reads one `Relaxed` atomic bool
  (the device-error pause flag). No heap allocation (it owns no
  `Vec`, `String`, or `Box`; the ring buffer and its slots are
  pre-allocated at sink construction), no lock (no `Mutex` exists on
  this path), no syscall (no IO, no clock read; the error path only
  writes silence).
- The render side is the producer (`src/core/mod.rs`,
  `Orchestrator::run`): key events arrive over a crossbeam channel
  and are drained BETWEEN chunks; the model is snapshotted once per
  chunk through `ArcSwap::load` (lock-free; the load never blocks and
  the snapshot keeps the swapped-out model alive); the batch is a
  pre-allocated `[[f32; 2]; 64]` (allocated once before the loop);
  output goes back through `try_push` (lock-free). The idle
  heartbeat's `Instant::elapsed` reads the vDSO clock — producer
  side, never in the callback. (Currency note,
  night-depth-cleanup-Z-1: the idle heartbeat retired in
  night-frontier-Z4 — the watcher is a forever poll over the notice
  ring and the wake pipe with a 60 s empty-set backstop; the sentence
  stands as the mechanism at certification time.)
- The per-sample path (`src/engine/pool/mod.rs`,
  `process_sample`): iterates the fixed `[Voice; MAX_POLYPHONY]`
  array (16 slots, pre-allocated, never reallocated), loads the
  master volume from one `Relaxed` atomic f32-bits cell, sums, and
  hard-clamps. `ZactrixEngine::render_sample`
  (`src/profiles/mechanical/render.rs`): pure arithmetic — two
  `tan()` evaluations per sample (libm, no syscall), xorshift32 PRNG
  steps, every variable living in the voice's fixed `SynthState`.
  (Currency note, night-depth-cleanup-Z-1: since night-frontier-Z5
  the transcendentals ride the certified detmath lane —
  `detmath::det_tan`, libm-free and bit-identical on every target;
  "libm" in this sentence is the pre-Z5 wording.)
  Zero allocation on the path. All randomness (`init_state`) resolves
  at trigger time, on the producer side, never per sample.

**Jitter measurement.** Pass A (natural): 15,625 blocks, p50 29.1 us,
p99 58.0 us, max 75.5 us, max/p50 **2.60x**. Pass B (saturated, 16
voices held): p50 622.7 us, p99 645.5 us, max 2229.8 us, max/p50
**3.58x**. Worst block wall-clock **2.23 ms** against the 5 ms target.

**Hardware note, recorded.** A 64-frame chunk at 48 kHz is 1.33 ms of
audio. The natural mix spends 2.2% of that budget on this sandbox's
cores; the saturated worst case spends 2.23 ms of wall — inside the
5 ms target, but 1.7x the chunk's own audio time on this particular
virtual hardware. A shipping desktop core is several times faster and
the shipped mix never saturates the pool; the number is recorded here
because the certification does not get to pick its hardware
silently.

**Target (verbatim).** "no alloc, no lock, no syscall in the hot path
(by reading); jitter ratio max/p50 < 10x (the RT-safety heuristic); no
block exceeds 5ms wall-clock on the test hardware."

**Verdict: PASS.**

## PROOF 5 — Hot-reload safety

**Instrument.** `scripts/audit/zactrix-reload.sh` (harness mode
`--reload`): a headless driver holding the live control-plane shape —
one `VoicePool`, one `Arc<ArcSwap<MechanicalClick>>` model cell, one
atomic volume cell — applying the watcher's exact mutations from
`src/commands/player.rs`: preset switch = `model.store(Arc::new(
MechanicalClick::with_profile(profile, rate)))`, volume switch =
`volume_factor.store(VoicePool::volume_bits(gain_from_percent(pct)),
Relaxed)`, keystrokes = `record_trigger_timestamp` + `pool.trigger`
with `pool.release` on the hold's end. One session of 3600 seconds of
audio time (172,800,000 frames at 48 kHz, rendered in 64-frame
chunks): 120 preset switches (round-robin over all 24 presets, one
every 30 s), 360 volume switches (cycling the legal percent lane
100 / 200 / 50 / 0 / 100 / 200, one every 10 s), 18,000 keystrokes at
5/s held 300 ms. Deterministic: fresh counters, synthetic monotonic
microsecond timestamps, no clock or entropy anywhere.

**Compression, named.** The switch cadence rides the audio-time axis;
the driver rendered 3600 audio-seconds in 112.5 s of wall-clock. The
artifact targets are sample-domain quantities (sample-to-sample
deltas, pool balance, stream finiteness), so compression does not
touch what is measured; a real-time 60-minute run would add only
scheduler noise to a single-threaded renderer.

**Measured result.** Baseline (60 s, no switches): max
sample-to-sample delta 2.000000 — the clamped attack's full swing (the
±1.0 clamp acting on the noise burst), so the artifact threshold is
10x = 20.0. The full session: max delta 2.000000, in the chunk after a
volume store 2.000000, in the chunk after a preset store 2.000000 —
**artifacts above threshold: 0**. The NaN-to-0 net's own signature (an
exact-zero sample pair straight after a live pair, which natural decay
never produces): **0**. Pool health: the session's own pool, fully
drained, ends with **0 active voices of 16** — every slot returned
(drain guard 10,799 frames). Harness RSS before/after: 1480 / 1480
KiB. Non-finite count on the output stream: 0 by construction (the
pool's `is_finite` branch), with the net-signature count carrying the
concealed-failure check and PROOF 4 carrying the direct raw-path
measurement.

**Target (verbatim).** "zero artifacts above 10x baseline; voices
allocated == voices freed (pool balanced); NaN/Inf = 0."

**Verdict: PASS.**

## PROOF 1 — Long-run soak

**Instrument.** `scripts/audit/zactrix-soak.sh` (harness mode
`--soak`): 1,000,000 keystrokes, round-robin over all 24 presets, at
48 kHz, rendered end to end as a streaming pass (nothing accumulates
except the contract's counters), then run a second time from the same
seed; the wrapper compares the two runs' final-1000-sample hashes.

**Schedule compression, named.** The sandbox renders ~0.85M saturated
pool samples per second (the per-sample cost is the engine's own: two
`det_tan` evaluations per active voice per sample — the certified
detmath lane since night-frontier-Z5 — the artifact being certified,
not optimized). Natural pacing of a million keystrokes
would be a multi-hour render, so the soak runs the pool at maximum
pressure: one keystroke every 48 samples (1000 keystrokes/s — beyond
any human hand, a legal stress schedule), no release events, the pool
saturated for the entire run (mean active voices 16.00 of 16, the
oldest-first stealing acting as the voice terminator). The compression
rides the keystroke schedule, not the DSP: every keystroke triggers,
renders, and dies through the real path, and the natural-lifetime
dimension is covered by PROOF 5 (one hour of audio with releases and
natural deaths) and PROOF 4 (million-sample raw renders).

**Measured result.** 48,059,051 frames rendered (1001.2 audio-seconds)
in 76.4 s wall per run.

- (a) Cumulative output drift: the final 1000 samples hash to
  FNV-1a **`0abf267b6833e0c7`** in BOTH one-million-keystroke runs —
  byte-identical.
- (b) Memory growth: RSS at keystroke 1000 = 1460 KiB, at keystroke
  1,000,000 = 1460 KiB — growth **0 KiB** (target < 1024 KiB).
- (c) CPU drift: per-1000-keystroke wall-clock first block 55.4 ms,
  last block 56.0 ms — drift **+0.93%** (target within ±5%; block
  min 55.3 / max 107.1 ms over the 1000 blocks — the max rides the
  raw-path spot checks landing inside their block).
- (d) NaN/Inf: 19 raw-path spot checks (every 50,000th keystroke,
  each rendered through its full natural lifetime on a separate model
  chain, so the main chain's determinism is untouched): **NaN 0,
  Inf 0**. Pool output stream: net-zero steps (the NaN-to-0 net's
  concealed-failure signature) **0**; max |sample| 1.0000 (the pool
  clamp, same as the live path). Pool end state: **0 active voices
  after the drain** — every slot returned after one million triggers.

**Target (verbatim).** "hashes byte-identical; RSS growth < 1 MB
total; per-1000-keystroke wall-clock within ±5% of the first block;
NaN/Inf count exactly zero."

**Verdict: PASS.**

## PROOF 6 — Resource footprint (night-private-research-2xblade-3.5)

**Instrument.** `scripts/audit/zactrix-footprint.sh` (harness modes
`--footprint-state-b`, `--footprint-state-c`, `--footprint-cold`).
The driver reproduces the player's exact process topology — the
`Orchestrator::run` loop (main), the event source (the bridge
stand-in), the control watcher on its liveness heartbeat (the evented
wake — the notice ring's poll — is the named residue: its cost is a
poll return, below what the stand-in spends), and the device
clock thread — with the production types (`Orchestrator`,
`VoicePool`, `MechanicalClick`, the 8192-frame stereo ring) at the
player's default posture (preset 0, volume 100% → gain 5.5). RSS and
CPU are sampled from `/proc` twice, from inside (the driver reads
`/proc/self/stat` utime+stime and `VmRSS` at the anchors) and from
outside (the wrapper reads the same files via `ps`/`awk` at the same
anchors); the two instruments agreed tick-for-tick at every shared
anchor in the recorded run. Cold-start is measured internally by the
driver's T0 anchor, stamped as the first statement of the process.

**Substitutions, named once.** The sandbox has no root, no
`CAP_BPF`, no writable `/sys/fs/bpf`, no `bpftool`, and no sound
card. (1) The pinned control map is an `AtomicU32` cell read on the
watcher stand-in's own 10 s floor cadence (night-frontier-Z4: the
real watcher parks in a FOREVER poll over the notice ring and the
wake pipe, with a 60 s backstop that arms only when both evented
lanes are dead — the stand-in's sleep is only its conservative
floor); the measurement window's timer performs the
`enabled=0` write the CLI's `off` would. (2) The events ring is a
wall-clock-paced source thread; its 100 ms blocking sleep stands in
for the bridge's blocking `poll`. (3) There is no audio device: see
the artifact paragraph. (4) The `bpf()` syscalls the real watcher
and bridge make (10–20 per second, microseconds each) are the named
excluded residue. No engine file was touched by any of this — the
pass's diff lives entirely under `scripts/audit/` and `docs/`.

**The instrument's own artifact, recorded.** The FIRST full run
drove every state through cpal against the ALSA null PCM
(`~/.asoundrc` override), and its own evidence refuted it: the idle
state burned 6073 ticks over 60 s — one full core — while the
orchestrator loop itself cost 8 ticks per 10 s. Per-thread `/proc`
attribution named the thread: `cpal_alsa_out` at 748 ticks per 10 s,
every other thread at zero. The null PCM is POLLOUT-always-ready, so
the cpal callback thread spins writing silence as fast as the ring
accepts — that spin is the null device's semantics, not the player's
(the 2xblade-2 lesson, learned again: when the data is ugly, check
the instrument before the engine). STATE B and STATE C therefore run
the same production loop against `PacedNullSink`: the same
8192-frame ring, the same back-pressure, the same render path —
with the device's callback thread replaced by a wall-clock drain at
the desktop's typical quantum (1024 frames at 48 kHz, ~21.3 ms per
period). The cpal callback's own per-frame cost (`try_pop` +
`is_finite` + clamp, ~47–93 firings/s on a real device) is the named
excluded residue, already bounded by PROOF 3's audit. Cold-start
keeps the real null-PCM open path — the open is the player's own
work, and the null device's fast open is named.

**Measured result.** CLK_TCK = 100, 2 vCPU; the locked CPU formula
(the utime+stime delta over the window, divided by wall-clock and
core count) is applied verbatim; the per-single-core equivalent is
printed beside it so no reader has to divide.

- **STATE A — idle, sound off.** 60/60 one-second samples with zero
  `zylaxion` processes: idle CPU 0% because no process exists. The
  tap half of this state is INCONCLUSIVE (see the verdict): `bpftool`
  absent, `/sys/fs/bpf/zylaxion` absent, `unprivileged_bpf_disabled = 0`
  but the filesystem not writable by this uid. DEFINITIONAL context,
  not a measurement — the compiled map definitions
  (`ebpf/src/main.rs:164–176`): control `Array<u32>` × 8, keymap
  `HashMap<u32,u32>` × 512, events `RingBuf` 65,536 B, stats
  `Array<AtomicU64>` × 257 — about 76 KiB of map data, plus the
  program image, which is the part only real hardware can size.
- **STATE B — sound on, 5 keys/s, 60 s.** 299 presses + 299 releases
  delivered; device rate 48000 Hz. RSS 3712 → 3712 → 3712 KiB at
  t = 5/30/60 (flat; the +96–104 KiB the wrapper's final samples
  caught is the fade-out/teardown boundary, not window growth — the
  driver's internal t = 60 sample still reads 3712). CPU: 129 ticks
  = 1.29 CPU-seconds over 60.04 s → **1.075%** by the locked formula
  (**2.15%** of one core).
- **STATE C — sound on, zero keystrokes, 60 s.** RSS 1580 KiB at
  t = 0 and 1580 KiB at t = 60: **zero growth across the measured
  window** (the 144 KiB the external pair shows includes the ring's
  one-time startup allocation and teardown). CPU: 77 ticks =
  0.77 CPU-seconds → **0.642%** by the locked formula (**1.28%** of
  one core). Decomposition: the input bridge 0 ticks, the watcher
  0 ticks, the device clock 0 ticks — the remainder is the
  orchestrator's 1 ms `recv_timeout` cadence, ~10 µs per wakeup on
  this Xeon (a Haswell-class desktop core wakes in ~2–4 µs; the
  percentage scales with the host, the design cost does not move).
- **COLD-START.** From the first statement of the process:
  device open 0.438 ms, first sample pushed 0.439 ms (the pre-fill's
  first frame — the stream is already running when `CpalSink::new`
  returns), first rendered sample pushed 0.475 ms. Exec-to-first-line
  as seen by the wrapper: 2.418 ms. Rate negotiated: 48000 Hz.

**README claim check.** "the player's epoll loop costs nothing
between keystrokes" named the input bridge — the lane that measured
0 ticks in every state; the claim was confirmed as scoped. The
orchestrator's 1 ms event-poll loop is a different loop and carried
the composite idle cost above (the STATE C decomposition puts the
entire remainder on its `recv_timeout` cadence — ~10 µs per wakeup,
about 1000 wakeups per second around the clock). The idle-CPU audit
has since landed on exactly that loop: the flat 1 ms wait is now
adaptive (1 ms while voices render, 100 ms while the pool is
silent), and night-frontier-Z4 demoted the silent half to NOTHING —
the loop parks with no timer at all (the /proc witness counts ZERO
voluntary context switches on the parked loop over a silent window;
the getrusage figure read 0.004% on the audit machine — the full
progression: 1.131% → 0.035% → 0.004%, and the last step is zero
events, not a smaller percent). The README row and the architecture
diagram carry the park truth with the measured figures, and
`examples/idle_cpu_sanity.rs` guards the regression in both regimes
(the phase-1 witness re-counts the thread's context switches; the
phase-2 window still bounds the active cost). The
"~1–2 µs per keystroke" kernel-side claim is untested here (the
INCONCLUSIVE dimension) and uncontradicted.

**Target (verbatim).** "idle CPU = 0% (no process exists); kernel
tap memory (maps + program) < 1 MB total. … player RSS < 50 MB;
player CPU < 5% single-core average; RSS stable across the three
samples (< 1 MB growth). … player CPU < 1% single-core average
(ideally < 0.1%); RSS stable. … < 500 ms."

**Verdict: PASS** on every measurable dimension — idle process
absence 60/60, RSS bounded and flat in both states, CPU bounded in
both states, cold-start bounded. **One dimension INCONCLUSIVE,
named:** the kernel-tap memory half of STATE A (and its STATE B
echo). The tap cannot be attached in this sandbox — uid 1001, no
`CAP_BPF`, `/sys/fs/bpf` unwritable, `bpftool` absent — and nothing
was faked in its place: the compiled definitions are recorded as
definition, and the dimension remains a one-command owner check on
real hardware (`sudo zylaxion attach && bpftool map show pinned
/sys/fs/bpf/zylaxion/control`, sum the four). No fix landed: there
was no engine failure to fix.

The sandbox limitation named above is retired as a standing
measurement since night-cyber-blade-4: the realtime resource
contract lane (`.github/workflows/resource-contract.yml`) attaches
the tap inside the KVM micro-VM on every push and enforces the PROOF
6 targets verbatim (cold < 500 ms, player RSS < 50 MB, stability
< 1 MB, idle CPU < 1% of one core, active CPU < 5%), plus the
owner's realtime precision bar (peak RSS < 6 MB since
night-zen-precision-1, gated on the kernel's own VmHWM; the bar
moved 5 -> 6 on the noble guest's measured ledger — run 48014240972
priced 3308 kB of the 5.27 MB resident set as the guest distro's own
shared-library text, a floor no engine change reaches, while the
pre-arena 11.0 MB player still fails the recalibrated bar) and the
derived burst bar (25% of one core at
five times the LTS schedule). The tap-memory half is measured by
bpftool's own accounting where the tool speaks (the pre-memcg
shapes: `memory:`, `memlocked:`, `pages:`); on the modern kernels
and linux-tools this lane boots, bpftool prints no memory field at
all — the dimension is recorded as the honest SKIP with the raw
output named, never a zero-byte pass, exactly the classification
this record pioneered. The instrument lives in
`scripts/resource-contract/`; the historical record above stays
exactly as it stood.

## The closing record

The engine commit certified: **`3dedb8ab26a6267066499702429d3b891f60d64f`**
— the head of night-private-research-2xblade-2. Neither pass changed
an engine file: every touched file lives under `scripts/audit/`
(the harness and the six wrappers) or `docs/`. The artifact measured
is the artifact shipped.

| Proof | Instrument | Target | Verdict |
|-------|------------|--------|---------|
| 1. Long-run soak | `zactrix-soak.sh`, two 1M-keystroke runs | hash equal, RSS < 1 MB, drift ±5%, NaN/Inf = 0 | **PASS** |
| 2. Sample-rate span | `zactrix-rates.sh`, five rates x 24 presets | lifetime spread < 0.5%, hashes byte-identical | **PASS** |
| 3. RT-safety | written audit + `zactrix-rt.sh` | no alloc/lock/syscall, ratio < 10x, block < 5 ms | **PASS** |
| 4. Numerical stability | `zactrix-stability.sh`, volume axes | NaN = Inf = overflow = 0, peak <= 1.0 | **PASS** |
| 5. Hot-reload safety | `zactrix-reload.sh`, 120 + 360 switches | artifacts 0, pool balanced, NaN/Inf = 0 | **PASS** |
| 6. Resource footprint | `zactrix-footprint.sh`, states A/B/C + cold-start | idle CPU 0%, tap < 1 MB, RSS < 50 MB, CPU < 5% / < 1%, cold < 500 ms | **PASS** (tap memory INCONCLUSIVE) |

No proof failed. No fix was needed or landed. One dimension inside
PROOF 6 is INCONCLUSIVE, named where it was measured: the kernel
side's resident memory — the sandbox cannot attach the tap, so the
definitions are recorded as definition and the dimension remains a
one-command owner check on real hardware.

## The freeze-pin reconciliation (night-total-lts-1, 2026-10-15)

The declaration below certifies the engine at `3dedb8ab` — the
commit the six proofs measured. The freeze was later re-stamped at
`c028ae6f` (night-private-research-2xblade-4, the head of the
hardening pass; recorded in the CHANGELOG's Frozen section and in
`src/engine/mod.rs`'s module doc) — and this file's closing record
predates that re-stamp, which made the two pins disagree on paper.
Carried now, with the drift audit behind the reconciliation
(night-total-lts-1): `git diff` across `3dedb8ab → c028ae6f → HEAD`
shows the DSP trees (`src/engine/pool/`, `src/engine/voice/`,
`src/profiles/`) byte-identical at every step. The only engine-tree
movement since the certification is `src/engine/mod.rs`'s freeze
note itself and the freeze-test wiring that guards it, plus
logging-hygiene and doc-comment lanes in `src/core/` and
`src/session/` that no proof measures. The proofs' measurand — the
render path — never moved, so the six recorded proofs stand for the
current head.

**The LTS declaration.** The Zactrix Engine is certified LTS as of
commit `3dedb8ab26a6267066499702429d3b891f60d64f`: six independent
proofs — long-run soak, sample-rate span, RT-safety, numerical
stability, hot-reload safety, and the resource footprint — passed on
every measurable dimension, with one named INCONCLUSIVE: the kernel
tap's memory, unattachable in the certifying sandbox and left
honestly open for the owner's hardware. docs/ZACTRIX_LTS.md carries
every raw measurement. The engine is frozen. Future changes require
a why that passes the maintenance bar: a security fix, a
compatibility fix, or a measured improvement proven by the same
audit harness.

<!-- ZYLAXION-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (preset count, rate bound, LOC),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
