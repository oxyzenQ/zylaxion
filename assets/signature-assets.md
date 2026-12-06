<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# asset signature checksums

Three-lane evidence checksums for every image under `assets/` and for
the D5 GPG trust anchors under `assets/gpg/` — the authenticity
record for LTS usage. BLAKE3 is the fast primary lane, SHA-512 the
classical independent lane, and SHAKE256 (NIST SHA-3 XOF, fixed
64-byte output) the algorithm-diversity lane: three hash families,
one signed set, so no single digest or toolchain revision stands
between an asset and its proof. A logo that does not reproduce its
digests here is a fake, a duplicate, or a silent re-encode, and none
of those ships: the digests are the one command any release, mirror,
or fork page can run before trusting an image file. A swapped or
re-keyed `gpg/maintainer-9877FF11433117A3.asc` fails by name before
it can vouch for anything. The lane set matches the release
tarballs' own triple-checksum proof (SHA-512 + BLAKE3 + SHAKE256,
[VERIFY_RELEASE.md](../docs/VERIFY_RELEASE.md)) — one evidence
standard across the project.

night-dragon-maintenance-X1 (2026-11-02): every image under `assets/`
(the original logo plate, the status-verbose capture, and the three
donation qr codes) carries a recorded BLAKE3 digest, so a future swap,
duplicate, or re-encoded fake of the logo is detectable against the
committed bytes. The digests were produced with the canonical `b3sum`
CLI and cross-verified against an independent BLAKE3 implementation
before landing. The sibling cosmostrix signature table agrees where
the trees share bytes: `qr/bitcoin.png` and `qr/solana.png` hash
identically in both repositories, which pins the two ledgers to each
other.

night-netrunner-Z1 (2026-11-23) extends the signed set past the
images to the GPG trust anchors: `gpg/maintainer-9877FF11433117A3.asc`
and `gpg/pinned-maintainer-fpr.txt` — the two
files the D5 commit-signature lane reads as its pin (build/gpg.rs
verifies, the runtime policy in src/ebpf/attest/ reports). A swapped
or re-keyed key file now fails `b3sum -c` by name BEFORE it can
vouch for anything, closing the one tamper surface the lane's own
docs left to "a visible diff": the diff is also a checksum mismatch.

night-cyber-blade-1 (2026-12-07) re-keys the trust anchors to the
owner's LTS key: the anchor file is now the new ed25519 primary
`42A3798A67CAA831A6B3A9269877FF11433117A3` (long id
`9877FF11433117A3`), fetched from two independent out-of-band sources
(keyserver.ubuntu.com and the owner's GitHub gpg_keys record, both
imported in isolated keyrings and cross-checked fingerprint set for
fingerprint set — primary, AUTH subkey, both signing subkeys, the
same expiries the owner published). The retired primary
`F5324E0967F104D58CE025F347A50AEF4B65AAC2` and its anchor file are
gone from the tree; its record lives in the git history and the
frozen audits. The release lane signs with the SIGN-CI subkey
`04A4E2E83F008DB5EDD3E3C8FE651912005874A7` pinned by fingerprint in
the release workflow. The zelynic estate still pins the retired
primary until its own migration lands, so the two ledgers' cross-pin
on the anchor rows is paused — the sibling tables stay byte-identical
to the retired key era and remain the honest record of it.

night-art-master-1 (2026-11-29) completes the triple-hash evidence
standard: the SHA-512 and SHAKE256 lanes joined the BLAKE3 lane, each
generated over the identical tracked bytes with the sorted-set rule —
`sha512sum` for the classical lane, and SHAKE256 squeezed to a fixed
64-byte output (128 hex chars; the length is explicit, never the
library default, because output bits are not security bits). The two
anchors' new-lane digests match the zelynic estate's tables
byte-for-byte, so the cross-pin between the two ledgers now holds on
all three lanes, not just BLAKE3. The machine-readable sidecars are
[signature.b3sum](signature.b3sum),
[signature.sha512sum](signature.sha512sum), and
[signature.shake256](signature.shake256), kept in `digest  path`
format so the checks below are the whole protocol.

night-art-master-1 (2026-11-30) completes the provenance layer
around this registry: the identity's raw pick, its two superseded
states, and a byte-identical master twin now live under
[IP-EVIDENCE/](../IP-EVIDENCE/README.md) with their own triple-hash
manifests, and gate-keepers section 15
(`scripts/gates/check-evidence-hashes.sh`) fails the build when
either registry drifts. The two registries pin different bytes by
design: these sidecars pin the live `assets/` estate, the evidence
manifests pin the provenance record.

Tools: `cargo install b3sum` (the BLAKE3 team's canonical CLI),
`sha512sum` (coreutils), and any SHA-3 implementation with an
explicit output length (Python's `hashlib.shake_256` below).

Verify the whole signed set in one run from the repo root — any
mismatch means the file on disk no longer matches the signed asset:

```bash
b3sum -c assets/signature.b3sum
sha512sum -c assets/signature.sha512sum
python3 -c "import hashlib,sys; bad=[p for l in open('assets/signature.shake256') for d,p in [l.strip().split('  ',1)] if hashlib.shake_256(open(p,'rb').read()).hexdigest(64)!=d]; print(bad or 'SHAKE256: all OK'); sys.exit(bool(bad))"
```

| file | bytes | blake3 |
|------|-------|--------|
| gpg/maintainer-9877FF11433117A3.asc | 2,395 | `ed1bc60b5ef7abbdb6dc281af7111ba6b7cb0769c9c97221f681407cdf25bb89` |
| gpg/pinned-maintainer-fpr.txt | 40 | `82e5cf3a2f5d54cde3ac6023c164444c6a0841b0c37a5aef2429cea95a05b14f` |
| zylaxion-demo-status-verbose.png | 323,054 | `cbb15746d0bf6af948d8daee2a7cd38f65db31518378f571c40aaa9efd9715eb` |
| zylaxion-original-logo-2026.png | 1,347,996 | `31081091ede857e08a78ba2fe9e923fac71bbb52e1c08679c53719f195286837` |

night-business-1 (2026-12-01): the three donation QR codes left the
tree and this signed set — their addresses are retired and the wallets
behind them were deleted, so the addresses have no owner anymore (the
full warning lives in the README's support policy and
COMMERCIAL_LICENSE.md section 7; never send funds to any address seen
earlier). Their table rows and sidecar lines are withdrawn; the
cross-pin those two rows carried against the sibling estate's QR bytes
no longer applies. night-cyber-blade-1 (2026-12-07) re-keys the two
gpg anchor rows to the LTS key; the anchor digests above are the LTS
era's.

The status-verbose capture is pinned on the same terms as the logo:
it is the README's demo face, so a re-encoded or substituted capture
is detectable against the committed bytes too.

When an asset legitimately changes, refresh the matching row in the
same commit that replaces the file, and regenerate all three sidecar
lanes over the new bytes (the commands above are the whole ritual;
[tools.md](tools.md) carries the toolkit that produced the assets).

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
