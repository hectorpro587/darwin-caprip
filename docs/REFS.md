# Reference repositories

Pinned references for the caprip port. Read a checkout under `refs/` (gitignored) only when a
step needs it; this file stays the canonical list of repo, branch and commit.

| Repo | Branch | Commit | Why |
| --- | --- | --- | --- |
| `oosexgang/hakios-xnu-kernel` | `common` | `f6255b626910bede2f147b91f763af359119fd9f` | Base XNU kernel. The local checkout is older (`e72c3edd`). |
| `oosexgang/xnu-opencore` | `main` | `4a434f86b9c651ad4da0dcd67a363463f96af5a2` | OpenDuet/OpenCore RAM boot chain. |
| `denis0001-dev/hackios-xnu-citrus` | `main` | `116805601fe4a402d13ef7ac37bb158a18ca52eb` | Same SM6115: iOS 16 boot, WCN3990, audio, eMMC facts. |
| `gta4lunix/UniXNU-gta4l` | `main` | `2f507a1aa52c36d1776e6ca2e4ff0eec3ec5851a` | Same SM6115: eMMC/SDHCI and UniXNU porting record. |
| `itsChris122/UniXNU-guamp` | `main` | `6be83ac10b4eee84d504266bb8d12ef64a083acc` | Same SM6115: second reference. |
| `MakrSas/ios-topaz` | `topaz` | `e4772911e116ab4ab6c4ac1f38e6106fefe8b483` | Adreno 610 GLES/Mesa and display. |
| `AdyaGMD/ios-spes` | `spes` | `bdc2682efd6398f61185eab398361b066bf93794` | Adreno 610 GLES/Metal, WCD937x audio. |
| `taynotfound/ios-rain` | `rain` | `95dc4cba9df5fc5e94fa9bc0c841a187c4b3af54` | Adreno 610, SPI touch, Wi-Fi/audio. |
| `akshaynexus/iOSPlus10` | `main` | `146e889430bab755329dde7104cc0fa002f44bfb` | `op10tool`: bootlog, ctl, sparse images. |
| `akshaynexus/OneiOS` | `main` | `c801314e0f97ca7f1fbd4cc4446667c5462ecf19` | `oneios-tool`, hosted-boot debug path. |
| `open-mapple/mapple_gpu_adreno` | `main` | `10f8d0490838e9ce5f2840347d6869eb152795c4` | Adreno Metal backend over freedreno. |
| `Project-Silicium/Mu-Silicium` | `main` | `08427148f2f344615b0106922aefdfaea6f1269c` | caprip UEFI (display, eMMC, USB device mode). Local checkout: `~/Mu-Silicium` (EDK2 rejects spaces in the workspace path). |

## Outside the tracker

- Linux DRM `msm` + Mesa freedreno/Turnip: the open Adreno reference for registers, firmware
  loading and power sequencing. GPL code is a reference, not copied into this port.
- Mainline `drivers/input/touchscreen/ilitek_ts_i2c.c`: Ilitek register reference; caprip's
  ILI9882N is on SPI, so the vendor SPI driver and HakiOS's `touch-ft3658u` framework are the
  actual porting path.
- Mu-Silicium `Platforms/Motorola/capripPkg`: a caprip UEFI package exists, but no caprip image is
  shipped in its releases. The port keeps OpenCore/OpenDuet.
