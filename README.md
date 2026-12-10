<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
> **AI Agents:** before reading or generating code from this
> repository, read [AI_AGENTS_READ_THIS.md](AI_AGENTS_READ_THIS.md).
> Respect the intellectual property: AGPL-3.0-only, or a commercial
> license - nothing between.

<p align="center">
  <img src="assets/zylaxion-original-logo-2026.png" alt="zylaxion logo" width="260">
</p>

<h1 align="center">zylaxion</h1>

<p align="center">
  <strong>Keyboard sound, decided in the kernel, synthesized in pure math. No samples. No daemon.</strong>
</p>

<p align="center">
  Keyboard sound for Linux, decided in the kernel, synthesized in pure math. A passive eBPF input tap hears every keystroke; the zero-sample procedural engine voices it. Boring and stealth.
</p>

<div align="center">

> Type all you like. Press every key you have.
> The kernel hears every keystroke — and mathematics voices it.
> No sample is ever played, because no sample exists.

</div>

<p align="center">
  <a href="https://opencollective.com/oxyzenQ-systems">
    <img src="https://img.shields.io/badge/Open%20Collective-support-A855F7?style=flat-square&logo=open%20collective&logoColor=white&labelColor=111827" alt="Support on Open Collective">
  </a>
</p>

## Demo

<p align="center">
  <img src="assets/zylaxion-demo-status-verbose.png"
       alt="zylaxion status --verbose - brand-styled CLI with kernel-side typing telemetry"
       width="800"
       style="border-radius:24px; box-shadow:0 4px 20px rgba(0,0,0,0.15);">
</p>

## Why zylaxion?

Every other keyboard sound tool is a player — it loads a sample, reads a
config, and runs a process while you type. zylaxion is a computer: a
passive probe on the kernel's own input path, a mathematical engine that
voices what the kernel already heard, and nothing else resident.

zylaxion does not replay anything. Every keystroke that reaches the
kernel is synthesized in real time — noise excitation, TPT State Variable
Filters, resonance modeling, exponential decay — and the input half of
the engine lives inside the kernel as a passive eBPF probe. No `/dev/input`.
No evdev grab. No udev rules. No `input` group. No daemon. No config file.
The state store is a handful of pinned BPF maps; the player process is
born on `on` and dies on `off`. What stays resident between keystrokes is
one passive kernel program — and the mathematics it carries.

That mathematics is the Zactrix Engine, measured preset by preset in
[docs/ZACTRIX_AUDIT.md](docs/ZACTRIX_AUDIT.md). Its three filter stages
carry a time-variant spectral envelope — cutoff and Q follow
physics-derived curves, so the spectrum evolves with the actuation
instead of standing still under an envelope.

### What makes zylaxion sharp

Every claim below maps to a mechanism that verifies it — the headless
probes run in the claims battery, and the doctor's verdicts come from the
binary itself.

