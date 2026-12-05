# Darwin on the motorola moto g(30) (`caprip`)

Bringing Apple's Darwin (XNU kernel + iOS user space) to the **motorola moto g(30)** — model
XT2129-1, codename `caprip`, Snapdragon 662 (SM6115, `bengal`), Adreno 610, 4 GB RAM,
720×1600 @ 90 Hz, eMMC — using **HakiOS** and **HakiOS OpenCore**.

Repository: <https://github.com/hectorpro587/darwin-caprip>
Tracker: <https://hackios.appaiproxy.com> (device slug `moto-g-30`)

**Status (2026-12-05): Phase 1 host proof done. Nothing has booted on the phone yet.**

| Item | State |
| --- | --- |
| Device identified over adb | done (`caprip`, SM6115, Android 17 userdebug, bootloader unlocked) |
| caprip device package (`board.dts`, `soc.dtsi`) | exists; `tools/boards.py check` passes |
| caprip-aware loader + kernel | built; both `name caprip` |
| `boot.img` packed | exists (96 MiB, with a 4 MiB RAM disk), **not booted** |
| QEMU proof | done: loader → kernel → `board: qemu-virt` → OpenCore menu in 6 s |
| Phone boot (RAM only) | not attempted |
| Touch / GPU / Wi-Fi / audio | not started |
| Tracker repo/device | registered: `hectorpro587/darwin-caprip` → `moto-g-30` |

## Safety

- **RAM only.** Everything is started with `fastboot boot`. This project never flashes, erases,
  unlocks, repartitions or wipes the phone. A reboot brings Android back.
- **No vendor or Apple files in the repo.** The phone's firmware, Android device trees, IPSWs,
  `.img` files, logs and screenshots stay local and gitignored.
- **No personal data.** The phone serial, IMEI, accounts and location are never printed or
  published. `caprip-debug` redacts the serial it needs for its own commands.
- **Only claim what a build, log, photo or video proves.** A build or a host test is not a
  working feature.
- **Ask before media uploads and before any phone write.** Status updates and posts are `ask`
  by default (see `AGENTS.md`).

## Quick start

```sh
# host tools, external checkouts, artifacts, phone state
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- doctor

# one-screen summary of the port
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- status

# build the loader, kernel and boot image (long)
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- build

# prove the image on the host first
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- qemu --duet

# RAM-only boot on the phone; asks first
cargo run --manifest-path tools/caprip-debug/Cargo.toml -- boot --secs 120
```

The CLI is one binary, `caprip-debug`. `--help` lists every command; `doctor` is the first thing
to run on a new machine.

## Repository layout

```
board.dts, soc.dtsi        the caprip device package (canonical copy)
tools/caprip-debug/        Rust CLI wrapping adb, fastboot, OpenCore, the build and the tracker
scripts/                   bootstrap, device-package sync, firmware copy, collect
docs/                      plan, hardware, boot, features, risks
.claude/skills/            the iOSOnAnd tracker skill
AGENTS.md                  project rules, including the tracker workflow
```

The HakiOS kernel checkout, the OpenCore checkout and the XNU build tree stay **external**:

| Variable | Default |
| --- | --- |
| `HAKIOS_DIR` | `~/hakios-xnu-kernel` |
| `OPENCORE_DIR` | `~/xnu-opencore` |
| `XNU_SRC` | `~/xnu-12377-hakios` |
| `TRACKER_CLI` | `~/.local/share/iosonand/cli.mjs` |
| `NODE` | `~/.local/opt/node-v22.14.0-linux-x64/bin/node` |

## References

- **POCO M3 `citrus`** — same SM6115, iOS 16; SM6115 addresses, WCN3990, audio, eMMC facts.
- **Redmi 10C `rain`** — Adreno 610 GLES working; SPI touch, Wi-Fi, audio.
- **Redmi Note 11 `spes`** — second Adreno 610 GLES reference.
- **Renoir** (`wannqn/darwin-renoir`) — the prior successful legacy port; patterns and firmware layout.

## Tracker

The port is tracked on the iOSOnAnd tracker at <https://hackios.appaiproxy.com> as device
`moto-g-30`, repo `hectorpro587/darwin-caprip`. The initial `in-progress` states are honest:
nothing has booted on the phone yet. See `AGENTS.md` and
`.claude/skills/iosonand-tracker/SKILL.md`.
