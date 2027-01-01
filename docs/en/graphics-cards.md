# Graphics cards and reports

What a computer has to offer, how Skald uses more than the minimum, and what to do when something goes wrong on a card you do not own.

Most games never need this page: Skald finds the card and uses what it has. Read it when a computer has two cards, when a game runs on your computer but not on another, or before you publish and want to know how your game does on a smaller card. How to make a scene faster is a topic of its own, see [performance](performance.md), and what the player can turn down is in [settings](settings.md#quality).

## `skald doctor`

```sh
skald doctor
```

Prints as JSON what this computer can do: every card with driver, memory, queues, limits and picture formats, what a card lacks if it is not suitable, the optional features, the shader compiler and the validation layer. `warnings` says in plain sentences what is wrong and what helps. It needs no game and starts none.

Look at three things first: `card`, `warnings`, and the `state` of `mesh` and `rays` under `features`. Both have to be `used` for a 3D scene with everything in it. A card that is ready for 3D looks like this, shortened, with a made-up card:

```json
{
  "skald": "0.2.1",
  "system": "windows x86_64",
  "threads": 16,
  "card": "Example RTX 9999",
  "cards": [{
    "name": "Example RTX 9999", "used": true, "kind": "discrete",
    "vendor": "0x10de", "device": "0x0000", "driver": "NVIDIA 999.99", "vulkan": "1.4.0",
    "memory_mb": 12000, "missing": [], "missing_for_2d": [],
    "missing_by_part": { "solid": [], "mesh": [], "rays": [] },
    "played_from": null,
    "heaps": ["12000 MB of the card", "16000 MB of the computer"],
    "queues": ["16 × graphics+compute+transfer", "8 × compute+transfer"],
    "limits": { "max_push_constants_size": 256, "max_image_dimension_2d": 32768 },
    "extensions": 200,
    "formats": { "R8_UNORM": "read, smooth, write, draw, blend", "D32_SFLOAT": "read, depth" }
  }],
  "features": [
    { "name": "mesh", "state": "used", "for": "drawing 3D scenes with every detail", "without_it": "a simpler way to draw",
      "needs": "VK_EXT_mesh_shader" }
  ],
  "validation_layer": false,
  "shader_compiler": "slangc 2026.24.2",
  "warnings": []
}
```

| Key | Meaning |
|---|---|
| `system`, `threads` | Operating system with processor type, and how many threads the processor runs at once |
| `card` | The card Skald would use, or `null` if none is suitable |
| `cards[].kind` | `discrete`, `integrated`, `software` (the processor pretends to be a card) or `other` |
| `cards[].memory_mb` | The largest memory of its own. For a card in the processor this is a part of the main memory |
| `cards[].missing` | What it lacks for 3D, with the names from Vulkan. Empty means that every game runs |
| `cards[].missing_for_2d` | What it lacks even for 2D |
| `cards[].missing_by_part` | The rest of `missing`, sorted by [what it is needed for](#what-a-card-must-have) |
| `cards[].played_from` | The source of the numbers when [`SKALD_AS`](#play-an-old-card) is set, otherwise `null` |
| `cards[].heaps` | Every memory the card can reach, and whether it is its own |
| `cards[].formats` | The picture formats Skald uses and what the card can do with each: `read`, `smooth` (mix neighbouring points), `write` from a compute shader, `atomic`, `draw` into it, `blend`, `depth`. `nothing` means the format is missing |
| `cards[].queues` | How many queues of each kind. A line without `graphics` but with `compute` is what [work beside drawing](#work-beside-drawing) needs |
| `cards[].limits` | The limits that matter to Skald: size of push constants, pictures, buffers and compute groups, number of allocations, anisotropy, places in the table of pictures, and the length of a tick of its clock in picoseconds |
| `cards[].extensions` | Only how many there are |
| `features` | The table of [optional features](#optional-features) for the card in use |
| `validation_layer` | Whether `--validate` has something to work with. It comes with the Vulkan SDK |
| `shader_compiler` | Its version, or `missing: it belongs into tools/slang of the engine, or set SKALD_SLANGC to your own`. A finished game says `not needed, the shaders are compiled` |

The `state` of a feature is one of these:

| `state` | Meaning |
|---|---|
| `used` | The card has it and Skald uses it |
| `missing` | The card or its driver does not have it |
| `available, off unless SKALD_WITH names it` | It works, but another way was faster where it was measured |
| `available, not used yet` | Only detected so far |
| `switched off by SKALD_WITHOUT` | You turned it off |

### The warnings and what to do

| Warning | What it means for you |
|---|---|
| `No graphics card in this computer can run Skald. It needs Vulkan 1.3: …` | Install the current driver first. If the warning stays, the card is too old. The lines after it say what each card lacks, for example `… lacks Vulkan 1.3` |
| `… draws 3D games in a simple way, without swell on water, because it lacks …` | The game runs, but looks [much plainer](#optional-features). The current driver may bring what is missing |
| `… runs 2D games only, because for 3D it lacks …: update the graphics driver, and if that does not help, …` | A [2D game](2d.md) works, a 3D scene ends with a message |
| `SKALD_AS is set, so this is …: remove that variable to use the real card` | The numbers are those of an [old card](#play-an-old-card), not of yours |
| `… has N MB of graphics memory, large scenes want 6 GB or more. Textures will be coarser` | The game runs. Try the preset `low` or `medium` |
| `… is no discrete card, expect a low frame rate` | If the computer has a second card, look at why it is not used: its `missing` says so |
| `… takes only N bytes of push constants, Skald needs 128` | The driver is unusual, probably one that translates. Look for the one of the maker |

## Which card is used

A computer can have several, a laptop often one in the processor and one of its own. Skald takes a card that can draw 3D before one that cannot, then one of its own before one in the processor, then the one with the most memory. `used` in the output of `skald doctor` marks it. A driver that only translates to Direct3D, and a processor that pretends to be a card, come last.

`SKALD_CARD` names another one, by a part of its name or by its number in that list, starting at 1:

```sh
SKALD_CARD=intel skald play
SKALD_CARD=2 skald doctor
```

A finished game listens to it too. If no card has that name, the program ends and says which ones there are.

On Windows a variable belongs to the terminal it was set in: `$env:SKALD_CARD = "intel"` in PowerShell, `set SKALD_CARD=intel` in the old command prompt. For a finished game that a player starts with the mouse, set it once for the user in the system settings.

## Try your game on a smaller card

You do not need the smaller card for a first impression:

```sh
SKALD_VRAM=6000 skald play                               # as if the card had 6,000 MB
SKALD_VRAM=6000 skald shot --memory -o small.png         # one picture and what fills the memory
SKALD_WITHOUT=async_loading,memory_budget skald play     # an older driver
SKALD_WITHOUT=world skald play                           # without mesh shaders and ray tracing, for 2D games
SKALD_AS=hd620 skald play                                # everything an Intel HD 620 lacks is hidden
```

`SKALD_VRAM` takes megabytes. It never makes a card larger than it is, and below 1024 it counts as 1024. The engine then behaves as on such a card: it frees what no scene needs, takes coarser textures and stops refining geometry, in the order described under [when graphics memory is short](performance.md#when-graphics-memory-is-short). What it cannot imitate is the speed of the other card. For that, lower the quality until the time fits, or ask somebody for a [report](#a-report-from-somebody-elses-computer).

### Play an old card

`SKALD_AS` hides everything of your card that an older one does not have: extensions, features, formats, limits, memory and queues. Skald then chooses its way as it would there, and what does not work there ends with the same sentence.

```sh
SKALD_AS=hd620 skald doctor        # Intel HD Graphics 620, the chip in many laptops from 2016
SKALD_AS=gtx1060 skald play        # NVIDIA GeForce GTX 1060 with 6 GB
SKALD_AS=uhd skald play            # Intel UHD Graphics, the chip in many laptops from 2021
```

The name of the card is then `Intel(R) HD Graphics 620 (played by …)`, so no measurement can be mistaken for one of the real card. A name Skald does not know ends the program and lists the known ones. Your own card can only lose something: where it has less than the old one, it keeps its own number. Only `queues` and `heaps` in `skald doctor` are shown as the old card has them, even if yours has fewer.

All three cards draw 3D scenes in the [simple way](architecture.md#drawing-without-mesh-shaders), which shows shapes and colours but no shadows yet.

The numbers of the first two come from reports that their owners sent to [vulkan.gpuinfo.org](https://vulkan.gpuinfo.org), whose data is licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The third card [described itself](#describe-your-own-card). Skald keeps the part it needs, in `crates/skald-gpu/cards/`.

| | `hd620` | `gtx1060` | `uhd` | Name in the report |
|---|---|---|---|---|
| Source | [report 54417](https://vulkan.gpuinfo.org/displayreport.php?id=54417) | [report 52505](https://vulkan.gpuinfo.org/displayreport.php?id=52505) | `skald doctor --card` | |
| Driver, Vulkan | Intel 101.2145, 1.3.215 | NVIDIA 582.78, 1.4.312 | Intel 101.7095, 1.4.323 | `driverVersion`, `apiVersion` |
| Memory | 4,225,878,016 bytes, shared with the computer | 6,323,961,856 bytes of its own | 4,187,648,000 bytes, shared with the computer | *Memory*, heaps |
| Queues | 1, for everything | 16 for everything, 8 that compute beside them, 4 that copy | 1, for everything | *Queue families* |
| Showing pictures | `IMMEDIATE`, `FIFO` | these, `MAILBOX` and `FIFO_RELAXED` | `FIFO`, the others were not asked | *Surface*, present modes |
| Mesh shaders | no | no | no | `VK_EXT_mesh_shader` |
| Ray queries | no | no | no | `VK_KHR_ray_query` |
| Acceleration structures | no | yes | no | `VK_KHR_acceleration_structure` |
| 16 bit numbers in shaders | yes | no | yes | `shaderFloat16` |
| Reading pictures without a format in the shader | no | yes | no | `shaderStorageImageReadWithoutFormat` |
| Largest picture | 16,384, in 3D 2,048 | 32,768, in 3D 16,384 | 16,384, in 3D 2,048 | `maxImageDimension2D`, `maxImageDimension3D` |
| Layers of a picture | 2,048 | 2,048 | 2,048 | `maxImageArrayLayers` |
| Largest buffer | 4,225,878,016 bytes | 4,292,870,144 bytes | 4,187,648,000 bytes | the smaller one of `maxBufferSize` and `maxMemoryAllocationSize` |
| Compute group | 1,024 × 1,024 × 64, together 1,024 | 1,536 × 1,024 × 64, together 1,536 | 1,024 × 1,024 × 64, together 1,024 | `maxComputeWorkGroupSize`, `maxComputeWorkGroupInvocations` |
| Shared memory of a group | 32,768 bytes | 49,152 bytes | 32,768 bytes | `maxComputeSharedMemorySize` |
| Places in the table of pictures | 6,160 | 4,294,967,295 | 6,159 | `maxPerSetDescriptors` |
| Points computed side by side | 8 to 32 | 32 | 8 to 32 | `minSubgroupSize`, `maxSubgroupSize` |
| Extensions, features, formats | 109, 169, 126 | 186, 273, 111 | 148, 121, 126 | *Extensions*, *Features*, *Formats* |

The file of each card lists all of them. Three places use them: the choice of the card and its features at the start, every picture and buffer when it is created, and every shader when its pipeline is built. A shader that needs what the old card lacks is an error that names the shader and the feature.

What `SKALD_AS` cannot show:

- **Speed.** Your card stays as fast as it is. No time measured this way says anything about the old card.
- **Errors of the old driver**, and how long it takes to compile a shader.
- **How many points it computes side by side.** The numbers are used where Skald asks for a width, but your card still runs shaders with its own.
- **Memory shared with the computer.** The amount is limited, but the memory is still that of your card.
- **Alignments, the tick of the clock, and the formats of the window**, HDR among them. Those stay those of your card.
- **The number of the driver.** `skald doctor` and the notes after a crash name the driver of your card. No part of Skald decides by it.
- **What else a format can do.** Reading, smoothing, writing, atomics, drawing, blending and depth are those of the old card, copying with a change of size is not.
- **XeSS and DLSS** are off, because these libraries would see the real card.

Everything that Skald chooses by itself follows the played card: the way of drawing, [how menus are drawn](#menus-in-a-simple-way), the sizes of the tables, the quality it begins with and which images a shader may write.

To add a card, let its owner [describe it](#describe-your-own-card), or take a report from vulkan.gpuinfo.org with a current driver and let `scripts/card_from_report.py` write the file. Its first lines show the call. Then add a line to `CARDS` in `crates/skald-gpu/src/device/role.rs` and a column to this table.

### Describe your own card

```sh
skald doctor --card              # writes skald-card.toml
skald doctor --card D:/old.toml
```

This takes a second, needs no game and draws nothing. The file has the form that `SKALD_AS` plays, so Skald can be tested for this card on other computers. It lists every extension, every limit of the core of Vulkan, the descriptors among them, every picture format with what the card can do with it, and the features of the core, of mesh shaders and of rays. The lines at the top add what `SKALD_AS` does not play: what the card lacks, what subgroups can do, the clock and the kinds of memory.

**Nothing is sent**, and the file names neither you nor your computer. With several cards it describes the one Skald would use, [`SKALD_CARD`](#which-card-is-used) chooses another. How the card can show pictures needs a window and is not asked: the file says `FIFO`, which every card has. Features of other extensions are left out.

Somebody without Skald can use a small program instead. It does the same on a double click and writes the file beside itself:

```sh
cargo build --release -p skald-gpu --example skald-card    # target/release/examples/skald-card
```

GitHub builds it for Windows and Linux in the workflow *Card*, as the files `skald-card-windows` and `skald-card-linux` of the run.

## What a card must have

What Skald asks for is sorted into four lists. A list that is not complete switches off only what needs it:

| List | Needed for | What is in it | From |
|---|---|---|---|
| base | Every game | Vulkan 1.3 and common features, such as compressed textures and addresses of buffers | GTX 900, RX 400, HD 620 |
| solid | Every 3D scene | Small numbers in shaders, indirect drawing with a count, the smallest value of a texture | HD 620 and GTX 1060, by their reports |
| mesh | Drawing 3D scenes with every detail | `VK_EXT_mesh_shader` | RTX 20, RX 6000, Arc A |
| rays | Light, shadows and reflections | `VK_KHR_ray_query`, `VK_KHR_acceleration_structure`, `VK_KHR_deferred_host_operations`, 16 bit numbers in shaders | RTX 20, RX 6000, Arc A |

The lists are in `crates/skald-gpu/src/device/demands.rs`. `missing_for_2d` in `skald doctor` is the first list, `missing_by_part` has the other three.

## Optional features

3D games show everything with mesh shaders and ray queries: RTX 20, RX 6000, Arc A or newer. Of these only an Intel Arc A750 under Windows 11 has been tested, NVIDIA and AMD cards are untested. Without either of them Skald draws them in a [simple way](architecture.md#drawing-without-mesh-shaders) that is still being built: reflections only of what is in the picture, and [water](architecture.md#water-without-rays) without swell. [2D games](2d.md) need neither, only Vulkan 1.3, which drivers offer from GTX 900 and RX 400 on, and a handful of common features that `missing_for_2d` names if one is absent. One real card of this kind has been reported so far, in a laptop with Intel UHD Graphics: the editor and 2D games run there, the games at 60 frames per second in battery saver mode. That is what somebody saw, not a measurement of ours. 3D has not been reported from any real older card yet. We tried it only on a new card with these features switched off, and nobody has tried the chip in an older Intel processor, such as HD 620. For those chips Vulkan 1.3 also takes a recent driver from Intel. A [report](#a-report-from-somebody-elses-computer) from such a computer helps.

Everything in this table is a bonus. Skald uses it where the card has it, and does without where it does not.

| Name | Needs | Used for | Otherwise |
|---|---|---|---|
| `memory_budget` | `VK_EXT_memory_budget` | Knowing how much graphics memory is left | Own bookkeeping |
| `async_loading` | A second queue family that can compute | Copying models and textures to the card [beside drawing](#work-beside-drawing) | Copying between the frames, on the same queue |
| `async_compute` | A second queue family that can compute | Ray tracing structures [beside drawing](#work-beside-drawing) | One pass after the other. This is the default, see below |
| `ray_pipeline` | `VK_KHR_ray_tracing_pipeline` | Light with one shader per hit | Ray queries in a compute shader. This is the default, see below |
| `mesh` | `VK_EXT_mesh_shader` | Drawing 3D scenes with every detail | The simple way to draw |
| `rays` | `VK_KHR_ray_query`, `VK_KHR_acceleration_structure`, 16 bit numbers in shaders | Light, shadows and reflections of 3D scenes | The simple way to draw, also if only one of the two is missing |
| `reorder` | `VK_EXT_ray_tracing_invocation_reorder` or the NV version | Not used yet. Would sort rays by what they hit | |
| `opacity_micromap` | `VK_EXT_opacity_micromap` | Not used yet. Would trace leaves without looking into their texture | |
| `position_fetch` | `VK_KHR_ray_tracing_position_fetch` | Not used yet. Would read the corners of a hit triangle without the vertex buffer | |

What every card must have, Skald asks for as well instead of assuming it: if a format of a picture, its size or a feature is missing, the program ends with one sentence that names the card and what it lacks. When the graphics memory is full, the message says how much of it is in use.

Every path can be switched for a test:

```sh
SKALD_WITHOUT=async_loading,memory_budget skald play     # as if the card did not have it
SKALD_WITH=ray_pipeline skald perf                       # turn on what is off by default
skald set feature.async_compute true                     # in the running dev mode
skald variants feature.async_compute true,false          # both side by side
```

`SKALD_WITHOUT=world skald --game my2dgame play` runs a 2D game without everything that only 3D needs: `mesh`, `rays` and the list *solid*. What else an older card lacks shows [`SKALD_AS`](#play-an-old-card).

In PowerShell: `$env:SKALD_WITHOUT = "async_loading"`. What was not set up at the start cannot be switched on later.

`SKALD_LOG=debug` prints more, among other things the name of every shader before the driver gets it. If a driver crashes the program without a word, the last line says at which one.

`ray_pipeline` is finished but off, because it is slower on the only card it could be measured on: on an Arc A750, the pass `light (rt)` takes 34 to 86 % longer with it in all pictures of the gorge and the cave. The shading code is the same for both. On other cards it may be faster, which a [report](#a-report-from-somebody-elses-computer) measures.

A name that does not exist is not an error, but the log says it: `SKALD_WITHOUT: there is no feature 'ray'. Known: memory_budget, ray_pipeline, …`.

## Menus in a simple way

Texts, displays and menus of the game are drawn by one large shader that reads its values from memory. Intel graphics inside the processor lost the card over it, so there are three simpler ways:

| `SKALD_PLAIN` | How | What is missing |
|---|---|---|
| `0` | One shader for everything. Every card except those below | Nothing |
| `1` | A small shader for each kind of item, which reads no memory for a pixel. The last picture of a frame is computed in one place and drawn in another. Intel graphics inside the processor | Panels in the world do not fade behind things: `hide` of [`ui:panel`](ui.md) counts as 1. [Shaders of the game](shaders.md) in menus are left out, the log says so once |
| `2` | Only boxes, letters and pictures made of triangles | The same, and round corners and soft edges |
| `3` | The processor paints the menus into one picture | The same. It costs time of the processor whenever a menu changes |

You need not choose. When the card stops working while a menu is drawn, Skald notes the next way for this card and this driver, says so in the message, and the next start uses it. Each way is tried once, the one that works stays. A new driver begins from the front. The note is `menus.txt` in the folder of Skald for your user (`%APPDATA%\Skald` on Windows): delete it to begin again. When the message could not name the step, the note is a guess: it is taken back if the next message names another step, and after 20 starts Skald tries the way before once more. When another step loses the card, it is not the menus that change, see [below](#what-lost-the-card-is-left-out).

## What lost the card is left out

When the card stops working in a step that draws no menu, the next start of a game with a window, or of the editor, leaves out the part that step belongs to, and the message says which one:

| Word | Steps | What is missing then |
|---|---|---|
| `stars` | `stars` | The stars |
| `weather` | `particles` | Falling rain and snow. The ground still gets wet |
| `water` | `water`, `wave_tile` | The surface of all water |
| `clouds` | `clouds`, `cloud maps`, `cloud_…`, `dome_part`, `dark_part` | Clouds and their shadows |
| `glow` | `glow`, `pack`, `shrink`, `cascade`, `collect` | Reflected light of 2D scenes |
| `light` | `light`, `clear`, `cast` | Lamps and shadows of 2D scenes: everything is evenly bright |
| `extras` | `sprites` | Sparks, water, mist and shaders of the game in 2D scenes |
| `plants` | `portraits`, `shrink_sheet` | Everything from [`[[scatter]]`](scene-format.md): trees, grass, stones |
| `effects` | `effects`, `veils`, `haze`, `fires`, `volumes`, `fx_…`, `puff_…`, `vol_light` | Fire, smoke, sparks, trails and heat in the air of 3D scenes, all [effects](effects.md). Their lamps still shine |
| `quality` | Every other step | Nothing is missing, but the [quality](settings.md#quality) is `low`, whatever the settings say. The settings themselves stay as they are |

The first time this is a guess, because a card can also be lost by chance. So the part is back after 20 starts, and if the card is lost over it again, it stays away. If the card is lost in the same step without that part, the quality goes down, and if it is low already, nothing changes any more: the message only names the step. Losses while the texts, the panels of the editor or the window are drawn, and those where the step is not known, leave nothing out.

The note is `left-out.txt` in the folder of Skald for your user, beside `menus.txt`, one line for each part: the word, the starts that remain or `known`, the card and its driver. A new driver begins from the front. Delete the file to have everything back at once. Commands without a window, such as `skald shot`, `skald compare` and `skald dev --headless`, neither read nor write it, so their pictures are always whole.

`SKALD_LEAVE_OUT=clouds,water` leaves parts out by hand, in every command, and notes nothing. An empty one brings everything back for one start.

## Work beside drawing

While the card draws the geometry, a second queue builds the ray tracing structures, and it uploads models and textures. In your own render pass, wrap what may run there in `Cmd::aside`, and call `Cmd::join` before anything reads the result:

```rust
cmd.aside(|cmd| my_pass.record(cmd, &x))?;
// … passes that do not touch what my_pass uses …
cmd.join()?;
```

- Only compute, copies and building ray tracing structures. No drawing.
- It must not touch images that are drawn into (`.color()` or `.depth()`). Those belong to the first queue.
- Everything recorded before `aside` is finished when it begins.
- Shaders with `groupshared` memory should not run at the same time as rays: on Intel cards both use the same cache.
- With one queue the same commands run in place, so a pass has to be correct either way. Test both with `feature.async_compute`.
- At most three sections per frame. Each costs two more submissions, so sections under about 0.3 ms are not worth it.

Times of passes that overlap add up to more than the frame takes. `gpu_ms` counts the frame from the first to the last pass.

## A report from somebody else's computer

```sh
skald doctor --report
```

renders the fixed views of the game several times and writes everything into one file, `skald-report.html`: hardware, features and limits, the time of every view, ten pictures, messages of the validation layer if it is installed, and the last crash and [hitches](performance.md#stutters) if there are any. The views come from [`pictures.toml`](testing.md#comparing-pictures). A game without that file is photographed at three moments of each scene.

Every run has its own process: normal, without optional features, with everything, and with the validation layer. If the driver crashes, the report still appears and names the picture at which it happened. If a picture is wrong only with optional features, one of them is to blame.

A finished game can do the same, without tools or sources:

```sh
"My Game.exe" --report
"My Game.exe" --report --out C:\Temp\report.html --pictures 5
```

**Nothing is sent.** The file can be opened in any browser before it goes to anybody. User name, computer name and the paths that contain them are replaced by `<user>`. It shows pictures of the game, never of the screen.

Both ways know the same options:

| Option | Default | |
|---|---|---|
| `--out FILE` | `skald-report.html` | Where to write. Without write access there, a finished game uses its folder in `%APPDATA%`. The line `Written: …` in the output names the file |
| `--pictures N` | 10 | Views per run |

What happens meanwhile is printed line by line:

```text
Rendering 10 views of 'mygame' several times, this takes a few minutes …
normal: finished, 10 pictures, 48 s
without optional features: finished, 10 pictures, 51 s
with everything: stopped with exit code: 0xc0000005, 3 pictures, 20 s
Written: C:\Temp\skald-report.html
Nothing was sent. Open the file in a browser to see what is in it, then send it yourself.
```

(The numbers only show the form.) The run `with everything` is left out where the card has nothing that is off by default, the one with the validation layer where the layer is not installed.

A run is stopped when nothing new happened for 5 minutes, no picture, no shader and no message, and in any case after 15 minutes. The report then names what the driver was busy with and for how long: `The graphics driver was still making sky.slang [sky] (301 s)`. That is where it stood, not always what is to blame: a shader that is only `adding … to what is stored` was made without trouble, and its turn came by chance. Pictures have 1280 × 720 points.

### Reading a report

The file has its parts in this order. Go through them the same way:

1. **The red lines at the top** are the warnings of `skald doctor`. An old driver or too little memory explains most reports.
2. **Computer** and **Optional features**. Compare them with your own output: a feature that is `used` there and `missing` on your card is a path you have never tried. Turn it on or off with `SKALD_WITH` and `SKALD_WITHOUT`.
3. **Time on the graphics card**, one row for each view, one column for each run. One view that is much slower than the others is a matter of that place in your game. All views slow is a matter of the card. A column faster than `normal` shows a feature that this card should use differently.
4. **Pictures**, the runs side by side. Wrong in `normal` and right in `without optional features`: one of the features is to blame, and the variable finds out which.
5. **Messages** of each run. `stopped with …` with fewer pictures than asked for means that the next view after the last one crashed. Its name is in the row of another run. `stopped, because nothing new happened` names what the driver was busy with. Is it `making` a shader, leave out the feature the shader belongs to, and send the line to whoever makes the driver. Is it `adding` or `storing`, the shader is not the reason: send the line to [us](../../CONTRIBUTING.md).
6. **Last crash**, the text of the newest folder described [below](#after-a-crash).

The same facts are in the file once more as JSON, in a `<script id="report">` at the end, with the time of every pass and the last five hitches, for a program or an [agent](agents.md) to read.

## After a crash

When the program dies in a window, or the graphics card stops answering, a folder stays behind in `cache/crash/`, for a finished game in `%APPDATA%/<id>/crash/` (Linux: `~/.local/share/<id>/crash/`):

| File | |
|---|---|
| `crash.txt` | Version, card and driver, the reason, where it happened, the last 200 messages. When the process itself crashed on Windows, the file of the program or driver it was in, with the place in it, and what called it |
| `last.replay` | Everything that was pressed since the last change of scene, up to a second before the end |
| `crash.dmp` | Windows only, when the process itself crashed: call stacks for Visual Studio or WinDbg |

`skald replay load cache/crash/<time>/last.replay` plays it again up to that point. The ten newest folders are kept. They may contain paths of this computer, so look into them before you pass them on, or let `--report` include the text without them.

### When Skald ends as soon as it starts

Some drivers do not refuse what they cannot do, they take the whole program with them. Double click `skald-try.exe` beside `skald.exe`, or run:

```sh
skald doctor --try
```

It makes the same small pipeline in several ways, then one picture, then every shader of 2D and of the editor. Each step is a program of its own, so one that dies ends only itself. After about a minute everything is in `skald-try.txt`, beside `skald-try.exe` or in the folder you stand in: which steps died, in which file of the driver, and which change helps. No folders and no names are in it, and nothing is sent. Add it to your [report](../../CONTRIBUTING.md).

After a driver died while it made a pipeline, the next start does without that one if something else can draw the same, and has it made without optimization if not. Everything else stays as fast as before. If the driver dies at the same one again, or at a fourth, every pipeline is made one after the other and without optimization; what comes out is stored apart, so only the first start like this takes long. Skald says so in one sentence and names the pipeline, and so does the report of the crash. It tries the usual way again when the shader has changed, when the driver or Skald has a new version, or when you delete the file `*.careful` it names. This works on Windows.

### When the card stops answering

A driver gives up when one step takes too long or reads where it must not. The game then ends with this message, and an editor opens again after it and offers what was not saved:

```text
The graphics card stopped working. Start it once more: if it happens again, the message then names the step

Skald 0.3.0 (2504a2f26), Intel(R) UHD Graphics (101.7095), menus 1, 3D scene start, 1920 x 1080 at 67 %, quality low, without clouds, picture 1240
```

The last line is for a [report](../../CONTRIBUTING.md), a photo of the message is enough: version and commit, card and driver, [how menus are drawn](#menus-in-a-simple-way) as the number of `SKALD_PLAIN`, what the last picture showed, its size and the part of it that is computed before upscaling, what was [left out](#what-lost-the-card-is-left-out), and how many pictures there were since the start. In an editor the size is that of its view.

1. Play it again up to that point: `skald replay load cache/crash/<time>/last.replay`. If it happens again, you have a way to reproduce it.
2. Start it once more, the finished game or `skald play`. After such an end the next three starts let every step wait for the one before, which is a little slower, and the message then names the culprit: `The graphics card stopped working in step 412 of 430: …`, with the names of the last steps. It also stands in `crash.txt`, and the message of a finished game says in which folder that file lies. Your own folders are shortened in it to `~` and `%APPDATA%`, so you can pass it on. For every other command, such as `skald shot`, set `SKALD_STEPS=1` in the environment.
3. If the step belongs to a [shader of your game](shaders.md), look for a loop without an end in it.
4. If it belongs to the engine, turn the optional features off one after the other. Then [report it](../../CONTRIBUTING.md) with the file that `skald doctor --report` writes.

While the steps are watched, a missing barrier no longer shows, because every step waits for the one before. An error that disappears with it is therefore a hint of its own, see [architecture](architecture.md).

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `No suitable graphics card found. …` | No card passes even for 2D. The end of the message says why for each one | [Troubleshooting](troubleshooting.md#no-graphics-card-or-the-wrong-one) |
| `This scene is 3D, and … cannot draw it because it lacks …: update the graphics driver, and if that does not help, use a computer with a GTX 900, RX 400, Intel HD 600 or newer.` | The card runs 2D only | A newer driver, another card, or `SKALD_CARD` if there are two |
| `This scene is 3D, but SKALD_WITHOUT turns off …: change that variable and start again.` | The card could do it | Remove `world` from the variable |
| `SKALD_AS asks for the card '…', but Skald can only play these: ….` | There is no description of that card | Take a name from the message, or [add the card](#play-an-old-card) |
| `… needs …, which Skald does not have on ….` | A shader uses something the card played by `SKALD_AS` lacks | Write the shader without it, or leave it out on such cards |
| `SKALD_CARD asks for '…', but this computer has: ….` | No card has that in its name | Take a part of a name from the message |
| `The picture '…' with […] points is too large: … takes at most […].` | A window, a mirror or a texture larger than the card allows | Smaller size, compare `max_image_dimension_2d` |
| `… cannot … pictures of the format …, which '…' needs.` | The driver lacks a format that every other known card has | Newer driver, then a [report](#a-report-from-somebody-elses-computer) |
| The laptop is slow and hot, `card` is the wrong one | The other card is not suitable or its driver is missing | Look at `missing` of the other card |
| It closes without a word | The driver took the program with it | `SKALD_LOG=debug`: the last line names the shader |
| A feature stays off although you set it | It was not set up at the start | Set `SKALD_WITH` before the start, `skald set feature.…` only switches what was set up |
| No report, `could not write …` | No right to write there | `--out` with a folder of your own |
