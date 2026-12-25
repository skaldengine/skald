# Graphics cards and reports

What a computer has to offer, how Skald uses more than the minimum, and what to do when something goes wrong on a card you do not own.

Most games never need this page: Skald finds the card and uses what it has. Read it when a computer has two cards, when a game runs on your computer but not on another, or before you publish and want to know how your game does on a smaller card. How to make a scene faster is a topic of its own, see [performance](performance.md), and what the player can turn down is in [settings](settings.md#quality).

## `skald doctor`

```sh
skald doctor
```

Prints as JSON what this computer can do: every card with driver, memory, queues and limits, what a card lacks if it is not suitable, the optional features, the shader compiler and the validation layer. `warnings` says in plain sentences what is wrong and what helps. It needs no game and starts none.

Look at three things first: `card`, `warnings`, and the `state` of `world` under `features`. A card that is ready for 3D looks like this, shortened, with a made-up card:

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
    "queues": ["16 × graphics+compute+transfer", "8 × compute+transfer"],
    "limits": { "max_push_constants_size": 256, "max_image_dimension_2d": 32768 },
    "extensions": 200
  }],
  "features": [
    { "name": "world", "state": "used", "for": "every 3D scene", "without_it": "only 2D scenes run",
      "needs": "VK_EXT_mesh_shader, VK_KHR_ray_query and VK_KHR_acceleration_structure" }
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
| `cards[].queues` | How many queues of each kind. A line without `graphics` but with `compute` is what [work beside drawing](#work-beside-drawing) needs |
| `cards[].limits` | The limits that matter to Skald: size of push constants, pictures, buffers and compute groups, number of allocations, anisotropy, and the length of a tick of its clock in picoseconds |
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
| `No graphics card in this computer can run Skald. It needs Vulkan 1.3 with mesh shaders and ray queries: …` | Install the current driver first. If the warning stays, the card is too old. The lines after it say what each card lacks, for example `… lacks mesh shaders, ray queries and ray tracing` |
| `… runs 2D games only. For 3D it lacks …` | A [2D game](2d.md) works, a 3D scene ends with a message |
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
```

`SKALD_VRAM` takes megabytes. It never makes a card larger than it is, and below 1024 it counts as 1024. The engine then behaves as on such a card: it frees what no scene needs, takes coarser textures and stops refining geometry, in the order described under [when graphics memory is short](performance.md#when-graphics-memory-is-short). What it cannot imitate is the speed of the other card. For that, lower the quality until the time fits, or ask somebody for a [report](#a-report-from-somebody-elses-computer).

## Optional features

3D games need Vulkan 1.3 with mesh shaders and ray queries: RTX 20, RX 6000, Arc A or newer. [2D games](2d.md) need neither, only Vulkan 1.3, which drivers offer from GTX 900 and RX 400 on, and a handful of common features that `missing_for_2d` names if one is absent. So far 2D has only run on a new card with the features for 3D switched off. Nobody has tried it on an older card or on the chip in an older Intel processor, such as HD 620. For those chips Vulkan 1.3 also takes a recent driver from Intel. A [report](#a-report-from-somebody-elses-computer) from such a computer helps.

Everything in this table is a bonus. Skald uses it where the card has it, and does without where it does not.

| Name | Needs | Used for | Otherwise |
|---|---|---|---|
| `memory_budget` | `VK_EXT_memory_budget` | Knowing how much graphics memory is left | Own bookkeeping |
| `async_loading` | A second queue family that can compute | Copying models and textures to the card [beside drawing](#work-beside-drawing) | Copying between the frames, on the same queue |
| `async_compute` | A second queue family that can compute | Ray tracing structures [beside drawing](#work-beside-drawing) | One pass after the other. This is the default, see below |
| `ray_pipeline` | `VK_KHR_ray_tracing_pipeline` | Light with one shader per hit | Ray queries in a compute shader. This is the default, see below |
| `world` | `VK_EXT_mesh_shader`, `VK_KHR_ray_query`, `VK_KHR_acceleration_structure` | Every 3D scene | Only 2D scenes run. A 3D scene ends with a message that says so |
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

`SKALD_WITHOUT=world skald --game my2dgame play` runs a 2D game without everything that only 3D needs. That comes close to an older card, but does not show what else such a card or its driver lacks.

In PowerShell: `$env:SKALD_WITHOUT = "async_loading"`. What was not set up at the start cannot be switched on later.

`SKALD_LOG=debug` prints more, among other things the name of every shader before the driver gets it. If a driver crashes the program without a word, the last line says at which one.

`ray_pipeline` is finished but off, because it is slower on the only card it could be measured on: on an Arc A750, the pass `light (rt)` takes 34 to 86 % longer with it in all pictures of the gorge and the cave. The shading code is the same for both. On other cards it may be faster, which a [report](#a-report-from-somebody-elses-computer) measures.

A name that does not exist is not an error, but the log says it: `SKALD_WITHOUT: there is no feature 'rays'. Known: memory_budget, ray_pipeline, …`.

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

(The numbers only show the form.) The run `with everything` is left out where the card has nothing that is off by default, the one with the validation layer where the layer is not installed. A run that takes longer than 15 minutes is stopped, and the report says so. Pictures have 1280 × 720 points.

### Reading a report

The file has its parts in this order. Go through them the same way:

1. **The red lines at the top** are the warnings of `skald doctor`. An old driver or too little memory explains most reports.
2. **Computer** and **Optional features**. Compare them with your own output: a feature that is `used` there and `missing` on your card is a path you have never tried. Turn it on or off with `SKALD_WITH` and `SKALD_WITHOUT`.
3. **Time on the graphics card**, one row for each view, one column for each run. One view that is much slower than the others is a matter of that place in your game. All views slow is a matter of the card. A column faster than `normal` shows a feature that this card should use differently.
4. **Pictures**, the runs side by side. Wrong in `normal` and right in `without optional features`: one of the features is to blame, and the variable finds out which.
5. **Messages** of each run. `stopped with …` with fewer pictures than asked for means that the next view after the last one crashed. Its name is in the row of another run.
6. **Last crash**, the text of the newest folder described [below](#after-a-crash).

The same facts are in the file once more as JSON, in a `<script id="report">` at the end, with the time of every pass and the last five hitches, for a program or an [agent](agents.md) to read.

## After a crash

When the program dies in a window, or the graphics card stops answering, a folder stays behind in `cache/crash/`, for a finished game in `%APPDATA%/<game>/crash/` (Linux: `~/.local/share/<game>/crash/`):

| File | |
|---|---|
| `crash.txt` | Version, card and driver, the reason, where it happened, the last 200 messages |
| `last.replay` | Everything that was pressed since the last change of scene, up to a second before the end |
| `crash.dmp` | Windows only, when the process itself crashed: call stacks for Visual Studio or WinDbg |

`skald replay load cache/crash/<time>/last.replay` plays it again up to that point. The ten newest folders are kept. They may contain paths of this computer, so look into them before you pass them on, or let `--report` include the text without them.

### When the card stops answering

A driver gives up when one step takes too long or reads where it must not. The game then ends with this message:

```text
The graphics card stopped working. Set SKALD_STEPS=1 and run it again with --validate to see in which step
```

1. Play it again up to that point: `skald replay load cache/crash/<time>/last.replay`. If it happens again, you have a way to reproduce it.
2. Let every step run alone with `SKALD_STEPS=1 skald --validate play`. That is slow and needs the validation layer, but the message then names the culprit: `The graphics card stopped working in step 412 of 430: …`, with the names of the last steps.
3. If the step belongs to a [shader of your game](shaders.md), look for a loop without an end in it.
4. If it belongs to the engine, turn the optional features off one after the other. Then [report it](../../CONTRIBUTING.md) with the file that `skald doctor --report` writes.

With `SKALD_STEPS=1` a missing barrier no longer shows, because every step waits for the one before. An error that disappears with it is therefore a hint of its own, see [architecture](architecture.md).

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `No suitable graphics card found. …` | No card passes even for 2D. The end of the message says why for each one | [Troubleshooting](troubleshooting.md#no-graphics-card-or-the-wrong-one) |
| `This scene is 3D, and … cannot draw it: that needs mesh shaders and ray queries (RTX 20, RX 6000, Arc A or newer). 2D scenes run.` | The card runs 2D only | Another card, or `SKALD_CARD` if there are two |
| `SKALD_CARD asks for '…', but this computer has: ….` | No card has that in its name | Take a part of a name from the message |
| `The picture '…' with […] points is too large: … takes at most […].` | A window, a mirror or a texture larger than the card allows | Smaller size, compare `max_image_dimension_2d` |
| `… cannot … pictures of the format …, which '…' needs.` | The driver lacks a format that every other known card has | Newer driver, then a [report](#a-report-from-somebody-elses-computer) |
| The laptop is slow and hot, `card` is the wrong one | The other card is not suitable or its driver is missing | Look at `missing` of the other card |
| It closes without a word | The driver took the program with it | `SKALD_LOG=debug`: the last line names the shader |
| A feature stays off although you set it | It was not set up at the start | Set `SKALD_WITH` before the start, `skald set feature.…` only switches what was set up |
| No report, `could not write …` | No right to write there | `--out` with a folder of your own |
