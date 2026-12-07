#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
# OS: Linux only — zylaxion is a Linux keyboard-sound tool; no other OS is supported.
#
# The resource contract init (night-cyber-blade-4, the supermassive
# lineage's shape): PID 1 inside the KVM micro-VM booted by
# .github/workflows/resource-contract.yml. The bring-up half runs on
# the runner (the pinned toolchain, the release-shape payload build —
# a guest cannot host a Rust toolchain); THIS script is the other
# half — the clean stage inside the guest: the kernel surfaces, the
# staged sound/input modules, the sound node posture, the install
# step, the real user, the bpftool promotion, the tap attach with the
# SUDO_USER hand-over — then the realtime resource contract engine
# (scripts/resource-contract/) measures the whole session.
#
# Contract: the engine owns the RRC-RESULT / RRC-CONTRACT / RRC-VERDICT
# sentinels (the serial console is the relay, the VM cannot pass exit
# codes through qemu — the supermassive verdict law kept verbatim).
# This init owns the surfaces the engine cannot see: the mounts, the
# module chain, the install step. If the engine dies without printing
# a verdict (a crash, an outer timeout kill), the init prints the
# failing verdict itself — the relay never goes silent.
#
# PID-1 rules (the zelynic kernel-floor lessons, kept): no systemd
# here — this script owns every mount; it must NEVER exit without
# ending the VM, and the exit rides qemu's isa-debug-exit port device
# (reboot(2) poweroff silently no-ops in a direct-boot guest) — see
# guest_exit.

set -u
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

# The root-owned __pycache__ wall, shell layer (night-cafe-1): the
# engine this script spawns inherits dont-write-bytecode, so no
# repo-local bytecode lands beside the scripts.
export PYTHONDONTWRITEBYTECODE=1

FAILURES=0

note() {
        echo "RRC-RESULT: $1 - $2"
        if [ "$2" != "PASS" ]; then
                FAILURES=$((FAILURES + 1))
        fi
}

guest_exit() {
        # The deterministic VM exit (the zelynic run-4 lesson): qemu's
        # isa-debug-exit device ends the VM the moment one byte lands
        # on port 0xf4; /dev/port is the root-writable port-I/O
        # window (seek = the port number), and the written value 0
        # makes qemu exit with status 1 — the rc the workflow's boot
        # step accepts as the guest's deliberate exit, the RRC-*
        # sentinel lines being the verdict.
        #
        # The drain beat (night-improve-27): the tail rows and the
        # verdict ride the kernel's console ring and the emulated
        # UART, and qemu ends the guest the instant the port byte
        # lands — on a fast runner that race beat the serial drain.
        # Two seconds lets every console byte land before the exit.
        sleep 2
        printf '\x00' | dd of=/dev/port bs=1 seek=244 count=1 2>/dev/null || true
        # Belts, in order: the raw poweroff syscall (if this guest
        # ever grows an ACPI S5 path), then the sleep loop (never
        # spin the runner's budget — the outer timeout owns the last
        # resort).
        python3 -c 'import os; os.sync(); os.reboot(os.LINUX_REBOOT_CMD_POWER_OFF)' 2>/dev/null || true
        while true; do sleep 60; done
}

Z=/opt/zylaxion
if ! cd "$Z"; then
        echo "RRC-VERDICT: FAIL (cannot cd $Z — rootfs assembly bug)"
        guest_exit
fi

# ── the kernel surfaces, before anything that needs them ─────────────
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs dev /dev
exec >/dev/console 2>&1
# The leg name rides the kernel command line (rrc=), the same channel
# the console and panic flags ride — no rootfs rebuild per leg.
leg=latest
for word in $(cat /proc/cmdline 2>/dev/null); do
        case "$word" in
        rrc=*) leg="${word#rrc=}" ;;
        esac
done
echo "RRC: init booted, kernel $(uname -r), leg ${leg}"

# A hostname for the guest (sudo prints an "unable to resolve host"
# line on every invocation in a hostless guest — noise in every
# captured row; one line kills it).
hostname zylaxion-vm 2>/dev/null || true
echo "127.0.0.1 zylaxion-vm" >> /etc/hosts 2>/dev/null || true

# The floor law, one direction here: the resource contract measures on
# an at-or-above-floor kernel (the workflow resolves the newest kernel
# the runner's own distro pockets serve). A drift below the floor is
# the resolver lying — fail loudly, never measure the wrong world.
kver=$(uname -r)
major=${kver%%.*}
minor=$(echo "$kver" | cut -d. -f2 | grep -oE '^[0-9]+' || echo 0)
if [ "${major:-0}" -gt 5 ] || { [ "${major:-0}" -eq 5 ] && [ "${minor:-0}" -ge 15 ]; }; then
        note "kernel $kver is at or above the 5.15 documented floor" PASS