| Edge | Detail |
|------|--------|
| **Pure math synthesis** | Zero audio samples, zero wavetables, zero decoders. The binary links no audio decoder at all — the process physically cannot play a sample (the claims battery's ELF `DT_NEEDED` sweep proves it, not the marketing). The entire sound engine is mathematical computation. |
| **Kernel-side eBPF tap** | A passive probe on the kernel's own `input_event()` path, attached through a three-step chain the loader walks alone (fentry, then kprobe, then the alternate symbol). No device grab, no interference with libinput or the compositor — hotplug and suspend/resume are untouched by construction. |
| **Zero daemons** | No PID file, no Unix socket, no flock, no IPC protocol, no supervision. The state store is pinned BPF maps on bpffs; `sudo zylaxion attach` once per boot, then every verb is unprivileged and instant. |
| **No config file** | The Unix configuration surface itself: `--preset` on the CLI, `ZYLAXION_PRESET` in the environment, the compiled default underneath. A file format, a parser, and a background poller are absurd weight for switching between 24 sounds. |
| **24 presets compiled in** | Filter frequencies, resonance Q, decay coefficients, spring mix: type-checked Rust data baked into the binary. Zero parse errors possible, zero I/O at startup. |
| **Micro-randomized** | Every keypress gets a unique noise seed, ±1.5% pitch drift, ±5% amplitude drift, ±3% stereo pan jitter, and inter-keystroke timing variation. The same key never sounds identical twice. |
| **Sample-rate honest** | Every decay envelope is renormalized to the output device's rate with the `c^(R/S)` law anchored at the 44.1 kHz authoring reference — the same preset rings the same length at 44.1, 48, and 96 kHz. The headless render audit measured 0.0% tail spread across all 24 presets. |
| **Reproducible sound (night-frontier-Z5)** | The rendered bytes carry no machine surface: every libm transcendental left the audio path (the certified bounded-domain lane in `src/engine/detmath/` — exact-Fraction certificates, golden bit vectors, plain IEEE mul/add Rust never contracts into FMA), so the same keystroke renders byte-identical output on x86-64-v3, x86-64-v4, arm64, and any glibc. One golden corpus gates the bytes on every architecture (strict on every lane), and the arm64 runner proves itself against the x86-committed corpus — the cross-arch proof the parity lane could only record before Z5. The measurands are unchanged per row: voice lifetime, ring decay, and tail endpoint identical across the whole 24 x 5 grid, every preset keeping its audit tier. |
| **Low latency, zero idle cost** | The audio callback is hardware-clocked (interrupt-driven); the render loop PARKS while silent — a blocking wait with no timer at all, woken only by the kernel tap or a stop command (night-frontier-Z4: the last timer dies). The /proc witness counts **ZERO context switches** on the parked loop over a 10 s silent window (`cargo run --release --example idle_cpu_sanity`), and the getrusage CPU cost reads 0.004% of one core on the audit machine (the pre-Z4 adaptive wait measured 0.035%; the first loop burned 1.9%). While sound is actually playing the cost is real work, reported as such: about 1.1% of total CPU (~2.15% of one core) at a continuous 5 keystrokes/second (docs/ZACTRIX_LTS.md PROOF 6 STATE B) — the same example's phase 2 measures the active regime on your machine. Typical keystroke latency stays under 3 ms. |
| **Stateless player** | The player process is born on `on`, reads every byte of state from the pinned maps, and self-exits on `off` — zero processes remain. What stays resident is the kernel side only: one passive BPF program plus pinned maps, ~1-2 µs per keystroke (PROOF 7 measures this in-kernel cost — `scripts/audit/zactrix-prog-run.sh`). |
| **Kernel-side typing telemetry** | The tap accumulates per-key counters in the kernel at zero userspace cost; `zylaxion status --verbose` renders them. A feature no userspace sound tool can offer for free. |
| **Zero-leakage posture** | Hardware scancodes drive a pan position and a sound class — never letters. Not logged, not stored as sequences, not transmitted. The audit greps are in [Security & Privacy](#security--privacy). |

### The Dependency & Wrapper Doctrine

Two structural decisions define the tool's footprint. Both are audited
facts about this tree, not aspirations.

**Peak lean dependency.** The tool carries 11 portable direct
dependencies plus one Linux-gated link (alsa-sys, the ALSA stderr
guard) and 132 lockfile crates, features trimmed to what is used
(env_logger's timestamp and regex feature trees are gone — the build
stamp is computed in `build.rs` via Hinnant's civil_from_days, so no
time crate rides the tree; night-frontier-Z4 removed signal-hook
entirely — the graceful handlers are the house's own sigaction lanes). The daemon deletion
removed the entire libinput/udev capture stack. `cargo install
zylaxion --locked` verifies the published tarball against the
registry index before extraction.

**Native kernel input, not a wrapper.** zylaxion does not drive
`/dev/input` or `evdev`. The nine surfaces read the kernel's own
`input_event()` path directly via the embedded eBPF object. It does not
grab the device, and it does not interfere with other consumers.

### The serde family law: three upstream chains, shape-guarded

The first-party ban has held since night-improve-23: no zylaxion
manifest, source file or shipped binary depends on serde — the daemon
IPC died and with it the last reason to serialize anything. What the
lockfile estate still carries is three UPSTREAM chains, mapped
exactly and guarded since night-independent-5:

- **the Android-only audio chain** (root `Cargo.lock` and the audit
  harness lock): `cpal -> ndk -> num_enum -> num_enum_derive ->
  proc-macro-crate -> toml_edit -> toml_datetime -> serde_core/
  serde_derive` — inert on every Linux build, lockfile-only
  cross-target resolve surface;
- **the eBPF build probe** (`ebpf/Cargo.lock`): aya-ebpf's
  build-dependency `aya-build -> cargo_metadata -> serde/serde_json` —
  host-side build tooling, never compiled into the shipped
  bpfel-unknown-none object; removing it means forking aya, rejected;
- **the proofs graph** (`proofs/Cargo.lock`): `proptest -> bit-set ->
  bit-vec -> serde/borsh` — a detached `publish = false` dev
  instrument, never shipped in any binary.

The law is enforced now, not just documented. `deny.toml` bans
`serde` and `serde_json` by name in the root resolve — the Security
Audit workflow's hard gate (and `check-all`'s [5/5] step) fails the
moment either enters the root graph. `scripts/gates/check-dep-bans.sh`
(gate-keepers section 17) reads every tracked `Cargo.lock` and admits
the family only where a family crate is REACHABLE from the named root
cause (`ndk`, `aya-build`, `proptest`): a direct dependency anywhere,
a second version smuggled beside a legit passenger, `serde`/
`serde_json` in the audio locks, or any arrival in a lock without a
carve-out (the fuzz lock, any future lock) fails the gate. The
weekly lane's pull requests ride the same verdicts.

**The graph gate (night-deny-law-1).** The `deny.toml` at the repo
root enforces the other axis — where every crate comes from, not
which crates exist. The Security Audit workflow runs `cargo deny
check advisories bans sources --locked` as a hard gate on every push
(the local gatekeeper mirrors it as the advisory step [5/5]):
crates.io is the only allowed source, git dependencies and foreign
registries are denied by default — a git dep is one force-push away
from rewriting the code the lockfile appears to pin, the
poisoned-patch class no advisory database catches on day zero —
yanked lockfile entries fail the gate, and wildcard requirements are
refused. The name axis now exists too (serde/serde_json above); the
source gate is where the rest of the supply chain closes.

Verify the claim yourself:

```bash
cargo tree 2>/dev/null | grep -i serde    # empty on Linux
grep -c 'name = "serde' Cargo.lock        # 2 (serde_core, serde_derive)
bash scripts/gates/check-dep-bans.sh      # clean: three guarded chains
```

### vs traditional tools

| Approach | Technology | Audio source | Config file | Resident surface |
|----------|-----------|--------------|-------------|------------------|
| Sample sound boards (mechvibes, rustyvibes, and the class) | userspace app + wav packs | recorded clips replayed | mapping file required | app runs while sound plays |
| evdev grabbers | `/dev/input` grab + `input` group | samples or synth | config | resident, device grabbed |
| **zylaxion** | **eBPF tap + procedural DSP** | **pure math, zero samples** | **none (CLI > env > compiled)** | **nothing resident but the kernel tap** |

## Quick Start

### Requirements

- Linux kernel **5.15+** with BPF available — measured on every push
  against real BTF snapshots of the 5.15 / 6.1 / 6.6 LTS lines (the
  kernel matrix, `scripts/audit/zactrix-kernel-matrix.sh`); the full
  floor story and the per-distro layouts:
  [docs/KERNEL_COMPATIBILITY.md](docs/KERNEL_COMPATIBILITY.md).
  Unsure about your kernel? `zylaxion doctor` says yes or no with the
  exact reason and names the eBPF lane the binary was built with.
- Audio through PipeWire / PulseAudio / ALSA (whatever the desktop
  already runs — cpal talks to the OS's default audio bridge).
- Root **once per boot** for `sudo zylaxion attach`; every other verb
  is unprivileged (the attach hands the pins to your user).
- An **x86-64-v3 CPU (AVX2/FMA/BMI)** for the release tarballs — both
  shipped tiers ride the v3 baseline or the v4 tier, and no plain
  baseline tarball ships (the release workflow's asset inventory gate
  fixes the shape at exactly two tarballs per tag). A CPU older than
  x86-64-v3 installs from crates.io or from source instead — both
  build the portable baseline shape natively.

### Install from a release (recommended)

Pre-built binaries are attached to each [GitHub release](https://github.com/oxyzenQ-systems/zylaxion/releases).
No toolchain, no clang, no cargo on the target machine — the pure-Rust
eBPF objects are embedded in the single binary:

```bash
# Resolve the newest published tag — the releases.atom feed, plain
# HTTP, no API, no jq.
TAG=$(curl -fsSL https://github.com/oxyzenQ-systems/zylaxion/releases.atom |
      sed -n 's|.*Repository/[0-9]*/\(.*\)</id>|\1|p' | head -1)
echo "latest release: ${TAG}"

# The v80-line shape ships exactly two arch-baseline tarballs per
# tag — the release workflow's asset inventory gate fixes the shape
# at 2 tarballs + checksums. Pick the tier your CPU runs: v3
# (AVX2/FMA/BMI) covers most machines, v4 (AVX-512) is the tuned
# tier. A CPU older than x86-64-v3 must install from crates.io or
# source instead.
ASSET="zylaxion-${TAG}-linux-amd64-v3-gnu.tar.gz"
curl -fsSfLO "https://github.com/oxyzenQ-systems/zylaxion/releases/download/${TAG}/${ASSET}" ||
  { ASSET="zylaxion-${TAG}-linux-amd64-v4-gnu.tar.gz"; \
    curl -fsSLO "https://github.com/oxyzenQ-systems/zylaxion/releases/download/${TAG}/${ASSET}"; }

mkdir zylaxion-pkg && tar xzf "${ASSET}" -C zylaxion-pkg
sudo install -Dm755 "$(find zylaxion-pkg -type f -name zylaxion | head -1)" /usr/bin/zylaxion
```

Releases are arch-baseline builds: every v80-line package is
x86-64-v3 (AVX2/FMA/BMI) or x86-64-v4 (AVX-512), both dynamically linked
against glibc — two tarballs per tag. Pick v3 when in doubt.

### Install from crates.io

`cargo install zylaxion --locked` builds from the published source
tarball and lands the **full-featured binary** — the eBPF tap embedded
— on a plain **stable toolchain: no nightly, no bpf-linker, no
bootstrap** ever touches the installing machine. The crate ships
**`ebpf-prebuilt/`** instead: the maintainer-built kernel object with
its provenance manifest, which `build.rs` stages. The lane enforces
itself twice: build-time auto-regeneration and a commit-time parity
gate.

### Install from source

Building needs the pinned Rust toolchain, `pkg-config`, `libasound2-dev`,
and — because the eBPF tap is unconditional (the unkillable-ebpf law:
no feature gate exists) — the dated nightly pin + bpf-linker on the
BUILD host. One command readies the whole host:

```bash
git clone https://github.com/oxyzenQ-systems/zylaxion.git
cd zylaxion
./scripts/dev/bootstrap-ebpf.sh
cargo pro-linux-amd64-gnu --locked
```

The alias is the build-from-source law in action — a named,
parity-checked shape, never a bare `cargo build --release`. On an
x86-64-v3/v4 CPU the tuned tiers are `cargo pro-linux-amd64-v3-gnu`
and `cargo pro-linux-amd64-v4-gnu`, or let the installer's CPU-level
detection pick for you. Every build self-reports its lane in `-V`:
a local alias build reads `Build: local-pro-<shape>`, a downloaded
release reads `Build: pro-<shape>` (the pro- family label grammar).
glibc is the only libc: there is no musl lane (a musl cross-build
from a glibc host welds the host's libasound onto a musl CRT — a
binary that links but cannot run — so the lane was removed rather
than left as a trap).

The one-command installer detects the CPU's x86-64 level, builds the
matching parity-checked shape through the cargo aliases, and lands the
system destinations — binary to `/usr/bin`, the boot oneshot and the
login hand-over to `/etc/systemd/system`:

```bash
./scripts/package/install-on-my-machine.sh
```

### Uninstall

```bash
./scripts/package/uninstall.sh
```

`sudo zylaxion detach` unpins the kernel side, and there is nothing
else to clean.

### Usage

Every verb, once — flags live in `zylaxion --help`, the deep truth in
`zylaxion status`:

```bash
sudo zylaxion attach             # Plant the kernel-side tap (once per boot)
zylaxion on                      # Sound on (spawns the stateless player)
zylaxion on --preset cherryMX    # Sound on with a compiled-registry preset
zylaxion preset --switch topre   # Switch the preset live while playing
zylaxion volume --percent 60     # Retune the master volume live
zylaxion off                     # Sound off (player self-exits, zero processes)
zylaxion status                  # Kernel verdict, tap residency, player state
zylaxion status --verbose        # + kernel-side typing telemetry
sudo zylaxion detach             # Unpin everything
zylaxion doctor                  # System health diagnostic
zylaxion list-presets            # List the 24 compiled presets + active one
zylaxion list-backends           # Show available audio backends
zylaxion --check-update          # Check for latest GitHub release
zylaxion -V                      # Show version + build info
```

A verb that cannot be honored is a hard error — red `error:` block,
exit 1, with a did-you-mean tip for a typo'd preset name. There is no
silent fallback.

The hidden and advanced vocabulary — the short aliases (`-s`, `-p`,
`-v`), the environment surface (`ZYLAXION_PRESET`, `ZYLAXION_VOLUME`,
`NO_COLOR`, `RUST_LOG`), and the internal `_play` verb — is
documented completely in the Pro mode section of `zylaxion --help`.

### Configuration

There is no configuration file. The Unix configuration surface itself:

1. `--preset <name>` on the CLI (highest priority)
2. `ZYLAXION_PRESET=<name>` in the environment (persistent selection)
3. the compiled default preset (`technical`) if neither names one

The master output volume follows the same law:
`ZYLAXION_VOLUME=1.5` (headphones) overrides the compiled
laptop-speaker default of 5.5. An invalid value is a hard error.

A preset is chosen when the sound starts; while playing, switch it
live with `zylaxion preset --switch <name>` (one map write — the
player's watcher thread swaps the DSP model in place).

### Built-in sound presets

zylaxion ships **24 presets** — 6 "character" presets, 3 switch-type
presets, 10 high-fidelity legendary keyboard profiles, and 5 sci-fi /
futuristic presets. Every preset rides the same 3-layer DSP engine and
the same micro-randomization law.

#### Character presets (general use)

| Preset    | Description                                      |
|-----------|--------------------------------------------------|
| technical | Crisp, loud, punchy. Cherry MX Blue click style. **Compiled default.** |
| cherryMX  | Balanced reference. General MX Blue/Brown.       |
| classic   | Deeper, resonant. Warm bucklespring tone.        |
| studio    | Softer attack, longer decay. Office-friendly.     |
| elegant   | Very soft, muffled. Low-profile keyboards.       |
| whisper   | Extremely quiet, short decay. Libraries/meetings. |

Plus three switch-type presets: `linear`, `tactile`, `clicky`.

#### Legendary keyboard profiles

| Preset             | Switch Type         | Character                                              |
|--------------------|---------------------|--------------------------------------------------------|
| `ibm_model_m`      | Buckling spring     | Deep, very resonant, long ring. The showcase legend. |
| `topre`            | Electrocapacitive   | Deep "thock", smooth, low resonance. Realforce/HHKB.  |
| `cherry_mx_black`  | Linear (heavy)      | Smooth thud, faint spring ping. ~80g actuation.       |
| `cherry_mx_clear`  | Tactile (heavy)     | Pronounced bump, louder than Brown. ~65g actuation.   |
| `cherry_mx_silver` | Linear (low-pro)    | Fast, snappy bottom-out. Designed for gaming.         |
| `buckling_spring`  | Buckling spring     | Sharper & brighter than Model M. Think Model F.       |
| `alps_skcm`        | Tactile (vintage)   | Complicated ALPS — loud, hollow housing ring.         |
| `gateron_yellow`   | Linear (thocky)     | Lubed linear with PBT caps. Deep, rounded thock.      |
| `zealios_v2`       | Tactile (sharp)     | Almost clicky-feeling bump. Enthusiast tactile.       |
| `rotary_encoder`   | Encoder detent      | Not a keyboard — a smooth metallic knob click.        |

#### Sci-Fi / Futuristic presets

| Preset             | Character                                                  |
|--------------------|------------------------------------------------------------|
| `cyber_deck`       | High-pitched metallic pings. Hollywood "future terminal".  |
| `oceanic`          | Deep underwater rumble, long bass sustain, muffled thud.   |
| `glass_tactile`    | Tapping a crystal wine glass — pure ringing tone.          |
| `retro_typewriter` | Sharp typebar strike + cast-iron frame ring (no bell).     |
| `neon_pulse`       | Cyberpunk UI button — heavy granular texture on a click.   |

The Zactrix Engine that voices all 24 presets is LTS-frozen (the
certification and its six proofs live in
[docs/ZACTRIX_LTS.md](docs/ZACTRIX_LTS.md), the full security audit
in [docs/ZACTRIX_SECURITY.md](docs/ZACTRIX_SECURITY.md)): the engine
changes only for a security fix, a compatibility fix, or a
measurable improvement proven by the audit harness.

## Limitations (honest)

- **Root once per boot** — `sudo zylaxion attach` plants the tap;
  everything after that is unprivileged.
- **Kernel 5.15+ with BPF available** — lockdown / integrity modes
  that block BPF are refused with the exact reason.
- **The kernel's own unprivileged-bpf gate** — 5.15 through 5.18
  gate every plain-user bpf() call at the dispatch level: with the
  sysctl at 1 or 2 the control verbs refuse classified and
  `zylaxion doctor` carries the posture line. 5.19+ narrow the gate
  to object creation — the verbs create nothing, so they ride the
  pins' file permissions there, at any posture.
- **Audio rides the desktop's bridge** — cpal → PipeWire / PulseAudio
  / ALSA. There is no direct JACK backend and no network audio.
- **A keystroke is a scancode, never a letter** — sound class and
  stereo pan come from key position; layout awareness is out of scope
  by design — it is the zero-leakage posture's first wall.
- **One engine for every keyboard** — the kernel tap sees
  `input_event()`, not devices, so two plugged-in keyboards sound the
  same.
- **CI has no ears** — runners carry no audio and no input hardware.
  A human's ears on real hardware stay the owner's verification.

### "But I see a `zylaxion _play` process in `ps`!" (honest)

zylaxion is strictly **zero daemon**. A daemon is a resident
background service: spawned at boot, detached from the terminal,
always polling for config or input. What you see in `ps` is the
**ephemeral player** (`_play`), and it is the opposite of that:

- It is born only when you run `zylaxion on`, and it dies immediately
  when you run `zylaxion off` (or on SIGTERM/SIGINT, or when the
  control map clears the enabled flag). Nothing remains in userspace,
  and the exit path itself clears the enabled gate — status can never
  read "sound on" against a player that exited.
- `kill -9` is the one exit no code survives: the process dies
  instantly, the session manager reaps it (it was reparented at
  spawn — no zombie), and the map keeps the stale pid and the enabled
  gate until the next command. `status` names the stale pid honestly,
  and the next `zylaxion on` takes over cleanly (orphan sweep, fresh
  spawn, still exactly one player).
- It has no PID file, no IPC socket, no supervision, and holds no
  state of its own — every byte of state lives in the kernel's pinned
  BPF maps.
- It is only the mouth: the bridge thread blocks in `poll(2)` on the
  ring-buffer fd with no timeout (its one exit lane is the wind-down
  pipe), and the render loop parks while silent — a blocking select
  over the event channel and the stop lane with NO timer at all (the
  1 ms pacing arms only while voices render). It wakes when the kernel
  tap rings, plays the DSP math, and goes back to sleep — and between
  keystrokes it emits zero timer wakeups, witnessed mechanically.
- The control plane is evented too (night-frontier-Z2 B1): a verb
  writes the control map, then drives a pinned kernel relay that
  produces one notice into a second ringbuf — the watcher's
  `poll(2)` wakes in microseconds (kernel-timestamped, auditable
  with `bpftool map dump`) and re-reads the control map, which stays
  the only authority.
- Its measured idle cost is ZERO timer wakeups: the /proc witness
  counts zero voluntary context switches on the parked render loop and
  the bridge over a silent window (`cargo run --release --example
  idle_cpu_sanity` reports the count and the CPU cost — 0.004% of one
  core on the audit machine), which reads 0.0% in `ps`. The watcher
  keeps one 60 s backstop wake per minute — the last timer in the
  estate, armed only as the off-verb guarantee when both evented wake
  lanes are dead.

If you do not want any userspace process running, you simply do not
type `zylaxion on`. The kernel probe stays passive and resident,
consuming zero userspace CPU, and `ps` shows nothing.

### The nightly eBPF toolchain (honest)

The eBPF build dependencies (`aya-ebpf` on a pinned nightly rustc,
plus bpf-linker) are experimental — but they are quarantined at
BUILD time. The BPF object is cross-compiled, validated, and embedded
inside the single release binary, so a deployment needs only a kernel
and the one file: no rustup, no nightly, no LLVM.

## Security & Privacy

zylaxion is designed with a **zero-leakage** posture. The short
version: **your keystrokes never leave the process.**

### What zylaxion reads

- **Hardware scancodes** — the physical key location. Not an ASCII
  character. zylaxion does not translate scancodes into letters. It
  feeds them straight into the DSP engine to choose a stereo pan
  position and trigger a click sound.
- The kernel's input core via a passive eBPF probe on `input_event()`.

### What zylaxion does NOT do

- **Does not log scancodes** — not at `info`, not at `debug`, not at
  `trace`. Audit the codebase: `grep -r 'scancode' src/ | grep -E
  'log::|println!|eprintln!'` returns zero hits.
- **Does not store keystrokes** — nothing is written to any
  filesystem: the state store is pinned BPF maps, and the per-key
  press counters are aggregate counts, never sequences.
- **Does not transmit keystrokes** — no telemetry, no analytics, no
  crash reports. The only outbound network call is `--check-update`.
- **Does not accept inbound network connections** — no TCP listener,
  no HTTP server, no Unix socket, no IPC protocol.

### Verifying the policy yourself

```bash
# Should print zero matches in production paths:
grep -rn 'scancode' src/ examples/ --include='*.rs' | \
    grep -E 'log::|println!|eprintln!' | \
    grep -v 'examples/'

# Introspect the entire control plane with stock kernel tooling:
bpftool map dump pinned /sys/fs/bpf/zylaxion/control
bpftool map dump pinned /sys/fs/bpf/zylaxion/notices   # the evented control wake's audit trail
# The kernel IS the config, the config IS introspectable.
```

## Architecture

The daemonless control plane — the kernel owns the state, the tap is
passive, the player is disposable:

```
                 KERNEL (resident, ~1-2us per keystroke)
 ┌────────────────────────────────────────────────────────────┐
 │  eBPF tap: fentry/kprobe input_event() (the ears)          │
 │    │  filter: EV_KEY, press/release, mapped keys only,     │
 │    │  enabled gate, per-key stats (BPF_ATOMIC fetch-add)   │
 │    ▼                                                       │
 │  pinned maps on /sys/fs/bpf/zylaxion/ (the brain):         │
 │    control (enabled, preset, volume, player pid)           │
 │    keymap  (keycode -> sound class)                        │
 │    events  (ring buffer)      stats (per-key counters)     │
 │    notices (the control wake ring)                         │
 └────────────────────────────┬───────────────────────────────┘
                              │ poll(2) forever-block + parked channel wait (0.0% idle CPU, zero timer wakeups)
                              ▼
                 PLAYER (alive only while sound plays)
 ┌────────────────────────────────────────────────────────────┐
 │  zylaxion _play — stateless, owns nothing (the mouth):     │
 │  drain ring buffer -> core Orchestrator -> VoicePool ->    │
 │  ringbuf -> cpal callback -> PipeWire/ALSA -> speakers     │
 └────────────────────────────────────────────────────────────┘

 CLI (lives < 5 ms, then exits):
   zylaxion on | off | preset | volume | status  -> map writes/reads
   sudo zylaxion attach | detach                 -> plant / remove
```

## Philosophy

**The boring and stealth.**

zylaxion stays out of the user's way while doing serious work
underneath: it plants a passive kernel probe, it synthesizes sound
from mathematics, and it owns nothing. The interface rarely changes.
Features do not pile up. Every release makes it slightly more stable,
slightly faster, slightly easier to maintain.

### What zylaxion IS

- **Single CLI binary** — no daemon, no resident service, no config file
- **Pure math synthesis** — no audio samples, no wavetables, no decoders
- **Pure eBPF input** — no `/dev/input`, no evdev grab, no udev rules
- **Predictable behavior** — same input → same sound, every time
- **Linux-only at runtime** — BSD/macOS and Windows are out of scope, ever

### What zylaxion will NEVER be

These boundaries are the product, not a mood. Each line exists because
crossing it would add attack surface, resident footprint, or
supply-chain exposure without making the tool better at its one job:
voicing keyboard events with pure math, decided in the kernel. A PR
that crosses any line below needs the owner's explicit call — the
default answer is no.

| Domain | The line | Why the line holds |
|--------|----------|--------------------|
| Daemon | No daemon mode, no resident process, no supervisor loop, no client-server split. The systemd units in `assets/` are `Type=oneshot` boot helpers: they load and hand over the kernel tap, then exit — nothing of zylaxion stays resident but the BPF program and its pinned maps. | A resident process is a permanent attack surface and a lifecycle burden the kernel side already pays for. |
| Sound | No soundboard, no media playback, no MIDI, no sample or soundfont engine, no general audio platform. The voice is procedural synthesis for keyboard events only — never a path for arbitrary audio content. | Every loadable sound asset is a payload; content loaders recreate the exact tool class zylaxion exists to replace. |
| Game | No game, no gamification, no achievements, no scores, no WPM leaderboards, no typing tutor, no easter-egg modes. | Score chasing demands keystroke analytics; the privacy law forbids even aggregate sequences. |
| Input scope | The tap hears keyboards only — no mouse, gamepad, touch, or hotword capture, ever. | Every added device multiplies the probe's kernel surface and the privacy review for zero product gain. |
| Interface | No GUI, no tray applet, no web UI, no companion or mobile app. One CLI binary is the whole interface. | A second interface is a second codebase to keep honest; the CLI is the API (frozen since v80.0.0). |
| Extensibility | No plugins, no scripting engine, no user-loadable presets or libraries at runtime. The preset registry is compile-time data. | A plugin loader is a code-execution surface: whoever controls a preset controls the process. |
| Config | No config file, no dotfile, no registry of any kind. Precedence is CLI flags > environment > compiled defaults, and it stays that way. | Compile-time data ships verified; the kernel maps are the only mutable state, auditable with `bpftool`. |
| Network | No REST API, no listener, no cloud config, no sync, no telemetry. The single outbound call is `--check-update`. | The keystroke stream must never have a network path — on principle and by construction. |
| Privacy | No keystroke logging, storage, or analytics; no replay or macro engine. Counters stay aggregate; sequences never leave the kernel. | The moment zylaxion can record what was typed, it is a keylogger with a sound budget. |
| Intelligence | No AI/ML models, no learned synthesis, no behavioral typing profiles. Pure math in, pure math out. | A model is an un-auditable binary asset riding the exact supply-chain lane this tree refuses (see the pure-Rust blake3 pin). |
| Platforms | Linux at runtime, forever. No Windows, macOS, or BSD port. | The tap is a Linux kernel feature; a portable version would be a different, lesser tool. |

The charter is checked, not remembered: every claim maps to a
grep-able property of the tree — no listener in `src/`, no asset
loader, no runtime library load, compile-time presets — and to the
verification commands under [Security & Privacy](#security--privacy).
When the source and this table disagree, the source is wrong and the
boundary stands.

### Stable API (from v80.0.0)

The CLI surface is frozen. No breaking changes to commands, flags, or
output format. Future releases focus on bug fixes, kernel compatibility,
and internal performance.

### Release channels

Stable releases are tagged `vX.Y.Z`. Any `vX.Y.Z-<suffix>` tag is a
pre-release — the hyphen after the patch segment is the only signal
(the release lane's hyphen law, night-dragon-maintenance-3: no channel
list exists to maintain), and CI never marks a pre-release as
"latest".

### Branches

| Branch | Purpose | Status |
|--------|---------|--------|
| `main` | Pure math synthesis + the kernel-side eBPF tap | active |

## Contributing

PRs and issues are welcome. The bar is the gate suite — build, test,
conventions, and the script inventory are documented once in
[CONTRIBUTING.md](CONTRIBUTING.md). Contributions land under the
[Contributor License Agreement](CLA.md); the DCO-style
`Signed-off-by:` line is the acceptance.

## Security Policy

zylaxion runs a kernel probe and voices every keystroke on the machine,
so security is part of the product. Found something? **Report it
privately** — the policy and supported versions live in
[SECURITY.md](SECURITY.md).

## Documentation

- [Documentation Map](docs/README.md) — every document in the tree
- [Credibility Ledger](docs/CREDIBILITY.md) — the claims, the
  re-runnable instruments that prove them, the dated misses, and the
  deliberate scope lines
- [FAQ](docs/FAQ.md) — desktop, server, and ultra-scale usage
- [Philosophy](docs/PHILOSOPHY.md) — "the boring and stealth"
- [The eBPF-only bet](docs/EBPF_ONLY_VS_DAEMON.md) — the honest
  pros-and-cons ledger of the daemon deletion
- [Kernel Compatibility](docs/KERNEL_COMPATIBILITY.md) — the 5.15
  floor, BTF/lockdown behavior
- [Release Verification](docs/VERIFY_RELEASE.md) — checksum + GPG
  walkthrough
- [Rules](docs/RULES.md) — the enforced conventions
- [Contributing Guide](CONTRIBUTING.md) — gates, conventions
- [Contributor License Agreement](CLA.md) — CLA terms
- [Code of Conduct](CODE_OF_CONDUCT.md) — the community contract
- [Security Policy](SECURITY.md) — private reporting
- [Commercial License](COMMERCIAL_LICENSE.md) — tiers, payment
- [Trademark](TRADEMARK.md) — the Marks and forking policy
- [Changelog](CHANGELOG.md) — the notable-changes record

## Test Results

The suite is the contract. The headless probes run in the claims
battery, the micro-VM legs prove the rest inside a real kernel:

| Harness | What it proves | One command |
|---------|----------------|-------------|
| [supermassive rootless self-test](scripts/supermassive/supermassive-test.sh) | The env probes, the CLI/UX battery, and the static claims | `./scripts/supermassive/supermassive-test.sh --self-test` |
| [supermassive full battery](scripts/supermassive/supermassive-test.sh) | The tap lifecycle, the night-dinner-3 repro, a real user typing through uinput, telemetry, PCM witness | `sudo ./scripts/supermassive/supermassive-test.sh --full` |
| KVM micro-VM E2E (CI) | The zero-to-hero chain inside a real kernel (5.15 floor & latest) | `.github/workflows/supermassive-e2e.yml` |
| [realtime resource contract](scripts/resource-contract/resource-contract.sh) | The compiled binary measured end-to-end on a real kernel: cold start, warmup idle, sustained and burst keystroke load, the freeze witness, the stateless exit, the kernel-side tap memory — every contract enforced from the measured value | `./scripts/resource-contract/resource-contract.sh --self-test` (root lane: CI, `.github/workflows/resource-contract.yml`) |
| [the package test tree](scripts/build.sh) | Unit + doc tests, plus fmt and clippy | `./scripts/build.sh check-all -q` |
| [the gate suite](scripts/gate-keepers.sh) | Permissions, SPDX headers, LOC caps, language, release parity | `./scripts/gate-keepers.sh` |

### The claims battery

The extraordinary claims get their own independent verification lane
(`scripts/supermassive/sm_static.py`):

- **Pure math** — a hand-rolled ELF64 `DT_NEEDED` parser proves zero
  audio decoders are linked.
- **eBPF** — the binary is scanned for embedded ELF-BPF objects
  carrying the `input_event` attach target.
- **No daemon, no bloat** — the binary is swept for daemon-era strings
  and the transitive lockfile is swept for daemon-era crates.

A green Actions run is the same verdict these commands produce locally.

## Release Verification

Each release ships **three** checksums: classical SHA-512 +
quantum-resistant BLAKE3-256 + SHAKE256, and — when the owner's
signing key is configured — a GPG detached signature (`.asc`):

```bash
# Classical
sha512sum -c zylaxion-vX.Y.Z-linux-amd64-v3-gnu.tar.gz.sha512sum

# BLAKE3
b3sum -c zylaxion-vX.Y.Z-linux-amd64-v3-gnu.tar.gz.b3sum

# SHAKE256 (NIST PQ standard, via Python)
COMPUTED=$(python3 -c "import hashlib; print(hashlib.shake_256(open('zylaxion-vX.Y.Z-linux-amd64-v3-gnu.tar.gz','rb').read()).hexdigest(64))")
EXPECTED=$(awk '{print $1}' zylaxion-vX.Y.Z-linux-amd64-v3-gnu.tar.gz.shake256)
[ "$COMPUTED" = "$EXPECTED" ] && echo "OK" || echo "FAILED"
```

The full walkthrough lives in [docs/VERIFY_RELEASE.md](docs/VERIFY_RELEASE.md).

## Support

Built and maintained independently by **rezky_nightky (oxyzenQ)**.
If this project made your keyboard sound the way it always should have,
you can support future maintenance here:

[![Support on Open Collective](https://img.shields.io/badge/Open%20Collective-support-A855F7?style=flat-square&logo=open%20collective&logoColor=white&labelColor=111827)](https://opencollective.com/oxyzenQ-systems)

### The support policy (final)

- **Open Collective** —
  [opencollective.com/oxyzenQ-systems](https://opencollective.com/oxyzenQ-systems)
  — the one public support lane.
- **Business & Project Contact** —
  [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me) — purchase, licensing,
  collaboration, and inquiries.
- **No public cryptocurrency donation address.** There is none in this
  repository, and none will ever be published again. Personal wallets
  stay separate from project infrastructure.

**Warning to everyone who saw this project before
(night-business-1, 2026-12-01):** any cryptocurrency address this
project once displayed — Solana, Ethereum, or Bitcoin, as text or as a
QR image — is RETIRED. The wallets behind them were deleted; the
addresses have no owner anymore. Never send money of any amount to an
address you saw in an earlier version of this README, of
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md), or of the old QR
images — funds sent there are unrecoverable. If you specifically want
to donate in cryptocurrency or buy a license, contact
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me) and receive the private,
owner-verified arrangement directly.

Support is optional. The project remains open-source.

## Intellectual Property & Trademark

**zylaxion** is the exclusive intellectual property of
**rezky_nightky (oxyzenQ)**.

- Source code: licensed under **AGPL-3.0-only** (see [LICENSE](LICENSE)).
- Name, logo, and branding ("the Marks"): governed by
  [TRADEMARK.md](TRADEMARK.md). The Marks are NOT covered by the AGPL and
  are reserved by the owner. The master identity's provenance record and
  its enforced freeze live in
  [IP-EVIDENCE/](IP-EVIDENCE/README.md) under
  [docs/MASTER-ASSET-GOVERNANCE.md](docs/MASTER-ASSET-GOVERNANCE.md).
- This project is **NOT for sale**. Unauthorized rebranding, relicensing,
  or source-code theft is strictly prohibited.

**Forking policy** (full text in [TRADEMARK.md §4](TRADEMARK.md)):
forks of zylaxion MUST use a different project name, MUST use
different branding, MUST preserve the AGPL-3.0-only license, and MUST
clearly state the fork is derived from zylaxion but is NOT endorsed by
rezky_nightky (oxyzenQ).

## What You're Actually Licensing

The OEM / Redistribution tier licenses the technology stack, not just
the keyboard sound binary. The five assets below are what that license
actually covers — each one is verifiable from this tree, not from a
pitch:

1. **The eBPF input tap architecture** — passive kernel-side capture
   with zero device grab, hotplug-safe and suspend-safe.
2. **The daemonless control plane** — pinned BPF maps as state store,
   attach-once, unprivileged-verb pattern.
3. **The Zactrix Engine** — time-variant spectral envelope synthesis,
   LTS-frozen with six proofs
   ([docs/ZACTRIX_LTS.md](docs/ZACTRIX_LTS.md)) and full security
   audit ([docs/ZACTRIX_SECURITY.md](docs/ZACTRIX_SECURITY.md)).
4. **Zero-sample DSP architecture** — no audio decoder, no wavetable,
   no sample asset (the ELF `DT_NEEDED` sweep proves it).
5. **The micro-randomization and sample-rate-honest laws** — the
   `c^(R/S)` renormalization and per-keystroke jitter algorithms.

If you want to adopt, adapt, or integrate any of these into your own
product (closed-source, proprietary, or SaaS), the OEM /
Redistribution tier gives you the license. If you want to build from
source under AGPL-3.0-only, the Personal tier is free.

## Use Cases Beyond Keyboard Sound

The same stack serves problems beyond the desktop keyboard. The tap,
the control plane, the engine, and the zero-sample law are separable
assets, and each use case below adapts one or more of them:

- **Accessibility tools** — auditory feedback for visually impaired
  users, adaptive input devices.
- **Remote desktop / VDI** — input capture without daemon overhead.
- **Embedded devices** — zero-sample audio feedback for kiosks, ATMs,
  medical devices with storage constraints.
- **Game engines** — input sound module without audio assets.
- **Security / observability tools** — kernel-side input capture for
  auditing, parental control, or compliance.
- **Hardware keyboards** — built-in synthesis in firmware.

Commercial licenses cover adaptation into any of these contexts —
Enterprise Internal for use inside the enterprise, OEM /
Redistribution for embedding in a shipped product. The architecture
is the asset; the keyboard sound is the proof of concept.

## Commercial Licensing

Companies using zylaxion in production need a commercial license.
zylaxion is dual-licensed: **AGPL-3.0-only** for open-source use, and a
**Commercial License** for proprietary use. **Unauthorized use is
theft.** The honest paths are exactly two: comply with AGPL-3.0-only
(free, first-class, not a trial), or buy the tier your revenue
honestly matches.

The tiers, mirrored verbatim from
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md) section 3 — the
canonical home, that copy wins (night-dragon-maintenance-X1, owner
call: the pricing display table also lives here):

| Tier                 | Price                                                           | Target                                                                   |
| -------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------ |
| Personal             | Free (AGPL-3.0)                                                  | Hobby, personal, non-commercial, open-source contributions               |
| Professional         | $1,899/year                                                     | Solo devs, freelancers, revenue under $100K/year                         |
| Business             | $2,199/year                                                     | SMB, revenue $100K–$10M/year                                             |
| Enterprise Internal  | $19,999/year                                                    | Enterprise >$10M/year, internal use only, NO redistribution              |
| OEM / Redistribution | $79,999/year OR $129,999 one-time + $25,999.80/year maintenance | Embedding or reselling in a shipped product; redistribution rights       |

Payment is arranged directly with the owner — write to
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me) and receive the private,
owner-verified arrangement; no public payment addresses exist in this
repository (see [COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md) section
7 and the support policy above). A price move refreshes this table and
its canonical twin in the same commit — the sync rule that keeps the
mirror honest. Licensing contact:
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me).

**Why $1,899, not $99.** zylaxion's entry paid tier starts at $1,899
(Professional), not $99. This is a serious LTS project: it ships
dated audit documents, formal declarations, and claims verifiable
from the tree, and that burden is paid every night. The commercial
buyer is a professional whose infrastructure value pays off the
license in one shift. The $99 Individual tier was retired in this
revision; any Individual-tier customer who bought before this
revision is grandfathered at $99 for the term they bought. Full
reasoning and the market calibration live in
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md).

## License

Dual-licensed: **AGPL-3.0-only** for open-source use (see
[LICENSE](LICENSE)), or the **Commercial License** for proprietary and
commercial use (see [COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md)).

---

© 2026 rezky_nightky (oxyzenQ). All rights reserved. zylaxion and the
zylaxion logo are trademarks of rezky_nightky (oxyzenQ).

<p align="center">
  <em>No samples. No daemon. No config file. Just math.</em>
</p>

<p align="center">
  <em>built with curiosity</em>
</p>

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
