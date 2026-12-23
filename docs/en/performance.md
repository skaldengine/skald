# Performance

Set the target in `game.toml`:

```toml
fps = 60
gpu_budget_ms = 15   # optional, default 90 % of the frame time
```

## What the engine does by itself

- **Detail.** Models are split into clusters with several levels of detail. The graphics card picks the level for each cluster so that the error stays below about 1.6 pixels. No hand-made LODs.
- **Hiding.** Clusters outside the view or behind something else are not drawn.
- **Resolution.** In a window, the internal resolution moves between 45 and 75 percent of the output. It drops when frames arrive late and the card is over budget, and rises when there is room. The result is reconstructed to full size over several frames, see [Upscaling](upscaling.md).
- **Light.** Rays are traced at the internal resolution and denoised. Instances that would be smaller than about three pixels are left out of ray tracing.
- **Streaming.** Textures are loaded only as fine as they appear on screen, and become finer as the camera approaches. Models and textures arrive on a background thread. When graphics memory gets tight, everything becomes a little coarser instead of failing.
- **Assets.** Meshes, textures and shaders are converted once and stored in `cache/`. Only what changed is converted again.

The player chooses a [quality](settings.md#quality), and the first start chooses it for them. Build and measure at `high`, which is what the dev mode shows, then look at `low` once: `skald settings graphics.preset low`.

Seven more values exist only for trying things out, through `skald set`. They last until the next change of the settings:

| Key | Default | |
|---|---|---|
| `quality.scale` | 0.67 | Internal resolution, 0.33 to 1. Setting it turns the automatic resolution off. |
| `quality.gi` | true | Indirect light |
| `quality.cache` | false | Indirect light is remembered in the world, see [Architecture](architecture.md#remembered-light). Off: every ray estimates it. New and not yet measured, therefore off |
| `quality.lod` | 2.2 | Permitted geometry error in pixels |
| `quality.sharpen` | 0.55 | |
| `quality.reference` | false | Average the light of all frames since the camera stopped instead of denoising it, see [Lights](lights.md#cost) |
| `quality.weather` | 1 | Steps through [clouds](weather.md) and number of drops and flakes, 0.4 to 2 |

## Reading `skald perf`

```sh
skald perf
skald perf --at gate --memory
```

```json
{
  "gpu_ms": 14.18,
  "budget_ms": 15.0,
  "fps_possible": 71.0,
  "passes": [["geometry", 4.4], ["light (rt)", 2.83], ["denoise", 2.17], ["select", 2.17]],
  "render": [1288, 724],
  "output": [1920, 1080],
  "scale": 0.67,
  "clusters": 43587,
  "triangles": 1803454,
  "vram_mb": [5677, 7007],
  "lights": { "on": 28, "visible": 3 },
  "warnings": []
}
```

This example shows the format and is shortened. It is not a benchmark.

Look at `budget_ms` first, then at the pass at the top of the list. `fps_possible` counts GPU time only. `world (rt)` and `fog` run [beside the geometry](graphics-cards.md#work-beside-drawing) on most cards. The passes then add up to more than `gpu_ms`, and geometry gets a little slower while the frame gets faster.

| Pass | Work | Usual cause | What helps |
|---|---|---|---|
| `select` | Choosing clusters | Very many instances or clusters | Fewer, larger models. Lower `count` in `[[scatter]]`. |
| `geometry` | Drawing geometry | Leaves, needles or grass close to the camera, many layers behind each other | Coarser model, fewer thin parts |
| `materials` | Evaluating materials, once per pixel | Depends mostly on resolution | Fewer layers per material |
| `recheck` | Second visibility pass | Fast camera, many things becoming visible | |
| `lamps` | Choosing a lamp for every pixel | Many lamps that reach the same place | Smaller `range` |
| `light cache`, `light field` | Remembered indirect light | Nearly constant | `quality.cache` to compare |
| `light (rt)` | Tracing rays | Dense foliage | `rt = false` on small plants, in `[[scatter]]` and `[[entity]]` |
| `denoise` | Denoising | Depends only on resolution | `quality.scale` to compare |
| `characters`, `world (rt)` | Skinning, ray tracing structures | Many characters at once | Fewer characters near the camera |
| `fog` | Volumetric fog | Constant, less when walls are near | |
| `dust` | Motes in the air | Only with `dust` | |
| `waves`, `river`, `water` | Waves, current and spray, water surface | Water that fills the screen. Computed water also takes processor time | Larger `cell` in `sim`, a smaller `size` |
| `tracks+sky`, `particles`, `composite`, `upscale`, `post`, `frame generation` | Snow tracks and sky, particles, composition, upscaling, post-processing, computed frames | Small and mostly constant | |

`skald change` reports GPU time and memory before and after every edit. It warns when a change costs more than 12 percent and more than 0.4 ms.

## Processor

`state` shows `cpu_ms`, the time for scripts, physics and animation. Above 8 ms the dev mode warns. The usual reason is a script that searches all entities every frame for every entity. Keep references instead of calling `world:find` in inner loops, and make decisions that do not need every frame in a loop with `wait(0.2)` inside `go`.

## Memory

`skald perf --memory` lists the largest allocations. A texture set at 4096 × 4096 takes about 64 MB, at 2048 × 2048 about 16 MB. Only the part that can be seen is loaded: a set that appears no closer than 20 m away takes a few MB. The engine uses at most 84 percent of the memory and releases what no scene needs from 60 percent on. Repeated models cost memory only once.

The first start prepares textures and models for the graphics card, which needs far more memory than playing: about 900 MB for one set at 4096 × 4096. Only as many are prepared at once as fit into 2.5 GB, the others wait. Later starts read the prepared files from `cache/cooked`.

When a scene fails to load in the dev mode, everything it had loaded is released. The log then says `Graphics memory after cleaning up`. If this number grows from one failure to the next, something keeps memory that it should not.

## Stutters

While a game runs in a window, `play` and `dev` watch every frame. If one takes 1.6 times as long as usual and at least 6 ms longer, the last five seconds are kept:

```sh
skald perf hitches       # all recorded ones, the newest first
skald perf hitches 3     # one of them with every frame and everything that ran beside it
```

```json
{"nr": 3, "scene": "klamm", "time": 41.3, "ms": 48.2, "usual_ms": 16.7,
 "causes": ["Script, physics and animation: 33.1 ms instead of 2.4 ms", "At the same time, loading: fern, oak_bark (9.8 ms)"],
 "folder": "cache/hitches/0003-klamm"}
```

`causes` names what was slower than in the frames before: script, preparing the picture, or passes of the graphics card. Then comes what happened at the same moment on other threads: models and textures being loaded or copied to the card, pipelines being built, zones that came or left, a change of scene. That is a hint, not a proof. In the folder, `picture.png` is the picture shortly after, `skald replay load game.replay` goes back to the moment. The 20 newest are in `cache/hitches/`.

Commands, saved files, loading screens and resizing the window do not count. A finished game records only when it is started with `--hitches`, into `%APPDATA%/<game>/hitches/`.

All pipelines are built before the first frame, with a progress bar, and the driver's result is stored on disk. So none can cause a hitch later, except in dev mode when a shader file changes.

`skald play --bot NAME --bench 60 --no-vsync` lists the slowest frames. `step_ms` is the time in scripts and physics, `draw_ms` the time for preparing the picture, `wait_ms` the time spent waiting for the graphics card, its driver and the screen, `slower_passes` what took longer there than usual. A long `step_ms` at a scene change means that the scene was not [prepared](scripting.md#scene-changes).

## Land

`skald perf` lists under `land` how many tiles of a [landscape](land.md) are drawn, how many are being computed, and how many plants stand around the camera. A scene without a `land` pays for none of it.

- The first start computes the whole landscape once and keeps it in `cache/cooked`. Later starts read it. Roads, grounds, plants, regions and every layer after the last river or erosion can be changed without computing it again.
- `grid` decides how long that takes, `cell` how many tiles there are close to the camera.
- Plants cost by `far` and `per_m2`: twice as far is four times as many. Small things need no more than 60 to 100 m.
- Only plants in the view, and those close enough to throw a shadow into it, are handed to the graphics card. At most 14,000 pieces of grass and 14,000 other plants stand around the camera; with more, all of them end a little closer.
- `detail` of a grass decides how far it keeps single blades. Together with `far` it is the largest cost of a meadow: compare values with `skald variants`.

## Fixed limits

| | |
|---|---|
| Instances | 32,768, the nearest ones |
| Clusters drawn per pass | 524,288 |
| Vertices of all visible animated characters together | 5 million |
| Characters with their full mesh in ray tracing | 6, within 11 m. The others use a simplified one. |
| Particles from scripts | 6,000 |

What exceeds a limit is not drawn.
