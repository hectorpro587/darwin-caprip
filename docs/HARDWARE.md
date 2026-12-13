# Hardware

Every value below was read from the phone over adb (`getprop`, `/proc`, `wm`, the Android device
tree) or from the dump in `$OPENCORE_DIR/out/caprip/dump`. Nothing here is guessed.

## Identity

| Fact | Value | Source |
| --- | --- | --- |
| Model | moto g(30), XT2129-1 | `ro.product.model` |
| Codename | `caprip` | `ro.product.device` |
| SoC | SM6115 / Snapdragon 662 | `ro.soc.model` |
| Platform | `bengal` | `ro.board.platform` |
| ABI | arm64-v8a | `ro.product.cpu.abi` |
| CPU topology | 4× Cortex-A53 (logical cores 0-3, MPIDR `0x000`-`0x003`) + 4× Cortex-A73 (cores 4-7, MPIDR `0x100`-`0x103`) | `cpu@` nodes in the dump's Android DT; PSCI tests in the loader |
| RAM | 4 GB (`MemTotal` 3,816,520 kB) | `/proc/meminfo` |
| Display | 720×1600, 90 Hz, 280 dpi | `wm size`, `wm density` |
| Panel | `qcom,mdss_dsi_txd_ili9882n_652_video_v1` | Android device tree |
| Storage | eMMC via `sdhci@4744000`, `mmcblk0`, A/B | device tree, `fstab` |
| OS now | LineageOS 24.0, Android 17, userdebug | `ro.build.*` |
| Bootloader | unlocked (`verifiedbootstate=orange`, `bl_state=2`) | `ro.boot.*` |
| Root | no (`adb root` disabled) | `adb shell id -u` |

## SoC blocks (`soc.dtsi`)

| Block | Address | Use |
| --- | --- | --- |
| GCC | `0x01400000` | clocks |
| DISPCC | `0x05f00000` | display clocks |
| DSI0 | `0x05e94000` | panel |
| TLMM | `0x0a7c0000` | GPIOs |
| SPMI core / cnfg / observer / channels | `0x01c40000` / `0x01c0a000` / `0x03e00000` / `0x01e00000` | PMIC keys, regulators |
| TSENS | `0x04411000` | thermal |
| CPU freq (OSM) | `0x0f521000`, `0x0f523000` | cpufreq |
| GIC dist / redist | `0x0f200000` / `0x0f300000` | interrupts |
| UFS (unused on caprip) | `0x04804000` | not the storage here |
| SDHCI (eMMC) | `0x04744000` | **the real storage** |
| I/O window | `0x00400000` + `0x3fc00000` | loader window |

## Display

- Panel: `qcom,mdss_dsi_txd_ili9882n_652_video_v1` (`mipi_mot_vid_txd_ili9882n_652`).
- Video mode, 720×1600, 90 Hz.
- Backlight is currently `soft` in `board.dts`; the DCS path needs `gcc-disp-ahb-cbcr`,
  `dispcc-mdss-gdscr` and `dispcc-mdss-ahb-cbcr`, which are not filled in yet.
- The loader framebuffer base is `0x5c000000`, from the device tree's splash region.

## Touch

- Ilitek **ILI9882N**, SPI.
- Chip select 1, 10 MHz, IRQ GPIO 67, reset GPIO 66.
- A second controller, Novatek NT36525B/C on CS3, is also in the Android device tree.
- HakiOS has `touch-goodix` and `touch-ft3658u` (SPI GENI) and `touch-ft5x06` (I2C); there is no
  Ilitek driver yet. The `ios-rain` SPI-GENI/GPI-DMA/SMMU work is the closest reference.

## Audio

- Codec: WCD9370/WCD9375 (`wcd937x`).
- Smart amp: Awinic AW882xx.
- Mic codec reset GPIO 92 (`mic { codec-reset = <92>; }`).
- The ADSP firmware is not dumped yet; `adsp { }` is left commented out.

## Wi-Fi / Bluetooth

- WCN3990 (`qca,wcn3990`), integrated, `qca_cld3_wlan.ko`.
- HakiOS' current driver is `bt_wcn6750` / `wcn6750`-oriented; WCN3990 needs the citrus/rain path.

## Modem

- Integrated Qualcomm X11 LTE.
- No modem work is planned until boot, touch and GPU are stable.

## What is missing

- The phone's firmware (GPU `a610_*`, WCN3990, ADSP, modem) is not dumped; `opencore`'s REPORT says
  the firmware is missing. It must come from a local LineageOS/stock image or user-provided files,
  never from the repo.
- Panel timings and DCS backlight offsets.
- eMMC/SDHCI support in the kernel (the current kernel is UFS-only).
- ILI9882N touch driver.
- WCN3990 Wi-Fi/BT driver.
- Adreno 610 GPU path (the current `adreno.c` is A660/GMU-only).

## References

| Port | Why |
| --- | --- |
| POCO M3 `citrus` | same SM6115; iOS 16; WCN3990, audio, eMMC facts |
| Redmi 10C `rain` | Adreno 610 GLES; SPI touch; Wi-Fi/audio |
| Redmi Note 11 `spes` | Adreno 610 GLES |
| Renoir | prior legacy port; firmware layout, RAM-only policy |