else
        note "kernel (uname -r = $kver, wanted >= 5.15 — the staging drifted below the floor)" FAIL
fi

# Everything the session needs (PID 1 owns them all): tmpfs scratch,
# bpffs (the pin surface), devpts (the pseudo-terminal shape sudo's
# PAM stack probes), loopback. No egress: the measurement is offline
# by design — zylaxion needs no network, and a deterministic guest
# beats a wired one.
if mount -t tmpfs tmp /tmp &&
        mount -t tmpfs run /run &&
        mkdir -p /sys/fs/cgroup /sys/fs/bpf /dev/pts &&
        mount -t cgroup2 none /sys/fs/cgroup 2>/dev/null &&
        mount -t bpf bpf /sys/fs/bpf &&
        mount -t devpts devpts /dev/pts &&
        ip link set lo up 2>/dev/null; then
        note "kernel surfaces (proc, sysfs, devtmpfs, bpffs, devpts, loopback)" PASS
else
        note "kernel surfaces" FAIL
fi

# The unprivileged-bpf posture, named for the archive (informational —
# a kernel policy is not a defect), then opened for the boot the same
# way the supermassive battery opens it: the player's control-plane
# ops cross the gate, and the distro default shuts it. The engine's
# rows name the posture they ran under.
echo "RRC: unprivileged bpf posture at boot: $(cat /proc/sys/kernel/unprivileged_bpf_disabled 2>/dev/null || echo absent)"
sysctl -w kernel.unprivileged_bpf_disabled=0 >/dev/null 2>&1 || true

# ── the staged module chain (the guest's sound and keyboard) ─────────
# The workflow extracts the .ko files from the SAME kernel's module
# debs (same-suite vermagic by construction) into $Z/modules/. The
# insmod order is the dependency order. uinput is the special case
# (night-badas-4 round 2, verified live): many kernels build it INTO
# vmlinuz, so a missing uinput.ko is the expected shape — the honest
# evidence is the driver's device surfaces, /sys/module/uinput kept
# for kernels that do populate it.
MODDIR="$Z/modules"
for mod in soundcore snd snd-timer snd-pcm snd-dummy uinput; do
        KO=$(find "$MODDIR" -name "${mod}.ko*" 2>/dev/null | head -1)
        if [ -z "$KO" ]; then
                if [ "$mod" = "uinput" ] &&
                        { [ -e /sys/module/uinput ] || [ -e /dev/uinput ] ||
                                [ -e /sys/class/misc/uinput ]; }; then
                        note "module uinput built into the kernel (no .ko staged)" PASS
                        continue
                fi
                note "module $mod staged from the kernel's own debs" FAIL
                continue
        fi
        if insmod "$KO" 2>/dev/null || grep -q "$mod" /proc/modules; then
                note "module $mod loaded" PASS
        else
                note "module $mod (insmod $(basename "$KO"))" FAIL
        fi
done

# The Debian input split (night-runner-1/2, the same law the
# supermassive staging carries): a kernel that ships evdev as a module
# needs the whole chain staged in dependency order; a kernel that
# builds them in stages nothing, which is the honest no-op shape.
for mod in serio libps2 i8042 evdev; do
        KO=$(find "$MODDIR" -name "${mod}.ko*" 2>/dev/null | head -1)
        if [ -z "$KO" ]; then
                echo "RRC: no ${mod}.ko staged (this kernel builds it in)"
                continue
        fi
        if insmod "$KO" 2>/dev/null || grep -q "$mod" /proc/modules; then
                note "module $mod loaded (the input split)" PASS
        else
                note "module $mod (insmod $(basename "$KO"))" FAIL
        fi
done

# The sound card is the measurement's stage: snd-dummy must have
# registered card 0 before the engine's cold start opens it.
sleep 1
if [ -e /proc/asound/card0 ]; then
        note "the ALSA sound card registered (/proc/asound/card0)" PASS
else
        note "the ALSA sound card registered (/proc/asound/card0)" FAIL
fi
if [ -e /dev/uinput ]; then
        note "the uinput device node is present (/dev/uinput)" PASS
else
        note "the uinput device node is present (/dev/uinput)" FAIL
fi

