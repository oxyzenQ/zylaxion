#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
# OS: Linux only - zylaxion is a Linux keyboard-sound tool; no other OS is supported.
#
# zylaxion build gatekeeper — local CI before commit/push.
# Usage:
#   ./scripts/build.sh check-all [-q]
#   ./scripts/build.sh miri [--filter <pat>|--no-install|--full] [-q]
#
# check-all runs five checks in order:
#   1. cargo fmt --check   — formatting must be clean.
#   2. cargo clippy        — zero warnings allowed (-D warnings).
#   3. cargo test          — all unit + doc tests must pass.
#   4. cargo audit         — supply-chain CVE scan (v5.0.0+).
#   5. cargo deny          — supply-chain graph gate: crates.io-only
#                            sources, yanked entries denied, wildcards
#                            refused (night-deny-law-1, deny.toml).
#
# miri dispatches the undefined-behavior runner (scripts/lib/miri.sh
# owns the scope: the audited pure families, the admission law, and
# the stamp file contract) - the same command CI runs, so the local
# verdict and the CI verdict read from one implementation.
#
# -q / --quiet is the essentials-only shape (the zelynic interface):
# the per-step banners are suppressed, verdict-bearing lines still
# emit. A quiet run that ends silently is a green run.
#
# The audit step is OPTIONAL: if `cargo-audit` is not installed, the
# script prints a warning and continues instead of failing. This keeps
# the gatekeeper usable in fresh dev environments without forcing
# everyone to install cargo-audit. To enable the audit gate, install
# with:  cargo install cargo-audit
#
# The deny step ([5/5], night-deny-law-1) carries the same OPTIONAL
# contract with cargo-deny: absent binary means a printed warning and
# a pass. Enable it with:  cargo install cargo-deny

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORKSPACE_ROOT="${SCRIPT_DIR}/.."
MANIFEST="${WORKSPACE_ROOT}/Cargo.toml"

MODE="${1:---check-all}"
QUIET=0
# The miri runner's own flags (consumed by scripts/lib/miri.sh; the
# entry script only parses them so --filter's argument cannot be
# mistaken for a mode).
MIRI_FILTER=""
MIRI_NO_INSTALL=0
MIRI_FULL=0

case "$MODE" in
    check-all | --check-all)
        # night-improve-1: accept the bare `check-all` spelling (the
        # zelynic gate shape, `./scripts/build.sh check-all -q`) next to
        # the historical `--check-all` so muscle memory and docs written
        # for either project work unchanged.
        shift || true
        ;;
    miri | --miri)
        # night-dragon-maintenance-1: the miri mode - the audited
        # pure-families runner (night-dinner-6's containment, now with
        # the sibling zejtron's one-implementation-two-surfaces shape).
        shift || true
        while [ "$#" -gt 0 ]; do
            case "$1" in
                --filter)
                    if [ "$#" -lt 2 ]; then
                        echo "error: --filter needs a pattern argument" >&2
                        exit 1
                    fi
                    MIRI_FILTER="$2"
                    shift 2
                    ;;
                --no-install)
                    MIRI_NO_INSTALL=1
                    shift
                    ;;
                --full)
                    MIRI_FULL=1
                    shift
                    ;;
                -q | --quiet)
                    QUIET=1
                    shift
                    ;;
                *)
                    echo "Usage: ./scripts/build.sh miri [--filter <pat>|--no-install|--full] [-q|--quiet]" >&2
                    exit 1
                    ;;
            esac
        done
        # shellcheck source=lib/miri.sh
        source "${SCRIPT_DIR}/lib/miri.sh"
        run_miri
        exit 0
        ;;
    *)
        echo "Usage: ./scripts/build.sh check-all [-q]"
        echo "       ./scripts/build.sh miri [--filter <pat>|--no-install|--full] [-q]"
        exit 1
        ;;
esac

# The quiet flag rides the second position: `check-all -q`.
if [ "${1:-}" = "-q" ] || [ "${1:-}" = "--quiet" ]; then
    QUIET=1
