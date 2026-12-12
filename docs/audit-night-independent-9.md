<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-independent-9 audit — the sig depth-matrix honesty verification, and the zejtron family-law port (2026-12-12)

The owner's mandate, verbatim in intent: check the gitconfig identity
first, verify the complete works honestly (not gimmick — prove the
machinery is real), skip if peak (no over-engineering), keep the
project consistent with zejtron, update every doc reference after any
change, and watch the CI until green. The analysis the owner pasted
rode the mandate: zejtron's depth matrix deliberately reads
`SIGNATURE: TAMPERED` on a snapshot build — the tool refuses to say
AUTHENTIC without VCS evidence, `-V` honestly scopes itself to the
runtime depths, and there is no silent fallback anywhere.

Head commit at audit time: `e04d05b` (night-independent-8's lane
expiry law). The verification ran in a stock Linux sandbox (no
root, no Rust toolchain — the CI seat owns the compile-level proof,
the documented division of labor), with zejtron itself cloned at its
release HEAD `291c1e6` (v80.7.1) as the gold-standard reference.

## The verdict, stated first

**The depth-matrix machinery is real, verified live at every layer
this sandbox can reach.** The masked provenance layers, the FNV and
blake3 folds, the tap-object stamp verification, the pinned-key GPG
binding — all real code with real tests, and the pinned key itself
was live-verified against a real signed release commit in an
isolated keyring exactly the way `build/gpg.rs` does it at build
time. What the audit found was NOT a gimmick but a family-law drift:
zylaxion's `sig` surface carried its own exit-code law (`TAMPERED`
exit 2) and row vocabulary (`FAIL`) where zejtron — the estate's gold
standard — runs the night-hit-2 law (`UNSIGNED` and `TAMPERED` both
exit 1 with the labeled error line; rows read `pass / unavailable /
refused`; the TAMPERED verdict names the first refusing depth). This
commit ports that law: same function, same UX, one family.

## The instruments and their results

### The identity check (the mandate's first seat)

`git config --global user.name` answers `rezky_nightky`,
`user.email` answers `130107241+oxyzenQ@users.noreply.github.com` —
the permanent identity, not "Z user".

### The pinned maintainer key, verified live

`gpg --import assets/gpg/maintainer-9877FF11433117A3.asc` into a
throwaway `GNUPGHOME`: the key imports cleanly — ed25519 primary
`42A3798A67CAA831A6B3A9269877FF11433117A3`, uid `rezky_nightky
(oxyzenQ)` — and the fingerprint matches
`assets/gpg/pinned-maintainer-fpr.txt` byte for byte. The pin is
single-sourced through `include_str!` on both the verifier
(`build/gpg.rs`) and the reporter (`src/ebpf/attest/mod.rs`), so the
two can never disagree about whose signature counts.

### The D5 pass path, proven on a real signed release commit

`git verify-commit 291c1e6` (zejtron's release HEAD, the exact
commit the owner's pasted analysis rendered AUTHENTIC 6/6 on its
clone leg) with the pinned key in an isolated keyring: **Good
signature from "rezky_nightky (oxyzenQ)"**, made by EDDSA subkey
`825D1B98FC8233A21FDF33266CB3A1E31A796990` which resolves to the
pinned primary — exit 0. That is verbatim the verification
`build/gpg.rs` performs at build time before stamping
`verified:<primary-fpr>`; the subkey-resolves-to-primary shape is
exactly the case the stamp lane and its tests document. The whole
key → commit → verdict chain is real machinery, proven live in this
sandbox — no gimmick anywhere in the D5 core.

### The fail-closed D5 states, verified as code and pins

The stamp grammar (`verified: / wrong-key: / no-key /
bad-signature / unsigned / no-vcs / unavailable / unstamped`)
byte-matches zejtron's `build/gpg.rs` apart from per-tool env names
(the diff is comments only). Every degraded state REFUSES with a
named sentence — `no-vcs` reads the exact family sentence "built
from a source snapshot without VCS evidence - the commit signature
cannot be verified here" — and the unknown-grammar arm fails
closed. The pure policy is pinnable without a keyring and is pinned:
`test/ebpf/attest_tests.rs` covers every state, and the no-vcs arm
is now pinned at the verdict level too (see the port below).

