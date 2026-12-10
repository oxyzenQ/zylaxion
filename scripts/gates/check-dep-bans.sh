#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
# OS: Linux only — zylaxion is a Linux audio tool.
#
# DEPENDENCY BAN CHECK (the serde family law across the five locks)
#
# The owner's dependency law (night-improve-23, enforced since
# night-independent-5): the first-party tree carries no serde — the
# daemon IPC died and with it the last reason to serialize anything,
# so no manifest, no source file and no shipped binary may depend on
# the family. The weekly lane kept bumping the family anyway
# (commit 096fea9: serde 1.0.229 -> 1.0.230 across four locks),
# because three UPSTREAM chains still carry it as transitive
# passengers — and an unenforced law cannot tell a passenger from a
# stowaway. This gate is the difference.
#
# The law, per tracked Cargo.lock:
#
#   Cargo.lock + scripts/audit/harness/Cargo.lock (the audio estate):
#     serde, serde_json        — BANNED outright, no carve-out can
#                                ever admit them here;
#     serde_core, serde_derive — admitted only while reachable from
#                                `ndk`, the Android-only audio chain
#                                (cpal -> ndk -> num_enum ->
#                                num_enum_derive -> proc-macro-crate
#                                -> toml_edit -> toml_datetime ->
#                                serde_core/serde_derive) — inert on
#                                every Linux build, lockfile-only
#                                cross-target surface.
#   ebpf/Cargo.lock: the family is admitted only while reachable from
#     `aya-build` (aya-build -> cargo_metadata -> serde/serde_json):
#     host-side build probe of upstream aya-ebpf, never compiled into
#     the shipped bpfel-unknown-none object. Removing it means forking
#     aya — a permanent fork the project must rebase, traded for a
#     transient host-only path. Rejected.
#   proofs/Cargo.lock: the family is admitted only while reachable from
#     `proptest` (proptest -> bit-set/bit-vec -> serde/borsh -> ...):
#     a detached, publish=false dev instrument; nothing here ships in
#     any binary.
#   every other tracked lock (fuzz/Cargo.lock today) and any lock a
#     future lane adds: BANNED outright.
#
# The guard is REACHABILITY, not presence (the zejtron section-20
# shape, strengthened twice):
#   - a hand-added direct serde dependency in ebpf/Cargo.toml does
#     not remove aya-build from that lock, so a presence test keeps
#     passing while the documented carve-out ("only as upstream's
#     passenger") is already violated;
#   - a smuggled SECOND version of a family crate (a new
#     zylaxion-ebpf dependency on serde 1.0.999 beside aya-build's
#     1.0.230 passenger) hides behind the legit entry when the graph
#     is keyed by name alone. The graph here is keyed by
#     (name, version) with lockfile-exact edges, so every version
#     entry of a family crate must individually ride the root cause.
#
# The two enforcement seats (the same verdict, two views):
#   - deny.toml bans serde and serde_json BY NAME for the root
#     resolve — cargo-deny (the Security Audit workflow's hard gate
#     and check-all's [5/5] step) fails loudly if either ever enters
#     the root graph. cargo-deny never sees the detached ebpf/proofs/
#     harness workspaces, which is why this gate reads EVERY tracked
#     lock with no tool but python3's stdlib.
#   - this script (gate-keepers section 17) carries the full family
#     law across all five locks, locally and in the Gate-keepers lane
#     that rides every push and pull request.
#
# Usage: scripts/gates/check-dep-bans.sh
# Output: one line per carve-out passenger and per finding; the
#         summary states the verdict. Exit 0 clean / exit 1 on any
#         finding.

set -euo pipefail

python3 - <<'PYEOF'
import re
import subprocess
import sys
import tomllib
from collections import deque

FAMILY = ("serde", "serde_core", "serde_derive", "serde_json")

# lock path -> (root cause, family members the chain may carry)
CARVE_OUTS = {
    "Cargo.lock": ("ndk", ("serde_core", "serde_derive")),
    "scripts/audit/harness/Cargo.lock": ("ndk", ("serde_core", "serde_derive")),
    "ebpf/Cargo.lock": ("aya-build", FAMILY),
    "proofs/Cargo.lock": ("proptest", FAMILY),
}

ROOT_CAUSE_CHAINS = {
    "ndk": "the cpal Android audio chain (cpal -> ndk -> num_enum -> "
           "num_enum_derive -> proc-macro-crate -> toml_edit -> "
           "toml_datetime -> serde_core/serde_derive)",
    "aya-build": "the upstream aya-ebpf build probe "
                 "(aya-build -> cargo_metadata)",
    "proptest": "the upstream proptest property-exhaustion graph "
                "(proptest -> bit-set/bit-vec -> serde/borsh)",
}


