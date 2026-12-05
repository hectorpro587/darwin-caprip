# Features

A feature is listed in `board.dts` only after its driver has been seen to work on this board
(`Documentation/porting.md`). The table below says what is true now, not what is planned.

## State (2026-12-05)

| Area | Feature / boot arg | State | Blocker |
| --- | --- | --- | --- |
| Boot to loader | — | host-proven (QEMU) | not booted on the phone |
| Boot to kernel log | — | host-proven (QEMU) | not booted on the phone |
| OpenCore menu / shell | `launchd_unsecure_cache=1` | host-proven (QEMU) | not booted on the phone |
| Boot to SpringBoard | — | not started | needs Darwin user space from an IPSW |
| Display / framebuffer | `loader { fb-base }` | EFI value set | unproven on the phone |
| Backlight | `backlight { }` (`soft`) | not started | DCS offsets not filled |
| Buttons | `buttons-pmic`, `spmi { }`, `buttons { }` | package has values | not tested |
| Touch | `touch-ft3658u`-style SPI | not started | no ILI9882N driver |
| CPU frequency | `cpufreq-epss` / OSM | package has OSM values | not tested |
| Thermal | `thermal { }` | package has TSENS | not tested |
| GPU | `gpu-a660` / `gpu=1` | blocked | Adreno 610 has no GMU; driver is A660-only |
| GLES | Mesa freedreno | blocked | needs the A610 GPU path |
| Metal | — | blocked | no A610 Metal path |
| Audio out | `speaker-aw88261`, WCD937x | not started | firmware + driver |
| Microphone | `mic-wcd938x` | package has reset GPIO | not tested |
| Wi-Fi | WCN3990 | not started | driver is WCN6750-oriented |
| Bluetooth | WCN3990 | not started | same |
| Battery | `battery-uefi` | not started | loader UEFI cache |
| Storage | eMMC / SDHCI | not started | kernel is UFS-only |
| Modem | X11 LTE | not started | later |
| Camera | — | not started | later |
| Haptics | — | not started | later |
| Brightness | `backlight` | not started | later |
| Sensors | — | not started | later |

## Boot arguments

| Argument | Effect |
| --- | --- |
| `-v` | verbose kernel log |
| `cpus=1` | one core first; a hang at the second core is PSCI |
| `console_screen=1` | console on the panel |
| `console_scale=2` | readable text on 720×1600 |
| `launchd_unsecure_cache=1` | OpenLaunchd cache |
| `thermal=0` | leave thermal off for the first boot |
| `debug=0xc` | `DB_NMI|DB_KPRT` (add when debugging) |
| `buttons=1` | PMIC buttons |
| `touchscreen=1` | touch driver |
| `cpufreq=1` | CPU frequency |
| `thermal=1` | thermal (read only first) |
| `backlight=1` / `backlight=2` | read only / drive |
| `gpu=1` | GPU |
| `adsp=1` | audio DSP |
| `battery=1` | battery |

The full list is `Documentation/boot-args.md` in the HakiOS checkout.

## Tracker areas

| Tracker area | This port |
| --- | --- |
| `boot` | loader, kernel, SpringBoard |
| `touch` | ILI9882N + buttons |
| `gpu` | Adreno 610 compositing |
| `gles` | Mesa freedreno on A610 |
| `metal` | not before GLES |
| `wifi` | WCN3990 |
| `audio` | WCD937x + AW882xx |
| `battery` | UEFI charger cache |
| `thermal` | TSENS + cpufreq |
| `stability` | no panic over a run |
| `brightness` | DCS backlight |
| `bluetooth`, `modem`, `camera`, `haptics`, `sensors` | later |

Only a log/photo/video from the phone moves an area to `works`.
