# Boot

## Chain

```
fastboot boot boot.img                 RAM only; nothing is flashed
  └─ ABL (the phone's bootloader)
      └─ OpenDuet (HakiOS OpenCore's UEFI)
          └─ loader.efi (HakiOS loader)
              └─ XNU kernel (verbose log; returns to the loader on panic)
                  └─ OpenLaunchd (RAM disk: menu, OC: log, shell)
                      └─ Darwin / SpringBoard (from an IPSW-built system image)
```

`fastboot boot` loads the image into RAM. A reboot (power + volume down, or `fastboot reboot`)
brings Android back. No partition is written.

## Debug from the first image

- Boot args: `-v cpus=1 console_screen=1 console_scale=2 launchd_unsecure_cache=1 thermal=0`.
- Add `debug=0xc` (`DB_NMI|DB_KPRT`) when the kernel debugger is wanted.
- The loader keeps the USB link after a panic and returns the kernel log.
- `opencore run` runs the kernel through the resident loader and brings the log back over USB;
  this does not need root.
- `opencore shell --via usb` gives a shell without root.
- `opencore log` reads the `logdump` partition and needs root; the phone has no root today.
- `oem screenshot` saves the framebuffer (loader/fastboot).
- `caprip-debug collect` bundles logs, screenshots and hashes.

## Commands

```sh
cd tools/caprip-debug

# host proof first (QEMU names its own machine qemu-virt)
cargo run -- qemu --duet --until "board: qemu-virt"

# RAM boot, asks first
cargo run -- boot --secs 120

# resident loader, log over USB
cargo run -- run --secs 60

# shell / one command over USB
cargo run -- shell
cargo run -- shell "ls /"

# screenshot from the loader
cargo run -- shot --out ../../out/screen.png

# logdump (needs root)
cargo run -- log --out ../../out/last.log
```

Direct OpenCore equivalents:

```sh
"$OPENCORE_DIR/opencore" boot "$OPENCORE_DIR/out/caprip/EFI" --secs 120
"$OPENCORE_DIR/opencore" run  "$OPENCORE_DIR/out/caprip/EFI" --secs 60
"$OPENCORE_DIR/opencore" shell "$OPENCORE_DIR/out/caprip/EFI" --via usb
```

The same debug entry points are also exposed through `caprip-debug`, which wraps the
existing tools instead of reimplementing them:

```sh
# native boot: op10tool bootlog (USB command server; writes logs/bootlog-<boot>.txt)
cargo run -- boot-log
cargo run -- panic                  # newest boot only
# hosted boot under Android: oneios-tool phone log / log panic over adb
cargo run -- boot-log --hosted --follow
cargo run -- panic --hosted
# USB command server and adb staging
cargo run -- ctl ping
cargo run -- phone --help
```

## Screen and log findings (2026-12-13)

- OpenDuet draws four progress stripes at the top of the framebuffer: white (start), blue
  (MMU/page tables), green (payload/UEFI tables), yellow (about to call `loader.efi`). One RAM
  boot reached all four; later boots of the same image reset before any stripe, so the early
  boot is not reliable yet.
- OpenDuet's `ConOut` writes text only to the UART. The HakiOS loader's `print` output is not
  shown on the phone screen; the stripes are the only on-screen diagnostic.
- `caprip` has no `logdump` partition. Its partition list has `logfs`, so `opencore log` cannot
  work as documented. Nothing writes to `logfs`: the port stays RAM-only.
- OpenDuet has no USB device-mode driver for the HakiOS loader's fastboot channel. The loader's
  USB log path therefore cannot start under OpenDuet.
- Mu-Silicium's `capripPkg` advertises Display, internal storage and USB Device Mode support.
  A local Mu-Silicium build is being evaluated as the UEFI layer; HakiOS XNU, the caprip device
  package and the RAM-only rule stay the same.

### Mu-Silicium run (2026-12-13)

