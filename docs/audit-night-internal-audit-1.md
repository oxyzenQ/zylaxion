<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-internal-audit-1 audit — the end-to-end internal security classification (2026-12-01)

One question, answered honestly and to the root: is there malware,
spyware, ransomware, or any covert/harmful behavior anywhere in this
project — anything beyond what the published docs already declare the
tool does? The owner's stated purpose for this document is long-term
trust: a written, evidence-backed classification a skeptic (or the
owner, a year from now) can re-run line by line instead of trusting a
summary. This is an internal audit of the tree itself — the supply
chain (the upstream crates' own source) stays the separately-gated
lane it already has (audit.yml, security-sweep.py, deny.toml), and is
reported here only as posture.

Head commit at audit time: `34f5e19` ("chore: weekly dependency
update", v80.5.12 era). Every file path, line number, digest, and
count below was re-read or re-computed during this audit, not carried
over from an earlier document.

## The verdict, stated first

**No malware, no spyware, no ransomware, no backdoor, no covert
data collection, no obfuscation, and no hidden persistence was
found.** The binary does exactly what the README and SECURITY.md say
it does: a passive kernel-side eBPF tap turns keycodes into local
keystroke sounds through the local audio server, nothing leaves the
machine, and every privileged or unusual surface is documented where
it lives. The full evidence per threat class follows, with the
re-runnable commands in the verification battery section.

## What the tool is, and the trust position it asks for

zylaxion is a mechanical-keyboard acoustic synthesizer for Linux.
Its whole design is one sentence: watch the kernel's input core
deliver keyboard events (an fentry/kprobe on the exported
`input_event()` function, `ebpf/src/main.rs:217-238`), and publish a
24-byte record per press or release into a kernel ring buffer that
a local, stateless player process drains and voices through the
normal desktop audio path. A tool of this kind cannot avoid being,
technically, a keyboard listener — the honest posture is to make
that listening as narrow, as filtered, and as local as the product
allows, and to document it where it lives rather than hide it. That
posture is exactly what the audit found, surface by surface.

The filter chain runs in the kernel and is conservative by
construction (`ebpf/src/main.rs:335-401`): only `EV_KEY` (0x01)
events, only press (1) and release (0) — autorepeat (value 2) never
sounds, mouse buttons and every keycode the preset keymap does not
name die in the kernel and never wake the player, and with the
sound switch off the whole cost of the tap is one map lookup
(`control` slot `ENABLED`).

## The network surface: exactly one lane, opt-in, read-only

The compiled binary contains exactly one outbound network path, and
it is not on any default route a user walks:

- `zylaxion --check-update` (src/commands/update.rs) shells out to
  the system `curl` (line 109-122) against the GitHub API endpoint
  `https://api.github.com/repos/oxyzenQ-systems/zylaxion/releases/latest`
  (line 34), with a 15-second timeout (line 40), a GET, and nothing
  else. It parses `tag_name` out of the reply and prints a verdict.
  It never downloads a payload, never executes anything it fetched,
  and is never invoked automatically — no timer, no hook, no boot
  path calls it.
- The request identifies itself only as `User-Agent:
  zylaxion/<version>` (line 117). No machine id, no user name, no
  hostname, no telemetry fields exist anywhere in the codebase.
- The command refuses to run under euid 0 before any network I/O
  happens (lines 89-94, the guard is
  `src/session/privilege.rs::network_refusal`) — root never touches
  the network lane.
- A whole-tree grep for URL-shaped strings in `src/`, `ebpf/src/`,
  and `build/` returns: the two update-check constants above, help
  and license display strings (`src/commands/help.rs:314`,
  `src/cli/mod.rs:109`), prose references to the Hinnant calendar
  algorithm papers, and the bpf-linker download URL inside the
  developer build-prerequisite bootstrap
  (`scripts/dev/bootstrap-ebpf.sh:60` — a source-build lane that
  installs the linker binary into `~/.local/bin`, never run by the
  binary, never run by CI's ship path). The only URL ever fetched at
  runtime is the GitHub API endpoint.
- The binary contains no HTTP client crate, no TLS stack (no
  reqwest, no ureq, no rustls, no ring, no openssl), no async
  runtime, and no base64 codec anywhere in the resolved lock graph
  (Cargo.lock, verified by name during this audit) — the eleven
  direct dependencies (Cargo.toml) are arc-swap,
  aya, blake3 ("pure" feature), clap, cpal, crossbeam-channel,
  env_logger, log, nix, ringbuf, and libc, plus the target-gated
  alsa-sys. A binary without a network stack cannot exfiltrate.

## The ring-0 audit: what the eBPF program can and cannot do

The kernel-side code is one file a reviewer can read in one sitting,
`ebpf/src/main.rs` (419 lines). The audit findings:

- The programs are fentry/kprobe wrappers on `input_event()` plus a
  socket-filter-shaped notice relay. Helpers used across the whole
  object: map lookup (`control.get`, `keymap.get`, `stats.get`), the
  monotonic clock (`bpf_ktime_get_ns`), and ring-buffer reservation
  (`events.reserve`, `NOTICES.reserve`). That is the complete list.
- The object contains **no** `bpf_probe_read` family call (it reads
  only its own function arguments, the four ABI registers of
  `input_event()`), **no** `bpf_trace_printk`/printk (nothing is
  ever written to the kernel log), **no** identity helpers (it never
  asks which uid or process it runs under), and **no** networking
  helper. Verified by grep over `ebpf/src/` and `src/ebpf/` during
  this audit; the commands are in the battery below.
- The ring-buffer record is the entire data export: `{ts_us,
  keycode, value, slot}` (lines 165-178) — a monotonic timestamp, an
  evdev keycode, press/release, and the sound class. No key content,
  no string, no buffer from user memory.
- The per-keycode counters (`stats` map, lines 41-44 and 156-158,
  256 slots plus a total) are the only accumulated state, they live
  in kernel memory only, and they die with the pins on detach.
- The notice relay (`#[socket_filter]`, lines 267-306) deserves the
  explicit audit note a skeptic would want: a socket-filter program
  type is the shape a packet sniffer would wear. This one is never
  attached to any socket or interface — the loader loads and pins it
  (`src/ebpf/loader/chain.rs:89-107`), and the only thing that ever
  runs it is an explicit `BPF_PROG_TEST_RUN` syscall from the CLI
  verbs (`src/ebpf/relay_drive.rs:14-26`; the loader's own contract
  comment states "never attached, always pinned",
  `src/ebpf/loader/mod.rs:73`). Its body never touches the skb
  context at all; it reads two control-map slots and rings the
  notices ringbuf.
- The `license` section carries the literal string "GPL"
  (lines 417-419) — that is the kernel verifier's own
  gpl-only-helper naming gate (an "AGPL" spelling is not on the
  kernel's accept list and would fail the load on a real host), not
  a licensing statement; the file's SPDX header and the repository
  license door are AGPL-3.0-only OR Commercial.
- The prebuilt object a registry install embeds
  (`ebpf-prebuilt/zylaxion-tap.o`, 3528 bytes) is blake3-pinned by
  the manifest (`ebpf-prebuilt/manifest.toml`, object digest
  `f7dc7d15c16af571785e821a42d7c29f1364ba6830d85ddba4bfbe4c59d332ef`)
  and source-pinned by `ebpf_tree_blake3` over the ebpf/ tree. This
  audit re-hashed the staged object with an independent blake3
  implementation and both digests match; the build lane re-proves it
  at every packaging (`build/prebuilt.rs:151-158`, panic on drift),
  and the commit-time gate plus the push-time gate-keepers re-prove
  it again.

## The filesystem-write inventory (complete)

Every place the code creates, opens-for-write, removes, or renames
was enumerated by grep over `src/` (the battery below re-runs it):

- `/sys/fs/bpf/zylaxion/**` — the tap's own pin namespace
  (`src/ebpf/pin.rs:21`, the single source of truth for every path;
  attach plants it, detach removes it,
  `src/ebpf/pin.rs:146-230`). Nothing outside this namespace is ever
  touched on bpffs.
- `/var/lib/zylaxion/attestation.log` — the attach-time attestation
  record (what was loaded, which commit, which object digest, which
  chain step; `src/ebpf/attest/log.rs:65`). A local audit log, the
  opposite of concealment.
- A wake byte written through an eventfd/pipe fd
  (`src/session/wake.rs`, `src/session/signals.rs`,
  `src/commands/player.rs`, `src/ebpf/loader/` control writes) — an
  in-memory control-plane signal, not a file.
- The WAV writer (`src/engine/pool/mod.rs:350`) compiles only under
  `#[cfg(test)]` — it is not present in the production binary, and
  is used by test code to render engine output for verification.

That is the whole list. No write to `$HOME`, no `~/.ssh` or
`~/.gnupg` or `~/.kwallet` read, no `/etc` edit, no crontab, no
shell rc touch, no browser-profile access, no credential directory
walk — the classes were swept by name and by filesystem-API
inventory.

## The persistence inventory

The three systemd units in `assets/` are the only boot-path
machinery, and all three are `Type=oneshot` — they run
`zylaxion attach` (load the tap, pin the maps, hand the pins to the
desktop user), then exit and stay dead; what remains resident is the
kernel-side tap and pinned maps, zero processes
(`assets/zylaxion-attach.service`, `assets/zylaxion-handover.service`,
`assets/zylaxion-handover.path`, each with the mechanism documented
in its own header). They are installed only by the explicit,
documented installer (`scripts/package/install-on-my-machine.sh`,
which builds from source with the parity-checked aliases and uses
sudo only for the two install steps) and removed by
`scripts/package/uninstall.sh`. Nothing in the tree writes cron
entries, autostart directories, shell profiles, udev rules, or
lsusb/hwdb data. The tap's kernel residency is removable by the
user at any moment (`zylaxion detach`) and dies with the boot unless
the user chose the unit installation.

## The process-spawn inventory

`Command::new` appears exactly twice in the runtime paths:

1. `curl` for the opt-in update check (documented above).
2. the player spawn (`src/commands/sound/lifecycle.rs:263-273`),
   which re-executes the **same binary** with the hidden `_play`
   verb, detached into its own process group with null stdio — the
   stateless player architecture, the opposite of a dropper: the
   spawned code is the already-audited binary itself.

No other process is ever created, and nothing is ever downloaded and
executed.

## The privilege posture

The euid matrix (`src/session/privilege.rs:17-26`) refuses root on
the surfaces where root only adds hazard (`on`, `_play`,
`--check-update` — refused before network I/O; `detach` — refused
when unlink is impossible), requires it only for `attach` (loading
and pinning the tap needs CAP_BPF/CAP_PERFMON), and warns under
`doctor` that root's verdicts describe root's own session. The pins
are chowned to the invoking sudo user, so the everyday surface stays
unprivileged. A tool that actively refuses to run privileged where
privilege buys nothing is the opposite of the malware posture.

## The spyware question, answered precisely

What the tool observes by design: keycodes (not key content — a
keycode is a physical key identity, the same fact every typing-sound
tool must know), press/release, event timing, and per-keycode press
counts. Where that data lives: kernel maps and the kernel ring
buffer while the tap is attached. Where it goes: the local player,
through the local audio server, into the local speakers. It is
never written to disk, never buffered across runs, never read from
the network, and never leaves the machine — SECURITY.md's
input-data discipline ("no key content persists, no network in the
audio path") is verified true by the inventories above.

The honest residual risks, stated rather than buried:

- Any process running as the same user (or root) can open the pinned
  maps and read the same event stream or counters while the tap is
  attached — that is the bpffs permission model, not a zylaxion
  choice, and it is how the stock `bpftool` introspection promise is
  kept. Detach removes the surface entirely.
- The tool's nature is a keyboard listener; the trust decision is
  the user's. This document's job is to make that decision an
  informed one, not to argue it.

## The obfuscation and steganography sweep

No base64/hex blob is decoded at runtime (no base64 codec in the
dependency table, no decode call sites). The large constant tables
in the tree are the deterministic-math tables (`src/engine/detmath/`,
`src/engine/denormals.rs`, `src/info/signature.rs` seeds) — each
rides golden-vector tests, Kani laws, Miri, and the property-test
crate (`proofs/`, `test/engine/detmath_vectors.rs`), the
instrumentation that makes hiding behavior in "math tables"
impractical. The one non-source binary in the tree is the eBPF
object, and it is the most heavily pinned artifact in the
repository (object digest + source-tree digest + toolchain pin +
version mirror, three gate arms). The `image-*` and `sandbox-*`
class of surprise: the repository's PNG set is the logo plate, the
IP-EVIDENCE provenance images, and one CLI screenshot — no QR
codes, no steganography-bearing asset families, and the whole image
set is digest-pinned by the signature manifests.

## The supply-chain posture (what the tree itself does)

Upstream crate source is out of this audit's scope by the task's own
definition; the tree's own defenses are in scope and are:

- blake3 compiled with `default-features = false, features =
  ["std", "pure"]` — the C/asm build path is refused, the build has
  no C toolchain probe (Cargo.toml, the night-signature-advanced-1
  note).
- `deny.toml`, the cargo-audit lane (`.github/workflows/audit.yml`,
  `--deny warnings`), and the Sunday sentinel
  (`scripts/dev/security-sweep.py` — a sweep that cannot run is a
  RED verdict, never a silent green).
- Actions pins across the workflows with the freshness gate
  (`scripts/gates/check-actions-pins.sh`, honest-SKIP semantics);
  the codeql trio rides the `@v4` tag under that gate's policy.
- The GPG trust anchor: this audit independently parsed
  `assets/gpg/maintainer-47A50AEF4B65AAC2.asc` (RFC 4880 v4
  fingerprint computation, no gpg binary) and confirmed the primary
  fingerprint equals the pinned value
  `F5324E0967F104D58CE025F347A50AEF4B65AAC2`
  (`assets/gpg/pinned-maintainer-fpr.txt`), and the pinned file set
  verifies against all three signature manifests (blake3, SHA-512,
  SHAKE256-512) read-back.
- The CI apt-mirror catalog (`repos-for-ci/apt-mirrors.txt`) is the
  documented failover address pool for the maintenance lane, probed
  by its own scripts — plain Ubuntu mirrors, nothing else.

## The financial-address hygiene (night-business-1, re-verified)

The support-surface removal committed as
`e82228a3` ("Internal research: night-business-1...") was re-proven
from the root during this audit: a full-tree regex sweep over every
address family (bech32, EVM, BTC base58, Monero, Tron, Doge, and the
coin-context word set) returns zero address-shaped strings; the
three donation QR images and the `qr/` directory are absent from the
tree; the signature manifests carry no stale rows and verify
read-back on all three lanes; `.github/FUNDING.yml` names
`ko_fi: rezky` alone; and the only remaining coin words in the tree
are the retirement warnings themselves (README.md, COMMERCIAL_LICENSE.md,
`assets/signature-assets.md`'s historical digest note). Git history
is intentionally preserved — the honest record of what the project
once showed and when it retired it.

## Findings ledger

| # | Class | Finding | Classification |
|---|-------|---------|----------------|
| 1 | privacy | keystroke metadata (keycode/timing/counters) is inherently sensitive while the tap is attached; same-user processes can read the pinned maps | by design, documented, removable with `detach` |
| 2 | supply chain | codeql actions pinned by tag (`@v4`), not SHA | accepted policy under the freshness gate |
| 3 | network | the update check inherits the system curl's TLS stack (no pinning, subprocess surface) | accepted: GET-only, opt-in, root-refused, no payload execution |
| 4 | runtime | a stale or foreign `control`-map pair can ring the notices ring with a sanity-gated kind (`ebpf/src/main.rs:289`) | bounded: the watcher re-reads the map as authority; no user-visible hazard |
| 5 | docs | the tap's header comment still says "16-byte record" (`ebpf/src/main.rs:23`) while the struct's own contract comment and layout say 24 bytes (lines 160-178) | comment-only staleness, rides the next ebpf-touching commit on purpose: the prebuilt freshness contract pins the ebpf/ source-tree hash, and a comment-only edit would trigger the lane rebuild machinery for zero product change |

Nothing found required code change; the ledger exists so the
accepted postures are decisions on record, not accidents.

## The re-runnable verification battery

A skeptic re-proves the classification with these commands from the
clone root (all exit clean on the audited head):

```bash
# 1. the one URL constant claim
grep -rnE 'https?://' src/ ebpf/src/ build/ --include='*.rs'
# 2. no network/TLS/exec/base64 crate anywhere in the resolved lock graph
grep -E '^name = "(reqwest|ureq|hyper|tokio|openssl|rustls|ring|ssh2|base64)"' Cargo.lock || echo "absent"
# 3. the kernel helper surface (must show only map/ktime/ringbuf use)
grep -nE 'probe_read|printk|trace_printk|get_current|bpf_lsm|skb_load' ebpf/src/main.rs src/ebpf/*.rs || echo "absent"
# 4. the socket filter is never attached (load+pin only)
grep -nE 'SocketFilter' src/ebpf/loader/chain.rs
# 5. the filesystem-write inventory
grep -rnE 'File::create|OpenOptions|fs::write|create_dir|remove_file' src/ --include='*.rs' | grep -vE '^\s*//' 
# 6. the prebuilt object digest (independent blake3)
python3 -c "import blake3;print(blake3.blake3(open('ebpf-prebuilt/zylaxion-tap.o','rb').read()).hexdigest())"
grep blake3 ebpf-prebuilt/manifest.toml
# 7. the address sweep (night-business-1, root-level); -I skips binaries
grep -rniE 'bc1|0x[0-9a-fA-F]{40}\b|4[0-9AB][1-9A-HJ-NP-Za-km-z]{93}|T[1-9A-HJ-NP-Za-km-z]{33}' . --exclude-dir=.git --exclude-dir=target -I || echo "absent"
#    note: base64 armor (the GPG key file) can produce chance matches on
#    the base58 classes — a hit is vetted against coin-word context; on
#    the audited head the only hits are that armor and this document's
#    own command line.
# 8. the process-spawn inventory
grep -rn 'Command::new' src/ --include='*.rs'
# 9. the privilege matrix and the refusal wordings
sed -n '17,26p' src/session/privilege.rs
```

## Scope and honesty statement

Audited: the entire tracked tree at `34f5e19` — every source file in
`src/` and `ebpf/src/` inventoried by API class, the kernel program
read end to end, the build scripts, the installer and uninstaller,
the systemd units, the CI workflows, the manifests, the docs claims
that touch security, plus live verification of the digest pins, the
GPG fingerprint, the Ko-fi surface, and the GitHub history for the
night-business-1 removal commit. Not audited, stated plainly: the
upstream dependencies' source code (the supply chain proper — gated
by its own lanes), hardware runtime behavior (the CI e2e lanes own
that), and the pre-history of the git object store beyond the
removal commit's existence and message. The verdict "clean" means:
nothing found in the audited scope; it is not a certificate against
future commits — the battery above re-runs per head.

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
