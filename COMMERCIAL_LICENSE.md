<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zylaxion Commercial License

zylaxion is dual-licensed:

- **AGPL-3.0-only** for open-source use (see [LICENSE](LICENSE)).
- **Commercial License** for proprietary and commercial use (this document).

If your use of zylaxion can satisfy the copyleft obligations of the
AGPL-3.0-only — including releasing your modifications, integrations, and
the corresponding source code to anyone you distribute to — you do not
need to pay anything. The AGPL path is complete, free, and first-class;
it is not a trial. The Commercial License exists for the uses AGPL
cannot honestly cover: keeping your modifications proprietary,
embedding zylaxion in a closed product, or redistributing it under
different terms.

---

## 1. Who Needs a Commercial License

You need a Commercial License if any of the following describe your use:

- **Production use at a company** — running zylaxion on commercial
  workstations, kiosks, demo units, or developer fleets, where the AGPL's
  copyleft obligations (open-sourcing your modifications and
  integrations) cannot or will not be met.
- **Product embedding** — shipping zylaxion (or a derivative of its
  synthesis engine) inside a closed hardware or software product,
  appliance, or image.
- **SaaS and content offerings** — providing a hosted or packaged
  experience whose value depends on zylaxion, where you would otherwise
  be obligated to release your service's zylaxion-related source code.
- **Redistribution under different terms** — distributing zylaxion (or a
  derivative) under terms other than AGPL-3.0-only.
- **Any use that cannot meet AGPL-3.0 copyleft obligations** — when in
  doubt about whether your use complies, that doubt is the signal to
  either study [LICENSE](LICENSE) carefully or buy the license that
  removes the question.

## 2. Who Does NOT Need One

The following uses are fully covered by AGPL-3.0-only and cost nothing:

- **Personal use** — keyboard sound on your own machines.
- **Hobby projects** — experiments, home labs, self-hosted setups,
  stream setups you do not sell.
- **Non-commercial research** — academic study, benchmarking,
  measurement, and publication of results.
- **Education** — teaching, coursework, and learning.
- **Open-source contributions back to upstream** — forking, fixing,
  extending, and opening PRs against this repository. The
  [trademark policy](TRADEMARK.md) governs the Marks, not this
  license; contribution forks keep the name unchanged and are welcome
  without permission or payment.

## 3. Pricing

