#!/usr/bin/env bash
# Checks that tools/run-qemu.sh still has the settings that keep a manual
# QEMU run sharp and stop it hanging on a restart. Run by CI.
#
# - -no-reboot and the restart loop: a machine reset hangs QEMU under WHPX,
#   so QEMU exits on a restart and the script starts it again when the
#   kernel printed its restart line (the same line kernel/src/power.rs
#   prints, also after `velora update` and `reboot`).
# - The VGA device with xres/yres of the chosen resolution (1920x1080 by
#   default): the firmware and Limine take the display's own mode, so the
#   picture is not stretched.
# - No DPI stretching on Windows (SDL_WINDOWS_DPI_AWARENESS, GTK
#   zoom-to-fit=off).

set -euo pipefail
cd "$(dirname "$0")/.."

SCRIPT=tools/run-qemu.sh
MARKER="Velora OS: restarting"
bad=0

need() {
    # Comment lines do not count: the setting must be in the code.
    if ! grep -v '^[[:space:]]*#' "$1" | grep -qF -- "$2"; then
        echo "check-run-qemu: $1 has lost: $2 ($3)" >&2
        bad=1
    fi
}

need "$SCRIPT" "-no-reboot" "a restart hangs QEMU under WHPX"
need "$SCRIPT" "while :; do" "QEMU is started again after a restart"
need "$SCRIPT" "grep -q \"$MARKER\"" "the restart line ends the loop iteration"
need kernel/src/power.rs "kprintln!(\"$MARKER\")" "the line run-qemu.sh waits for"
need "$SCRIPT" "VGA,xres=\$W,yres=\$H" "the display's own resolution"
need "$SCRIPT" "RES=\"1920x1080\"" "1920x1080 by default"
need "$SCRIPT" "SDL_WINDOWS_DPI_AWARENESS=permonitorv2" "no DPI stretching of the SDL window"
need "$SCRIPT" "zoom-to-fit=off" "no stretching of the GTK window"
need "$SCRIPT" "cp \"\$VARS\" build/run-vars.fd" "fresh firmware variables every start"

if [ "$bad" != 0 ]; then
    exit 1
fi
echo "check-run-qemu: $SCRIPT has -no-reboot, the restart loop, the resolution and no DPI stretching"
