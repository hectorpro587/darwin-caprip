#!/usr/bin/env bash
# Copy the phone's firmware from a local vendor image or directory into firmware/caprip.
# It never downloads anything and never writes to the phone.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)

if [ "$#" -eq 0 ]; then
	echo "usage: $0 --from DIR|ZIP [--out DIR]" >&2
	echo "the source must be a local LineageOS/stock vendor image, already on this machine" >&2
	exit 2
fi

exec cargo run --quiet --manifest-path "$repo/tools/caprip-debug/Cargo.toml" -- firmware "$@"
