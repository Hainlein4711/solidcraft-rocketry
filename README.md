# Model Rocketry for SolidCraft

![Model Rocketry overview](images/workshop-card.png)

Print the parts of a model rocket that fit your body tubes: pick a tube size (BT-5 to BT-80 or your own), and the plugin builds a nose cone in one of the classic aerodynamic shapes, centering rings for the motor tube, a fin can that slides over the tube, or a coupler that joins two tubes. Every part is exact native geometry in [SolidCraft](https://solidcraft.io/), ready to edit or export, and laid out to print without supports.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open **[Model Rocketry on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/rocketry)** and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-rocketry
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All four tools live under the **Model Rocketry** drop-down in SolidCraft's **Model** tab:

| Tool | In the Model Rocketry drop-down | Description |
|---|---|---|
| `rocketry.nose-cone` | **Nose Cone** | A nose cone with shoulder as one exact solid of revolution: tangent ogive, conical, elliptical, parabolic series, power series, Von Kármán (LD-Haack) or LV-Haack. Solid or hollow, optional shock-cord bar inside the shoulder and optional rounded tip. |
| `rocketry.centering-ring` | **Centering Ring** | Rings that hold a `13`, `18`, `24` or `29 mm` motor tube (or a custom one) in the body tube, with optional lightening holes and a notch for the engine hook; up to four in one go. |
| `rocketry.fin-can` | **Fin Can** | A sleeve that slides over the body tube with `3`, `4` or `6` trapezoidal fins (root chord, tip chord, span, sweep, thickness) and an optional root reinforcement. |
| `rocketry.coupler` | **Tube Coupler** | A tube or stage coupler that fits inside the body tube, with an optional centre stop band of the tube's outside diameter. |

### Body tubes and motor tubes

The tube presets use the commonly published diameters of the "BT" sizes:

| Preset | Outside diameter | Inside diameter |
|---|---|---|
| BT-5 | 13.82 mm | 13.16 mm |
| BT-20 | 18.69 mm | 18.03 mm |
| BT-50 | 24.79 mm | 24.13 mm |
| BT-55 | 33.66 mm | 32.59 mm |
| BT-60 | 41.58 mm | 40.51 mm |
| BT-70 | 56.31 mm | 55.25 mm |
| BT-80 | 66.04 mm | 64.97 mm |

The motor presets assume the usual motor tube outside diameter: 13 mm motor in a BT-5 (13.82 mm), 18 mm in a BT-20 (18.69 mm), 24 mm in a BT-50 (24.79 mm), 29 mm in a 30.73 mm tube. **Tubes from different makers differ: measure your own tubes and check the fit with a test print** before you print a whole set. Every tool has a clearance field for that, and a custom size.

### Nose cone

The shapes are built from their published formulas, with `L` the nose length, `R` the base radius and `x` the distance from the tip:

| Shape | Radius at `x` |
|---|---|
| Conical | `R x / L` |
| Tangent ogive | `sqrt(ρ² − (L − x)²) + R − ρ`, with `ρ = (R² + L²) / 2R` |
| Elliptical | `R sqrt(1 − (1 − x/L)²)` |
| Parabolic series | `R (2 x/L − K' (x/L)²) / (2 − K')`, `K'` from `0` (cone) to `1` (full parabola) |
| Power series | `R (x/L)^n`, `n` from `0.3` to `1` |
| Von Kármán (LD-Haack) | `R/√π · sqrt(θ − sin 2θ / 2)`, `θ = arccos(1 − 2x/L)` |
| LV-Haack | as Von Kármán, plus `sin³θ / 3` under the root |

- The base diameter is the tube's outside diameter; the shoulder's diameter is the tube's inside diameter less the clearance (`0.3 mm` by default). The shoulder may be at most twice the tube's inside diameter long, and the nose at least half its diameter.
- **Hollow** (on by default) leaves a wall of the set thickness everywhere, measured square to the surface, and leaves the shoulder open at the bottom. The wall must be at least `1 mm` thinner than the shoulder's radius.
- **Shock-cord bar in the shoulder** adds a bar across the shoulder's opening, flat on the bed, to tie the shock cord to. A solid nose gets a 45° pocket above the bar.
- **Tip rounding radius** replaces the sharp tip with a sphere that meets the shape tangentially, which makes the nose a little shorter (the reply gives the new length). An elliptical or blunt tip that is already rounder than the radius is left as it is.
- Print it standing on the shoulder, tip up. The nose's base overhangs the shoulder only by the tube's wall.

The reply gives the diameters, lengths and the part's `volume_mm3`.

### Fin can

Print the fin can standing on its aft end. The fins' trailing edges then lie flat on the bed when **sweep + tip chord = root chord** (as in the defaults), and need no supports. A trailing edge that rises towards the tip prints without supports when it rises at least as much as the span (45°); otherwise the reply says `support_free: false` and how to change the fins. A tip trailing edge aft of the can's aft end is refused. Fins that would meet each other at the root (too many, too thick, or too much reinforcement on a thin tube) are refused too.

### Centering ring and coupler

Centering rings are printed flat. Lightening holes sit between the inner and outer edge, clear of the engine-hook notch; a ring too narrow for them is refused. The coupler is printed upright; the underside of its stop band is a 45° chamfer. **Length** `0` makes the coupler twice the tube's inside diameter long.

## Safety

Model rocketry has its own rules: follow your national model rocketry safety code and use certified motors only. Printed plastic parts are not rated for a motor's heat: keep them away from the motor's exhaust and ejection charge (use a motor tube and recovery wadding as your kit asks), and check every part before flight.

## In SolidCraft

![Model Rocketry in SolidCraft](images/in-app.png)

## Previews

| Von Kármán nose cone (`nose-cone`) | Ogive nose cone (`nose-cone`) |
|---|---|
| ![Von Kármán nose cone](images/nose-cone-von-karman.png) | ![Ogive nose cone](images/nose-cone-ogive.png) |

| 4-fin can (`fin-can`) | Centering rings (`centering-ring`) | Tube coupler (`coupler`) |
|---|---|---|
| ![Fin can with 4 fins](images/fin-can.png) | ![Two centering rings with lightening holes](images/centering-ring.png) | ![Tube coupler with stop band](images/coupler.png) |

## Build & Test

```sh
./build.sh
```

`build.sh` runs the unit tests, builds the component, checks the package and runs its test cases (`rocketry/tests/`) with `solidcraft-cli plugin test --require-cases`. `node scripts/check-docs.mjs` checks this README against the plugin.

## Works well with

- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Check overhang angles, estimate print mass, and calibrate clearance test pieces.
- **[FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts)** — Add custom mount patterns or panel cutouts to ground-support and launch boxes.
- **[Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export)** — Export the parts of a rocket with weights in one go.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Found a bug, or missing a tube size or nose shape? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/rocketry) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-rocketry/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Model Rocketry is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

Dual-licensed under **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`). `solidcraft-workshop.json` lists `Apache-2.0`. Independent clean-room plugin: the shapes come from their public mathematical definitions; no code of any rocketry program was used. Not affiliated with SolidCraft or any rocketry brand; "BT" sizes are named as common tube sizes only.
