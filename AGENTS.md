# AGENTS.md — rules for working on this port

This repository is a Darwin (iOS) port to the **motorola moto g(30)**, codename `caprip`,
model XT2129-1, SoC SM6115 / Snapdragon 662 (`bengal`), Adreno 610, 4 GB RAM, 720×1600,
eMMC, bootloader unlocked.

## Hard rules

1. **RAM only.** Never run `fastboot flash`, `erase`, `format`, `unlock`, `repartition`, `wipe`,
   `set_active`, or anything that writes the phone's storage. Boot with `fastboot boot` only.
   A reboot must always bring Android back.
2. **Ask before every phone write or boot.** `fastboot boot` runs code on the phone; show the
   exact command and get a yes. `caprip-debug` prints the command and asks unless `--yes`.
3. **No personal data.** Never publish or commit the phone serial, IMEI, MEID, ICCID, phone
   number, accounts, location, or any screenshot that shows them. `caprip-debug` redacts the
   serial it reads.
4. **No vendor or Apple files.** Firmware (`.mbn`, `.mdt`, `.b*`, `.elf`, `.tlv`), Android device
   trees, IPSWs, `.img`, `.zip`, `.ipa`, `.dylib`, `.so` and extracted system files stay local and
   gitignored. Do not commit them; do not upload them to the tracker.
5. **No secrets.** Never commit API keys, `TRACKER_TOKEN`, `~/.config/iosonand/tokens.json`,
   `cli.mjs`, `.env*`, or `TRACKER_QUEUE.md`.
6. **Only claim what is proven.** A build, a host test, a QEMU run and a phone boot are different
   things. A tracker area becomes `works` only after a log/photo/video from the phone shows it.
7. **Reuse before writing.** Prefer existing crates via Cargo, existing HakiOS drivers, and the
   existing OpenCore tools. Write C/C++ only where Rust or the existing code cannot go.
8. **Keep the device package canonical here.** `board.dts` and `soc.dtsi` at the repo top are the
   source of truth; `scripts/sync-device.sh` copies them into the kernel checkout.

## Device facts

| | |
| --- | --- |
| Model / codename | moto g(30) / `caprip` |
| SoC | SM6115 / Snapdragon 662, `ro.board.platform=bengal` |
| GPU | Adreno 610 (no GMU) |
| RAM | 4 GB |
| Display | 720×1600 @ 90 Hz, 280 dpi; panel `qcom,mdss_dsi_txd_ili9882n_652_video_v1` |
| Touch | Ilitek ILI9882N, SPI (CS1, 10 MHz, IRQ GPIO 67, reset GPIO 66) |
| Audio | WCD9370/WCD9375 + AW882xx |
| Wi-Fi / BT | WCN3990 |
| Storage | eMMC via `sdhci@4744000`, A/B partitions |
| OS now | LineageOS 24.0, Android 17, userdebug, no root |

## Base and references

- **Base:** HakiOS `common` + HakiOS OpenCore (OpenDuet). No Mu-Silicium build, no flash.
- **Same chip:** `citrus` (POCO M3, SM6115, iOS 16) — addresses, WCN3990, audio, eMMC.
- **Same GPU:** `ios-rain` (Redmi 10C, Adreno 610, GLES works), `ios-spes` (Redmi Note 11).
- **Prior port:** `wannqn/darwin-renoir` — patterns, firmware layout, RAM-only policy.

## Build and boot

```sh
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- doctor
scripts/sync-device.sh
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- build
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- qemu --duet
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- boot --secs 120   # asks first
```

The current `out/caprip/boot.img` carries the caprip build: both `loader.efi` and the kernel name
`caprip`, and QEMU boots them to the OpenCore menu. It has **not** been booted on the phone yet,
so `boot` stays `in-progress` until the phone's own log shows `platform caprip` and
`board: caprip`.

## First-commit gate

```sh
cd tools/caprip-debug
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- doctor
cd ../..
python3 "$HAKIOS_DIR/tools/boards.py" check
"$OPENCORE_DIR/opencore" doctor
"$OPENCORE_DIR/opencore" validate "$OPENCORE_DIR/out/caprip/EFI"
git grep -nE 'ion_[A-Za-z0-9]{20,}|ghp_[A-Za-z0-9]{20,}' -- . ':!docs' || true
```

## iOSOnAnd tracker

- Tracker: <https://hackios.appaiproxy.com>
- CLI: `~/.local/share/iosonand/cli.mjs` (sha256 `3a9e6fa328df28b0227c047de01ac5c833464cf934ee26a75d7c2c6d9326cbe4`;
  read it, never commit it)
- Node: `~/.local/opt/node-v22.14.0-linux-x64/bin/node`
- Every command needs `TRACKER_URL=https://hackios.appaiproxy.com`.
- Login: `node cli.mjs login` (GitHub gist proof via `gh`) or `TRACKER_TOKEN` set outside chat.
  Never paste a token into a command that is shown or committed.
- Repo: `hectorpro587/darwin-caprip` (public).
- Device slug: `moto-g-30` (registered 2026-12-05; the catalog now shows it as tracked).

### Registration (done 2026-12-05)

These commands were already run successfully; keep them as the reference for a fresh tracker.

```sh
export TRACKER_URL=https://hackios.appaiproxy.com
export NODE="$HOME/.local/opt/node-v22.14.0-linux-x64/bin/node"
export CLI="$HOME/.local/share/iosonand/cli.mjs"

"$NODE" "$CLI" whoami
"$NODE" "$CLI" repo-add hectorpro587/darwin-caprip --new-device "moto g(30)" \
  --model caprip --soc "Snapdragon 662 (SM6115)"
"$NODE" "$CLI" repo-lineage hectorpro587/darwin-caprip \
  --base oosexgang/hakios-xnu-kernel --relation derived-from \
  --note "caprip device package + port tooling on top of HakiOS common"
"$NODE" "$CLI" repo-lineage hectorpro587/darwin-caprip \
  --base oosexgang/xnu-opencore --relation uses \
  --note "OpenDuet/OpenCore RAM boot chain"
```

Then set honest starting states (`in-progress`, not `works`):

```sh
"$NODE" "$CLI" status-set moto-g-30 boot in-progress \
  --detail "port started; caprip-aware loader/kernel not booted yet" --source <pushed commit URL>
```

### Preferences

The user chose **updates = ask** and **posts = ask**. They are stored outside the repo in
`~/.config/iosonand/agent-prefs.json`:

```json
{"updates":"ask","posts":"ask"}
```

- `ask`: show the exact `status-set`/`feature-add`/`gpu-set`/`post-add` command and its detail,
  then wait for a yes.
- `auto`: run it after a log/photo proves or breaks something, then report what changed.
- `off`: list what could be updated; never write.

### Media

Always ask before uploading any image or video. Show the exact file, size and caption first.
Check that the frame shows no serial, IMEI, account, notification or location. Use
`media-upload`/`update` only after the yes.

### Honesty

- `boot` is `works` only after Darwin reaches the home screen on the phone, with a log/photo/video.
- `touch`, `gpu`, `gles`, `wifi`, `audio`, `battery`, `thermal` are `in-progress` while the driver
  is being written, and `works` only after the phone shows it.
- A host test or QEMU run can be mentioned as host-verified, never as device-verified.

### Offline queue

If the tracker is unreachable, use `node cli.mjs queue <write command> ...` and `flush` later.
`TRACKER_QUEUE.md` is gitignored.
