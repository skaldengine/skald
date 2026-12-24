# Graphics cards and reports

What a computer has to offer, how Skald uses more than the minimum, and what to do when something goes wrong on a card you do not own.

## `skald doctor`

```sh
skald doctor
```

Prints as JSON what this computer can do: every card with driver, memory, queues and limits, what a card lacks if it is not suitable, the optional features, the shader compiler and the validation layer. `warnings` says in plain sentences what is wrong and what helps. It needs no game and starts none.

## Which card is used

A computer can have several, a laptop often one in the processor and one of its own. Skald takes a card that can draw 3D before one that cannot, then one of its own before one in the processor, then the one with the most memory. `used` in the output of `skald doctor` marks it. A driver that only translates to Direct3D, and a processor that pretends to be a card, come last.

`SKALD_CARD` names another one, by a part of its name or by its number in that list, starting at 1:

```sh
SKALD_CARD=intel skald play
SKALD_CARD=2 skald doctor
```

A finished game listens to it too. If no card has that name, the program ends and says which ones there are.

## Optional features

3D games need Vulkan 1.3 with mesh shaders and ray queries: RTX 20, RX 6000, Arc A or newer. [2D games](2d.md) need Vulkan 1.3 only, which drivers offer from GTX 900 and RX 400 on. Everything in this table is a bonus. Skald uses it where the card has it, and does without where it does not.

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

`SKALD_WITHOUT=world skald --game my2dgame play` tries whether a 2D game runs on an older card.

In PowerShell: `$env:SKALD_WITHOUT = "async_loading"`. What was not set up at the start cannot be switched on later.

`SKALD_LOG=debug` prints more, among other things the name of every shader before the driver gets it. If a driver crashes the program without a word, the last line says at which one.

`ray_pipeline` is finished but off, because it is slower on the only card it could be measured on: on an Arc A750, the pass `light (rt)` takes 34 to 86 % longer with it in all pictures of the gorge and the cave. The shading code is the same for both. On other cards it may be faster, which a [report](#a-report-from-somebody-elses-computer) measures.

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

## After a crash

When the program dies in a window, or the graphics card stops answering, a folder stays behind in `cache/crash/`, for a finished game in `%APPDATA%/<game>/crash/` (Linux: `~/.local/share/<game>/crash/`):

| File | |
|---|---|
| `crash.txt` | Version, card and driver, the reason, where it happened, the last 200 messages |
| `last.replay` | Everything that was pressed since the last change of scene, up to a second before the end |
| `crash.dmp` | Windows only, when the process itself crashed: call stacks for Visual Studio or WinDbg |

`skald replay load cache/crash/<time>/last.replay` plays it again up to that point. The ten newest folders are kept. They may contain paths of this computer, so look into them before you pass them on, or let `--report` include the text without them.
