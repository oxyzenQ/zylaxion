#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
# OS: Linux only — zylaxion is a Linux keyboard-sound tool; no other OS is supported.
#
# ZYLAXION IP-EVIDENCE TRIPLE-HASH MANIFEST GENERATOR
#
# Regenerates the three evidence manifests under IP-EVIDENCE/manifests/
# (BLAKE3, SHA-512, SHAKE256 with a 64-byte output) over every evidence
# file except the manifests themselves - the three lanes exclude each
# other by design, so no lane's edit ever churns its siblings. The
# manifest names are extensionless on purpose (the SHA256SUMS Unix
# convention), one name per lane, no lane writes into another's file.
#
# The governance standard (docs/MASTER-ASSET-GOVERNANCE.md, section 5)
# requires recalculating the manifests whenever an evidence file
# changes; this script is the one recalculation recipe, so a hand-
# edited manifest can never drift from the bytes it covers.
#
# Manifest format: pure `DIGEST  RELATIVE-PATH` lines, paths relative
# to IP-EVIDENCE/, sorted byte-wise (LC_ALL=C) for stable diffs. No
# comment lines - the BLAKE3 checker rejects them, so the format stays
# one thing everywhere. The format contract lives in the gate
# (scripts/gates/check-evidence-hashes.sh) and IP-EVIDENCE/README.md.
#
# Usage: run from the repository root:
#   bash scripts/dev/generate-evidence-manifests.sh
#
# Platform: UNIX-only (b3sum, sha512sum, python3). Not for Windows.

set -euo pipefail

for tool in b3sum sha512sum python3; do
	if ! command -v "${tool}" >/dev/null 2>&1; then
		echo "FAIL: ${tool} not on PATH - all three lanes need it (one"
		echo "generator, one standard: partial manifests would be the drift)."
		exit 1
	fi
done

cd IP-EVIDENCE

# The covered set: every evidence file, manifests excluded, byte-sorted.
FILES=$(find . -type f ! -path './manifests/*' | sed 's|^\./||' | LC_ALL=C sort)
if [ -z "${FILES}" ]; then
	echo "FAIL: no evidence files under IP-EVIDENCE/ - refusing to write"
	echo "empty manifests (an empty lane would verify nothing)."
	exit 1
fi

# BLAKE3 lane - the project's primary digest (256-bit default output).
# shellcheck disable=SC2086
b3sum ${FILES} >manifests/BLAKE3SUMS

# SHA-512 lane - the SHA-2 family's independent verification view.
# Intentional word splitting: FILES is the newline-sorted file list.
# shellcheck disable=SC2086
sha512sum ${FILES} >manifests/SHA512SUMS

# SHAKE256 lane - the SHA-3 XOF view at an explicit 512-bit output
# (hashlib.shake_256(data).hexdigest(64), the standard's pinned call).
# shellcheck disable=SC2086
python3 - ${FILES} >manifests/SHAKE256-512SUMS <<'PYEOF'
import hashlib
import sys

for path in sys.argv[1:]:
	with open(path, "rb") as fh:
		digest = hashlib.shake_256(fh.read()).hexdigest(64)
	print("%s  %s" % (digest, path))
PYEOF

echo "OK: three lanes regenerated over $(printf '%s\n' "${FILES}" | wc -l) evidence files:"
echo "  manifests/BLAKE3SUMS"
echo "  manifests/SHA512SUMS"
echo "  manifests/SHAKE256-512SUMS"
