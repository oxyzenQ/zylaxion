<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zylaxion Project Rules

Absolute source of truth for maintaining consistency, efficiency, and quality.

## Architecture & Code Quality

- **LOC law (night-improve-18, the no-mercy era):** no single `.rs`
  file anywhere in the tree may exceed 600 lines — no marker, no
  mercy. `scripts/gates/check-loc.sh` walks the whole git index and
  fails the gate on any over-cap file; over the cap means SPLIT, the
  same hour, a pure move with gates green in between (the former
  `// LOC_EXEMPT:` debt lane is retired — all six pre-gate files were
  split). The same gate enforces the layout law: the package's src/
  root holds exactly its entry file (`main.rs` for the binary,
  `lib.rs` for a library), every other module lives in its subsystem
  directory (`dir/mod.rs` style), and every `*.rs` test file lives
  under the package's `test/` tree (the Pattern C `#[path]`
  wiring, one theme per file) under the same cap.
- **Modular `main.rs`:** `src/main.rs` MUST stay within 100–300 LOC. Bootstrap and wiring only. Logic goes into specific
  modules (the zelynic foundation shape, night-improve-14).
- **Release Profile:** `[profile.release]` uses `lto = "fat"`, `codegen-units = 1`,
  `opt-level = 3`, `strip = true`, `panic = "unwind"` (night-cyber-blade-4:
  fat LTO — the resource contract's smaps decomposition measured the
  resident player's touched text as its largest private bucket, and
  the owner's precision bar pays from it (6 MB since
  night-zen-precision-1; the noble guest's ledger priced 3308 kB of
  the 5.27 MB resident set as the distro's own shared-library text,
  and the unwind lever stays owner-adjudicated to unwind); the profile contract
  constant in `src/info/build.rs` and its drift-guard test pin the
  same value in lockstep).

## Kernel Surfaces (night-improve-25)

Kernel surfaces (tracepoints, symbols, BTF names) are claims. Verify
against mainline before coding to them. Cite the file and line, or do
not claim it. The `input_event` tracepoint shipped as load-bearing
fiction for a full revision because a research doc's fallback note
was copied forward without checking `include/trace/events/` — the
exported `input_event()` function was the approved plan all along,
and a five-minute source check would have caught the drift before
any code existed. The same law applies to kprobe blacklist
assumptions, BTF symbol availability, and every `CONFIG_*` fact a
refusal message states as certain.

## Version & Update Command

All `-V` / `--version` output MUST follow this exact format:

```
zylaxion: v<version>
Keyboard sound for Linux, decided in the kernel, synthesized in pure math. A passive eBPF input tap hears every keystroke; the zero-sample procedural engine voices it. Boring and stealth.
Build: local-linux-amd64-gnu (<short-sha or unknown>)
Build-time: YYYY-MM-DD HH:MMZ
Signature: Pure eBPF builtin — Official Build by rezky_nightky (oxyzenQ)
Depth-matrix: fp=<16-hex> status=verified anchor=b3:<64-hex> layers=d0:masked-words,d1:masked-words,d2:dual-fingerprint,d3:blake3-anchor (runtime depths; d4/d5 ride zylaxion sig)
Copyright (c) 2025-2026 rezky_nightky (oxyzenQ)
License: AGPL-3.0-only OR Commercial
Source: https://github.com/oxyzenQ-systems/zylaxion
```

A `--check-update` subcommand MUST be implemented to check the latest
upstream GitHub release.

## Local Tooling

- **`scripts/build.sh check-all [-q]`:** Local CI gatekeeper (the bare
  `check-all` spelling rides beside the historical `--check-all`).
  Runs five checks sequentially, exiting on first failure:
  1. `cargo fmt --check` — formatting must be clean.
  2. `cargo clippy -- -D warnings` — zero warnings allowed.
  3. `cargo test` — all unit + doc tests must pass.
  4. `cargo audit` (v5.0.0+) — supply-chain CVE scan. Optional: if
     `cargo-audit` is not installed, the script prints a warning and
     continues instead of failing. Install with `cargo install
     cargo-audit` to enable the audit gate.
  5. `cargo deny` — supply-chain graph gate (crates.io-only sources,
     yanked entries denied, wildcards refused, `deny.toml`). Optional:
     if `cargo-deny` is not installed, the script prints a warning and
     continues. Install with `cargo install cargo-deny` to enable the
     graph gate. `-q` suppresses the per-step banners; verdict-bearing
     lines still emit.
  CI runs this same invocation as the required check on main (the
  `Dragon Guard - CI` check job is named `build.sh check-all -q`),
  with both optional tools installed and pinned — the local gate and
  the CI gate are one contract.