def tracked_locks():
    out = subprocess.run(
        ["git", "ls-files", "--", "*Cargo.lock"],
        capture_output=True, text=True, check=True,
    ).stdout
    return sorted(line for line in out.splitlines() if line)


def parse_lock(path):
    """Return the (name, version) -> set of (name, version) graph.

    Dependency strings carry the version whenever a lock holds more
    than one version of a crate (Cargo's disambiguation format,
    e.g. 'serde 1.0.230'). A version-less string resolves to the one
    entry when the name is unambiguous, and to NOTHING when it is
    not - a ban gate fails closed: an ambiguous edge is not a shape
    the carve-outs document, and the unreachable family entries it
    leaves behind are findings, not noise.
    """
    with open(path, "rb") as fh:
        data = tomllib.load(fh)
    nodes = {}          # (name, version) -> True
    by_name = {}        # name -> set of versions
    raw_edges = []      # ((name, version), [dep strings or dicts])
    for pkg in data.get("package", []):
        name = pkg["name"]
        version = pkg.get("version", "?")
        node = (name, version)
        nodes[node] = True
        by_name.setdefault(name, set()).add(version)
        raw_edges.append((node, pkg.get("dependencies", [])))

    edges = {node: set() for node in nodes}
    for node, deps in raw_edges:
        for dep in deps:
            if isinstance(dep, str):
                match = re.match(r"(\S+)(?:\s+(\S+))?", dep)
                dep_name = match.group(1)
                dep_version = match.group(2)
            else:
                dep_name = dep.get("name", "")
                dep_version = dep.get("version")
            if dep_version is not None:
                target = (dep_name, dep_version)
                if target in nodes:
                    edges[node].add(target)
            else:
                versions = by_name.get(dep_name, ())
                if len(versions) == 1:
                    edges[node].add((dep_name, next(iter(versions))))
    return nodes, edges


def reachable_from(root_cause, nodes, edges):
    """Every (name, version) transitively reachable from any version
    of root_cause (the root cause's own entries excluded)."""
    start = deque(node for node in nodes if node[0] == root_cause)
    seen = set()
    while start:
        node = start.popleft()
        for target in edges.get(node, ()):
            if target not in seen:
                seen.add(target)
                start.append(target)
    return seen


def main():
    locks = tracked_locks()
    if not locks:
        print("dependency ban check: FAIL - no tracked Cargo.lock found")
        print("  (the gate must read the lock estate; a missing estate")
        print("   is a wiring defect, not a clean verdict)")
        return 1

    findings, carve_outs = [], []
    for lock in locks:
        nodes, edges = parse_lock(lock)
        present = sorted(
            node for node in nodes if node[0] in FAMILY
        )
        if not present:
            continue
        rule = CARVE_OUTS.get(lock)
        if rule is None:
            for node in present:
                findings.append(
                    "%s: %s %s - no carve-out exists for this lock; the"
                    " family is banned here outright" % (lock, *node)
                )
            continue
        root_cause, allowed = rule
        reach = reachable_from(root_cause, nodes, edges)
        for node in present:
            if node[0] in allowed and node in reach:
                carve_outs.append(
                    "%s: %s %s (passenger of %s)"
                    % (lock, node[0], node[1], root_cause)
                )
            elif node[0] not in allowed:
                findings.append(
                    "%s: %s %s - this member is banned in this lock even"
                    " inside the carve-out (only %s ride %s here)"
                    % (lock, node[0], node[1], "/".join(allowed), root_cause)
                )
            else:
                findings.append(
                    "%s: %s %s - present but NOT reachable from the"
                    " carve-out root cause '%s' (%s); a direct or"
                    " out-of-shape dependency, not upstream's passenger"
                    % (lock, node[0], node[1], root_cause,
                       ROOT_CAUSE_CHAINS[root_cause])
                )

    for line in carve_outs:
        print("  carve-out (upstream chain passenger): %s" % line)
    for line in findings:
        print("  BANNED: %s" % line)

    if findings:
        print("dependency ban check: FAIL (%d finding(s)) - the serde"
              % len(findings))
        print("family law is first-party since night-improve-23; a")
        print("finding means a family crate sat outside its guarded")
        print("upstream chain. Remove the dependency or re-shape the")
        print("carve-out deliberately (README doctrine, deny.toml).")
        return 1

    print("dependency ban check: clean - no first-party serde anywhere;")
    print("the family rides only the three shape-guarded upstream chains")
    print("(ndk for the root and harness Android audio locks, aya-build")
    print("for the ebpf build probe, proptest for the detached proofs")
    print("instrument); every other tracked lock carries zero family")
    print("crates (%d lock(s) read)." % len(locks))
    return 0


sys.exit(main())
PYEOF