# ── the sound node posture (night-dinner-5d) ─────────────────────────
# udev never runs in an initramfs guest; the desktop's /dev/snd
# posture (root:audio 0660) is applied by hand — the engine's real
# user needs exactly this node half.
groupadd -f audio 2>/dev/null || true
if [ -d /dev/snd ] && ls /dev/snd/* >/dev/null 2>&1; then
        if chgrp audio /dev/snd/* 2>/dev/null &&
                chmod 660 /dev/snd/* 2>/dev/null; then
                note "the sound nodes carry the desktop posture (root:audio 0660)" PASS
        else
                note "the sound nodes carry the desktop posture (root:audio 0660)" FAIL
        fi
else
        note "the sound nodes exist under /dev/snd" FAIL
fi

# ── the install step (zero to hero: the payload lands in /usr/bin) ───
# The way install-on-my-machine.sh lands it, minus systemd (no init
# system lives in an initramfs guest).
if install -Dm755 "$Z/zylaxion" /usr/bin/zylaxion; then
        if /usr/bin/zylaxion -V >/dev/null 2>&1; then
                note "the payload is installed and answers -V at /usr/bin/zylaxion" PASS
        else
                note "the payload answers -V at /usr/bin/zylaxion" FAIL
        fi
else
        note "install -Dm755 \$Z/zylaxion /usr/bin/zylaxion" FAIL
fi

# ── the real user (the no-input-group law) ────────────────────────────
# zed is the guest's real user: in the audio group (the sound nodes),
# in NO input group — the keystrokes reach the tap through the kernel
# probe, never through a device grant. Idempotent: the engine's sudo
# lane rides this name.
useradd -m -s /bin/bash zed 2>/dev/null || true
usermod -aG audio zed 2>/dev/null || true
if id zed >/dev/null 2>&1; then
        note "the real user zed exists (audio group, no input group)" PASS
else
        note "the real user zed exists (audio group, no input group)" FAIL
fi

# ── the counter witness (night-dragon-lts) ────────────────────────────
# The engine's tap-memory lane reads bpftool; noble ships bpftool as
# a uname-keyed wrapper that exits 2 for any other kernel, and this
# guest boots archive kernels no noble tools package names. The
# versioned binary itself is kernel-agnostic — the init promotes the
# highest installed versioned binary onto PATH. Best-effort: a guest
# image without any versioned binary keeps the engine's honest SKIP
# classification.
BPFTOOL_BIN="$(ls /usr/lib/linux-tools/*/bpftool 2>/dev/null | sort -V | tail -1)"
if [ -n "$BPFTOOL_BIN" ]; then
        if ln -sf "$BPFTOOL_BIN" /usr/local/bin/bpftool; then
                note "the tap-memory witness rides bpftool ($BPFTOOL_BIN)" PASS
        else
                note "bpftool symlink onto /usr/local/bin" FAIL
        fi
else
        echo "RRC: bpftool absent in the guest image — the tap-memory row degrades to the honest SKIP"
fi

# ── the tap attach (the SUDO_USER hand-over, the exact environment
# `sudo zylaxion attach` produces) ─────────────────────────────────────
if [ -x /usr/bin/zylaxion ]; then
        if SUDO_USER=zed /usr/bin/zylaxion attach >/dev/null 2>&1; then
                note "the tap attaches with the SUDO_USER hand-over" PASS
        else
                note "the tap attaches with the SUDO_USER hand-over" FAIL
        fi
else
        note "the tap attaches (no payload at /usr/bin/zylaxion)" FAIL
fi

# ── the measurement (the engine owns the verdict now) ─────────────────
# The five-minute law lives in the engine's own watchdog (--max-session
# 300); the init's outer kill timer is the belt that turns a wedged
# engine into a named failing verdict instead of a hung job.
ENGINE="$Z/scripts/resource-contract/resource_contract.py"
if [ ! -f "$ENGINE" ]; then
        echo "RRC-VERDICT: FAIL (the engine is not staged: $ENGINE missing)"
        guest_exit
fi
set +e
timeout 420 python3 "$ENGINE" \
        --binary /usr/bin/zylaxion \
        --user zed \
        --report /tmp/rrc-report.json \
        --max-session 300
ENGINE_RC=$?
set -e
# rc 0 = every contract held; rc 1 = a contract failed (the engine
# printed its own verdict and rows — the evidence is the finding);
# anything else is an engine death the relay must name.
if [ "$ENGINE_RC" -ne 0 ] && [ "$ENGINE_RC" -ne 1 ]; then
        echo "RRC-VERDICT: FAIL (the engine died without a verdict: rc $ENGINE_RC — the outer timer or a crash)"
fi

# ── the post-session hygiene (the stateless law, re-witnessed) ────────
# Whatever the verdict was, the session must leave nothing behind: a
# leftover player means the measurement itself created a resident —
# the exact defect this test exists to catch. The row is hygiene,
# not a second verdict.
sleep 2
if pgrep -u zed -x zylaxion >/dev/null 2>&1; then
        echo "RRC: hygiene - a player still runs after the session; killing the leftover (the evidence rows above carry the finding)"
        pkill -u zed -x zylaxion 2>/dev/null || true
fi
/usr/bin/zylaxion detach >/dev/null 2>&1 || true

if [ "$FAILURES" -ne 0 ]; then
        echo "RRC: the init stage carried $FAILURES failed row(s) (the engine's verdict above is the authority)"
fi

guest_exit
