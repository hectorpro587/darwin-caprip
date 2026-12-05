# Building

Everything here is built on Linux, without flashing the phone. The kernel and loader are built
from external checkouts; this repository holds the device package, the CLI and the docs.

## Prerequisites

| Tool | Why | Notes |
| --- | --- | --- |
| Rust 1.85+ | `caprip-debug` | `rustup` is enough; no sudo |
| Python 3.12+ | OpenCore, `tools/boards.py` | |
| `adb`, `fastboot` | phone access | Android platform tools |
| `dtc` | device tree | |
| clang + LLVM 18/20 | loader and kernel | `ld64.lld`, `lld-link`, `llvm-objcopy` |
| `qemu-system-aarch64` | host boot proof | |
| `unzip` | optional firmware copy | |
| theos + `iPhoneOS16.5.sdk` | kernel build | `~/theos`, `~/sdks` |
| `gh` | tracker login | portable install to `~/.local/bin` |

`caprip-debug doctor` checks all of these, plus the checkouts and artifacts.

## External checkouts

```sh
export HAKIOS_DIR="$HOME/hakios-xnu-kernel"     # oosexgang/hakios-xnu-kernel, branch common
export OPENCORE_DIR="$HOME/xnu-opencore"        # oosexgang/xnu-opencore
export XNU_SRC="$HOME/xnu-12377-hakios"         # assembled kernel tree
```

The device package at this repository's top must be copied into the kernel checkout before the
loader and kernel are built:

```sh
scripts/sync-device.sh
# same as:
#   install -Dm644 board.dts "$HAKIOS_DIR/arch/arm64/boot/dts/caprip/board.dts"
#   install -Dm644 soc.dtsi  "$HAKIOS_DIR/arch/arm64/boot/dts/caprip/soc.dtsi"
```

`tools/boards.py check` then validates it.

## Build order

```sh
cd tools/caprip-debug

# 1. host tools, checkouts, artifacts, phone
cargo run -- doctor

# 2. copy the device package into the kernel checkout
../../scripts/sync-device.sh

# 3. generate the board tables, build the loader and the kernel, rebuild the EFI, pack boot.img
cargo run -- build

# or one piece at a time
cargo run -- build --loader
cargo run -- build --kernel
cargo run -- build --pack
```

`build` sets `TOOLCHAIN=llvm` and `XNU_CLANG_DIR=/usr/lib/llvm-20/bin` (or `llvm-18`) unless the
environment already sets them. The broken root-owned `ld64.lld` symlink in the kernel checkout is
never used: `XNU_CLANG_DIR` wins.

The first build is long. The kernel build needs the theos SDK and the Mach-O tools; see
`Documentation/building.md` in the HakiOS checkout.

## Host proof before the phone

```sh
cargo run -- qemu --duet --until "board: qemu-virt"
```

QEMU's machine has its own framebuffer, so the loader takes it for `qemu-virt`, not `caprip`. The
run proves that the loader and the kernel built here start, that the generated board table is
consulted (`board: qemu-virt (QEMU virt (aarch64)): virtio`), that the RAM disk is mounted, and
that OpenLaunchd reaches its menu. The `caprip` row itself is proven by
`caprip-debug status` (`names caprip` in both binaries) and by `tools/boards.py status caprip`.

A screenshot is local; ask before uploading it.

## Tests and gates

```sh
cd tools/caprip-debug
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- doctor
```

In the kernel checkout, with the package present:

```sh
python3 tools/boards.py check
python3 tools/boards.py status caprip
```

In the OpenCore checkout:

```sh
./opencore doctor
./opencore validate out/caprip/EFI
```

## Troubleshooting

| Symptom | Cause | Fix |
| --- | --- | --- |
| `no ld64.lld` | LLVM dir not found | `XNU_CLANG_DIR=/usr/lib/llvm-20/bin cargo run -- build --kernel` |
| `no ld64.lld` on `/usr/bin` | Ubuntu's clang has no Mach-O linker | use the LLVM 18/20 dir, not `/usr/bin` |
| `boards.py check` says the package is unknown | package not synced | `scripts/sync-device.sh` |
| `opencore validate` fails | EFI built without the new package | `cargo run -- build --pack` |
| `opencore log` fails | phone has no root | use `cargo run -- run` (USB) instead |
| QEMU shows `board: not one of the N` | loader/kernel built without caprip | rebuild after syncing the package |