### The `-V` line, byte-parity with zejtron

zylaxion's `Depth-matrix:` line renders
`fp=... status=verified|tampered anchor=b3:... layers=d0:masked-words,d1:masked-words,d2:dual-fingerprint,d3:blake3-anchor (runtime depths; d4/d5 ride zylaxion sig)`
— the exact zejtron token stream with the tool's own name in the
scope note (the family design: each sibling names itself). The
partial-scope honesty the owner's analysis praised ("`-V` says
verified for the subset it can verify; `sig` says TAMPERED for the
full ladder") is the same behavior here, by the same construction.

## The finding — the family-law drift (and the port)

Side by side, `zylaxion sig` before this commit against zejtron's
current law (all read from source, both trees):

| Seat | zejtron (gold standard) | zylaxion before |
|---|---|---|
| TAMPERED exit code | 1 (both non-authentic classes) | 2 |
| Error line after the report | `error: SIGNATURE: TAMPERED (D5: ...)` labeled lane | none — hard exit |
| Row vocabulary | `pass / unavailable / refused` | `pass / FAIL` |
| D3-unreadable / D4-absent-stamp | `unavailable` — named, verdict stays honest | `FAIL` — counted as tampering |
| TAMPERED verdict line | names the first refusing depth + reason | count only `(5/6 depths verified)` |
| Unsigned / Authentic lines | `UNSIGNED (5/6)`, `AUTHENTIC (n/6; Dx unavailable...)` | same count shape (already parity) |

The exit-2 seat was the script-visible drift: a fleet script gating
"signature failure" reads 1 from zejtron and would read 2 from
zylaxion — and 2 is this tree's usage-error code, so a tampered
zylaxion binary was indistinguishable from a typo. The port lands
the zejtron night-hit-2 law whole:

- **`src/ebpf/attest/mod.rs`** gains the family `DepthStatus`
  (`Pass / Unavailable / Refused`, the word each row renders);
  `commit_signature_verdict` and `object_anchor_verdict` speak it;
  the D5 sentences align to zejtron's exact bytes (hyphen
  separators — the owner's pasted example quotes them verbatim).
- **`src/commands/sig.rs`** renders the family row frame (id+name
  padded to column 21, the status word, the em-dash, the detail —
  `D5 commit-signature  refused — ...`), splits its D2 refusal into
  zejtron's two named arms (anchor break vs fingerprint break — the
  provenance view now exposes the sub-facts), renders D3-unreadable
  as `unavailable` (never faked, never counted as tampering), and
  lands the verdict shapes: `AUTHENTIC (n/6; Dx unavailable on this
  host)`, `UNSIGNED (n/6)`, `TAMPERED (D5 commit-signature —
  <reason>)`. `print_sig_report` exits 1 on both non-authentic
  classes after rendering the labeled error line through this
  estate's own `error:` lane (the GNU `zylaxion:` prefix is this
  CLI's estate-wide voice; the message body is the zejtron byte
  shape). Usage errors keep exit 2.
- **The loader's anchor gate consumes the same three-state verdict
  fail-closed** — only `Pass` loads; `Refused` (drift) and
  `Unavailable` (absent stamp) both refuse the load. The gate's
  behavior is unchanged; only the vocabulary the sig row renders
  moved.
- **Tests**: `test/commands/sig_tests.rs` pins the new row shape,
  the refused vocabulary, the verdict-line arms (including the
  no-vcs snapshot arm reading TAMPERED by name — the owner's exact
  scenario) and the error-line bodies over hand-built ladders (the
  zejtron render-test pattern); `test/ebpf/attest_tests.rs` pins the
  three-state policy arms.
- **`scripts/audit/tamper-sig-probe.sh`** (the CI end-to-end tamper
  probe) now demands the family law: control arm exit 1 with
  `D5 ... refused`, tamper arm exit 1 with the verdict line naming
  the `D4 tap-object` row and its reason.
- **Docs**: `VERIFY_RELEASE.md` and `GLOSSARY.md` state the live
  exit law; this record carries the change.

