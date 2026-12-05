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

# host proof first
cargo run -- qemu --duet --until "board: caprip" --screenshot ../../out/qemu.png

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

## Current gap (2026-12-05)

`out/caprip/boot.img` is packed, but `strings` on both `loader.efi` and the kernel shows **no
`caprip`**: they are the redwood build. The EFI is caprip (device tree and framebuffer), but the
code that boots is not. The first real gate is:

1. sync the package,
2. `boards.py gen`,
3. build loader + kernel,
4. rebuild EFI and pack,
5. prove `board: caprip` in QEMU,
6. only then `fastboot boot` on the phone.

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