fi

# The miri stamp banner (the sibling zejtron's contract): every
# build.sh invocation shows where the UB verification stands, so a
# contributor sees a STALE stamp before trusting a green run.
# shellcheck source=lib/miri.sh
source "${SCRIPT_DIR}/lib/miri.sh"
show_miri_status

banner() {
    # Verdict-bearing lines always emit; step banners honor -q.
    if [ "$QUIET" -eq 0 ]; then
        echo "$1"
    fi
}

banner "==> [1/5] cargo fmt --check"
cargo fmt --manifest-path "$MANIFEST" --all -- --check

banner "==> [2/5] cargo clippy"
# --all-features matches ci.yml and maintenance.yml exactly: a
# feature-gated warning must fail the local gate too, not only CI
# (night-zen-lts-2).
cargo clippy --manifest-path "$MANIFEST" --all-targets --all-features -- -D warnings

banner "==> [3/5] cargo test"
if [ "$QUIET" -eq 1 ]; then
    cargo test --manifest-path "$MANIFEST" --quiet
else
    cargo test --manifest-path "$MANIFEST"
fi

banner "==> [4/5] cargo audit (supply-chain CVE scan)"
if command -v cargo-audit >/dev/null 2>&1; then
    # Run cargo-audit against EVERY tracked Cargo.lock (the five-lock
    # estate, night-zen-1: root, fuzz/, ebpf/, proofs/,
    # scripts/audit/harness/)
    # — the same surface the Security Audit workflow verifies and the
    # Sunday security sweep classifies, so the local gate can never
    # certify a tree a sibling lock is poisoning.
    # `cargo audit` does NOT accept --manifest-path — the --file flag
    # names each lock from the workspace root.
    #
    # `--ignore RUSTSEC-xxxx-xxxx` can be added here for
    # acknowledged-but-unfixable advisories (none currently).
    #
    # `--no-fetch` is NOT used — we want fresh advisory DB
    # updates every run so we catch newly-disclosed CVEs.
    #
    # The list is null-delimited end to end (night-zen-2). Exit code
    # 0 = no vulnerabilities. Non-zero = at least one vulnerability
    # found; the first red lock fails the build (set -euo pipefail)
    # with the lockfile named in the echo right above it.
    while IFS= read -r -d '' lock; do
        echo "    auditing ${lock}"
        (cd "$WORKSPACE_ROOT" && cargo audit --file "$lock")
    done < <(git -C "$WORKSPACE_ROOT" ls-files -z -- '*Cargo.lock')
    echo "    OK  no vulnerabilities found."
else
    echo "    WARNING  cargo-audit not installed, skipping security scan."
    echo "    Install with:  cargo install cargo-audit"
    echo "    Then re-run:   ./scripts/build.sh check-all"
fi

banner "==> [5/5] cargo deny (supply-chain graph gate)"
# night-deny-law-1: the graph-shape axis the CVE scan does not own.
# deny.toml (workspace root) is the policy: crates.io-only sources,
# yanked lockfile entries denied, wildcard requirements refused.
# The hard verdict lives in the Security Audit workflow's deny job;
# locally this step is advisory, the same soft-skip-when-absent
# contract as cargo audit above.
if command -v cargo-deny >/dev/null 2>&1; then
    # cargo deny does NOT accept --manifest-path either — it reads
    # deny.toml and Cargo.lock from the current directory, so the
    # same cd-into-root contract applies.
    #
    # --locked is a global flag (before the subcommand): the gate
    # reads the committed lockfile and never resolves a fresh one
    # mid-verdict.
    (cd "$WORKSPACE_ROOT" && cargo deny --locked check advisories bans sources)
    echo "    OK  graph gate clean (sources, bans, advisories)."
else
    echo "    WARNING  cargo-deny not installed, skipping graph gate."
    echo "    Install with:  cargo install cargo-deny"
    echo "    Then re-run:   ./scripts/build.sh check-all"
fi

banner "==> All checks passed."
