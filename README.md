# FPV Parts for SolidCraft

![FPV Parts overview](images/workshop-card.png)

Parametric FPV drone and action-camera parts for TPU and PETG in clean-room Rust/WebAssembly: 30.5/25.5/20 mm flight-controller stack adapters, angled standoff action-cam mounts, rear antenna & GPS pods, 14/19/20 mm camera cages, and 16×16/19×19 mm motor arm bumpers.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open [FPV Parts on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-fpv-parts
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All five tools are in the **FPV Parts** drop-down.

| Tool | In the FPV Parts drop-down | Description |
|---|---|---|
| `stack-adapter` | **FC / ESC Stack Adapter** | Converts between `30.5×30.5`, `25.5×25.5`, `20×20 mm`, or custom FC/ESC hole patterns with M2/M3 bores and weight cutout. |
| `actioncam-mount` | **Angled Action-Cam Standoff Mount** | Standoff-clamping TPU mount with `0°–45°` tilt and 3-prong M5 action-cam fingers or flat cradle. |
| `antenna-gps-mount` | **Rear Standoff Antenna & GPS Mount** | Rear standoff pod with SMA bulkhead bore, T-antenna sleeve, and optional 18×18 or 25×25 mm GPS bay tilted by the angle you set. Both antenna bores open into a chamber below for the nut and the cables. |
| `camera-cage` | **FPV Camera Mount Cage** | 14 mm Nano, 19 mm Micro, or 20 mm Digital HD camera bracket sized to your frame inner width with M2 pivot holes. |
| `arm-bumper` | **Motor Arm Bumper / Skid** | Protective arm tip bumper with carbon arm pocket and 16×16 or 19×19 mm M3 motor hole pattern. |

## In SolidCraft

![FPV Parts in SolidCraft](images/in-app.png)

## Previews

| 30.5 to 20 mm Stack Adapter | 25.5 to 20 mm Stack Adapter | Angled Action-Cam Mount |
|---|---|---|
| ![30.5 to 20 mm stack adapter](images/stack-adapter-30-to-20.png) | ![25.5 to 20 mm stack adapter](images/stack-adapter-25-to-20.png) | ![Angled 3-prong action-cam mount](images/actioncam-mount.png) |

| Antenna & GPS Pod | 19 mm Camera Cage | 16x16 Arm Bumper |
|---|---|---|
| ![Rear standoff antenna and GPS mount](images/antenna-gps-mount.png) | ![19 mm micro FPV camera cage](images/camera-cage.png) | ![16x16 motor arm bumper](images/arm-bumper.png) |

## Build & Test

```sh
./build.sh
```

## Works well with

- **[Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig)** — Arca-Swiss plates, 15 mm rod clamps, NATO rails, and cold shoes for cinema/action rigs.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Parametric electronics cases for ground stations and LiPo chargers.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Printability checks, clearance fits, and filament estimates.

## Feedback

Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-fpv-parts/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

FPV Parts is free and open-source (`MIT OR Apache-2.0`).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
