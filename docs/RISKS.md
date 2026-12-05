# Risks

| Risk | Likelihood | Impact | Mitigation | Evidence |
| --- | --- | --- | --- | --- |
| Adreno 610 has no GMU; `adreno.c` is A660-only | high | GPU/Metal blocked | software rendering first; port the A610 path from `ios-rain`/`ios-spes`; Mesa freedreno; keep `metal` in-progress | citrus blocked, rain/spes GLES 36–49 fps |
| ILI9882N touch has no HakiOS driver | high | no touch | port the vendor Ilitek driver; reuse `touch-ft3658u` GENI-SPI/clocks/pins; start `touchscreen=-1` read-only | rain/spes SPI touch |
| WCN3990 vs WCN6750-only driver | high | no Wi-Fi/BT | port from citrus/rain; firmware from a local vendor image; `wifi_step=` look-only first | citrus/rain |
| eMMC vs UFS-only kernel | medium | no persistence | RAM-only first; loader UEFI block I/O; SDHCI driver later | caprip uses `sdhci@4744000` |
| Root unavailable (`adb root` disabled) | medium | `opencore log`/`dump --root` blocked | USB loader (`run`, `shell --via usb`); ask about root only if needed | `adb shell id -u` = 1000 |
| Firmware not dumped | medium | GPU/Wi-Fi/audio blocked | extract from a local LineageOS `vendor.img`; never commit; enumerate exact files before claiming | OpenCore REPORT |
| No Darwin user space (no RAM disk) | high for "home screen" | first boot stops at menu/shell | stage loader → kernel log → menu/shell → SpringBoard; download the IPSW only when needed | `opencore info` says RAM disk missing |
| Loader/kernel built but never booted on the phone | high until the first boot | first boot may hang or differ from QEMU | RAM-only `fastboot boot`, 120 s window, USB log/screenshot, reboot to Android | QEMU proves the chain; phone log is the missing proof |
| `ld64.lld` broken root-owned symlink | medium | kernel build fails | use `XNU_CLANG_DIR=/usr/lib/llvm-20/bin`; never touch the root-owned link | `ls -l` |
| Toolchain: clang 18 vs 19+ | medium | kernel build warnings | `TOOLCHAIN=llvm`, LLVM 20 dir; `BUILD_WERROR=0` | `build.config.common` |
| `fastboot boot` runs code from RAM | low | phone may hang | recovery power+volume down; never flash; ask before each boot | RAM-only policy |
| Tracker overclaim | medium | misleading public record | only log/photo/video moves to `works`; updates are `ask` | `AGENTS.md` |
| Personal data leak | medium | privacy | redact serial; no IMEI/account/location; ask before media | `caprip-debug` redaction |
| Vendor/Apple files committed | medium | legal/repo size | `.gitignore`, CI hygiene scan, `firmware/` local only | `.gitignore` |