Prices are pegged to USD, payable through the owner-arranged payment
lane (see [Payment](#7-payment) below). Tiers are self-declared by the buyer in
good faith — pick the tier that honestly matches your situation; nobody
audits you, but misrepresenting revenue to underpay is a breach of the
license terms.

| Tier                 | Price                                                           | Target                                                                   |
| -------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------ |
| Personal             | Free (AGPL-3.0)                                                  | Hobby, personal, non-commercial, open-source contributions               |
| Professional         | $1,899/year                                                     | Solo devs, freelancers, revenue under $100K/year                         |
| Business             | $2,199/year                                                     | SMB, revenue $100K–$10M/year                                             |
| Enterprise Internal  | $19,999/year                                                    | Enterprise >$10M/year, internal use only, NO redistribution              |
| OEM / Redistribution | $79,999/year OR $129,999 one-time + $25,999.80/year maintenance | Embedding or reselling in a shipped product; redistribution rights       |

**Professional, not $99.** Professional ($1,899/year) is the entry
paid tier: single-seat for solo developers and freelancers at revenue
under $100K. The former Individual ($99/year) tier is retired in this
revision — any Individual-tier customer who bought before this
revision is grandfathered at $99 for the term they bought. Teams from
$100K of revenue ride Business. The architecture licensed is
identical; the price is the honest cost of a serious LTS project, not
a volume discount.

**Why $1,899, not $99.** This is a serious LTS project: the tree
ships dated audit documents, formal declarations, and claims that are
verifiable from the source, and that burden is paid on every release.
The commercial buyer is a professional whose infrastructure value
pays off the license in one shift. The $99 Individual tier was
retired in this revision and the ladder now matches the
serious-tool standard set across the portfolio (zelynic, zejtron).

**Enterprise Internal vs OEM / Redistribution.** Enterprise Internal
($19,999/year) is internal use only — run zylaxion on any number of
hosts inside the enterprise, build internal tooling around it, but
do not embed or resell it in a distributed product. OEM /
Redistribution ($79,999/year, or $129,999 one-time + 20%/year
maintenance) grants redistribution rights: embed the eBPF input tap,
the daemonless control plane, the Zactrix Engine, and the zero-sample
DSP discipline inside a shipped product.

**OEM pricing note:** the OEM tier offers two equivalent paths —
annual ($79,999/year) for buyers who prefer opex, and perpetual
($129,999 one-time + $25,999.80/year maintenance, i.e. 20%) for
buyers who prefer capex and want to cap long-term risk. Total cost
over multi-year horizons:

- 1 year: annual = $79,999; perpetual = $155,998.80
- 3 years: annual = $239,997; perpetual = $207,998.40
- 5 years: annual = $399,995; perpetual = $259,998
- 10 years: annual = $799,990; perpetual = $389,997

The perpetual option is not stackable with the multi-year discount.
Grandfathering applies to whichever path the buyer purchased.

**Why $79,999 and not $29,999.** zylaxion is the only tool in the
Linux ecosystem that ships eBPF input-event capture wired directly
to a procedural DSP engine. Not "one of a few" — one of one. Every
other approach (userspace daemon, evdev grabber, LD_PRELOAD, sample
player) violates at least one of the four constraints the tool
exists to satisfy: zero daemon, no device grab, hotplug-safe by
construction, zero config file. The architecture is not redundant;
it is the minimum sufficient shape for the constraint set. The
$79,999 anchor reflects that uniqueness, calibrated below the
zelynic and cosmostrix OEM anchors ($149,999) — whose categories
have competitors — and modestly above zejtron's ($99,999) — whose
category has Sysdig, Plixer, and dozens of CLIs. A first mover in
a category that does not yet exist prices the category, not the
LOC.

Notes:

- **Revenue thresholds** refer to your total annual revenue (company or
  individual, whichever applies), not your zylaxion-specific revenue.
- **Multi-year discount** (owner discretion): 20% off a 2-year term,
  30% off a 3-year term.
- **The ladder climbs with the work.** zylaxion's value increases
  year by year; the owner re-prices the business end of
  the ladder as the project compounds. Grandfathering is the standing
  rule: buyers who paid before a price move are grandfathered at the
  price they bought, for the term they bought. The business end moves
  with the work: Business $2,199/year and Company $29,999/year were
  the owner's pricing call for zylaxion (night-improve-17) — Personal
  stays free, and the Individual ($99/year) tier was retired in this
  revision (night-price-2): Professional ($1,899/year) is the entry
  paid tier, and Individual-tier buyers are grandfathered at the
  $99 they bought, for the term they bought. Existing Company-tier
  customers at $29,999 keep their purchased price for their purchased
  term — the Company tier is renamed to OEM / Redistribution with
  identical rights, so nothing changes for existing buyers, and the
  earlier $9,199 cohort is grandfathered the same way. New licenses
  follow the current table ($79,999/year or $129,999 perpetual +
  20%/year).
- **Redistribution rights** are granted at the OEM / Redistribution
  tier only. Trademark licensing is separate — see
  [TRADEMARK.md](TRADEMARK.md).
- No free tier above Personal is granted without explicit owner
  approval.

### Unauthorized Use

zylaxion's code is open to read, learn from, and build on — under
AGPL-3.0-only's honest terms, or under a paid Commercial License.
What is NOT open is taking it: stealing the code, forking it
illegally, stripping or ignoring the license, or shipping it
inside a closed-source commercial product — whether done by a
company or by an individual — without contacting the owner
(rezky_nightky / oxyzenQ,
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me)) and paying
for the license first. It is theft — not a gray area, not a
loophole, not a clever business move: the theft of one person's
years of work, a breach of AGPL-3.0-only and of this Commercial
License. If closed source is what you need, the commercial tiers
exist precisely for that; buy the one that matches your use. If you
cannot or will not pay, the AGPL path is complete and free —
open-source what you build. There is no third path that leaves you
clean.

## 4. What You're Actually Licensing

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
source under AGPL-3.0-only, the Personal tier is free. This is
technology licensing, not a keyboard-sound subscription. The
$79,999/year OEM / Redistribution tier is priced against the cost of
replicating the architecture in-house (an estimated 6-12 months of
R&D), not against consumer keyboard sound products.

The OEM / Redistribution tier is not priced for a keyboard sound
binary. It licenses the embeddable DSP architecture — the eBPF input
tap, the daemonless control plane, the Zactrix Engine (LTS-frozen
with six proofs), the zero-sample DSP discipline, and the
micro-randomization law — for adaptation into embedded devices, game
engines, accessibility tools, and hardware keyboards. See "Use Cases
Beyond Keyboard Sound" (section 5 below, mirrored in the README).
The OEM / Redistribution price reflects the architectural surface,
not the proof-of-concept application.

## 5. Use Cases Beyond Keyboard Sound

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

## 6. What Each Tier Grants

Every paid tier — Professional, Business, Enterprise
Internal, and OEM / Redistribution — grants, for the license term:

- **Use without AGPL copyleft** — the right to use, modify, and integrate
  zylaxion in your products and infrastructure without the obligation to
  open-source your modifications.
- **Priority support** — your licensing and integration questions are
  answered ahead of the free queue.
- **Internal modification rights** — private forks and patches for your
  own use, with no disclosure requirement.

The **Professional** tier adds the response SLA the table names, on
top of the queue priority every paid tier holds.

The **Enterprise Internal** tier additionally covers enterprise-scale
internal use: run zylaxion on any number of hosts inside the
enterprise and build internal tooling around it — with no
redistribution rights.

The **OEM / Redistribution** tier additionally grants:

- **Redistribution rights** — the right to distribute zylaxion (or your
  derivative of it) as part of your own offering, under your own terms,
  to your customers. This is the only tier that carries it.
- Rebranding and redistribution of the Marks still requires separate
  trademark permission — see [TRADEMARK.md](TRADEMARK.md).

## 7. Payment

Payment is **USD-pegged and arranged directly with the owner**: send a
licensing inquiry first (section 8 below), and the owner replies with
the payment arrangement for the chosen tier and term — a private,
one-time path verified by both sides before any money moves. When the
arrangement is a cryptocurrency transfer, the exchange rate is taken
from CoinGecko or CoinMarketCap at the moment of the transaction
agreement, same as before.

**This repository publishes no payment addresses, and it never will
again.** Public addresses are a phishing and impersonation hazard: a
scammer only needs to paste a look-alike address, and a retired
address can never be reclaimed.

**Warning to anyone who saw earlier versions of this document
(night-business-1, 2026-12-01):** the cryptocurrency addresses and the
QR images this document once published (Solana, Ethereum, Bitcoin) are
RETIRED. The wallets behind them were deleted; those addresses have no
owner anymore. Never send money of any amount to any address you saw
in an earlier README, license document, or QR code — funds sent there
are unrecoverable. Every legitimate payment lane starts at
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me).

Donation policy: [Open Collective](https://opencollective.com/oxyzenQ-systems)
is the one public support lane; cryptocurrency donations ride the same
private contact arrangement as commercial payments.

## 8. Verification Process

1. **Send a licensing inquiry** to [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me)
   (or open a GitHub issue at [@oxyzenQ](https://github.com/oxyzenQ))
   naming your chosen tier and term.
2. **Agree the payment arrangement** with the owner inside the inquiry
   thread — the private, one-time path for your tier (section 7).
3. **Pay through the agreed arrangement** and submit the proof
   (transaction hash or receipt) by replying to the inquiry thread.
4. **The owner verifies the payment** — amount, recipient, and
   settlement.
5. **License PDF issued within 48 hours** of verification, sent to
   your inquiry email.

The license PDF names the licensee, the tier, the term, and the grant
scope. Keep it; it is the proof of your commercial rights.

## 9. Contact

- **Licensing email**: [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me)
- **GitHub**: [@oxyzenQ](https://github.com/oxyzenQ)

For trademark matters, see [TRADEMARK.md](TRADEMARK.md) — commercial
licensing and trademark licensing are separate.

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