What did NOT change, deliberately (the skip-if-peak law): the six
depths and their names (`tap-object` stays zylaxion's domain word,
as `camera-object` stays zejtron's), the masked-layer machinery and
its generator, the `-V` line, the field block (identity, contact,
fingerprint, anchor, commit, build-time, the zylaxion-only
attest-log line), the unsigned-class note, the self-hash closing
note, the banner frame, and the whole D4/D5 policy semantics (fail
closed, pinned key, snapshot refusal). No JSON lane was added —
zylaxion's CLI estate carries no `--json` surface anywhere, and
grafting one onto a single verb would be new surface, not family
parity.

## The re-runnable battery

| Claim | Instrument | Result (2026-12-12) |
|---|---|---|
| Gitconfig identity | `git config --global user.name/email` | rezky_nightky / 130107241+oxyzenQ@users.noreply.github.com |
| Pinned key is the documented maintainer key | isolated-keyring `gpg --import` + `--show-keys` vs the pin file | ed25519 primary 42A3...17A3, byte-exact match |
| The D5 pass path works on a real signed commit | `git verify-commit 291c1e6` (zejtron release HEAD) with the pinned key | Good signature, subkey → pinned primary, exit 0 |
| Stamp grammar parity | `diff build/gpg.rs` both trees | comments only — same state machine |
| `-V` line parity | source read of both `Depth-matrix:` lines | same token stream, tool name in the scope note |
| Fail-closed D5 | attest policy source + test pins | every state refuses by name, unknown grammar fails closed |
| Family exit law after the port | `print_sig_report` + sig_tests + tamper-sig-probe.sh | 0 authentic / 1 both non-authentic classes / 2 usage only |
| Compile-level proof | CI on this commit's head once it lands (the toolchain-less sandbox's documented division of labor) | the push's CI watch — armed; the pre-push main board (the task-8 head `e04d05b`) reads green on every visible lane via the HTML board, and this head rides the same lanes the moment the owner's PAT re-arms the push |

## The push-day re-run (the fresh-sandbox battery)

The sandbox recycled between the commit and the push; the battery
re-ran live before anything rode the wire, new hands, same
verdicts. The gitconfig still answers rezky_nightky (not "Z
user"), the pinned key re-imports byte-exact against the pin file,
and `git verify-commit 291c1e6` again answers Good signature from
"rezky_nightky (oxyzenQ)" through the pinned primary — the D5
core re-proven. The re-run's own out-hunt caught two sync seats
the first pass missed: INNOVATIONS carried the old exit-2 law in
present tense ("exits 2 on any tamper"), and the CHANGELOG's
Unreleased section had no night-independent-9 entry — both synced
in the follow-up commit before the push. The b3sum seat re-armed
the same honest way (the official 1.8.7 musl binary,
sha256-verified against the GitHub API digest, exact size match)
so the commit gate passed for real — no `--no-verify` — the
prebuilt parity gate reads in sync, and the CI watch on the
pushed head is the compile-level proof.

The first push rode at 10:32Z and the board came back red: six
lanes failed, every build-shaped one at build.sh section 1/5
(cargo fmt --check — five hunks the port left across sig.rs and
sig_tests.rs), so no lane ever reached the compile. The Kani lane
failed at its own install step (an infra flake, green on the prior
head). The sandbox then re-armed the whole toolchain the honest
way — rustup 1.98.1 (the root pin, rustfmt + clippy), the dated
nightly nightly-2026-09-18 with the checksum-pinned bpf-linker
0.11.1 through bootstrap-ebpf.sh, and the trixie-matched
libasound dev pair extracted into a local prefix — and ran the
entire check-all locally, the gate the CI seat owns. The sections
the red board never reached then caught four real defects: the
ported print_sig_report had stopped routing through the sig_report
test seam (dead code under deny(warnings) — the seam now takes the
collected ladder and the printer feeds it the same single pass),
ProvenanceView.verified duplicated the derivable
fingerprints/binding/anchor conjunction (removed; the test asserts
the three facts), and two clippy drifts (then_some,
explicit_auto_deref) reconciled. The local gate reads: fmt clean,
clippy -D warnings clean, 345 + 21 tests green — and the release
binary itself proves the family exit law live: `sig` exits 1 on
the unsigned class with the labeled error line, `-V` exits 0,
usage errors keep 2. The 10s A/B on the changed surface reads
parity (1-2ms both binaries on `-V` and `sig`).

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
