#!/usr/bin/env bash
# Copy the canonical caprip device package into the HakiOS checkout, then validate it.
# This writes to the checkout only; the phone is not touched.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
device=${1:-caprip}
hakios=${HAKIOS_DIR:-"$HOME/hakios-xnu-kernel"}
target="$hakios/arch/arm64/boot/dts/$device"

[ -f "$repo/board.dts" ] || { echo "missing $repo/board.dts" >&2; exit 1; }
[ -f "$repo/soc.dtsi" ] || { echo "missing $repo/soc.dtsi" >&2; exit 1; }
[ -d "$hakios" ] || { echo "no HakiOS checkout at $hakios (set HAKIOS_DIR)" >&2; exit 1; }

mkdir -p "$target"
install -m644 "$repo/board.dts" "$target/board.dts"
install -m644 "$repo/soc.dtsi" "$target/soc.dtsi"
echo "synced $device into $target"

python3 "$hakios/tools/boards.py" check