- Built Mu-Silicium `main` (`08427148`) for `caprip` in `~/Mu-Silicium`; EDK2 rejects spaces in
  `WORKSPACE`, so the checkout cannot live under this repository's path.
- `fastboot boot` of the packed image reached the Mu-Silicium display, then the HakiOS loader.
  The loader came up over USB as fastboot product `xnuloader`, board `caprip`.
- Loader log over USB: `display 720 x 1600 at 5c000000`, `platform caprip`, `usb: started`.
- The loader loaded the kernel at physical `a5004000..a6644000`, entry `fffffff0075824a8`,
  and jumped to `a55824a8`. The kernel printed nothing and did not return.
- `bootcpu=4`: PSCI `CPU_ON` for core 4 returned NOT_SUPPORTED. The loader stayed alive on
  core 0 and returned its log, which is the useful failure.
- `bootcpu=1`: the USB session disappeared. `oem run 1`: the phone reset.
- The loader's core mapping assumed a flat `MPIDR = core << core_shift`. caprip is two
  clusters of four (`0x000`-`0x003` and `0x100`-`0x103`), so `bootcpu=4` addressed the
  nonexistent `0x400`, while `bootcpu=1` addressed the big core `0x100`. The loader now maps
  logical cores through the cluster size (fixed 2026-12-13).
- The kernel already has checkpoints (`start.s` 1-11, `arm_init.c` 30-52, display 53-57).
  Checkpoint 1 runs before the MMU is on and faults by design; checkpoint 8 is after MMU
  enable, and 10/11 are later. `oem run 8` did not return, so the first hang is before
  checkpoint 8.
- Next: boot the fixed loader and run the kernel on a real big core with checkpoint 8, then
  bisect 8-10 if it returns.

## What success looks like

From `Documentation/porting.md`:

| Line | Meaning |
| --- | --- |
| `platform caprip` | the loader recognised the phone |
| `board: caprip (motorola moto g(30), sm6115): no features listed` | the kernel found its row |
| `MiniIOMobileFramebuffer: display … on a panel of …` | the UEFI framebuffer is the display |
| launchd, then SpringBoard | Darwin is up, drawn in software |

If the kernel says `board: not one of the N this kernel knows`, the loader passed another name or
the kernel was built without the caprip package.

## Phase 1 result (2026-12-05)

The loader and the kernel are now the caprip build: `caprip-debug status` reports `names caprip`
for both, and `tools/boards.py status caprip` lists the package. `out/caprip/boot.img` (96 MiB)
carries the loader, the kernel and a 4 MiB OpenLaunchd RAM disk.

Host proof, with the QEMU machine's own framebuffer:

```
platform qemu-virt
Darwin Kernel Version 12377.121.6 ...
board: qemu-virt (QEMU virt (aarch64)): virtio
[1;1HOpenCore Boot Menu (HakiOS OpenCore 0.7.5)
```

The board row is chosen by the loader from the framebuffer base (`0x5c000000` on caprip), so the
phone is the first place `board: caprip` can appear. The next gate is the first RAM-only boot:

```sh
cargo run -- boot --secs 120     # shows `fastboot boot ...` and asks first
```

Expected on the phone: `platform caprip`, then `board: caprip (motorola moto g(30), sm6115)`, then
the OpenCore menu. SpringBoard needs the iPhone device-tree identity and the Darwin user space,
which are not in this image yet; the loader was built with its placeholder identity.

## Recovery

- Hold **power + volume down** to leave a hang and return to the bootloader/Android.
- `fastboot reboot` from the host.
- Never flash a recovery or boot image to recover: nothing was written, so a reboot is enough.

## Log capture

- USB: `caprip-debug run`, `caprip-debug shell`.
- Loader screenshot: `caprip-debug shot`.
- Root-only: `caprip-debug log` (logdump).
- Bundle: `caprip-debug collect` → `logs/collect-*/report.txt`, `device.json`, `last-log.txt`,
  screenshots. Ask before uploading any of it.
