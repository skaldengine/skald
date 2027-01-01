# Performance

Set the target in `game.toml`:

```toml
fps = 60
gpu_budget_ms = 15   # optional, default 90 % of the frame time
```

## What the engine does by itself

- **Detail.** Models are split into clusters with several levels of detail. The graphics card picks the level for each cluster so that the error stays below about 1.6 pixels. No hand-made LODs.
- **Pages.** Fine detail is loaded in small pages when it can be seen. The size of the source model costs disk space, not graphics memory.
- **Copies.** `[[scatter]]` without `collide` never touches the CPU. Hundreds of thousands of plants are fine.
- **Hiding.** Clusters outside the view or behind something else are not drawn. A block of 64 plants that was hidden in the last picture is not looked at plant by plant, only checked once more as a whole, so nothing appears late.
- **Resolution.** In a window, the internal resolution moves between 45 and 75 percent of the output. It drops when frames arrive late and the card is over budget, and rises when there is room. The result is reconstructed to full size over several frames, see [Upscaling](upscaling.md).
- **Light.** Rays are traced at the internal resolution and denoised. Instances that would be smaller than about three pixels are left out of ray tracing.
- **Streaming.** Textures are loaded only as fine as they appear on screen, and become finer as the camera approaches. Models and textures arrive on a background thread. When graphics memory gets tight, everything becomes a little coarser instead of failing, see [memory](#when-graphics-memory-is-short).
- **Assets.** Meshes, textures and shaders are converted once and stored in `cache/`. Only what changed is converted again.

The player chooses a [quality](settings.md#quality), and the first start chooses it for them. Build and measure at `high`, which is what the dev mode shows, then look at `low` once: `skald settings graphics.preset low`. If one scene can do with less than the others, or needs more, [it says so itself](settings.md#a-quality-for-one-scene).

Eleven more values exist only for trying things out, through `skald set`. They last until the next change of the settings:

| Key | Default | |
|---|---|---|
| `quality.scale` | 0.67 | Internal resolution, 0.33 to 1. Setting it turns the automatic resolution off. |
| `quality.gi` | true | Indirect light |
| `quality.cache` | false | Indirect light is remembered in the world, see [Architecture](architecture.md#remembered-light). Off: every ray estimates it. Costs 0.5 to 0.8 ms and 20 MB. New and not yet better than off everywhere, therefore off |
| `quality.masses_ms` | 8 | Milliseconds that `select`, `geometry` and `recheck` may take together, 0 = no limit. Above it trees [become pictures](land.md#distant-trees) closer to the camera, near trees of a landscape get coarser, or fewer plants of it stand at once, down to 40 percent. The engine tries one after the other, a step takes about two seconds, and what does not save time is taken back. 6 at `low`, 7 at `medium`, 12 at `ultra`, no limit at `cinematic` and in pictures that stand alone |
| `quality.crowd` | false | People and swarms of a [simulation](simulation.md#looks) beyond about 116 m become one field: the processor touches them once per step of the simulation, the card moves them in between. New and not yet measured, therefore off |
| `quality.lod` | 2.2 | Permitted geometry error in pixels |
| `quality.fade` | 0.15 | Seconds a level of detail takes to fade into the next, 0 = at once. 0 at `low` |
| `quality.sharpen` | 0.55 | |
| `quality.reference` | false | Average the light of all frames since the camera stopped instead of denoising it, see [Lights](lights.md#cost) |
| `quality.grass` | 0 | Metres after which grass ends on a card without ray tracing and mesh shaders, 0 = where the game says. 6 at `low`. Cards with both do not look at it |
| `quality.weather` | 1 | Steps through [clouds](weather.md) and number of drops and flakes, 0.4 to 2 |

## Measured frame rates

Measured with example games on an Intel Arc A750 (8 GB) with an i5-12600K under Windows 11, in a window without vertical sync, with version 0.2.0 on 24 December 2026.

| Scene | Output | Frames per second | Slowest 1 % | GPU per frame | Drawn at |
|---|---|---|---|---|---|
| Klamm, a walk through the gorge | 1080p | 80 | 33 | 12.3 ms | 37 % |
| Weltenflug, the whole flight | 1080p | 77 | 37 | 12.8 ms | 52 % |
| Weltenflug, the first minute | 1440p | 68 | 24 | 14.5 ms | 34 % |
| Winterwacht, opening at the fire | 1080p | 68 | 33 | 14.4 ms | 47 % |
| A new third person game from `skald new` | 1080p | 82 | 37 | 12.0 ms | 67 % |

"Drawn at" is the share of the output resolution, per axis, that the engine really draws. It adjusts this share to hold 60 frames per second and reconstructs the rest over several frames. The slowest frames are a known weakness of this version: now and then one takes twice as long as the others, although neither the processor nor the graphics card has more to do. Klamm needs 5.8 GB of graphics memory and is loaded after 3 seconds. All light is ray traced in every row.

`skald play --no-vsync --bench 88` in the folder of [Weltenflug](https://github.com/skaldengine/weltenflug) repeats the second row on your machine.

## Reading `skald perf`

```sh
skald perf
skald perf --at gate --memory
skald perf --parts             # what 'materials' consists of, and what each model adds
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
  "geometry": { "pages": [2210, 3584, 8192], "missing": 0, "coarser": 1.0, "ray_parts": 412, "ray_mb": 310, "lists_full": 0.21, "fading": 940, "tree_pictures": 5200,
    "eased": { "pictures": [0.5, 0.33], "coarser": [0.0, 0.26], "fewer": [0.0, 0.14] } },
  "lights": { "on": 28, "near": 12, "visible": 3 },
  "warnings": []
}
```

This example shows the format and is shortened. It is not a benchmark.

`geometry` shows the state of streaming: pages in use, pages there is memory for now, and at most; `missing` pages on their way; `coarser` above 1 means that memory is short and detail was reduced; `lists_full` above 1 means that something is missing in the picture; `fading` clusters are drawn twice because their level of detail is changing, about 3 percent of all at most; `tree_pictures` are distant trees drawn as [pictures](land.md#distant-trees); `trees_without_picture` is only there if trees around the camera stay meshes because one of their materials has a shader of the game, and names both, those first that stand there most and largest; `eased` is what [`quality.masses_ms`](#what-the-engine-does-by-itself) does at the moment: how far trees are turned into pictures earlier, near trees made coarser and plants thinned out, from 0 to 1, and beside it which share of the time of `select`, `geometry` and `recheck` each of them would save if it was used fully. Before it has tried one, that share is only a guess: 0.33, 0.26 and 0.14.

Look at `budget_ms` first, then at the pass at the top of the list. `fps_possible` counts GPU time only. `world (rt)` and `fog` run [beside the geometry](graphics-cards.md#work-beside-drawing) on most cards. The passes then add up to more than `gpu_ms`, and geometry gets a little slower while the frame gets faster.

| Pass | Work | Usual cause | What helps |
|---|---|---|---|
| `select` | Choosing clusters | Very many instances or clusters | Fewer, larger models. Lower `count` in `[[scatter]]`. |
| `geometry` | Drawing geometry | Leaves, needles or grass close to the camera, many layers behind each other, `relief` that fills the screen | Coarser model, fewer thin parts, `relief` only where it can be seen from the side |
| `materials` | Evaluating materials, once per pixel | Depends mostly on resolution | Fewer layers per material. A second version of the pass without [decals](materials.md) and [contact with the ground](materials.md#contact-with-the-ground) runs while a scene has neither, about 1.2 ms cheaper at 1080p on an Arc A750 |
| `recheck` | Second visibility pass | Fast camera, many things becoming visible | |
| `lamps` | Choosing a lamp for every pixel | Many lamps that reach the same place | Smaller `range` |
| `lamp_grid` | Finding out which lamps reach which place, with ray tracing | Hundreds of lamps with a long `range` around the camera. Lamps further away than 1 km cost next to nothing | Smaller `range` |
| `light cache`, `light field` | Remembered indirect light | Nearly constant | `quality.cache` to compare |
| `light (rt)` | Tracing rays | Dense foliage | `rt = false` on small plants, [`rt_detail`](scene-format.md#entity-a-thing) of 0.05 to 0.1 on trees. Both keys work in `[[entity]]`, `[[place]]`, `[[scatter]]` and in `[[plant]]` of a [biome](land.md#biomes) |
| `denoise` | Denoising | Depends only on resolution | `quality.scale` to compare |
| `characters`, `world (rt)` | Skinning, ray tracing structures | Many characters at once | Fewer characters near the camera |
| `fog` | Volumetric fog | Constant, less when walls are near | |
| `dust` | Motes in the air | Only with `dust` | |
| `waves`, `river`, `water` | Waves, current and spray, water surface | Water that fills the screen. Computed water also takes processor time | Larger `cell` in `sim`, a smaller `size` |
| `open sea`, `moving water` | Waves, foam and wakes of a [`sea`](scene-format.md#a-sea-made-by-the-wind), the window around the camera for foam and wet shores | Constant, however far the sea reaches. Boats under way add their wakes | `graphics.water = "low"` leaves out the waves of the wakes and one layer of ripples |
| `hair`, `hair shadow` | Single hairs from [`groom`](hair.md#cost), their shadow on each other. Missing when no such figure is near | A coat that fills the picture | `graphics.hair`, shorter `length` |
| `glass find`, `glass`, `glass light` | Finding, tracing and lighting of [glass and veils](transparency.md#cost), patterns of light. Missing when nothing transparent is in view | Glass that fills the screen, many layers, cut stones close up | Lower `bounces`, `thin` for panes |
| `tracks+sky`, `particles`, `composite`, `upscale`, `post`, `frame generation` | Snow tracks and sky, particles, composition, upscaling, post-processing, computed frames | Small and mostly constant | |

In a game with [shaders of its own](shaders.md), `programs` says which programs draw their surfaces: `draw` the ones at work, `being_made` and `in_line` the smaller ones this picture still waits for, `for_later` how many others are prepared beside the game. While something is being made or in line, a larger program draws the same picture and `gpu_ms` is too high. A line under `warnings` says so too, also in `skald state`. Measure again when it is gone. Without a window, `skald perf` first waits for the programs a player would see, which takes up to a minute after a shader has changed. A file you have just saved counts too, with and without a window: the measurement begins when the new shader is drawn. After 90 seconds it measures the old one, says so under `warnings` and names under `being_made` what is still missing. If the new shader has a mistake, the one from before is measured at once, and the warning names file and line. With `--bench`, `larger_programs` says in how many frames that was the case, and `skald perf record` puts a `warning` into its answer.

`larger` under `programs` names the materials in view whose shader [misses the smallest program](shaders.md#how-it-works-and-its-limits), those that cover most of the picture first, and everything that is to blame. It is a hint and no mistake: often the look needs it.

| Reason | What helps if the look does not need it |
|---|---|
| `a.set`, `a.depth`, `a.relief`, `cutout` | [`shader_paints = true`](shaders.md#a-shader-that-paints-the-whole-surface) if the shader reads its pictures itself. Or leave out all of `a`, or write `set = ""` in it |
| `b`, `layers` | Leave them out. The shader can mix pictures itself |
| `special`, `fabric`, `cloth`, `wear`, `folds`, `moss`, `pane` | Leave the key out. `special = "road"` is only named if the shader reads neither `p.rubber` nor `p.dry` |
| `contact`, `snow` | `contact = 0` or `snow = 0` in the material. They only count where the scene has [`[env.contact]`](materials.md#contact-with-the-ground), or where snow lies or may fall |
| `wind` | `shader_paints = true`. One such material in the scene is enough for the wind of all |
| `the function move of the shader`, `bones`, `scars`, `dirt`, `a wet body`, `decals on the thing` | Comes from at least one thing in view and not from the material. The others stay cheap |

If the list consists of things that `shader_paints` does away with, the line says so. This is for shaders that read their pictures themselves, such as those of leaves and bark:

```toml
[fern]
a = { set = "fern", uv = true }
cutout = true
shader = "fern"
shader_paints = true          # `a` only cuts out the shape, the shader paints
values = { look = "fern" }
```

[A shader that paints the whole surface](shaders.md#a-shader-that-paints-the-whole-surface) shows the shader for it, and what rays see.

Things hidden behind others are named too. What lies under a decal of the scene and plants of a landscape are not.

`waves` and most of `water` cost next to nothing while no water lies in the view, or while hills, houses or a wood hide all of it.

`skald change` reports GPU time and memory before and after every edit. It warns when a change costs more than 12 percent and more than 0.4 ms.

### What a pass consists of

`skald perf --parts` measures twice. The first measurement is the usual one, and nothing about it changes. In the second one the parts of a pass wait for each other, so that each has a time of its own. Then one more picture is drawn and counted.

```json
"parts": {
  "materials": {
    "ms": 4.1, "sum": 4.4, "columns": ["part", "program", "ms"],
    "rows": [["with a shader", "own_resolve.slang [resolve_own]", 2.2], ["without a shader", "geometry.slang [resolve]", 1.3]]
  }
},
"counted": {
  "models": { "columns": ["model", "triangles", "clusters", "pixels_percent"], "rows": [["fir", 812000, 9400, 21.5]], "more": 31 },
  "materials": { "columns": ["material", "shader", "pixels_percent"], "rows": [["bark", "bark", 12.5]], "more": 8 }
}
```

`parts` holds **times**. `ms` is the pass as it usually runs, `sum` what its parts take one after the other. That is a little more, because otherwise they run side by side. So compare the parts with each other, and take the time of the pass from `ms`.

| Part of `materials` | |
|---|---|
| `without a shader` | Surfaces of the engine. Looks at the whole picture, even where every surface has a shader |
| `without a shader, layers and paint` | The same for materials with layers, paint or fabric |
| `sorting the pixels` | Finds out which pixels belong to which program |
| `with a shader` | Your shaders, in the program that can do most of what a material can |
| `with a shader, layers and paint` | The large program for what only few materials need |
| `with a shader, smallest program` | Your shaders on surfaces that [need nothing else](shaders.md#how-it-works-and-its-limits) |
| `landscape`, `distant trees` | The ground of a [landscape](land.md), and trees drawn as pictures |

`counted` holds **counts, not times**: the triangles and clusters of each model that were drawn after everything hidden was left out, and the share of the picture in which it is in front. Models are sorted by triangles, materials by their share, 20 of each, and `more` says how many follow. Many triangles on few pixels are a reason for a slow `geometry`: make such a model coarser. A material that covers much of the picture is the one to simplify when `materials` is slow. Glass, water, hair and effects are not counted. Models have no times because the card draws all of them in one go.

Only `materials` comes apart so far. On a card without ray tracing there are no parts and no counts, and `note` says so.

### Shortcuts

```sh
skald perf savings                      # what each shortcut of the renderer is worth here
skald perf savings --of denoise         # only those whose names start like this
skald perf --without glass_half,fog_rest
skald look --without all                # the picture without any of them
skald film --to 5 --without all         # the same in motion
```

The renderer leaves out work where nobody should notice it. `cinematic` quality and reference pictures do without these shortcuts and without those for [glass](transparency.md#shortcuts).

| Name | What it does | What may look different |
|---|---|---|
| `light_dark` | No ray looks for the sun at night, or where clouds let less than 0.4 percent of it through | Nothing |
| `light_leaves` | A leaf or a blade whose card is smaller than about seven pixels, and at least 14 m away, stops a ray with its whole card. Nothing reads its texture | Shadows of leaves far away are a little too dark |
| `denoise_group` | A tile of 8 × 8 pixels reads its surroundings once and shares them | Nothing |
| `denoise_past` | The light of the last frame comes from one filtered look where all four neighbours belong to the same surface | Nothing but rounding |
| `denoise_sun` | How much sunlight varies nearby comes from four filtered looks instead of nine | Nothing but rounding |
| `upscale_group` | A tile of 8 × 8 pixels reads the small picture once. For the engine's own upscaler and for FSR | Nothing |
| `fog_rest` | Every second cell of the fog sends no rays for a frame where its past is good | Slightly more noise in the fog, and it follows changing light a little later |
| `cloud_near` | No look for clouds in front of ground that is nearer than any cloud or fog bank can be | Nothing |
| `clouds_none` | While the [weather](weather.md#states) has no `clouds`, no `cirrus` and no `bank`, the passes `clouds` and `cloud maps` are left out. With a `bank` alone only the shadow of the clouds is | Nothing |
| `composite_lamps` | A look checks the ball around a glowing lamp before its exact shape | Nothing |
| `geometry_hidden` | The test for hidden clusters reads the depth one or two levels finer, with as many looks. Helps dense models whose inside nobody sees | Nothing |
| `materials_slim` | Beyond the [`far`](materials.md#layers-that-end-at-a-distance) of its last layer a surface takes the small step. One with a [shader of the game](shaders.md) takes the large step only where its material has layers, paint and the like, or where a decal or contact with the ground is | Nothing |
| `water_unseen` | No waves and no water surface while no water lies in the view or something hides it, and only those stretches of a river that can be seen. Water that [rises and runs](scene-format.md#water-that-rises-and-runs) is always drawn | Nothing |

`savings` switches these off one at a time and measures again. A card that had nothing to do runs slower at first, so the picture is drawn for at least 2 seconds before, until its time no longer changes. `warm_up` says how many frames that took, and the time at the beginning and at the end. Then the picture with all shortcuts is measured again after every second shortcut, and each one is compared with the times before and after it. Where the whole frame and the passes of a shortcut disagree by more than 3 percent of the frame, the shortcut is measured again, up to two more times. If two of these agree, their middle counts, so a shortcut that really saves something in other passes keeps its number, and a disturbance that only hit one measurement is gone.

| Field | Meaning |
|---|---|
| `frame_ms`, `frame_ms_range` | The whole frame with all shortcuts: the middle of all measurements, the shortest and the longest |
| `groups` | The passes that a group of names belongs to: `ms` with all shortcuts, `chance_ms` how far those measurements lie apart, `ms_without_all` without any shortcut |
| `savings` | One row for each: `ms` is the time of its passes without this one shortcut, `saves_ms` how much longer that takes, `saves_frame_ms` the same for the whole frame. `chance_ms` and `chance_frame_ms` say how far the two measurements it was compared with lie apart |
| `unsure` | Shortcuts whose measurements all came out differently, with `saves_frame_ms` of each. Their row has the middle one, and a chance as large as the difference. Usually empty. Measure them again with `--of NAME` |
| `warning` | The card did not come to rest within 15 seconds, programs are still being made, or `frame_ms_range` is wider than 3 percent. Close what else uses the card and measure again |

What is not clearly more than its `chance_ms` is chance. If `saves_ms` is negative on your card, the shortcut costs more than it saves there. The numbers do not add up: two shortcuts can save the same ray. `not_running` names those that do nothing in this picture and says `why`: none of their passes runs, or `materials` does without the program they stand for, because nothing in the picture needs it, because of a decal or `[env.contact]`, or because it is not made yet. They are not measured, so a 0.0 among the `savings` is a result. `light_dark` also saves rays in the light cache, the fog and on water, so look at `saves_frame_ms` there.

## Processor

```sh
skald perf cpu                 # 240 frames, every part of a frame
skald perf cores               # which thread worked on what, on which core
skald perf scripts             # the lines of your scripts that cost most
```

`skald perf cpu` lets the game run and measures the processor time of each part:

```json
{
  "cpu_ms": 3.1, "worst_1_percent_ms": 4.4, "longest_ms": 5.2,
  "step_ms": 1.9, "draw_ms": 1.2, "waiting_ms": 9.8,
  "columns": ["part", "ms", "longest_ms", "calls", "allocations", "other_cores_ms", "kb"],
  "parts": [
    ["step", 1.9, 3.6, 1, 210, 0.8, 95],
    ["step/characters", 0.9, 1.4, 1, 60, 0.8, 31],
    ["step/script", 0.5, 1.9, 1, 90, 0, 12]
  ],
  "scripts": [["scripts/klamm.luau:212", "watch", 0.21]]
}
```

This example shows the format. It is not a benchmark.

A path like `step/characters` means that the part belongs to `step`, so do not add the two. `record/table` prepares what the shaders know about every entity: `hair` finds fur and hair near the camera, `figures` places the vertices of characters, `own shaders` finds what wears a shader of the game, `rows` fills the table, `rays` and `copies` choose the ray tracing detail of entities and of scattered copies near the camera, `bent rays` does so for what a shader moves, `decals` sends decals, `fields` sends the rows. `allocations` counts how often memory was requested per frame, `kb` how much of it. `other_cores_ms` is what helpers computed at the same time. `waiting_ms` is not work: the processor was waiting for the graphics card.

| Part | Work | What helps |
|---|---|---|
| `script`, `events and draw()` | Your scripts | See below |
| `characters` | `clips`, `walking`, `poses`, `faces` | Fewer characters at once |
| `physics` | Moving bodies and characters against the world | Simple `collider` shapes instead of `mesh` for things that move |
| `particles`, `senses`, `acoustics`, `weather`, `ways` | What their names say | |
| `view` | Which things the card gets to see | Fewer entities. `far` on small things |
| `record` | Commands for the graphics card | Depends on the settings, not on the scene |

`skald perf scripts` plays 900 steps without drawing and looks a thousand times per second which line is running. The time includes what the line calls in the engine. The usual finding is a script that searches all entities every frame for every entity. Keep references instead of calling `world:find` in inner loops, and make decisions that do not need every frame in a loop with `wait(0.2)` inside `go`. Reading and setting a single number, such as `world.env.fog` or `world.sky.time`, costs next to nothing. A colour or a table, such as `world.env.zenith` or `world.env.grade`, is much slower, so keep it in a variable while it does not change. The dev mode warns above 3 ms and names the lines.

### Which core does what

`skald perf cpu` follows one thread through the frame. `skald perf cores` watches all of them at once, for 120 frames, and answers where the other cores have nothing to do:

```json
{
  "frame_ms": 9.6, "busy_cores": 2.4,
  "columns": ["thread", "ms", "percent", "cores", "parts"],
  "threads": [
    ["main", 8.1, 84, [2, 4], ["rows 2.10", "script 0.90"]],
    ["hand 0", 2.2, 23, [6, 8], ["rows 1.30", "poses 0.60"]]
  ],
  "cores": [[2, 5.2], [4, 2.9], [6, 1.4], [8, 0.8]],
  "at_once_ms": [1.4, 5.0, 1.1, 0.9, 0.6, 0.6],
  "alone_ms": [["script", 0.9], ["rays", 0.8]],
  "other_threads_ms": 0.7,
  "images": ["cache/dev/cores.png"],
  "trace": "cache/dev/cores.json"
}
```

This example shows the format. It is not a benchmark. All times are per frame.

- `threads`: how long each one worked, without waiting, the cores it was on, and the parts it spent the time in without the parts inside them. `main` computes the game, `picture` draws [beside it](#drawing-beside-the-game), every `hand` helps whoever asks, the others load.
- `at_once_ms`: how long nobody worked, then how long exactly one thread did, two, and so on. The second number is the time in which all other cores stand idle.
- `alone_ms`: what that one thread did in this time. A part at the top of this list gains the most from being spread over cores.
- `other_threads_ms`: threads that compute without writing it down: sound, the driver, physics.

The picture shows two usual frames one after the other as a time line, one row per thread and below it one row per core. The file under `trace` holds everything and opens in `chrome://tracing` or [ui.perfetto.dev](https://ui.perfetto.dev). The dev mode always draws after the step. To see both side by side, run the game in a window: `--bench` records its last two seconds, writes them under `cores` in its result, and puts the two files into `cache/perf/`.

Up to seven helpers take part, and two cores always stay free. `SKALD_HANDS=11` in the environment changes the number of helpers, `SKALD_HANDS=0` leaves everything to one thread, to compare.

`SKALD_ALONE=1` runs the game as on a computer with a single thread, for example in a browser. There are no helpers, and what is usually made beside the game, such as the next scene, a zone or paths, waits in a list. Each step of the game takes from this list until 4 ms have passed, and finishes at once what it cannot wait for any longer. The part is called `beside`. The next scene, zones and the navigation mesh are made in pieces: after each thing, model, file or tile the work can stop and go on in the next step. What comes out is the same to the last bit. A single long piece, such as reading one very large file, is not cut up, so it shows how long a frame gets there.

### Drawing beside the game

Usually a frame is computed first and drawn afterwards, on one core. When the processor needs clearly longer than the graphics card, a window changes over by itself: while the next step of the game is computed, another core prepares the picture of the last one. The time per frame is then that of the longer of the two instead of their sum. With `display.low_latency` on, the next step begins as late as possible, and buttons and mouse are read at that moment. If the processor is the slower part, that is so early that the step is finished together with the picture before it. If the graphics card is, the picture is sent off 1.5 ms before the card is done with the one before it, so none stands in line and grows old. In Weltenflug with 34 characters at 1080p that gave 71 frames per second and 32 ms from input to picture, against 60 and 30 ms with one after the other (three runs each, taking turns, other programs running). When the graphics card is the slower part, nothing is gained, so the engine goes back to one after the other. `apart` in the result of `--bench` says for which share of the frames that was the case, and `input_to_picture_ms` what it did to the delay. A game in which every millisecond counts, against other people or in a car, can turn it off in its [`settings.toml`](settings.md) with `"display.beside" = false` under `[defaults]`, and players can change it in the menu. The dev mode always computes one after the other. To compare, `SKALD_APART=1` in the environment turns it on for good and `SKALD_APART=0` off.

A function of a script becomes machine code when it uses more than about 0.15 ms in every step for a second. For less it is not worth it: short functions that run once per step are faster without. So nothing is spent on what runs rarely, and a change of scene does not wait for it. The [course](racing.md) that was driven last stays laid out as well, so a race starts again at once. The results are the same to the last bit either way. Loops that reckon with numbers gain most, about a third. Loops with vectors gain only if machine code knows that they are vectors, so say it for local names and parameters: `local at: vector = m.at`, `function pull(a: vector, b: vector)`. What mostly asks the engine for something, such as `e.pos`, takes as long either way. To compare, the environment variable `SKALD_JIT=0` turns machine code off, and `SKALD_JIT=all` makes all of it while a script is loaded. A script that does not come back within three seconds is stopped with an error that names its line.

## Memory

```sh
skald perf memory              # main and graphics memory by kind, and the largest texture sets
skald perf memory --of cliff   # only texture sets with this in their name
skald perf --memory            # GPU time, and the largest allocations of graphics memory
```

`ram_mb.private` is what belongs only to this program. Windows counts graphics memory in it as well, so subtract `vram_mb` to see what the game itself holds. When all programs together have used up what the computer has, some of them crash, so this is the number to watch. The shape of a model that others collide with (`collider` with `mesh`) and that plants grow on is held once, however often the model stands in the scene and in whatever size.

A texture set at 4096 × 4096 takes about 64 MB of graphics memory, at 2048 × 2048 about 16 MB. Only the part that can be seen is loaded: a set that appears no closer than 20 m away takes a few MB. `texture_sets` lists the 30 largest: `loaded` and `file` are the longer edge in pixels, as it is in graphics memory now and as the file has it, `wanted` is what the engine would load for the place of the camera if there were room enough. With `textures_eased` below 1, memory is short and all of them are loaded coarser by about this factor. If a picture that your own shader lays over something large stays coarse, [tell the engine its size](shaders.md#values). The engine uses at most 84 percent of the memory and releases what no scene needs from 60 percent on. Repeated models cost memory only once.

### When graphics memory is short

A card with 6 GB, or one that other programs fill, gets the same picture with less detail. This happens in stages, each before the next is needed:

1. What no scene needs goes. Then roughness, metal and occlusion of large textures get half as wide, which saves a quarter of the memory of all textures and is hard to see. If that is not enough, textures become coarser until the game stays within its share (`graphics.texture_memory`).
2. Pages of geometry and ray tracing meshes stop growing while less than 4 percent of the memory that Windows allows is free. Fine parts that were not used for a moment go, and the allowed error rises by half at most. Only when the pages that a picture needs do not fit does it rise further.
3. If the card still refuses, that one buffer or picture goes to main memory. The game gets slower instead of ending, says so in the log, and leaves less to textures from then on.

Only when main memory is full as well does the game end with a message that names what did not fit.

To see your game on a smaller card than yours, set `SKALD_VRAM` to its megabytes: `SKALD_VRAM=6000 skald shot --memory -o small.png`. Everything above then happens as if the card had no more.

### Times without the dev mode

`skald shot` prints what each step took on the card in the last frame. That is a single picture, in which nothing is left over from earlier frames: every shadow map is drawn anew, for example. What a player pays is less. `skald shot --play 240 -o small.png` goes on for 240 frames as a running game does and prints the mean and the longest time of each step in milliseconds. A second line does the same for whole frames and says below which time 50, 95 and 99 percent of them stay: one long frame among many short ones is what players feel as a stutter.

## Start

Shaders, the files of the game, the world of the first scene, models and textures load at the same time on several cores. Textures come coarse first, and before the first picture those that are seen from close up get finer for at most 0.15 s. The rest sharpens while the game runs. The log of `skald play` says where the time went (the numbers here only show the format):

```
Loaded after 2.4 s (files 0.2, shaders 0.3, basics 0.4, models 0.7, world 0.1, textures 0.6), …
```

The first start of a game also converts its pictures into the format of the graphics card, which takes most of the time for large ones. In a window, only the levels up to 512 × 512 are converted before the first picture. The full pictures follow while the game runs: first those that are seen from close up, then all others, on half of the cores and behind the game. Close the game earlier and the next start continues with what is missing. Measure frame times from the second start on. Everything without a window (`skald dev --headless`, `shot`, `compare`, `test`, `build`) converts all of it first, so that pictures are always the same.

`shaders` is long only the first time after an update of the driver or the engine. A long `world` usually means `[[scatter]]` on models with many triangles or a missing file of [ways](ai.md). Models, textures and sounds that `skald build` has packed need no conversion.

## Limits for a scene

`budget.toml` in the folder of the game says what a scene may cost:

```toml
[all]                    # every scene
allocs = 2000

[scene.klamm]
step_ms = 4.0            # one step without drawing, on average
draw_ms = 3.0
gpu_ms = 15.0
ram_mb = 2500
parts = { physics = 1.0, script = 1.5 }
```

| Limit | |
|---|---|
| `step_ms`, `step_worst_ms` | Scripts, physics, characters. On average, and in the slowest 1 % of the steps |
| `draw_ms`, `gpu_ms` | Preparing the picture, time of the graphics card |
| `frame_ms`, `frame_worst_ms`, `fps`, `stutters` | Only in `--bench`. `fps` is a lower limit |
| `allocs`, `alloc_kb` | Requests for memory per frame |
| `ram_mb`, `vram_mb` | Main memory of this program, graphics memory |
| `load_s` | Only in `--bench`: from the start of the program until the first picture of the game |
| `parts` | ms per part, with the names from `skald perf cpu` |

Limits of a scene go before those in `[all]`. A limit that a tool cannot measure is ignored there: `skald test` has no graphics card and knows nothing of `gpu_ms`.

```sh
skald perf budget              # measure the running scene and compare
skald perf budget --write 1    # write limits for it: half more than measured now
skald test                     # fails if a step costs more than allowed
```

`skald test` measures the time the processor really spent on each step, not the time that passed, so other programs disturb it little. A bot over a limit plays once more alone before it fails, and the message names the most expensive parts. Scenes in which a bot spent fewer than 120 steps are not judged. The numbers depend on the computer: leave some room, and write limits on the slowest one that has to pass.

## History

`skald test`, `skald perf budget` and `--bench` add what they measured to `cache/perf/<game>.jsonl`, together with the time, the commit, the computer and the picture size.

```sh
skald perf history             # what changed, and a chart in cache/perf/
skald perf history --scene klamm
```

Only measurements under the same circumstances are compared: same scene, same bot or picture size, same computer. `changed` lists what is clearly above or below the usual value of the last measurements.

The first start prepares textures and models for the graphics card, which needs far more memory than playing: about 900 MB for one set at 4096 × 4096. Only as many are prepared at once as fit into 2.5 GB, the others wait. Later starts read the prepared files from `cache/cooked`.

When a scene fails to load in the dev mode, everything it had loaded is released. The log then says `Graphics memory after cleaning up`. If this number grows from one failure to the next, something keeps memory that it should not.

## Why does my game stutter?

A game stutters when one picture takes much longer than the pictures before it. The engine watches this for you. It always remembers the last 600 pictures, about ten seconds, and what happened in each of them.

**1. Play** until it stutters. Start the game with `skald dev`, or press play in the [editor](editor.md#where-the-time-goes).

In the editor you need no terminal: open the panel [Profiler](editor.md#where-the-time-goes) and press *Show the next stutter*. It shows the same as the commands below.

**2. Ask** in a second terminal, while the game is still running:

```sh
skald perf stutters
```

```json
{"frames": 600, "frame_ms": 16.7, "worst_1_percent_ms": 31.4, "stutter_count": 1,
 "stutters": [{"frame": 412, "scene": "yard", "time": 8.3, "ms": 48.2, "usual_ms": 16.7, "causes": [
   {"id": "script-search", "ms": 30.1, "at": "scripts/yard.luau:12",
    "text": "scripts/yard.luau:12 looked through 90000 things with world:all in one frame (90 calls, 27.0 ms). …",
    "help": "Search once, keep the result in a variable, and search again only now and then: …"}]}],
 "always": []}
```

`text` says what was slow, `at` names the line of your script, and `help` says what to do about it. The numbers are milliseconds. A picture may take 16.7 of them for 60 pictures per second, and 33.3 for 30.

**3. Change** what `help` says, play again and ask again.

These are the reasons it knows:

| `id` | What happened | What helps |
|---|---|---|
| `loading` | A model or a texture was loaded in the middle of the game | Name it under `preload` in `game.toml`, or call `world:prepare("scene")` some seconds before the next scene |
| `shaders` | Shaders were compiled | Happens once after a change while you develop. A finished game does it before it begins |
| `script-search` | A script looked through the whole world, with `world:all` or `world:near` | Search once and keep the result, search again every half second |
| `script` | A script did much in one frame | Spread the work with `go()` and `wait()` |
| `garbage` | Scripts made many tables and texts and threw them away | Make a table once and change what is in it |
| `lamps`, `card` | The graphics card had more to do: too many shadows, too much in view | Smaller `range` of the lamps, fewer or simpler things |
| `physics`, `animation`, `ai`, `sound`, `world` | This part of the engine had more to do | `help` says it for each |
| `picture` | Many new things had to be prepared for the picture | Spawn them over several frames |
| `scene-change`, `zone` | A scene or a [zone](scene-format.md#zone-parts-of-a-large-world) began | `world:prepare`, a larger `near` |
| `waiting`, `outside` | Nothing in the game was slower: the driver, another program or the operating system | Close other programs |

`always` lists what is slow in every picture. That is no stutter, but the game runs better without it: a search in every frame, many new tables in every frame, or a processor or a graphics card that cannot keep up.

### One frame in detail

```sh
skald perf frame 412
```

shows everything that happened in this frame: every part of the engine with its time, the lines of the scripts, the searches, the passes of the graphics card, what was loaded, how much was drawn, the memory and the garbage of the scripts. Without a number it takes the worst one.

### Before and after

A recording is a file. Make one, change something, make another one, and compare them:

```sh
skald perf record --out before.json
skald perf record --out after.json
skald perf compare --before before.json --file after.json
```

`compare` lists `was`, `now` and `change` for the whole frame and for the parts that changed most. Without `--file` the older recording is compared with the running game. Record both on the same computer and in the same place of the game.

`perf record` keeps what was played last. `--frames 600` plays that many new frames first, and so does `perf record` when nobody has played yet, as with `skald dev --headless`. Without `--out` the file is `cache/perf/<game>/recording.json`. `perf stutters` and `perf frame` read a file with `--file`, no game has to run for that.

### Without a graphics card

```sh
skald test --record
skald perf stutters --file cache/perf/mygame/test-walk.json
```

`--record` keeps the last 600 steps of every [bot](testing.md#bots) and the steps that took much longer than the others. There are no pictures in it, only scripts, physics and everything else the processor does. Bots with [several players](networking.md) are not recorded.

### What it costs

The engine only writes down numbers it has anyway, into memory that it uses again and again. Nothing is written to the disk until you ask. In the editor it rests while no game is played. A finished game does not record at all unless it is started with `--hitches`.

## Stutters

While a game runs in a window, `play` and `dev` watch every frame. If one takes 1.6 times as long as usual and at least 6 ms longer, the last five seconds are kept:

```sh
skald perf hitches       # all recorded ones, the newest first
skald perf hitches 3     # one of them with every frame and everything that ran beside it
```

```json
{"nr": 3, "scene": "klamm", "time": 41.3, "ms": 48.2, "usual_ms": 16.7,
 "causes": ["Script, physics and animation: 33.1 ms instead of 2.4 ms (script +30.2 ms)", "At the same time, loading: fern, oak_bark (9.8 ms)"],
 "folder": "cache/hitches/0003-klamm"}
```

`causes` names what was slower than in the frames before: script, preparing the picture, or passes of the graphics card. Then comes what happened at the same moment on other threads: models and textures being loaded or copied to the card, pipelines being built, zones that came or left, a change of scene. That is a hint, not a proof. In the folder, `picture.png` is the picture shortly after, `recording.json` holds the frames around it for `skald perf stutters --file`, `skald replay load game.replay` goes back to the moment. The 20 newest are in `cache/hitches/`.

Commands, saved files, loading screens and resizing the window do not count. A finished game records only when it is started with `--hitches`, into `%APPDATA%/<id>/hitches/`.

With [low latency](upscaling.md#latency) on, the engine sleeps before each frame, and a hitch can come from there. `low_latency` in `hitch.json`, and with every frame under `slowest` in `--bench`, says what happened in the wait that belongs to this frame:

| | |
|---|---|
| `nap_ms`, `margin_ms` | How long it meant to sleep, and how much earlier than necessary the frame was to be ready |
| `overslept_ms` | How much later than planned the operating system woke it |
| `fetch_ms` | How long the screen or the desktop kept the next picture of the window |
| `queue_ms` | How long another thread, one that loads for example, held the queue of the graphics card |
| `ran_dry` | The graphics card was already done when the frame after this sleep arrived |
| `paused` | Low latency had stepped aside |

`causes` names `overslept_ms`, `fetch_ms` and `queue_ms` when they were longer than usual. In `frames`, the columns behind `gpu` show them for every frame, together with `turn`, the wait until the graphics card began this frame, `nap`, `dry` (1: `ran_dry`) and `scale`, the resolution inside. "Uneven frames, no lost time" means that nothing was slow: one frame began right after the last one and the next waited for both. `--bench` adds a summary under `low_latency`: the `rule` (`new`, `old` or `off`), the number of `naps` and how many of them let the card run dry, the average margin, the share of frames in which low latency was paused, and the longest of each wait. When the picture is [drawn beside the game](#drawing-beside-the-game), `ran_dry` and `queue_ms` can belong to the frame before.

A finished game builds every pipeline that one of its scenes needs before the first frame, with a progress bar, and stores the driver's result on disk, see [The first start](shipping.md#the-first-start-on-another-computer). So none can cause a hitch later. While you develop, a game that begins with a scene in 2D, such as a menu, does the same in the window of `skald play` and `skald dev` if it has scenes in 3D: the first start can take minutes, the next ones are short. If the game begins in 3D, only the pipelines of the first scene are built at the start, and the first landscape and the first water make the picture stop once. `skald film` and everything else without a window builds the side for 3D when the first such scene comes. A changed shader file does too.

`skald play --bot NAME --bench 60 --no-vsync` lists the slowest frames. `step_ms` is the time in scripts and physics, `draw_ms` the time for preparing the picture, `wait_ms` the time spent waiting for the graphics card, its driver and the screen, sleep for low latency included, `slower_passes` what took longer there than usual, `longest_parts` what the processor did in that frame. `parts` lists the average of all frames, `start_s` is the time from starting the program to the first picture of the game, `over_budget` what broke a [limit](#limits-for-a-scene). A long `step_ms` at a scene change means that the scene was not [prepared](scripting.md#scene-changes). `--after 10` leaves out the first ten seconds, and `--frames frames.csv` writes the times of every frame into a table, for a chart or a comparison of your own.

## Land

`skald perf` lists under `land` how many tiles of a [landscape](land.md) are drawn, how many are being computed, and how many plants stand around the camera. A scene without a `land` pays for none of it.

- The first start computes the whole landscape once and keeps it in `cache/cooked`. Later starts read it. Roads, grounds, plants, regions and every layer after the last river or erosion can be changed without computing it again. If the same game goes on running, a changed road computes itself and the roads that touch it, all others stay as they are. The models of the ground beside roads and of road surfaces also lie there, one file for each piece. The last two states of a land stay, and so does every state a running program uses. Older pieces are removed in the background.
- `grid` decides how long that takes, `cell` how many tiles there are close to the camera.
- Plants cost by `far` and `per_m2`: twice as far is four times as many. Small things need no more than 60 to 100 m.
- Plants lie on the graphics card, and it picks those that are visible, so the processor only hears of pieces that come and go. Up to 20,000 pieces of grass and 30,000 other plants stand around the camera (14,000 with `graphics.plants` at 0), and the nearest 14,000 throw shadows; with more, all of them end a little closer, and that limit moves slowly so that nothing jumps. Groups of 64 that lie beyond it cost one test. In a split screen every picture has its own, a little fewer each. Tiles that two cameras need exist only once.
- Who drives or flies fast does not wait for the land. The engine asks for tiles and plants where the camera will be in one and a half seconds (up to 300 m ahead), one picture takes in no more than 16 tiles and about 6,000 plants, and what still comes too late takes shape in half a second instead of appearing. After a cut there is nothing to foresee: the picture waits up to 60 ms, and the rest follows.
- Memory has a limit. What nobody has looked at for four seconds goes; from 1,536 tiles on (512 more for each further camera), or four million plants, it goes at once, and empty memory is given back. `tiles` and `mb` under `land` show it.
- `detail` of a grass decides how far it keeps single blades. Together with `far` it is the largest cost of a meadow: compare values with `skald variants`.

## Fixed limits

| | |
|---|---|
| Entities with a model | 32,768, the nearest ones |
| Copies from `[[scatter]]` without `collide` | No limit in the scene, about 1 million visible at once |
| Clusters drawn | 1,048,576 |
| Pages of all loaded models together | 262,144, that is 32 GB |
| Vertices of all visible animated characters together | 5 million |
| Characters with their full mesh in ray tracing | 6, within 11 m. The others use a simplified one. |
| Particles | 262,144 |
| Things with `glass` or `veil` | 4,096 |
| [Decals](transparency.md#decal) in the world, on one thing | 8,192, 24 |

What exceeds a limit is not drawn.
