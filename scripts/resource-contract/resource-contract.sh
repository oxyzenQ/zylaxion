#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
# OS: Linux only — zylaxion is a Linux keyboard-sound tool; no other OS is supported.
#
# The realtime resource contract front door (night-cyber-blade-4): one
# canonical entry, the supermassive lineage's shape — bash is the front
# door, Python is the engine (/proc parsing, threaded uinput injection,
# monotonic clock arithmetic, and watchdog discipline are things bash
# cannot do well).
#
# Usage:
#   ./scripts/resource-contract/resource-contract.sh --self-test
#   sudo ./scripts/resource-contract/resource-contract.sh \
#       --binary /usr/bin/zylaxion --user zed
#
# The root lane is what the resource contract CI leg drives
# (scripts/ci/resource-contract-init.sh, PID 1 inside the KVM guest):
# the tap attached by the init, the sound staged, the real user
# created — the engine owns the measurement itself. The --self-test
# lane is the rootless unit battery: pure-Python checks of the parsers,
# the contract math, and the report rendering, runnable on any machine
# with a python3 and no kernel privileges at all.
#
# The root-owned pycache guard (night-cafe-1, the same law the
# supermassive entry carries): no bytecode caches beside the scripts,
# at any privilege level.
export PYTHONDONTWRITEBYTECODE=1

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# The self-test lane rides the sibling battery file: the engine file
# stays the measurement instrument, the battery stays the unit proof.
for arg in "$@"; do
        if [ "$arg" = "--self-test" ]; then
                exec python3 "${SCRIPT_DIR}/resource_contract_selftest.py" "$@"
        fi
done

exec python3 "${SCRIPT_DIR}/resource_contract.py" "$@"