- **`scripts/dev/version-to.sh vMAJOR.MINOR.PATCH`:** Single-source-of-truth version bumper.
  Patches the root `Cargo.toml` (no sibling manifest carries its own
  version). Zero tolerance for manual version edits.

## Build Prerequisites

zylaxion plays audio through `cpal`, which talks to the OS audio server
(PipeWire / PulseAudio / ALSA) via the ALSA backend. Only the ALSA
development headers are required at build time; no PipeWire native
headers are needed.

CI installs them in `.github/workflows/ci.yml` via `apt-get install`:

- `pkg-config` — needed to locate `alsa.pc`.
- `libasound2-dev` — ALSA C headers (consumed by `cpal`'s ALSA backend).
- night-improve-23: the `libinput-dev`/`libudev-dev` rows are gone — the
  input lane is the kernel-side eBPF tap, which needs no input
  libraries, and the BPF object ships embedded (developing `ebpf/`
  additionally needs the dated nightly + bpf-linker:
  `./scripts/dev/bootstrap-ebpf.sh`).

A CI runner missing any of these will fail at `cargo clippy` with
`pkg-config` exiting non-zero.

> **History note:** v2.0.0 briefly introduced native PipeWire integration
> via `pipewire-rs` (which pulled in `bindgen`, `libclang-dev`,
> `libpipewire-0.3-dev`, `libspa-0.2-dev`). This was reverted in v3.0.0
> because the `pipewire-rs` crate is unmaintained and breaks on PipeWire
> 1.0+ systems. The ALSA bridge used since v1.0.x has near-zero overhead
> and is rock-solid.

## Kernel-side Boot Oneshot (night-improve-23)

- `assets/zylaxion-attach.service` is a systemd **system** ONESHOT unit
  (`Type=oneshot`, `RemainAfterExit=no`) — NOT a daemon: it runs
  `zylaxion attach`, exits, and stays dead. What remains resident is
  the kernel side only (one passive BPF program + pinned maps).
- `scripts/package/install-on-my-machine.sh` — the installer (the
  family keeps one, the zejtron shape; night-dragon-maintenance-3
  retired the install.sh sibling) — deploys it to
  `/etc/systemd/system/zylaxion-attach.service` and enables it; bpffs
  pins do not survive a reboot, so the oneshot replants the tap at
  every boot. The install posture is system-only (night-master-2):
  binary to `/usr/bin`, oneshot to `/etc/systemd/system`, no flags.
- `assets/zylaxion-handover.path` + `zylaxion-handover.service` are
  the login hand-over (night-dinner-19): the boot oneshot runs before
  anyone logs in, so the pins it plants are root-owned; the path unit
  watches `/run/user/*` and re-runs `zylaxion attach` at the first
  desktop login, which hands the pins to that user and relaxes the
  bpffs front door. The installer deploys and enables the pair; the
  uninstaller removes it.
- A hand-planted tap stays available without any installer:
  `sudo zylaxion attach` (which also hands the pin ownership to the
  invoking user — and, since night-dinner-19, heals an
  already-attached root-owned pin set in place, no detach needed).
- The user service of the daemon era is gone with the daemon — there is
  nothing to supervise anymore.

## Security & Privacy (v3.1.0+)

zylaxion has a **zero-leakage** posture. Hard rules:

- **Never log scancodes.** The `KeyEvent` struct (in `src/core/`)
  carries a raw hardware scancode that can be mapped back to typed
  text via the user's keyboard layout. Logging it — even at `debug`
  or `trace` level — would create a side-channel leak exploitable by
  anyone who can read the player's stderr: the terminal that spawned
  it, a shell scrollback, or any log capture that stderr reaches.
  - **Forbidden**: `log::debug!("scancode: {}", event.scancode)`,
    `println!("key: {:?}", event)`, `eprintln!("got {}", event.scancode)`.
  - **Allowed**: `log::debug!("input event received")` (generic,
    no scancode, no key identity).
- **The control plane has no protocol.** night-improve-23 deleted the
  IPC socket (and its `0o600` law died with it — there is no socket).
  The pinned BPF maps are the only control surface; bpffs file
  permissions decide who can write them, and the attach hands the
  pins to the invoking sudo user.
- **No inbound network.** zylaxion opens no TCP listener, no HTTP
  server, no gRPC port, no Unix socket.
- **No outbound telemetry.** The only network call is the explicit
  `zylaxion --check-update` subcommand, which fetches one GitHub
  release tag and exits. There is no background phone-home, no
  analytics, no crash-reporter.
- **No on-disk state.** zylaxion writes no files anywhere — no pid
  file, no socket (the IPC socket was deleted with the daemon in
  night-improve-23; `docs/GLOSSARY.md`'s socket entry is history),
  no history file, no debug log, no profile dump. The player's pid
  lives in the pinned control map's `PLAYER_PID` slot (the "pidfile
  in the kernel"), and the single-instance and liveness surfaces read
  that slot — the disk inventory is empty by construction.

Audit verification (run before every release):

```bash
# Should print zero matches in production paths:
grep -rn 'scancode' src/ examples/ --include='*.rs' | \
    grep -E 'log::|println!|eprintln!' | \
    grep -v 'examples/'
```

## CI/CD (GitHub Actions)

- **Unfiltered CI (night-dragon-maintenance-2, the owner's call, the
  zejtron estate's mature shape):** every push-triggered lane — CI,
  Miri, Supermassive (deep battery + the KVM E2E legs), Security
  Audit — burns on EVERY push, no path filter, no branch filter. The
  former surface globs (night-badas-2/6, the zelynic boost-10
  one-spelling law) retired: the estate-wide spelling's sync tax
  across every build workflow cost more than the runner minutes it
  saved, and a filtered lane can be blindsided by a change its globs
  never named. A docs-only commit buys a few idle minutes; a missed
  break buys a red main — the asymmetry is the whole argument.
- **No detector job:** the former `changes` job (a full
  `fetch-depth: 0` clone plus a git-diff regex re-implementing
  GitHub's native path filter) is gone (night-badas-6, the zelynic
  NIGHT-improve-13 lineage) and stays gone — unfiltered needs no
  detector at all.
- **Gate-keepers CI (night-badas-5):** `Dragon Guard - Gate-keepers`
  (gate-keepers.yml) runs on EVERY push and PR, UNFILTERED — the
  wholesale non-code gates (permissions, headers, LOC caps, language,
  emoji, actions pins, release parity, name-case) plus the workflow
  lint quad (actionlint, yamllint, codespell) can never be skipped by
  a docs-only change, the exact class of commit they police. Zero
  build minutes: bash, git, python3 and four pinned lint tools.
- **Scanner rule:** a scanner workflow carries the surface it scans
  (the zelynic NIGHT-improve-11 law) — `Dragon Guard - Security
  Audit` (audit.yml, cargo-audit `--deny warnings` over every tracked
  lockfile — the five-lock estate: root, fuzz/, ebpf/,
  proofs/, scripts/audit/harness/) scans on every
  push and PR unfiltered (night-fly-1 retired the weekly Sunday
  clock — the no-schedule law: every test lane wakes on commit
  alone, and cargo-audit fetches the advisory DB fresh each run).
  It is the canonical CVE verdict; the local gate runs cargo audit
  only when the tool is installed (the optional-if-uninstalled lane).
- **No schedule on the test lanes (night-fly-1):** the test lanes —
  CI, Supermassive, Supermassive E2E, Miri, Kani, Fuzz, Security
  Audit, Gate-keepers, Reproducible, rates-parity — wake on push and
  PR alone; no `schedule:` block rides any of them. The clocked
  lanes are the maintenance, hygiene and publish contracts:
  `maintenance.yml`
  keeps the weekly Sunday 03:00 UTC dependency sweep and the Sunday
  security sweep riding it (AXP1-ZnQ — Architect's eXecution Protocol
  1, night-solid-defense-1 — the
  owner's supply-chain sentinel, `scripts/dev/security-sweep.py`: a
  pre/post advisory diff over every tracked lockfile; an advisory the
  in-range auto-update clears is reported and the run stays green, a
  finding nothing in the requirement set can reach fails the run —
  call the owner);
  `pr-hygiene.yml` keeps the daily 03:30 UTC expiry sweep
  (night-independent-8) that closes an un-blessed weekly
  chore/deps-YYYY-MM-DD pull request past its 24h window with a
  comment naming the law and deletes its branch — the queue a
  sleeping owner leaves behind self-cleans day-by-day; and
  `crates-io.yml` / `release.yml` wake on tags only.
- **Every CI job runs under the fifteen-minute wall (night-fly-1):**
  no auto-triggered job may carry a `timeout-minutes` above 15 — a
  run that hangs dies at its cap instead of burning 30-60 unattended
  minutes. The floor stays the ten-minute budget (night-zen-2): a
  job that cannot finish inside ten is mis-sized and gets fixed, not
  promoted; the Kani fast legs sit at their measured 12.
- **Every deep proof rides push (night-depth-hardening-4's second
  measurement round):** no verifier lane may skip on an
  auto-trigger — the Kani deep legs (one harness = one SAT instance)
  run on every push and PR inside the fifteen-minute cap, because
  the reshaping landed: the string-walking bodies the deep harnesses
  ride are flattened to manual scans (the iterator machinery was a
  measured memory bomb at ANY input concreteness), and every leg
  measures seconds locally (2-12 s). A leg that outmeasures the cap
  goes red as the honest signal that a reshape regressed — the fast
  sixteen ride the micro-matrix families, the deep three ride their
  own named legs, and nothing is dispatch-only.
- **Publish lanes are the ONE gated exception:** `crates-io.yml` and
  `release.yml` wake ONLY on a pushed `v*` tag (the tag-means-publish
  contract, the zelynic NIGHT-ask-1 shape) — never blind-triggered by
  ordinary pushes.
- **Per-job time budget (night-zen-2):** every CI job carries an
  explicit `timeout-minutes`, and the estate floor is 10 minutes per
  job. A lane may be sized above the floor to its measured cold
  record (the fail-fast doctrine, not a speed claim), but no job may
  sit below it: a cold-cache miss is allowed to buy its compile
  honestly — and night-fly-1 caps the sizing at the fifteen-minute
  wall for every auto-triggered lane (the publish lanes are the
  carve-out).
- **Node.js:** `FORCE_JAVASCRIPT_ACTIONS_TO_NODE24=true` in all workflow env.
- **Dependabot:** REMOVED. Do not use Dependabot.
- **Dependency updates:** Custom `maintenance.yml` workflow auto-updates deps
  (every tracked lock via `scripts/dev/update-deps.sh`, night-zen-1 — root,
  fuzz/, ebpf/, proofs/, scripts/audit/harness/) and commits directly to `main`.
  NO PRs. NO branch spam. The lane's write surface is scope-locked
  (night-independent-2, the zejtron staging wall ported): only the workspace
  lockfiles, `ebpf-prebuilt/`, and `repos-for-ci/` may ever ride the weekly
  commit — the diff wall fails the lane loud on anything else, staging is
  exact-path, and the push rebases onto the fetched main tip first (the
  contract's home is docs/MAINTENANCE.md, "Dependency hygiene").
  The same lane runs AXP1-ZnQ (Architect's
  eXecution Protocol 1; night-solid-defense-1,
  the owner's supply-chain sentinel — every banner, annotation, and summary
  signs as AXP1-ZnQ — Architect's eXecution Protocol 1 — so a red
  Sunday names its watcher; the zejtron shape
  ported whole), `scripts/dev/security-sweep.py`, cargo audit `--format json`
  over every tracked lock before and after the update: fixable advisories
  land as the auto-update commit (the body carries the sentinel's note),
  unfixable ones fail the run AFTER the commit lands — call the owner; the
  verdict is the job's only exit-1 point and a scanner that cannot run is
  red, never green. The scan-only dispatch (`scan_only`, the zejtron
  night-supply-1 red button) runs the whole verdict on the committed tree
  any day of the week and ships nothing.
- **Maintenance schedule:** Weekly Sunday 03:00 UTC = 10:00 WIB.
- **Bot identity:** Commits as `github-actions[bot]`.
- **Workflow titles:** the `Dragon Guard - <lane>` family, exactly as
  in the zelynic reference (CI, Supermassive, Supermassive E2E, Miri,
  Release, Reproducible Release Chain, Cross-Arch Parity (arm64),
  Dependency Maintenance, crates.io publish, Gate-keepers,
  Security Audit, Fuzz, Kani) — one family, one grep surface (docs/GLOSSARY.md,
  "Dragon Guard").
- **Supermassive lane names:** the hosted deep battery runs as many
  small lanes in `supermassive.yml` (`supermassive lane - ...`), and
  the KVM floor lives in `supermassive-e2e.yml` (night-ci-split-1).
  The E2E leg names keep the zelynic low/best specs shape —
  `supermassive e2e - low specs (the 5.15 documented floor)` and
  `supermassive e2e - best specs (the archive's head)` (night-badas-5),
  with the LTS-span witness seats beside them (the 6.1 bookworm / 6.6
  Arch / 6.8 noble GA runtime records, night-runner-1). No musl twins
  in the E2E matrix: glibc is the only libc the matrix ships.
- **Reproducible release chain lane (night-depth-hardening-Z1):**
  `Dragon Guard - Reproducible Release Chain` (reproducible.yml) runs
  on EVERY push: two independent hosts follow ONE pinned recipe
  (`scripts/release/repro-build.sh` — pinned toolchain, SOURCE_DATE_EPOCH,
  static musl v3, redacted paths, locked deps, the sha256-pinned alsa
  source in a private musl prefix) with NO shared build cache, and the
  verify job `cmp`s the two binaries byte-for-byte. The musl shape is
  the identity instrument only — the shipping contract stays glibc-only
  (night-dragon-maintenance-T1), zero new release surface.
- **Linting:** Run `actionlint` and `yamllint` on `.github/workflows/*`.

## Branding & Metadata

- **Author:** `rezky_nightky (oxyzenQ)`. No casing inconsistencies.
- **Repository:** `github.com/oxyzenQ-systems/zylaxion` (capital Q).
- **Contact:** `oxyzenQ@proton.me`.
- **Project name:** `zylaxion` (lowercase). Never capitalized in any
  context — machine-enforced by `scripts/gates/check-name-case.py`.
- **Badges:** ONLY Open Collective (`opencollective.com/oxyzenQ-systems`),
  brand purple `#A855F7`.
- **Support and payment surfaces (night-business-1, moved by
  night-cyber-blade-2):** Open Collective
  (`opencollective.com/oxyzenQ-systems`) is the one public support
  lane and `oxyzenQ@proton.me` is the business contact; NO public
  cryptocurrency addresses anywhere in the tree, ever — the retired
  wallets make any old address dangerous.
- **License:** AGPL-3.0-only OR Commercial (the dual-license
  SPDX OR expression, night-ux-orion-2 - AGPL-3.0-only, or the
  Commercial License for closed-source use).
- **Trademark:** See `TRADEMARK.md` (the repo root — the
  `docs/trademark.md` path this row used to name does not exist).
- **File headers:** All code, config and doc files MUST carry the
  masterclass SPDX form (night-ux-orion-2, enforced by
  `scripts/gates/check-headers.sh`):
  ```
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
  ```

## Git & Repo Hygiene

- `.gitignore`: Keep lean. Ignore `worklog.md`, `codex/`, `agent/`, `agent-ctx/`,
  and other AI tool directories.
- No tracked AI artifacts.

## Preset System (zylaxion-specific, night-improve-22 the no-config law)

- All acoustic presets are compile-time data in `src/profiles/registry.rs`:
  24 hand-tuned presets, type-checked by rustc, pinned in-range by the
  registry test tree (each value must survive `validate_and_clamp` with
  zero drift). There is no config file, no search path, no watcher.
- Active preset resolution lives in `src/session/preset.rs`:
  `--preset <name>` on the CLI → `ZYLAXION_PRESET` in the environment →
  the compiled default (`technical`). The master output volume follows
  the same law via `ZYLAXION_VOLUME` (default 5.5, invalid values are
  hard errors — no silent fallback anywhere).
- A preset is chosen when the sound starts; while playing,
  `zylaxion preset --switch <name>` swaps it live (one control-map
  write). The former 1-second mtime poller and the `testconf`
  validator died with the config file — a validator for compile-time
  data would validate nothing.
- Unknown preset names produce the canonical error with the full
  catalog plus the did-you-mean tip (the suggestion engine, edit
  distance 2).
- DSP parameters flow: `registry` → `session::preset::resolve()` →
  `MechanicalClick::with_profile()` → `VoicePool::trigger()` →
  `init_state()`. All TPT filter coefficients are set from profile
  values — this chain must never be broken.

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
