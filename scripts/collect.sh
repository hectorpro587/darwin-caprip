#!/usr/bin/env bash
# Bundle logs, screenshots, device info and image hashes under opencore/out/caprip/logs.
# Ask before uploading any of it.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
exec cargo run --quiet --manifest-path "$repo/tools/caprip-debug/Cargo.toml" -- collect "$@"
