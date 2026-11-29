<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# local tools

The owner's local image/demo toolkit, carried from the sibling
zejtron estate's assets/tools.md. These are the commands that
produce the assets this repo ships - the rounded-corner logo
(`assets/zylaxion-original-logo-2026.png`, 1254x1254 with the 68px
corner radius) and the terminal demo captures (`assets/zylaxion-*.png`,
the 120x40 grid every demo screenshot uses). Nothing here builds or
tests the binary; the tools page exists so the asset shapes
reproduce exactly instead of drifting by hand.

### usually for rounder corner image

```sh
magick input.png \( -size 1254x1254 xc:none -fill white -draw 'roundrectangle 0,0 1253,1253 68,68' \) -alpha off -compose CopyOpacity -composite output.png
```

### for demo on terminal use this size

```sh
alacritty -o "window.dimensions.columns=120" -o "window.dimensions.lines=40"
```

### the digest-refresh ritual (night-art-master-1)

When an asset file changes, regenerate the three evidence sidecars in
the same commit — one command per lane, run at the repo root:

```sh
b3sum assets/gpg/* assets/qr/* assets/zylaxion-*.png > assets/signature.b3sum
sha512sum assets/gpg/* assets/qr/* assets/zylaxion-*.png > assets/signature.sha512sum
python3 - <<'EOF'
import hashlib, pathlib
files = sorted(p for p in pathlib.Path('assets').glob('**/*')
               if p.is_file() and p.suffix in ('.png', '.asc', '.txt'))
out = '\n'.join(f'{hashlib.shake_256(p.read_bytes()).hexdigest(64)}  {p}' for p in files)
pathlib.Path('assets/signature.shake256').write_text(out + '\n')
EOF
```

Then verify the three lanes read back clean (`b3sum -c`,
`sha512sum -c`, and the SHAKE256 check in
[signature-assets.md](signature-assets.md)) and commit the sidecars
with the asset. The SHAKE256 output length is always 64 bytes — the
explicit squeeze is the standard, not the library default.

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
