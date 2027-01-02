# Architecture

Skald is written in Rust, Slang and Luau. It is made for games of every kind and for authors who work through text files and commands, people as well as coding agents. It began with story-driven third-person action, which is why that part is the most complete. The Rust part knows things, characters, light, sound and input. What a race, a round or a quest is stands in [building blocks](building-blocks.md) written in Luau, and a scene that does not ask for one never loads it. Most design decisions follow from this. Why single places are the way they are, with bugs of drivers and measured values, is in the [internals](internals/README.md).

- **One path per problem.** One renderer, one lighting method, one level-of-detail system. There is no fallback for older hardware.
- **Nothing is baked.** No lightmaps, probes or navigation meshes. A saved file is visible as soon as it is loaded.
- **Everything can be repeated.** Random numbers and time come from the world, and the length of every step is recorded with the input. The same recording gives the same result, which is what makes rewind, replays and bots work.
- **Everything is addressable.** Whatever the window shows can also be queried, changed and photographed from the command line.

## Crates

| Crate | Responsibility |
|---|---|
| `skald-files` | The one way to read files: loose in the project, from pack files in a finished game. Also writes the packs, and keeps the files of the player. |
| `skald-work` | The processor: measures parts of a frame, spreads work over the cores, holds limits and the history of measurements. Knows nothing about games. |
| `skald-profile` | Why a game [stutters](performance.md#why-does-my-game-stutter): the last frames with everything that happened in them, the slow ones among them, their cause in words, recordings as files. Knows nothing about games and needs no graphics card |
| `skald-gpu` | A thin Vulkan 1.3 layer over `ash`: [what a card must have](graphics-cards.md#what-a-card-must-have), memory, bindless resources, automatic image transitions, acceleration structures, pipelines with hot reload, GPU timing |
| `skald-draw` | [Describes a pass](#describing-a-pass) of the light way to draw as data and checks the limits of browsers and old cards. Knows no graphics interface |
| `skald-wgpu` | Carries out such a pass with `wgpu`, [in a browser](#a-2d-scene-in-a-browser) or on a card. `skald-render` uses it only with the feature `web`, no game for Windows or Linux contains it |
| `skald-asset` | Cooks source meshes and PNG textures into GPU-ready files |
| `skald-sim` | [Simulations](simulation.md): tables, formulas, layers, flow fields, streets and the town. Knows nothing about graphics |
| `skald-render` | The frame: resources, passes, limits, quality settings |
| `skald-land` | [Landscapes](land.md) from text: height, ground, rivers, roads, plants, maps. Plain functions without the engine. |
| `skald-nav` | Navigation mesh, path search, avoidance and air space as plain functions, without knowing the engine |
| `skald-drive` | The physics of cars and tracks as plain mathematics: tyres, suspension, engine, helpers, road, fastest line, drivers, laps. Tested against numbers of real cars without the engine |
| `skald-wheel` | Steering wheels: the force that a car asks for, and everything between it and the device: recognising, pedals and calibration, limits of the force, a made-up wheel for tests. The feature `device` reads real ones through DirectInput, only `skald-cli` switches it on. [Why it is like that](internals/steering-wheels.md) |
| `skald-sound` | The mixer: voices, buses, reverberation, head filters, computed sounds, music, reading and writing sound files. Knows nothing about games. |
| `skald-video` | [Films](ui.md#films): reads AVI files with Motion JPEG and keeps the next pictures ready on a thread of its own. Knows nothing about games. |
| `skald-net` | Playing together: connections over UDP, encryption, channels, compressed snapshots, rollback, a simulated bad line. Knows nothing about games and reads no clock, time comes from outside. |
| `skald-core` | The game: scenes, world, scripting, animation, physics, sound, particles, interface, input. Knows nothing about Vulkan. |
| `skald-server` | A server without a window, the relay and the list of open games, as a library for `skald host` and as [a program of its own](your-own-server.md). Knows neither a window nor a sound device nor a gamepad |
| `skald-screen` | Reads, checks and changes [screens](screens.md), and arranges them without a window with the Luau modules of the engine. Not part of a finished game |
| `skald-packages` | Reads [packages](packages.md) and says which file counts |
| `skald-fetch` | Loads packages: lists, archives, Git, and the folder on the computer where they stay. Only with the feature `dev`, a finished game does not contain it. Also searches and loads [free assets](free-assets.md). Only [`skald package`](packages.md#commands) and `skald assets` call it, a game that is started never does |
| `skald-start` | The games of [`skald new`](kinds-of-games.md): their text files, and the generators for their models and textures |
| `skald-read` | Reads files of other programs for `skald import`: models, figures, motions and pictures, all handed on in the form of glTF. Not part of a finished game |
| `skald-edit` | Edits the text files of a game without touching what nobody changed: things with stable numbers, undo, merging with changes from outside. Used by `skald scene`, not part of a finished game. |
| `skald-ui` | Everything between the game and the person in front of it: fonts and signs, texts in all languages, dialogues, input, settings. Knows no world. |
| `skald-2d` | [2D scenes](2d.md) as plain data and functions: canvas, sprites and their sheets, tiles with their rules and outlines, bodies in the plane, imports of Aseprite, Tiled and LDtk |
| `skald-scene` | The scene format with all keys and defaults, prefabs, zones, height maps |
| `skald-cli` | The `skald` binary: window, dev mode, commands, tests, packaging, MCP server |

Dependencies point one way: `skald-cli` → `skald-edit` and `skald-server` → `skald-core` → `skald-scene` → `skald-ui` → `skald-render` → `skald-asset` and `skald-gpu` → `skald-files`. `skald-render`, `skald-gpu` and `skald-wgpu` share `skald-draw`, which uses none of the others. `skald-core` also uses `skald-sound`, `skald-net` and `skald-sim`, both it and `skald-render` use `skald-land`, and everything may use `skald-work`. `skald-profile` uses only that: it keeps the last frames, finds the slow ones and names the cause. `skald-read` uses none of them. The standard Luau modules are in `crates/skald-core/lua` and are compiled into the binary. `skald-core` passes `skald-scene` and `skald-ui` on under short names, `skald_core::scene`, `skald_core::text`, `skald_core::input` and so on. The shaders are in `shaders/`.

Third-party libraries cover the parts that are not specific to this engine: `rapier3d` and `rapier2d` for physics, `cpal`, `symphonia` and `libopus` for reaching the sound device and unpacking sound files, `mlua` with Luau for scripting, `meshopt` for mesh simplification and clustering, `intel_tex_2` for texture compression, `winit` and `gilrs` for windows and gamepads. `ufbx`, `draco-core` and `basisu` read files of other programs and are part of the tool only.

## The engine and the games

The engine knows two places and keeps them apart. `skald_files::Workspace` holds both:

| | In code | What is there |
|---|---|---|
| Home | `root.engine("shaders")` | The files of the engine: shaders and their compiled form (`spirv/`), font, shader compiler, player, recipes. Only read. Beside the program or in a folder above it, in the repository its root, or the folder in `SKALD_HOME`. |
| Workspace | `root.join("cache/…")`, `root.game(name)` | The folder of the user: games, `cache/`, `dist/`. For a game on its own this is the folder of the game. With a `skald.toml` several games share it, which is how the repository works. |

No code builds such a path itself, and none names a demo game. `crates/skald-cli/tests/independence.rs` fails if it happens. The [demo games](demos.md) are read like any other game.

`python scripts/pack_engine.py` puts the home into one folder that needs neither the repository nor Rust, and checks that no file names a folder of the computer it was made on. The Windows programs contain the runtime of Visual C++ (`+crt-static`), because a fresh Windows does not have it. The script stops if a program or a library needs a file that is neither part of every Windows nor beside it. It needs no graphics card: `skald shaders FOLDER`, a command only for this script, compiles every shader that the engine loads without one. The list is the one of `skald build`: what the renderer and the editor register, for all cards, 2D and 3D. A file that only includes others and gives their entries a name of its own is in it like any other. `scripts/try_engine.py` builds a game with the finished folder and fails if a shader of the engine had to be compiled for that. `slangc` is part of the folder. It is under the Apache License 2.0 with the LLVM exception, which allows that together with its notices.

## Compile time

`cargo build --release` is the profile to work with, `skald build` uses `dist`. The working profile in `Cargo.toml` is made so that one changed line compiles in seconds:

- **No optimisation across code units** (`lto = "off"`). With it, one line made the compiler generate most of `skald-core` again.
- **256 small code units.** With few units the compiler merges modules by size, and one new line shuffles them.
- **Crates of others, and our small hot ones** (`skald-sound`, `skald-nav`, `skald-files`) are compiled in one piece: rarely built, as fast as in the finished game.
- **The linker of Rust** (`rust-lld`) on Windows, set in `.cargo/config.toml`.

The price: a small function is not inlined into another module on its own. Write `#[inline]` above a short function that runs thousands of times per frame and is called from other files.

`python scripts/build_times.py core render` changes one line in each of these crates, builds, takes it back and prints time, CPU time and memory of the slowest crates (needs `pip install psutil`). `--sizes` only counts lines and warns above 25,000: such a crate should give a topic to a crate of its own.

## Compiling for a browser

`skald-core` and everything below it also compile for `wasm32-unknown-unknown`. A 2D game [already plays in a page](#a-2d-scene-in-a-browser), [`skald build --web`](#the-page-of-skald-build---web) makes such a page. `scripts/web/check.sh` keeps it that way on GitHub, whenever a crate changes that `skald-core` needs. It works on Linux, loads the C++ compiler of the WASI SDK and calls

```sh
cargo check -p skald-core --no-default-features --target wasm32-unknown-unknown --locked
```

What a browser does not have stands behind a feature. All of them are on by default, a program for Windows or Linux contains everything:

| Feature | Without it |
|---|---|
| `cook` of `skald-asset` and `skald-core` | Nothing packs pictures. `cook_single`, `cook_set`, `cook_sky` and `thin_volume` answer that the picture is not prepared. `skald-core` still packs the volumes of smoke and fire while it loads them, so a build for the web has to put the packed ones into the game before a page can show them |
| `udp` of `skald-net` and `skald-core` | There is no `Udp`. A game can neither host nor join nor search, and says so. `Finder::over` takes any other `Line` |

Three things depend on the system instead: Luau has no JIT there, `Entry::load` of Vulkan answers that there is no Vulkan, and XeSS and DLSS are missing. A crate below `skald-core` that depends on `skald-asset` or `skald-net` gets them without their features. A crate that calls one of the functions above switches the feature on in its own `Cargo.toml`.

## The GPU layer

There is exactly one descriptor set, holding up to 16,384 sampled images, 4,096 storage images, the samplers and the acceleration structures. A card without mesh shaders or rays gets a set no larger than its `maxPerSetDescriptors`: 5,118 sampled images and 511 storage images on an HD 620, which allows 6,160 in all. A scene that needs more ends with a sentence that says so (`crates/skald-gpu/src/device/bindless.rs`). Shaders index into it. Buffers are not bound at all, they are passed as 64-bit addresses. All pipelines share one layout with 128 bytes of push constants.

Shaders only write to storage images: `RW[image][point] = value`. Older cards, among them Intel's HD 620, cannot read a storage image whose format the shader does not state, and here one array holds images of all formats. To read an image that is in the state `Use::Storage`, call `rw_load(image, point)` from `shaders/image_access.slang` with the same number. Under a binding of its own the descriptor set has a second place for every storage image, through which the shader samples it without a change of layout. Within one dispatch, read only points that no other invocation writes. A shader that reads the other way does not compile, and `scripts/check_shaders.sh` names every compiled shader that needs the feature `StorageImageReadWithoutFormat`.

Some rules exist because drivers misread correct shaders. All of them were found on Intel Arc, driver 101.9150, and cost nothing on other cards:

- Never cast a pointer to another type and then move it, as in `(Cluster*)(data + a) + b`. Values read through it are wrong, and wrong counts in a mesh shader stop the card. Leave the pointer at the start of its memory, move only the number, and return the structure as a value, as `cluster_at` in `shaders/cluster.slang` does.
- Never index an array in the push constants with a loop variable. Give every entry its own name.
- Barriers between steps name `MEMORY_WRITE` as source. With `SHADER_STORAGE_WRITE` alone the next step sometimes reads old data, different in every run. `--validate` reports a missing barrier. `SKALD_STEPS=1` hides it, because it puts a full barrier before every step: if a picture is right with it and wrong without, look for a missing barrier.
- Never read the pipeline cache with `vkGetPipelineCacheData` while another thread builds a pipeline with it. Vulkan allows it, this driver crashes.

Images know their current state. A pass declares which images it samples and which it writes, and the layer inserts the barriers. It collects them until the next dispatch, draw or copy and then records one command for all. Whoever records commands of their own takes the command buffer from `cmd.raw()`, which writes the waiting barriers first.

Shaders are written in Slang and compiled to SPIR-V by `slangc`. Every pipeline is built before the first frame, so nothing compiles during play. One that only some games need, such as the ground of a landscape, is announced with `Pipelines::later` and built with `wake` when a scene asks for it. If another pass registers the same one with `add`, it is built at the start, whichever of the two came first. `skald build` packs the shaders of everything announced, because a finished game has no compiler. In dev mode a changed shader is recompiled together with everything that includes it, and if it does not compile, the previous version stays active. [Shaders of a game](shaders.md#how-it-works-and-its-limits) join them through generated text: `crates/skald-render/src/own`.

### Shaders that also run in a browser

A second, lighter way of drawing is being built. It needs neither mesh shaders nor rays, and it is meant to run in browsers too. WebGPU knows no addresses of buffers and no bindless images. So the shaders both ways share do not touch either directly, they ask one place. Whoever needs everything includes `common.slang`, as before.

| File | What it holds |
|---|---|
| `scene_types.slang`, `mesh_types.slang`, `lamp_types.slang`, … | The structures. A field that points somewhere is a `Ref<T>`, into the memory of meshes a `MeshRef<T>` |
| `scene_ref.slang` | What those are. For Vulkan they are plain pointers. With the word `WEB` they are places in two tables, the scene and the meshes. The values of a pass come from a uniform buffer of 128 bytes |
| `scene_access.slang` | `scene(pc.f)`, `instance(f, i)`, `mesh(f, i)`, `material(f, i)`, `vertex(m, i)`, `lamp(f, i)`, `air(f)`, `lamps(f)`, `pages(f)` |
| `images.slang` | `image(id)` for textures of materials and lamps, `map(id)` for the maps of the whole scene, `volume(id)` for those with a depth, `noise_volume()`, the samplers |
| `scene_rays.slang` | The structure for rays. Only shaders that trace include it |

Rules for a shader both ways use:

- Take a `Scene`, an `InstanceView`, a `MeshView`. For Vulkan these are pointers, in a browser copies. So write `i.mesh`, not `i->mesh`, and never write through them.
- Ask `given(i.skinned)` instead of comparing with `nullptr`.
- Declare the values of a pass with `PASS(Push);` instead of a push constant. In a browser they are read from a uniform buffer, at the same places. So they do not count as one of the eight storage buffers a browser allows.
- No 64 bit or 16 bit numbers, no wave functions, no `T2[…]`, no `RW[…]`. An image a pass writes gets a binding and a format of its own.
- Write `o.pos = PLACED(point);` where a vertex shader says where its corner is. In a browser the picture runs upwards, with Vulkan downwards, and `PLACED` turns it.
- Do not index a list inside a copy with a number that changes. The browser would load the whole list first. `pages(f)` shows how to avoid it.

A structure needs the same places in both. A browser reads a reference as two 32 bit numbers, so everything in front of it must fill up 8 bytes. A test in `skald-render/src/gpu_layout` checks that.

`crates/skald-render/tests/web.rs` compiles every shader in `tests/web/` and every `shaders/raster_*.slang` to WGSL, checks the result with the validator of `wgpu` and counts what it binds against the limits WebGPU promises. It needs `slangc`, no graphics card. A second test compiles the `raster_*.slang`, the 2D shaders and the others such a card uses to SPIR-V and refuses what a GTX 1060 or an HD 620 may lack: 16 bit floats, also hidden in `f16tof32` and `f32tof16`, waves, mesh shaders and rays. `tests/web/` holds small steps that use what both ways share.

`python scripts/compare_shaders.py [COMMIT]` tells whether every shader still compiles to the same SPIR-V, also with a shader of a game built in. Use it after a change that only moves things. A branch named `ci-…-shaders` runs it on GitHub. `slangc` gives the same result for the same shaders every time, so each difference comes from a change. A function with a pointer as argument already changes the order of instructions: `view(f->instances, c.x)` keeps the order of `f->instances + c.x`, `instance(f, c.x)` does not.

## Describing a pass

A pass of the light way to draw is data. `skald-draw` describes it and knows no graphics interface, `Steps` in `crates/skald-gpu/src/steps/` carries it out with Vulkan, and `Steps` in `crates/skald-wgpu/` does the same with `wgpu` in a browser. The rays keep their direct Vulkan code. The light of a 2D scene (`frame/flat/light.rs`) already works this way.

**Once, when the renderer is made:** name what the pass uses, then its steps in their order.

```rust
fn pass() -> Result<Pass> {
    let mut p = Plan::new::<Values>("things");
    let (things, seen) = (p.buffer("things"), p.buffer("seen"));
    let (ids, depth) = (p.image("ids", Format::Rg32U), p.image("depth", Format::Depth32F));
    let color = p.image("color", Format::Rgba16F);
    let behind = Depth { image: depth, clear: Some(0.0), writes: true };
    let draw = Draw::new("things", "raster_draw.slang", ["draw_vs", "draw_fs"]).counted(seen, 0);
    p.step(Step::compute("raster_choose.slang", "choose", [64, 1, 1]).reads(&[things]).writes(&[seen]));
    p.step(Step::raster(&[Target { image: ids, clear: Some([0.0; 4]) }], Some(behind), &[draw]).reads(&[things, seen]));
    p.step(Step::compute("raster_shade.slang", "shade", [8, 8, 1]).reads(&[things, ids, depth]).writes(&[color]));
    p.done()
}
let steps = Steps::new(pipelines, pass()?);
```

**In every picture:** say which buffers and images stand behind the names, and one job for each compute step and each draw. No description is built or checked again.

```rust
let bound = Bound { buffers: &[(&t.things).into(), (&t.seen).into()], images: &[&t.ids, &t.depth, &t.color] };
let jobs = [Go::Over([count, 1, 1]), Go::Counted, Go::Over([width, height, 1])];
steps.record(cmd, pipelines, &bound, &jobs.map(|go| (go, values)));
```

- `Go::Over` counts points, the machine divides by the size of the group. `Go::Counted` takes the numbers from the buffer that the description names, which has to be bound as a whole `Buffer`. For data of one picture pass the address from `cmd.data`. `Go::Skip` leaves a job out. A step that draws is left out when all its draws are skipped. With `corners: 0` it still clears its images.
- A loop is written as several steps, for example one per cascade of a shadow map. Equal pipelines exist only once.
- `writes` also means reading and writing a buffer. A step waits when it uses a buffer that an earlier one wrote, or writes one that an earlier one reads. Before drawing it waits for everything written, so that this barrier and those of the images become one command. Images change their state by themselves.
- After the pass every buffer it wrote is visible to what follows, and every image it changed can be read. If a later pass writes a buffer that this one only reads, call `cmd.barrier()` between them.
- All steps of a pass get a block of the same shape: 8 bytes for each buffer, then the values, then 4 bytes for each image that some step reads or writes, all in the order in which they were named. An image that is only drawn on has no number. The shader declares exactly that as its `Push`. The number of an image leads to `RW` in a step that writes it and to `T2` in all others.
- `Tape` carries out a pass without a card and lists commands and barriers. `Pass::agrees_with` compares the groups with the text of the shader. `frame/flat/light/tests.rs` shows both, and how to check the block.

`Plan::done` refuses what a browser with the default limits of WebGPU or an old card cannot do, with a sentence that says how to fix it. A test that only calls `pass()` is enough to find that out without a card.

| In one step | At most |
|---|---|
| Buffers, read and written together | 8 |
| Images read | 16 |
| Images written by computing | 4, as `Rgba8`, `Rgba16F`, `R32F`, `R32U` or `Rg32U` |
| Images drawn on | 8, together 32 bytes per pixel, not `Rg11b10F`. `R32F`, `R32U` and `Rg32U` cannot blend |
| Points in a group | 256, per side 256, 256 and 64 |
| Block of a pass | 128 bytes, the size every Vulkan card promises |

A step cannot read an image that it changes: a browser forbids it, and the Intel HD 620 cannot read storage images without a stated format. A step that draws changes only its targets. `Rg16F` and `Rg11b10F` can be drawn on or read, but a compute step cannot write them in every browser.

The description does not see what only the shader knows: shared memory of a group (16 KB in a browser), the textures of materials that a shader reaches through the one descriptor set, and buffers larger than 128 MB. Steps have no single levels of an image yet, so a depth pyramid keeps its own code until it needs them.

**The machine with `wgpu`** reads the same `Pass` and takes the same jobs. It makes a pipeline and a bind group layout for each step from `reads`, `writes` and the formats. It needs no barriers, `wgpu` finds them itself. The bindings are the same for every shader:

| Group | What it holds |
|---|---|
| 0 | The table of the scene (0), the table of the meshes (1), the block of the pass as a uniform buffer (2). A storage buffer for the block would count as one of the eight. Where Vulkan has an address, the block has a place in the table |
| 1 | The samplers, 6 smooth and 7 with hard edges |
| 2 | What the step names: an image under its number in the pass, a buffer that some step writes under 16 plus its number |
| 3 | The sheets of a draw |

A draw that needs another picture for every call, such as the sprites of a 2D scene, says `.sheets(3)` in its description. They count among the 16 images. Such a step is called with `Steps::paint` and a list of `Stroke`, as many as there are pictures to change. `Plan::draws_also_on(Format::Rg11b10F)` allows this format as a target for a card that has said it can draw on it, `Card::scene` tells which one it is.

## A 2D scene in a browser

`frame/flat/web/` in `skald-render` draws a 2D scene with these steps, `web::Drawing` is the door. The order of the passes, their values and their shaders are the ones of the way with Vulkan. What differs:

- There are no pictures behind numbers. Sprites that follow each other and share a sheet are one draw, and signs of the interface likewise.
- Shaders come as text in WGSL, made by `python scripts/web/wgsl.py FOLDER`, which writes `shaders.json`. `slangc` translates each entry point on its own. The script calls every one of them `main`, because words such as `cast` are reserved in WGSL, and takes away an `@interpolate` that `slangc` leaves on a field without a place, which `wgpu` refuses.
- [Effects of a game](shaders.md) are drawn as plain sprites. HDR is missing. A view that stands on its head, for two players at one table, answers with an error.
- Where the browser cannot draw on `Rg11b10F`, the scene is `Rgba16F`.

`tests/web/draw/` proves it, and it holds the page that plays a game. The program `native` does everything that needs no browser:

| Command | What it does |
|---|---|
| `record KIND BOT FROM COUNT EVERY FILE` | Lets a bot play a starter game and writes what the renderer is given into a recording |
| `draw`, `vulkan`, `compare` | Draw pictures of the recording with `wgpu` and with Vulkan and compare them with the measure of `skald compare` |
| `pack KIND NAME FILE` | Makes a starter game and puts it into one pack |
| `play PACK SHADERS FOLDER` | Plays that pack the way the page does, with keys and then with the bot to the end, and draws it with `wgpu` |

The page (`page/`) loads the pack into memory and starts the game from it: `round/` holds the game, the keys and the sound without a window. A picture takes one step of the game. The sound is mixed in the same program and handed to an audio worklet, 0.09 s ahead. It begins with the click on *Play*, because browsers forbid it earlier. A browser translates the shaders for the card only when they are drawn with for the first time, which took more than two seconds on an Intel card under Windows. So the page draws behind the title until ten pictures in a row come quickly, and shows *Play* only then. When pictures come slower than 40 times a second, the page draws fewer points. Not there yet: gamepads, scenes in 3D. `tests/web/watch.py` opens the page in Chrome without a window, presses keys, listens, and opens it once more without WebGPU, where it has to say what is missing. A real card rounds the edges of small letters differently from the card in software on GitHub: 0.1 % of the points were more than 8 of 255 apart on an Intel card under Windows. Up to 0.5 % count as the same picture. A branch named `ci-web-draw…` runs all of it on GitHub, the folder of the page is its artifact `play`.

### The page of `skald build --web`

`tools/build/web/` in `skald-cli` writes [the page of a game](browser.md). The engine in it is a folder of its own, the same for every game: `tests/web/draw.sh` compiles it, `python scripts/web/player.py` puts it into `cache/web/player` with a list of its files and the version, and `python scripts/pack_engine.py --web=FOLDER` takes it into a release as `player/web`.

- `index.html` names everything else, and every other name contains a part of the checksum. So there is one file only that a browser has to ask for again.
- `page/packs.js` loads the packs, compares size and checksum and tries three times. A pack of a later scene is asked for until it comes, and the game waits for it. The bytes stay outside of the memory of the program, `src/ship.rs` reads from them. `files::add` hands in a pack while the game runs.
- `world:load` of a scene whose pack is not there yet stays where it is, `Game::stands_still` says so, and the page asks for that pack next. On a computer all packs are there from the start, so nothing changes.
- `page/saves.js` holds the saved games. The database of the browser cannot be read in the middle of a step, so all files are read before the start into `files::user::Shelf`, and every change goes out again in one transaction. Only one tab writes, it holds a lock. The transaction ends with `commit()`: without it Chrome may throw away what is written while the page closes. The page writes every second of the clock, not of the game, because a slow computer plays slower than the clock.
- `page/thumbs.js` draws the stick and the buttons of a phone as parts of the page, not of the game: they stay sharp and quick when the game draws slowly. Which buttons there are and what a finger means is decided by the engine, `skald-ui/src/input/touch.rs` and `finger.rs`. A tap in a menu counts when the finger leaves, otherwise a swipe through a list would press the row it begins on. Upright the picture is at most as high as it is wide: with less than 1080 units of `ui` across, menus would not fit.
- `page/needs.js` says what a browser lacks. What keeps `start.js` itself from running, a missing file, a double click, an old browser, is said by the only script inside `index.html`. The page allows it by its checksum, and a test compares the two.
- `licences.txt` in the player holds the licence of every package that `cargo metadata` names for it, made by `scripts/licences.py`. A package without a file of its licence gets the usual text of it with the names of its authors. What is no package, such as the C library, is in `docs/licences/`. `tests/web/named.py` compares the text with `cargo tree` and with the packages the program itself names. The page links the file and does not load it, so it is not in the numbers of `skald build --web`.
- Program and shaders are stored with Brotli under the ending `.bin` and unpacked by the page: many servers do not compress, GitHub Pages hands a `.bin` out as it is, and some unpack a `.gz` on the way without being asked. Brotli saves a third against gzip. Chrome offers it to pages only for what the server marks so, not in `DecompressionStream`. So the page brings a decoder of its own, `tests/web/unpack/`, a program of 100 KB with gzip. `page/unpack.js` feeds it with what arrives and hands the pieces on to the compiler of the browser, so the program is ready soon after its last byte. Program, shaders and packs load at the same time, and the bar counts all of them.
- The program is built with the feature `flat` of `skald-core`. The constant `FLAT` then ends every function that only 3D needs in its first line, and the compiler leaves out what nobody calls any more: characters, cars, landscapes, simulations, ways, the lines to other computers. `script/absent.rs` holds the names a script finds missing there, with a sentence that says why. What runs in 2D on a computer has to run there too, so a function that has a branch for 2D keeps it. `tests/web/weigh.py` lists what is in the program, by crate and by module, as the artifact `weight` of the workflow.

`node --test tests/web/page.test.mjs` tests the scripts without a browser. `tests/web/speed.py` measures how long it takes until *Play* appears, and what a picture costs, with the line and the processor of a phone, for the page that is online and the new one. `tests/web/finish.py` plays Jumper with keys from the start to the open gate: it reads what the bot of the game wants and presses the keys for it. A branch named `ci-web-build…`, `ci-web-saves…` or `ci-web-licences…` builds a game from `skald new` and plays its page in Chrome. `tests/web/kept.py` saves, loads the page again and opens a second tab. `tests/web/phone.py` plays as a phone, its fingers come from `Input.dispatchTouchEvent` of Chrome. `kept.py` also opens the licences: Chrome then asks the server for `/favicon.ico`, as it does for every bare text file, and only that one request may fail. `tests/web/trouble.py` tries what goes wrong: saves into a file and into another browser, storage that is full, a pack that comes late or never, a browser without WebGPU or without a card, an address without https, a double click on the file, an upload with parts missing.

Chrome on GitHub draws with SwiftShader, a card in software. With `--use-angle=vulkan --disable-vulkan-surface` it finished none of its frames there: the page went on at 60 pictures a second, up to 94 frames waited, and after a few seconds the card was gone, in 31 of 39 sessions. With `--use-angle=swiftshader` none of 21 lost it, and never more than four frames waited. So that one is the first in `WAYS` of `tests/web/look.py`.

## A frame in 2D

A [2D scene](2d.md) has a frame of its own in `skald-render/src/frame/flat/` and runs none of the passes below: light of the lamps with shadows, glow, one draw call for all pictures, look. The targets of the 3D frame are not allocated.

## A frame

These are the passes in order. The names in the first column are the ones `skald perf` prints.

| Pass | What happens |
|---|---|
| `tracks+sky` | Updates the snow trail map (2048² texels over 48 m around the camera; where it moves on, earlier tracks come back from memory) and draws the sky into a 512 × 256 map with mips, used for ambient light and misses |
| `characters` | Skins characters in a compute shader |
| `world (rt)` | Refits or rebuilds the acceleration structures of the characters, then the top-level structure: refitted when only a few things moved, left alone when nothing changed at all. Runs beside the geometry, see below |
| `select` | Culls scattered copies and instances, then walks down the cluster trees, then culls clusters. Splits near triangles that have [relief](#relief) |
| `portraits` | Only while a new kind of tree comes into view: takes its [pictures](#pictures-of-distant-trees), four per frame |
| `geometry` | Draws the surviving clusters with mesh shaders into a visibility buffer: one number per pixel that names cluster and triangle |
| `recheck` | Rebuilds the depth pyramid, tests again what was hidden last frame, draws what became visible |
| `materials` | Looks up the triangle of every pixel, evaluates its material and writes the G-buffer |
| `hair`, `hair shadow` | Only with figures whose material has [`groom`](hair.md) near the camera. `hair` runs after the geometry: a few hundred guides per coat are simulated, all other hairs follow the nearest three, what is hidden drops out, the rest is drawn as narrow bands that write only their number, and each pixel then gets colour, direction and motion of its hair. From there on it is lit like everything else. `hair shadow` darkens the sunlight after denoising by the hairs that lie in front |
| `light cache`, `light field` | Renews a part of the remembered indirect light, see [below](#remembered-light). Beside the geometry |
| `lamps` | Sorts the lamps into a grid around the camera and picks one for every pixel |
| `light (rt)` | Traces sun shadow, one lamp, one indirect ray and one reflection ray per pixel |
| `denoise` | Denoises the lighting over time and space |
| `far mirrors (rt)` | Only while a thing with [`mirror_reach`](materials.md#mirrors-that-see-far) is in the scene. Traces the reflection of its pixels anew, further and as sharp as the picture |
| `fog` | Lights and integrates a 160 × 90 × 72 fog volume that reaches as far as `fog_far`, 70 m unless the scene says otherwise. Every cell sends one ray to the sun and one to a lamp. Mist is added here, each cell asks only the mists [on its field of a map](#mists-on-a-map). Cells behind walls are skipped. |
| `composite` | Combines surfaces, light, fog, fire, stars and aurora |
| `waves`, `river`, `water` | Only in scenes with water. Three wave fields by Fourier transform. The current of rivers on a 512 × 512 grid that moves with the camera: rays find obstacles, a pressure solve lets the water flow around them. 14,000 drops and wisps of spray that collide with rocks, and the rings around whatever moves in the water. Then the surface with traced reflections, refraction, foam and light on the bed, and waterfalls as a volume with 14 steps per ray |
| `open sea` | Only in scenes with a [`sea`](scene-format.md#a-sea-made-by-the-wind). Turns the list of waves the processor made from the wind and brings it into space: two fields of 256 × 256, 1187 m and 211 m wide, by Fourier transform. Then the foam on breaking crests, and the wakes of up to four boats in a window of 384 m. The game computes the same list on 128 × 128 for boats and swimmers |
| `moving water` | Only in scenes with water that [rises and runs](scene-format.md#water-that-rises-and-runs) or has a swell or a `sea`. The processor computes the shallow water equations, conserving momentum and mass, on the grid of `sim`. The card takes over the cells around the camera and keeps a window of 96 × 96 m in cells of 12.5 cm with the surface, the foam that drifts on it and the height up to which the ground is wet |
| `flow` | Fire and smoke nearby: where walls are in the grid (rays), air, heat and smoke one step further, pressure, light in the smoke. Only grids whose turn it is, so that the time per frame stays fixed |
| `smoke` | The view through these grids, for every fourth pixel, just before `particles` lays it over the picture |
| `effects` | Particles: birth, movement, collision, light and order, all on the graphics card |
| `glass light`, `glass beams`, `glass find`, `glass` | Only with [glass and veils](transparency.md). `glass light` colours the sun behind them. `glass beams` sends a grid of 97 × 97 rays through up to 16 bodies and draws where the light lands. `glass find` marks the tiles of 8 × 8 pixels that show something transparent and passes over veils with an opacity of 0, `glass` follows the view through all layers there, for every pixel, or with much glass in the picture for every second one and wherever neighbours disagree. Tiles with nothing but thin panes have two small programs of their own, one for the way through and one for what they mirror. Its shortcuts have switches of their own, see [Shortcuts](transparency.md#shortcuts) |
| `particles` | Draws snowflakes, spray, trails and particles. What is behind glass comes before `glass` |
| `upscale` | Temporal anti-aliasing and upscaling to the output resolution, by one of [several methods](upscaling.md) |
| `lens` | Depth of field, only with an open aperture |
| `exposure` | Metering, local exposure (exposure fusion), colour table when a value changed |
| `post` | Motion blur, glare, sharpening, colour table |
| `frame generation` | Only when it is on: scatters the movement of every pixel to the middle between two frames, fills the gaps from the background and mixes both frames where they can see the spot |
| `ui` | Interface, on the drawn and on the computed picture. Then colours for HDR, gamma and colour blindness, only when one of them is set |

Everything up to `particles` runs at the internal resolution, by default 67 % of the output per axis. The last passes run at full resolution.

Three groups of images lie in the same memory, because no two are needed at the same time: the noisy light with the first half of `denoise`, the images of `water`, and depth of field with the glow of `post`. Each group begins with `cmd.anew(…)`, which says that the old content is worthless and waits until the group before is done (`targets/mod.rs`, `Gpu::images_in_turn`). An image whose content the next frame reads must never go in there.

`world (rt)` needs nothing that `select` to `materials` draw, so it runs at the same time on a second queue that can only compute, if the card has one. `light (rt)` waits for it. Models and textures are uploaded on another queue of that kind. For this a frame is recorded into several command buffers, and timeline semaphores say who waits for whom. With a single queue the same commands run one after the other. See [Work beside drawing](graphics-cards.md#work-beside-drawing).

### Preparing and drawing

`Renderer::record` has two halves. `frame/prepare.rs` brings scene, characters, scattered fields and lamps onto the card and hands over a `Ready`. `frame/draw/` turns it into a picture. What only rays need is kept apart, so that another way to draw can stand beside it:

| | For every way to draw | Only for rays |
|---|---|---|
| Steps | `Common` in `frame/passes/common.rs`: choosing, geometry, sky, fog, water, glass, particles, everything after upscaling | `RayPasses` in `frame/passes/rays.rs`: acceleration structures, light, denoising, `composite`, hair, skin |
| Images | `Inner` in `frame/targets/mod.rs`: depth, visibility, motion, the picture | `RayImages` in `frame/targets/rays.rs`: the G-buffer and all images of the light |
| Order | `frame/draw/mod.rs`: `below`, then one way to draw, then `above` and `finish` | `frame/draw/rays.rs` |

`Passes::rays` and `Inner::rays` are empty when nothing traces rays, and then none of it is allocated. `solid` in `sides.rs` decides which steps a renderer gets. A step that cannot work without the images of the rays takes them as an argument. One that only reads them if they are there asks `Inner::read`, which gives zeros otherwise.

### The list of a frame

The tests in `crates/skald-render/src/paper/` run the whole renderer without a graphics card. In place of the driver stands a card made of paper that only writes down what it is told: every pass, the images it draws into and every barrier, in order. `crates/skald-render/tests/frames/` holds the lists of a few frames, and a test fails when a frame asks for something else. A renderer may still make programs in the background when its test is over. The paper card knows which device asks and leaves those out, so they do not turn up in the next test.

If you meant to change a frame, the test prints a patch for `git apply`. Or write the lists anew and read the difference:

```sh
SKALD_FRAMES=new cargo test -p skald-render paper
git diff crates/skald-render/tests/frames
```

With `SKALD_FRAMES_FULL=FOLDER` the tests also write everything they saw there, with push constants, addresses and stages of the barriers. Two versions of the engine whose folders are equal give the card the same commands. After a change of the size two buffers of equal size may swap their addresses by chance, then record once more. The list says nothing about what a shader computes, for that there is `skald compare`.

The paper card is also strict. It remembers for every image what it was made for, in which layout each of its mips is, which drawing is open and which pipeline is bound, and a test fails with one sentence for each thing that a real card would not take: an image that is to be written by a shader but has no view for it, a wrong layout, a pipeline made for other formats, a step whose pipeline still sleeps, something computed in the middle of a drawing. `every.rs` sends everything the renderer can draw through it, once as each card that `SKALD_AS` knows and once with every way to draw menus, in three qualities and with every [frill](graphics-cards.md#what-lost-the-card-is-left-out) left out. It also fails when a pipeline is made that it never uses, so a new effect has to be added there.

Most images are not bound, a shader finds them through a number in its push constants or in a list. `paper/reach/` follows these numbers. It reads the compiled shader backwards from each place that takes an image to the place its number comes from, and before every draw and every dispatch it looks up what really stands there. A test fails when nothing was put at that number, when the image is gone, when it is 3D and the shader wants a flat one, when it holds whole numbers and the shader reads others, when one of its mips has another layout than the binding says, or when the number means that there is no image and the shader never asks: it compares neither that number nor anything within 64 bytes of it with a constant. `every_number_leads_a_shader_to_a_picture` does this for everything in `every.rs`, `games.rs` for all shaders of `skald recipe` and of the laboratory, each used in every way it has a function for. Both need `slangc` and are skipped without it, on GitHub they fail instead.

What the paper card cannot see: a number that only the graphics card knows, because a shader wrote it or it depends on the pixel. Then all entries of the list are checked, or none if the start of the list is unknown. Nor does it know pictures in HDR and the window.

The same card carries [`skald dev --headless` without a graphics card](cli.md#without-a-graphics-card) and lists the shaders for `skald build`. There it writes nothing down. `Gpu::is_paper` asks for it, and whoever wants to read a picture back has to: everything it hands out is empty.

### Rays

Rays are traced with queries inside compute shaders. `bounce` in `trace.slang` is the one function for a ray that comes back with light, and `rt_rays.slang` holds the same pass as a ray tracing pipeline, for [cards where that is faster](graphics-cards.md#optional-features).

Rays of reflections and glass pass their light through `in_fog` in `ray_fog.slang`: height fog is integrated by formula, each mist is looked up in three places of the way through it, and one point of the way asks for sun, lamps and shadow. The noise that makes wisps is asked in one place, and only where the way through the mist is shorter than 6 m. On a longer way the wisps even out, so their mean stands for them. A hit that the last frame already shows takes its colour from there. That picture has the fog between camera and hit in it, so `cleared` takes this fog out again before the fog of the ray is added. Where less than a quarter of the light came through, `last_seen` refuses and the hit is shaded anew. The glass pass uses `in_fog_plain` instead, which has the same fog and mists, without wisps, without a shadow ray and without lamps: on an Arc A750 one more ray, or a loop of steps, made this large shader almost twice as slow, even in scenes without fog. Rays for diffuse light get no fog: `ambient_fog` already takes its light from them.

#### Mists on a map

`frame/mist_map.rs` draws the up to 32 mists of a picture on two maps seen from above, 32 × 32 fields each, one bit for a mist. `mist_map.slang` reads them. `mist_map` in `Frame` points to them. They are made anew for every picture, and only with rays and if there is a mist. Without them the pointer is empty, and a shader that asks gets the whole list.

| Map | Covers | A bit says |
|---|---|---|
| `rays` | everything that a mist can reach | a ray that begins on this field can hit this mist within `fog_far`. Outside of the map there is none |
| `cells` | 1.6 times `fog_far` around the camera | a part of this mist lies on this field. Outside of the map all are asked |

A ray reads one field, where it begins, and crosses as many others as it likes: every mist is drawn larger by `fog_far`, and no ray asks for fog further away than that. A map never says that a mist is missing where one is, so it changes no picture. The smaller `fog_far` is beside the distance from mist to mist, the more it saves.

## Geometry

### Clusters and levels of detail

When a mesh is cooked, it is split into clusters of at most 64 vertices and 124 triangles. Neighbouring clusters are grouped, each group is simplified to about half its triangles with its outer edge locked, and the result is split into clusters again. This repeats until nothing useful is left to remove. Loose parts such as twigs are grouped by position, and parts smaller than the error disappear. Where texture seams block a group, coarse levels simplify across them. Every cluster stores its own error and the error of the coarser version that replaces it.

At runtime a cluster is drawn when its own error is below the allowed number of pixels and that of its replacement is not. Because group edges are locked and errors only grow towards coarser levels, neighbouring clusters always agree and the surface has no cracks. Detail therefore changes in small patches across a model instead of for the whole model at once, and there are no levels of detail to author.

A patch does not change at once. The levels are chosen from two places: where the camera was at the start of a short transition (0.15 seconds) and where it will be at its end. Clusters that only one of them asks for dissolve into dots and give way to the others dot by dot, and the temporal filter makes a soft change of it. While the camera stands, both places are the same and nothing is drawn twice. A page that arrives from the disk waits for the next transition and then fades in the same way. Patches of a few pixels change at once, and the limit rises when more than 3 percent of all clusters are drawn twice. Leaves and blades need no fading: the coarser level has half as many, twice as large, so on the way there one of two neighbours shrinks to nothing while the other takes over its area and colour.

Leaves whose shape a texture cuts out stay rectangles at every level: two become one larger one that keeps showing a leaf. Needles and grass made of geometry consist of many loose parts, which ordinary simplification would simply delete. For such meshes the cooker merges blades and keeps their total area, so a distant tree gets coarser but not thinner.

Thin solid parts such as rails, bars and boards would lose thickness, because the simplifier only drops corners and never adds one outside. On coarse levels the cooker therefore moves the remaining corners outwards until the surface or the volume of the loose part is what it was in the original. It always starts from the original corners, not from the level before, so nothing grows from level to level. No place becomes more than half as thick again, no part leaves the sphere around its original, so nothing gets longer, and nothing leaves the box around the mesh. Moving corners changes no triangles and no errors. Open sheets, characters and plants with cut-out leaves are left alone, and a part that is smaller than the error still disappears, unless it is one of many: when at least 24 long thin parts of one material, such as the branches of a bare tree or the bars of a fence, would vanish, a few of them become thicker rods with three sides and take over the area of their neighbours.

A material with `sticker` asks for more care. Its parts are neither merged like leaves nor thickened, the simplifier may not remove whole pieces, and where a piece still lost more than a quarter of its area, half the root of that area counts as the error of the group (`gone` in `mesh/parts.rs`). The surface behind it may be off by a pixel, so when drawing, `in_front` in `geometry_corner.slang` moves the corners of a sticker towards the camera by one and a half pixels. They move along the line of sight, so only their depth changes. The test for hidden clusters gets the same 10 cm of slack for such models.

### Selection on the GPU

The CPU submits a list of instances: characters and everything a script can move. A compute shader tests each against the view frustum, its projected size and last frame's depth pyramid. Every mesh has a tree over its cluster groups, whose nodes know the largest error below them. The shader walks down these trees level by level and skips whole branches that are outside the view, hidden or finer than needed. What remains are single clusters, where it applies the error test and drops those that face away. The result is one indirect mesh shader draw.

`[[scatter]]` without `collide` becomes a field: the copies lie on the graphics card once, in blocks of 64 neighbours, and are never touched by the CPU again. The shader tests the blocks, then the copies of the visible ones, and only what passes gets a row in the instance table. The rows of all other things stay on the card as well: every frame compares them with the last one and sends only what differs, so nobody has to report what moved. A million copies therefore cost memory (32 bytes each) and a fraction of a millisecond, no matter how many the CPU could handle.

Rays need more: every copy near enough to throw a visible shadow, up to 24,000, gets a row and one or more entries in the ray tracing world. These rows stay on the card as well. The CPU looks after them block by block on all cores, each block in one of eight frames, the closest ones at once. A block is only worked out again when the camera moved, a finer mesh arrived or a copy disappeared, and only blocks that changed are sent. A single picture works out all of them, so it does not depend on the frames before.

Clusters that were hidden according to last frame's depth go on a second list. After the first pass the depth pyramid is rebuilt from the current frame and that list is tested again, so a surface that has just come into view appears in the same frame.

A frame has room for 32,768 instances from the CPU, a million visible copies from fields, a million clusters and 131,072 pictures of trees. `skald perf` shows under `lists_full` how close the fullest list is to its limit.

### Pictures of distant trees

Leaves smaller than a pixel cost as much as large ones and only flicker. So a tree of a field that is about 72 pixels tall becomes a picture of itself. `shaders/portrait_bake.slang` takes 8 × 8 of them with rays, from directions spread over the upper hemisphere, 80 × 80 pixels each, against the ray tracing meshes the tree has anyway, in a small world of its own. No model needs new files for it. One sheet holds colour and coverage, the normal and the depth, and how open and how translucent a place is, all multiplied by the coverage so that the mipmaps are right.

The copy still gets its row in the instance table, but instead of walking its cluster tree the shader puts it on a list of its own. A mesh shader draws one quad in front of its bounding sphere, just large enough for the box of the tree as it is seen from there, with room for the wind. The fragment shader follows the view through the picture twice, first to the depth found there and then to where it really hits, moves it by the same wind as the mesh, and writes a depth and the number of the picture into the visibility buffer. `resolve_portrait` turns that into the G-buffer, with the snow, tint and light through leaves of the material. Everything after that, shadows, light, fog and motion, does not know the difference. Which of the three nearest directions a pixel takes is a matter of chance, as is the change from the mesh, and the temporal filter averages both.

`crates/skald-render/src/frame/portraits/` decides which kinds get a sheet (`wish.rs`) and holds the limit in milliseconds (`budget.rs`, [how it learns](internals/frame.md#what-a-wood-may-cost)).

Without rays the same sheet is drawn instead of traced (`drawn.rs`). The steps that choose clusters for a [shadow map](#shadows-of-the-sun) choose them for four directions at once, one draw puts the four pictures side by side at four times the size, and `raster_far_shrink.slang` makes each point of the sheet from 16 of theirs. The tree asks for the pages it needs like everything else, so its first pictures may be coarse. When finer pages have arrived, the sheet is taken again two seconds later, at most three times. `portrait_card.slang` and `portrait_shade.slang` hold what both ways do in the same way: which direction a pixel takes, where it hits, and its colour, snow and normal.

### Pages

Only the coarsest levels of a mesh stay in graphics memory, at most 128 KB. Everything finer lies in pages of up to 128 KB, packed so that a corner takes 20 bytes instead of 36 and a triangle 3. While the shader walks the trees it notes which pages it would have needed and how much their absence can be seen. Two frames later the CPU reads the list, three threads fetch the pages from the file or the pack, the most visible first, and a few megabytes per frame go to the card. A cluster is drawn as long as the finer page that replaces it is missing, so the surface stays closed with any set of pages.

The pool grows up to a seventh of the graphics memory. When it is full, the page that was not needed for the longest time makes room, and if everything in it is needed, the allowed error rises a little until it fits. Moving on through a landscape therefore changes which pages are loaded, not how much memory is used.

### Relief

A material layer with `relief` stands out of its mesh by the height in its texture. For clusters near the camera, a compute shader splits every triangle until its parts are about seven pixels long, and the mesh shader lifts their corners. How often an edge is split depends only on its own two ends, so neighbours always agree and no cracks appear. Corners where textures or materials meet stay on the mesh for the same reason. The lift fades out where it would be less than two pixels high.

[Without mesh shaders](#drawing-without-mesh-shaders) nothing stands out. There `sunk` in `res/flags.rs` turns the relief of a layer into `depth`, the larger of both values counts. So stones and furrows still shift against each other when you pass, up to 14 m away, but outlines stay flat. A layer with relief alone, without `depth`, `uv` or `terrain`, stays flat: its depth would need the larger pass of the materials over the whole picture. In a test with a path of pebbles in front of the camera, on an Arc A750 at 1280x720, the depth costs `materials` nothing measurable at `low`, 0.03 to 0.06 ms at `medium` and 0.04 to 0.07 ms at `high`. With the larger pass as well it was 0.3 ms at `low` and 0.47 ms at `high`.

### Glass is not drawn

Transparent things never enter the visibility buffer. They are in a ray tracing structure of their own, so the ray of a pixel finds all layers in the right order, bends at each one and ends on the solid world, where the finished picture is reused if it shows that place. A list of the bodies the ray is in decides what it enters and leaves when liquids and vessels overlap.

[Decals](transparency.md#decal) are boxes in a third structure. A point asks with a very short ray which boxes it lies in. That works the same for pixels and for whatever a ray hits, so decals are in reflections and in indirect light.

### Visibility buffer

Geometry writes no colours, only which triangle covers which pixel. The `materials` pass then computes every material once per visible pixel, no matter how many surfaces lie behind each other, and it does not pay for the partly covered pixel groups at the edges of tiny triangles. It fetches the three vertices, derives position, texture coordinates and their exact change from pixel to pixel, and evaluates the layers of the material. The pass exists in four versions, because code costs time even where it does not run: with and without what only some materials have (paint, `fabric`, stacked layers), and with and without decals and contact with the ground. Every frame takes the smallest that fits. If some materials in it need the large version, both run, and each leaves out the pixels of the other.

Solid clusters need no fragment work at all. Only clusters with holes, such as leaves cut out by a texture or a wall that fades in front of the camera, are drawn by a second pipeline that can discard pixels.

### Drawing without mesh shaders

A card without mesh shaders or without rays draws the same clusters another way, `frame/raster/` and `shaders/raster_*.slang`. `Passes` then holds `raster` instead of `rays`, and what only the full way needs is known but never compiled. The rules of [Shaders that also run in a browser](#shaders-that-also-run-in-a-browser) hold for all of it.

| Step | What happens |
|---|---|
| `raster_choose.slang` | The same choice of clusters as in `geometry_cull.slang` and `geometry_tree.slang`, compiled with the word `RASTER`. `raster_lists.slang` gives it other lists: one buffer for all queues, counted with atomics instead of waves |
| `raster_fields.slang` | Grass, trees and other copies from [fields](#selection-on-the-gpu), see below |
| `raster_far_draw.slang` | [Distant trees](#pictures-of-distant-trees), one card of two triangles for each |
| `raster_draw.slang` | One indirect draw for solid clusters, one for those with holes. Each copy is a cluster of 124 triangles, corners beyond its last triangle fall together into nothing. Solid clusters of at most 32 triangles have a draw of their own, so that a tuft in the distance does not cost the corners of a large one |
| `hzb.slang` | The pyramid of depths, then both steps again for what was hidden last time and is not now |
| `raster_shade.slang` and others | Sky, material, light and smooth edges, see [Light without rays](#light-without-rays) |

What it leaves behind for the steps that follow:

| Name | Format | Content |
|---|---|---|
| `t.vis` | `R32_UINT` | 0 where nothing is, else `n` with `n - 1 = slot << 7 \| triangle` |
| `visible` | Two `uint` per slot | The first is read with `thing_of` and `level_of`, the second is the cluster in the mesh. Solid clusters fill the list from the front, those with holes from the back, small ones have a place of their own behind it. From `AT_FAR` on it is the list of distant trees: the second number is the sheet, and the triangle in `t.vis` is the direction |
| `t.depth[cur]` | `D32_SFLOAT` | 1 is near, 0 is infinitely far |
| `t.hzb` | `R32_SFLOAT` | The pyramid of this depth |

`surface_seen` in `raster_surface.slang` turns the number of a pixel into what `geometry_resolve.slang` works with, a `VOut` with position, normal, texture coordinates and how fast they change. `v.ids.y` is the material. For a tile of a landscape, a thing with `I_LAND`, that place holds the grounds of the tile instead. `t.motion` is `Rgba16F` here, because a browser cannot write `Rg16F`.

Grass is the same grass as on other cards: the same seeds in the same places, the same models with their levels of detail, the same wind. `seed_shape.slang` decides for both ways how far a copy is seen, how many are left in the distance and what its row in the table of instances says. Only the choice before it is shorter. The processor looks which blocks of 64 copies are near enough and in the picture (`fields/low.rs`), and one compute step goes through these blocks. Copies behind something else are not sorted out there, that happens with their clusters like with everything else. At `low` grass ends 6 m from the camera (`quality.grass`), because its pixels cost more than its triangles: a meadow takes 0.11 ms more in `materials` on an Arc A750 at 1280x720, but only 0.03 ms more in `geometry` and `recheck`. That limit is for models up to 2.5 m high. Trees from a field are drawn like grass, and further away as [pictures of themselves](#pictures-of-distant-trees). They cast [shadows from the same pictures](#shadows-of-a-wood).

Missing so far: relief, glass, hair.

### Light without rays

Material and light need nothing but what the [table above](#drawing-without-mesh-shaders) lists. A new kind of thing gets slots of its own in `surface_seen`, the light does not notice. The passes, all described with `skald-draw`:

| Pass | File | What happens |
|---|---|---|
| `raster clouds` | `raster_clouds.slang` | Only with `[weather]`: a part of the clouds and of their shadow on the land, see [below](#sky-fog-and-clouds-without-rays) |
| `raster sky` | `raster_sky.slang` | The colours of the sky as a small map with mips, for reflections and fog. With `[sky]` or `[weather]` only in every fourth frame |
| `raster fog` | `raster_fog.slang` | Fog, mists and rooms, summed up along the view in a coarse grid |
| `raster near` | `raster_near.slang` | How open a place is to the sky within 0.8 m, further away within more, and whether something right beside it takes the sun, both looked up in the depth image at half size and smoothed in two steps |
| `raster shade` | `raster_shade.slang`, `raster_land.slang`, `raster_far.slang` | Material, sunlight, light of the sky, reflection of the sky, fog and air in one step. There is no G-buffer |
| `shadows` | `raster_shadow_choose.slang`, `raster_shadow_draw.slang` | What the sun sees, see [Shadows of the sun](#shadows-of-the-sun) |
| `raster stars` | `raster_stars.slang` | The stars of `[sky]` at night |
| `raster waves` | `raster_waves.slang` | Only with water, once: a tile of 256² with waves and foam that every water uses |
| `raster water` | `raster_water.slang` | Only while water lies in the view: its surface, then its colour and reflection, see [below](#water-without-rays) |
| `raster rain` | `raster_rain.slang` | Only with `[weather]` or `snowfall`: rain, snow, hail, sand, splashes and drips, see [below](#rain-and-snow-without-rays) |
| `raster ribbons`, `effects`, `volumes`, `fires` | `raster_ribbons.slang`, `light_effects.slang`, `light_volume.slang`, `light_fire.slang` | Only while there are any: slashes, particles, clouds of smoke and flames, see [below](#decals-and-effects-without-rays) |
| `raster lamps` | `raster_lamp_grid.slang` | Which lamps reach which cell of the grid, see [Lamps without rays](#lamps-without-rays) |
| `raster smooth` | `raster_smooth.slang` | Smooth edges and upscaling. Like `taa.slang`, with 5 neighbours instead of 9 and without the memory for thin things |

`raster shade` writes the colour, the movement and `Inner::surface`: normal and roughness, for later passes. `put_motion` in `raster_pixels.slang` is the only place that knows the format of the movement.

The shader of a material is large, so there are few variants, and a scene that needs only `shade_plain` never builds the others: `shade_rich` for paint, `fabric` and layers, `shade_marked` for the ground plan, `shade_land` for landscapes, `shade_far` for distant trees. If a scene has both kinds of materials, each variant leaves the pixels of the other one alone.

Light that surfaces pass on to each other is missing on this way. Where it shows most, a plant gets a stand-in: beyond 20 to 25 m, blades and leaves seen from behind turn their normal over, and one that then looks down got 30% of the light of the sky and nothing else, so it was nearly black. `from_ground` in `raster_light.slang` adds what a sunlit meadow throws up. It counts only for things with `wind` and for distant trees, only outdoors, and does not ask whether the ground below lies in shadow. In a test with trees and grass, the darkest quarter of the distant grass went from (41, 56, 44) to (60, 79, 40), with rays it is (58, 83, 32).

These shaders write `#define RASTER` before their first `#include`. In files that both ways share it leaves out what needs rays or images that this way does not fill. Missing so far: remembered light.

#### Sky, fog and clouds without rays

The tables of the air, the noise and the light of the sky come from the same shaders as on the full way, `air_tables.slang`, `cloud_noise.slang` and `air_ambient.slang`. The clouds and the fog are the same functions, but computed where they cost less:

- **Clouds are a dome.** `raster_clouds.slang` paints them into a map of 512² that covers the sky. Each frame paints one of 64 tiles. A finished dome is blended in while the next one is being painted, so the clouds you see are a few seconds old at 30 frames per second. Wind and a moving camera shift the finished domes, so they do not stand still. A jump of the camera by more than 3 km or a sudden change of weather or light paints all of it at once. `raster/turn.rs` keeps track.
- **So all clouds are behind everything.** A mountain does not stand in a cloud, and a camera inside one sees it as a sky, not around its own hands. The fog banks of `[weather]` lie in the fog grid near the camera and are a plain layer beyond it.
- **The shadow of the clouds** is the same map as on the full way, 16 of its 256 rows per frame.
- **Fog is summed up once.** One step computes a grid of up to 96 × 54 × 48 cells, without a memory for the last frame. Every cell looks at four places of the shadow maps, so that closed rooms stay clear of sunlight in the air and wide openings throw beams. The beams are as coarse as the cells, and lamps do not light the fog.

What sky, clouds and fog should cost on an Intel HD 620 inside 896 × 504 is an estimate from the number of calculations: about 1 ms per frame. Nobody has measured it.

#### Small shadows without rays

`raster_near.slang` lets things stand on the ground. For every second pixel in both directions it follows two lines through the depth image to both sides, 16 looks in all, and measures how much of the sky the neighbourhood leaves free (Jimenez et al. 2016). It looks 0.8 m far, and from 27 m on 3% of the distance, so that houses seen from high above still darken the ground at their walls. The effect fades out between 180 and 300 m. Six more looks go towards the sun for the last centimetres that a shadow map is too coarse for, up to 60 m away. The pattern of the noise repeats every 4 × 4 pixels, and two smoothing steps over 4 pixels remove it, so it does not flicker and needs no memory. Each value carries the distance of its place in 16 bits. `raster_pixels.slang` takes the neighbours whose distance fits, so nothing bleeds over edges.

The openness dims the light of the sky and its reflection, never the sun or lamps. Bright surfaces are dimmed less, because they pass light on to each other. What is not in the picture casts nothing: a thing behind another one or beyond the edge. By the number of calculations it should take about 1 ms on an HD 620 inside 896 × 504. Nobody has measured it.

#### Reflections in the picture

A smooth surface, roughness below 0.4, or a puddle up to its rim looks for its reflection in the picture before it takes that of the sky map. `raster_mirror.slang` follows one ray in 16 steps through the depth image, narrows the hit down in four more and takes the colour from the last finished frame at the place where that spot was. So a reflection is one frame old and may itself contain reflections. It passes into the sky map where the ray leaves the picture, ends behind something or the surface gets rougher. What is outside the picture, behind things or seen only from its back is missing in the reflection. The first frame after a cut has only the sky.

It happens inside `raster shade`, only for such pixels and only if `graphics.reflections` is at least `medium`. With `low`, as in the preset `low` meant for an HD 620, smooth surfaces show the sky map alone.

#### Rain and snow without rays

Drops, flakes and splashes are the ones of the full way, `rain.slang`, and so are wet ground, puddles and snow on the land, `material_weather.slang`. What differs is how they learn what lies under a roof. The full way shoots rays from above. Here `shade/roof.rs` draws the scene as the rain sees it, with the pass of the shadows of the sun, into two maps of 1024²: 64 m wide for roofs and porches and 512 m wide for what is far away. The view is slanted like the rain, and the depth in such a map is the height of the place, so `roof.slang` gives the same answers on both ways.

| Rule | Why |
|---|---|
| A map stays until the camera leaves its middle, the rain slants differently, something below it changes or pages of a model arrive | Most frames draw none |
| It is looked at again every 12 frames, the far one every 120 | A door or a cart shelters after a fraction of a second |
| A thing with `shelter = false` is not in it. The rays of the full way do not see it either: the bit 32 is missing in its mask | It is there for reflections or shadows and is no roof |
| Figures and glass are not in it | Figures carry their own wetness. Under a roof of glass it rains through, unlike on the full way |
| Nothing is drawn while it neither rains nor anything is wet | Dry games pay nothing |

Lamps do not light the drops yet. How many drops there are follows `graphics.weather`: half of them in the preset `low`. The estimate for rain at that setting on an HD 620 is 0.5 ms per frame, plus one pass like a shadow map whenever a map is drawn. Nobody has measured it.

#### Water without rays

Lakes and rivers of `[[water]]` and of landscapes are drawn in two steps of the pass `raster water`:

1. **The surface** goes into two images of its own, `face` (direction, foam and which water it is) and `front` (depth). A lake is one piece of 10 × 10 squares. A river uses the rows of the full way with every sixth point across, and `raster/water/pieces.rs` leaves out more rows the farther a stretch is away, except where it falls.
2. **Colour and reflection** are painted over the finished picture, only inside the rectangle that holds all visible water. The first draw multiplies what lies below by the colour that the water swallows on its way, so shallow water shows the ground and deep water its own colour. The second adds the light inside the water, the reflection, the glitter of the sun and foam.

The waves do not come from the simulation of the full way. One tile is computed when the first water appears and then moves over the surface twice, in two sizes and directions, along the current in rivers. The reflection is the map of the sky. From `graphics.reflections` at `half` on, the picture of the frame before lies on top of it, as on wet ground. A camera below the surface sees everything through the colour of the water.

Missing so far: the swell of an open sea and water that runs, both stay level; waves around somebody who walks through; the ground shifted by refraction; light patterns on the ground; drops that rocks throw up in rapids; lamps on the water; shaders of a game for water. **Spray** rises where a river falls more than 1.5 m, from `medium` on, for the six nearest falls within 70 m. `light_spray.slang` keeps nothing between frames: where a drop or a wisp is follows from its number and the time. So it flies through rocks, unlike on the full way. It also lays a patch of foam on the water at the foot, where that is level. Nobody has measured it. Where a river falls or runs over a lake its edge is ragged and its foam thins out towards it (`rim` in `water/bed.rs`), between its banks both reach the edge.

Half a picture of water at `low` is estimated at 0.5 to 0.8 ms per frame on an HD 620. Nobody has measured it.

#### Decals and effects without rays

**Decals** are found in a table instead of a structure for rays. `decals/cells.rs` divides space into cubes of 2, 8, 32 and 128 m, puts every decal into the cubes it touches, of the size that fits it, and writes that as one list that is only made anew when a decal comes or goes. A point looks at four cubes at most. Among those that cover it, the eight newest count, as on the full way. Scenes without decals use the shader without them.

**Particles** are the ones of the full way, `effects.slang`, stepped, sorted and lit on the card. What rays answer there is answered here by `effect_plain.slang`:

| Question | Answer without rays |
|---|---|
| What does a spark hit? | Whatever the depth image shows on its way. What is not in the picture stops nothing |
| Does the sun reach it? | The shadow maps, looked up as for the fog |
| Which lamps reach it? | The first eight of its cell, with the shadow of the strongest |
| What colour is the dust of this ground? | That of the last picture at this place, without its light |
| Where does somebody burn? | At a point of the figure. On things that do not move their limbs, at a place that is seen |

**Fire** and the clouds of explosions are followed through their boxes in 18 steps at most, instead of 44 and 40. **Slashes** and other ribbons are the same.

**Light in the air** around a fire, a flash or an explosion is not gathered in the fog as on the full way, but reckoned for each lamp from the way of the eye past it, `light_shine.slang`. One look at the shadow of the lamp keeps it from shining through walls. The 6, 12 or 24 brightest lamps without a cone get it with `graphics.fog` at `medium`, `high` or `ultra`, none at `low`. How far it reaches follows from the density of the fog, so lamps in clear air cost next to nothing.

**Smoke that fills the picture** has an upper limit. `fx_count` splits the picture into 8 × 5 fields and adds up how many layers of puffs and flames lie on each. If all of them together are more than 14, 20 or 32 pictures full with `graphics.smoke` at `low`, `medium` or `high`, `effect_thin.slang` draws only a share of the puffs in the deepest fields and makes them a little denser. What shallow fields leave over goes to the deep ones, so a cloud far away loses nothing. Shallow fields keep all their puffs, so thin places stay as they are and only deep stacks lose puffs. A puff that lies on several fields takes the mean of them. It counts by what is seen of it, so the faint ones right before the camera go first and the thick ones stay. Which of two equal ones goes depends on a number that each puff keeps, and it fades in or out over a quarter of a second. `ultra` has no limit. At `low` each puff also computes one noise instead of four. Measured on an Arc A750 that plays a UHD, 1366×768, seven smoke grenades right before the camera, 240 frames, mean and longest: drawing took 1.09 and 2.08 ms at `low` without the limit and 0.19 and 0.23 ms with it, at `high` 2.06 and 3.86 against 0.93 and 1.15 ms. Moving and lighting the puffs takes another 0.14 ms at every quality. That was before shallow fields passed on what they leave over, so it can be somewhat more now, never above the limit. A real UHD is slower, nobody has measured by how much.

Smoke that is computed and flows around walls (`[flow]` of an effect) is not there: such effects show their particles and volumes, as with `graphics.smoke` at `off`. Missing are also dust in the light, and shaders of a game for particles, ribbons and decals. Of the [`[[screen]]` steps](shaders.md) of a game only those with `at = "after"` run there, and no `[[compute]]`. A few hundred particles that do not fill the picture are estimated at 0.3 ms per frame on an HD 620, a cloud of smoke in front of the whole camera at 1 to 2 ms at `low`. Nobody has measured either.

#### Shadows of the sun

`frame/shade/` draws the scene as the sun sees it, into three square maps around the camera on a weak card and four on others (`Grade` in `cascades.rs`). Each map reaches further than the one before and is coarser. `sun_shadow.slang` reads them with `sun_shadow(f, p, n, px)`: any shader may call it that has the `Frame`. Beyond the last map, sunlight ends only at the [houses and caves](scene-format.md#indoor-houses-and-caves) of a scene.

| Rule | Why |
|---|---|
| The maps lie around the camera, not around what it sees | Turning the camera draws nothing anew |
| Only the finest one moves forward by its own reach when the camera looks down by more than 27 to 49 degrees (`heart` in `cascades.rs`) | Seen from 14 m above, it would otherwise hang in the air, and the shadow of the hero would be four times as coarse and half washed out |
| A map stands still until the camera leaves its margin, and moves by whole texels | Edges do not crawl |
| Each map has two images, one for what stands still, one for what moves. The shader takes the higher of both | What stands still is drawn once. `memory.rs` knows which things are in the image and has it drawn again when one is gone or has come to rest |
| A tile of a landscape that becomes finer or coarser may wait before its map is drawn again: 60 frames in the finest map, twice as long in each map after it (`GROWN`) | Nothing moves when tiles change, so the old image still fits. On a walk through a wood 162 of 900 frames drew a whole map anew, most of them only for that |
| At most one image of still things per frame, the far maps take turns with what moves | No frame has to pay for all |
| Pictures without a running game draw everything anew each time | The same picture every time |

The choice of clusters is that of the picture, with one difference: the error of a level of detail is measured in texels of the map, not in pixels. All maps go through one pass, a cluster remembers in four bits which map it is for. It asks for missing pages like the picture does and before it, so `reset` of the picture is left out in such a frame. The farther a thing stands from everything a map covers, the coarser it may be: its shadow is blurred there anyway, by the size of the sun (`spread` of a sight). When a map takes more triangles than its card has time for, `keep_to_the_budget` makes its levels coarser. When a list on the card was full, some clusters are missing, and by chance others in every run. Such a map gets coarser as well and is drawn again at once, in pictures without a running game too. `skald shot` prints how full the lists were.

Weak cards smooth each shadow over six by six texels, so that an edge that runs almost along the texels shows no steps. They read the corners and the middle first, and the rest only where those disagree. In the finest map they look at five spots around the place before that, as near a lamp: where a crown 20 m away hides the sun, six looks spread as wide as its blurred edge, because hard edges of single twigs make every wall look dirty. Calculated for 5200 leaves at 25 m, the mean error against 64 rays falls from 0.16 to 0.06, for 20% more looks in the shadow of leaves and none in the open. Others look for what throws the shadow and make the edge wider with its distance, by the size of the sun.

#### Shadows of a wood

Trees from a `[[scatter]]` or a biome are too many for the choice of clusters, so each of them is one card in the maps of the sun (`frame/shade/wood.rs`, `raster_wood.slang`). The card faces the sun and shows the [picture](#pictures-of-distant-trees) of the tree that was taken from about there. Its shape gives the depth inside the crown, so the light sinks into a tree instead of ending at a wall. Near trees need their pictures too, which is why on this way a tree that casts shadows gets them even if none stands far away.

| Rule | Why |
|---|---|
| Cards lie only in the image of what stands still, and do not sway | The wood is drawn with the map, not in every frame |
| `fields/tall.rs` gives each block of 64 trees a stamp. When the sum of the stamps within a map is another one than when it was drawn, the map is drawn anew, one per frame, each at most once per second | New ground arrives while you walk |
| They are drawn after the pictures of the trees are taken | A single picture has its shadows at once |
| A card moves the shadow back by 2% of the width of its tree | The leaves you see are not those of the picture, and would darken each other |

A shadow is as fine as the picture: 80 texels for a whole tree, about 12 cm for one 10 m high. One map holds up to 16384 trees. Within the last map a distant tree takes its shadow from there, beyond it still darkens its own lower part.

### Lamps without rays

Both ways share the grid of the lamps and its format, not how it is filled. With rays a full cell draws lots, and the denoiser removes the noise. A lamp that would win more than one lot is in for certain and counts exactly, and only the others draw for the places left: otherwise one strong projector would win nearly every lot, and a hundred candles beside it would share the few left over. Without rays there is no denoiser: `raster_lamp_grid.slang` keeps the strongest lamps of a full cell, 32 in the finest level. The grid is filled again only when a lamp has changed or the camera has gone two metres further (`Store::moved`).

`raster_lamps.slang` adds up all lamps of a cell for each pixel. A point or a spot is one direction. A surface, a tube or a glowing model close by is four points of it for the light, further away one. Its highlight comes from the point next to the mirrored view. Skin and hair have formulas of their own, which ask `s.spec` how much of the light arrives. The faces of visible lamps are looked up for each pixel, at most twelve of them, the largest first.

The lamps that shine brightest at the camera get shadow maps, 4 on a weak card and 24 on others (`Lamps` in `cascades.rs`). A narrow cone is one map, everything else a cube of up to six, turned like the lamp. Every map is an image of its own. They go through the same pass as the maps of the sun, which has room for 16 maps per frame, so one or two new lamps are drawn per frame and the others wait for their turn. After that every side of the cube is on its own: it is drawn again only when something in its direction moves, comes or goes, or when the lamp has moved by more than 15% of its radius. `LampShadows::due` compares the sum of the stamps of all things there. Each side remembers from where it was drawn, so the shadows of a trembling flame fit although nobody draws them anew. Sides on which something moves are drawn in every frame: drawn in every second one, the shadow of somebody who walks past the lamp jumps. A figure right beside the lamp is on all six. Of the others a weak card draws up to three per frame, and none waits for long. Nothing closer than `gap` or 1.2 times the radius casts a shadow, as with rays, and nothing inside a glowing model. A bar narrower than the lamp and right beside it, such as the case of a tube or a chain, casts none either (`Look::wider_than`): it would only leave half a shadow, and a map knows no halves. A lamp without a map shines without a shadow.

Near a wide lamp a shadow is mostly half a shadow: a stone 0.8 m from a flame of 0.16 m radius has an edge that reaches 0.1 m to both sides half a metre behind it. `half_shadow` in `lamp_shadow.slang` looks around the place at five spots, takes the mean depth of what stands in the way, and makes the edge as wide as the radius of the lamp asks for, with eight more looks turned by the noise of the pixel. All five agree nearly everywhere, and then it is over. It looks up to 16 texels far, so the map of a lamp wider than 0.08 m keeps that much room at its borders. Where the search would stay within 2.5 texels, for small or distant lamps, the edge is the even one of the sun. Recalculated for a ring of ten stones around a fire, the mean error against 64 rays to the flame falls from 0.113 to 0.056.

### Characters

Skinning uses dual quaternions with four weights per vertex and up to 256 joints. A compute shader writes the deformed vertices, and the G-buffer pass and the ray tracing structures read the same result. A distant character deforms only the vertices its current level of detail needs. Up to six characters within about 11 m use their detailed ray tracing mesh, the rest a coarse one that is updated less often the further away they are. Rays leave a character by as much as its ray tracing mesh may be off, by at most 5 mm up close, so that no part of it lies in its own shadow. When a character has loose hair and together they would be too much for rays, the hair gets at most half as many triangles of its own, so that skin and clothes keep all of theirs.

## Light

There are no shadow maps and no reflection probes. The only screen-space effect is a short march for contact shadows of lamps. For every pixel of the internal resolution the lighting pass traces:

- one ray towards a random point on the sun's (or moon's) disc, up to 300 m, for soft shadows
- one ray towards one [lamp](lights.md), chosen as described below
- one ray in a random direction, up to 60 m, for indirect light
- one ray for reflections, up to 80 m (`reflection_reach` of the quality), on surfaces with a roughness below 0.62

Where a ray hits something that was visible in the last frame, that frame's finished colour is reused, without looking up the mesh or the material. Light bounces further with every frame at the cost of a single ray. Other hit points read the [remembered light](#remembered-light), except in sharp mirrors, where they are lit on the spot by the sun and one lamp, so that shadows keep their edges.

Which lamp gets the ray decides how noisy the picture is. Two steps find it:

1. **Light grid.** Four nested cubes of 16³ cells surround the camera, with cells of 2, 8, 32 and 128 m. A compute shader fills them from coarse to fine with the lamps that reach each cell. If too many do, the list becomes a fair sample in which every entry counts for several.
2. **Reservoirs (ReSTIR DI).** If at most twelve lamps reach a cell, a pixel weighs all of them by the light they would bring without shadows. Otherwise it draws eight, and compares them with the lamp that won at the same place in the last frame. Then it asks two neighbouring pixels for their winners. Each candidate counts by how likely both would have been to pick it, so the result stays true on average. Two lamps that were last found to be hidden are remembered per pixel and drawn less often.

Glowing surfaces work the same way, with a random point on the surface. Smooth materials take their highlight from the reflection ray instead, which sees the surface with its picture. A few steps through the depth picture add shadows of details that the ray tracing mesh does not have.

The result is noisy. The denoiser keeps diffuse, specular and sun light apart, reuses up to 40 earlier frames for each pixel and then smooths four times with growing distance, respecting depth and normals. Whether two neighbours stand in the same light is judged by a short running mean of their surroundings and by how much the rays scatter there, not by a single ray. Otherwise the many rays that miss a small window would outvote the few that hit it, and the room would turn out too dark.

Fog is traced as well: every cell of the fog volume casts one shadow ray towards the sun and one towards a lamp from the light grid, which gives visible shafts behind trees and walls and in front of every window. The cells keep about 16 frames of history, less where a lamp moves or flickers. Fire is a looped volume that is marched in the composite pass and emits a real light.

The image is rendered with a jittered camera, and the upscaler collects these samples over time into the output resolution. It clips history against the current neighbourhood to prevent ghosting, compares with the old depth to notice what has just come into view, and remembers lines thinner than a pixel so that wires and grass do not blink. Particles, water and reflections mark where the past cannot be trusted. Bloom, exposure and colour follow.

Local exposure works like a photographer who merges three shots of one scene. In quarter resolution the picture is developed three times, normally, darker and brighter. For each place a weight says which of the three is exposed best. Laplacian pyramids join them without seams. What reaches the full picture is not the small result but a straight line per place that maps brightness to brightness (guided filter), so edges against the sky stay free of halos. White balance, tone ranges, the AgX tone curve, curves and `.cube` table are baked into one table of 48³ colours, only when a value has changed.

Depth of field gathers in half resolution, separately for what lies in front of the focus and behind it. A sample contributes where its own disc reaches, with its real brightness, so a small light becomes a clear disc. What is in front covers by area and lets a sharp background through at its rim.

### Remembered light

This part is new and off by default: `skald set quality.cache true` turns it on. Without it the light of the open sky falls on water, spray and fog as if nothing stood in its way, except in a box of `[[indoor]]`. A waterfall in a deep gorge is therefore darker with it, like the rocks beside it.

It follows a torch that is lit or put out to 95 percent within 0.2 seconds. After a door closes the last daylight takes about a second to fade from the walls. When the sun or the sky jumps, for example because a script turns the clock, everything remembered counts less for about half a second.

What the camera does not see has light too, and it must not change when the camera turns away and back. Two stores hold it, both fixed to the world and not to the picture:

1. **Light cache.** A hash table with room for half a million pieces of surface. The key is the place, the side the surface faces and whether it lies [indoors](scene-format.md#indoor-houses-and-caves), so a wall does not take light from its other side. A cell is 25 cm wide near the camera and doubles with distance. A ray of the picture that asks for a cell creates it and keeps it alive. Up to 16384 cells per frame get new light: one ray to the sun, one to a lamp from the light grid, one into the surroundings, which reads the cache or the field at its end. Light therefore travels one bounce further with every frame. A cell averages about 30 measurements, but only a few when its lamp flickers or moves. Cells nobody asked for within 600 frames make room, and before that their old light counts less the longer nobody asked, so a fire that went out behind the camera is dark soon after it turns back.
2. **Light field.** Five nested boxes of 24 × 16 × 24 probes around the camera with a spacing of 1 to 16 m. Each probe stores the mean light and its main direction. One box is renewed per frame with four rays per probe. After a cut every box that lies somewhere else now is measured at once, with three times the rays. Everything that floats asks here: fog, rain, spray, particles, foam, water. Probes inside rock do not count, and inside a box of `[[indoor]]` only probes within the same box do, so thin walls keep the daylight out.

Shaders do not read either directly. They call `ambient_at`, `ambient_mean` or `ambient_fog` in `shaders/ambient.slang`, which also work when both are off. Both together take 18 MB for each camera of a split screen, freed when the camera is no longer drawn. The debug views 11 to 13 of [`skald look`](cli.md#views) show them.

## Sky and weather

Only in scenes with [`[sky]` or `[weather]`](weather.md). The other scenes run the same shaders with these parts switched off.

| Pass | What happens |
|---|---|
| `air` | Three small tables after Hillaire (2020): how much light the air lets through, light scattered many times, and the sky as seen from the camera. The sky map for reflections and ambient light is painted from them. |
| `cloud maps` | Shadow of the clouds on the land, 256² over 16 km, and the clouds all around for reflections and ambient light. The noise cubes are calculated once. Not while the weather has no clouds. |
| `shelter` | Two maps of what lies above every spot, traced along the falling rain against everything but characters: 64 m finely around the camera, 512 m coarsely. A part of them is renewed in each frame. |
| `clouds` | Rays through the cloud layer in a quarter of the output size, each with another offset, collected over time into half of the output. Depth goes along, so mountains stand in clouds and the camera can fly through. |
| `far air` | The air between camera and surface |
| `stars` | 120 real bright stars at their places, 9,000 invented fainter ones |

Rain, hail, snow and sand exist only in the shader that draws them: the place of a drop is a function of its number, the wind and the time. Nothing is stored or simulated, and the sheltering map ends its path at the roof. Splashes, rings in puddles and drips from edges use the same map.

## Snow

Snow is part of every material rather than a texture. A shader decides per pixel how much lies there from four things: the direction of the surface, noise, how sheltered the spot is, and the snow amounts of the scene, the entity and the material. Vertex colours can force snow or keep a spot free, for example under a roof.

Footsteps, falls and blade tips press stamps into the trail map. The terrain shader reads it, moves the vertices down and shows packed snow in the track. Tracks fill up again while it snows.

On a landscape the snow of `[weather]` is a program of its own, `resolve_land_snow`, and so is the one with the shaders of the game. A picture without snow runs the other one, which holds nothing of it. When the first flakes fall the program with snow is made beside the running game, and the land gets white as soon as it is there. `frame/land_steps.rs`

## Terrain

Terrain is an ordinary mesh that goes through the same cluster pipeline, drawn with a material whose `special` is `terrain`. It mixes fresh snow, packed snow, one ground layer and rock on steep slopes, controlled by vertex colours, and can stand out as real geometry through [`relief`](scene-format.md#materials) or seem to through parallax mapping. Tracks press the mesh down only if its first material is called `terrain`. Beside the mesh there is a height map. Characters walk on it and on fixed colliders. A game without one has flat ground at height 0.

## Landscapes

A [landscape](land.md) has no mesh and no height map in a file. `skald-land` computes the height of any place from the text: first everything that needs the whole land at once (rain, rivers, lakes, moisture, light) on a grid of up to 4096 × 4096 points, which is kept in `cache/cooked`, then roads, cliffs and roughness for each place on its own. A grid of squares names the lines that can reach a place, so a land with a thousand roads asks only the few that are near. Characters, plants and pictures ask the same function and therefore agree.

For the picture, a tree of square tiles covers the land out to the horizon. Each has 57 × 57 vertices and a skirt, all share one set of clusters and indices, so a tile is only 100 KB of vertices in a slot of a large buffer. Threads of their own compute the tiles, and ray tracing gets a structure per tile, with a quarter of the triangles and the skirt. A vertex carries both its own place and the one it would have in the next coarser tile. The vertex shader moves between the two with the distance, so when four tiles become one nothing moves at all. What the ground is made of is decided per pixel in `land.slang`: up to eight materials by weights in the vertices, blended by their relief.

Plants are sown in cells by the same rules on every computer. The rings of cells around the camera hold small plants close by and trees far away. Nothing of it is stored; a plant is known by its kind and its place in the grid, which is all a saved game has to remember.

## Streaming

At the start everything that can go side by side does: files, skies and the world are read and built while the window and the graphics card are still opening, shaders while models and textures arrive. Textures come at 512 × 512 first and become finer as long as something else is not ready. The log says how long each part was waited for (`Loaded after …`) and when the game begins. A few more lines come only when something is slow: which part of reading the files took long, what a large landscape spent its time on, how long the files of the models were opened, and how many zones came at once after a jump. From one second on, each of these has a line of its own with its parts, also when the scene changes later: building the world (`The world of scene … was built in …`), beginning its script (`Scene … began in …`), plants and ground around the camera (`The land around was made in …`) and everything before a picture is drawn (`A picture of scene … was prepared in …`). `What the ground took: …` follows the line about the ground and tells the processor, the graphics card and the driver apart: a computer that is busy with something else can hold its threads up, although they have normal priority while a picture waits for them. The line about the zones often comes twice at a start, once for the camera of the scene and once for the place where a script puts it. Give `[camera]` that place, and the first ones are not built for nothing.

What a start has to know of every model, such as its size and its materials, is kept in `heads.index` in the folder of prepared files of the game. The next start opens only the files of models that have changed. The file can be deleted at any time, a finished game does not need it.

Meshes are streamed in [pages](#pages). While the game runs, one more thread fetches new models and textures, one at a time and in pieces of at most 8 MB per frame. The game only hooks in what is complete. Texture files store each mip separately, so a coarse version costs only its own bytes. Every twelve frames the engine has looked at all things once and knows for each texture set how many texels can be seen. Sets that are too coarse are fetched again, the worst first, sets that have been finer than necessary for six seconds are replaced by smaller ones.

[Zones](scene-format.md#zone-parts-of-a-large-world) and prepared scenes are built on threads of their own. A zone enters the world a fixed number of frames after it was called, 200 things per frame, so that a recording plays the same way every time. When the camera jumps, the game waits for the zones around it. Several are then built at the same time, and they enter in the order of the scene file.

A seamless scene change moves the coordinates of everything that lasts from frame to frame: camera history, snow tracks, waves, cloth, footprints, particles. The shaders subtract the sum of these moves before they sample world-space textures and noise.

## The simulation

One simulation step runs in this order: waiting script coroutines, the script's `tick`, children of what the script moved, ways and avoidance, moved platforms with whoever stands on them, characters with movement and animation, loose bodies, attached objects, blade hits, particles. Then the events of that step are delivered to the script and its `draw` builds the interface.

In a window a step is as long as a frame, averaged over the last four and limited to 1/20 s. Without a window, and in tests, bots and pictures, it is exactly 1/60 s.

Walking characters are not physics bodies. They are capsules that slide along colliders and push each other apart. A ray under the feet finds the ground, terrain or collider, and the capsule begins above the height of a step. Without a collider nearby all of this costs one lookup in the height map. Feet are placed on colliders only within 45 m of the camera, further away they follow the plane the character stands on. Physics handles loose bodies, rays and static colliders. The terrain becomes a collider in tiles of 30 m, wherever a loose body is.

A scene with [`sim`](simulation.md) runs a second world beside the entities, in the crate `skald-sim`: tables with one array per field. Rules are translated into small programs that work on blocks of 256 rows on all cores. What they add, spawn and give is collected per block and applied in the order of the rows, and random numbers are a function of seed, step, rule and row. So the result does not depend on the number of cores. People and carts of a town do nothing between two events: a timer wheel wakes them, and their place on the street is computed from the time of departure when somebody asks for it, for the picture for example. Streets, yards and overlays are painted onto the terrain by its shader, from a grid that stores for each point the nearest street and the distance to its edge.

The navigation mesh is built from the same colliders and height maps, in tiles of 16 m: solid things become columns of cells, cells a body fits on become areas, areas become polygons. Tiles are stored under a hash of everything they were made of. While the game runs, changed tiles are rebuilt on other threads and put in a fixed number of frames later, so that a recording gives the same result on every machine. For the same reason all budgets count work, not time: at most 3,000 polygons are searched per frame, the rest of the requests wait. A [mesh that travels](ai.md#a-mesh-that-travels) has no rectangle: a place in its list goes to another tile only after eight further changes, so that nobody who still holds the number of an old polygon ever means a new one. Beyond it a character follows a graph of the landscape with one node per 32 m, whose edges know slope, water and bridges. See [Characters that think](ai.md).

Animation clips describe where hands, feet, hips and blade are. The engine solves arms and legs with inverse kinematics, puts feet on the ground, and adds walking, breathing, leaning, looking and hit reactions procedurally. Cloaks and skirts are cloth simulations on bone chains, or on the triangles of the model if it is listed in `fabrics.toml`. When a character falls, a body per limb takes over, and motors in the joints pull towards the animation. See [Physics](physics.md) and [Animation](animation.md).

Most of the tens of thousands of entities of a scene are plants and stones that never change. So `world.entities` keeps three bytes beside each of them: two for what it is (a character, a loose body, a light, named, something to climb), and whether it was touched in this frame or the last, one for its place in the [tree](#the-tree-of-objects). A loop asks for what it needs and only visits that, everything else costs a glance at these bytes:

```rust
for e in w.entities.of(CHAR) { … }                 // or LOOSE | SHINES, several at once
let mut k = 0;
while let Some(i) = w.entities.next(k, CHAR) {     // when the loop changes the world meanwhile
    k = i + 1;
    w.entities[i].pos.y += 1.0;                    // changing one marks it
}
```

`entities[i]` for writing and `iter_mut()` set the mark, so `iter_mut()` over all makes everything count as moved: it belongs into rare events, not into a frame. Previous positions for motion blur, ground effects and the snapshots of [rollback](#playing-together) all read these marks. Reading must not set them: a script field reads through `get`, never through `get_mut`.

### The tree of objects

`world.tree` knows which object is below which. It lies in one list in depth-first order, so everything below an object stands right behind it in one stretch, however deep it goes. Whoever writes to an object that has a parent or children marks it. `settle` collects these marks, sorts them by their place in the list and goes through each stretch once, from the front to the back:

- What rests is not visited. Of 50,000 objects in 6,250 cars, one car that moves costs its 8 objects.
- The place of a child is always calculated from its parent and its own `local` place, never from its last place in the world. So nothing drifts, and the same moves give the same bits on every machine.
- If the parent of an object changes, only the tree it now belongs to is laid out again, at the end of the list. The gap closes when gaps take up half of the list.
- On the way down the pass also carries whether something above is switched off or invisible. `is_drawn()` of an entity answers for all its parents, pictures and lamps ask it.

An object below `Root` follows its parent unless it moves by itself, as a figure or a loose body does. Then its `local` place follows it instead. `Hand` and `Bone` follow the pose of a figure, and `Fixed` takes along everything, that is what `e:attach` without a bone does. `place_object` puts an object somewhere in the world and `place_now` reads where it is, both also between two passes. `let_go` takes it out of its parent and leaves it where it is.

## Playing together

[Networking](networking.md) sits around the simulation, in `skald-core/src/net/`, and does nothing until a script asks for `skald/net`. There are two models.

**The server decides.** Clients send every press with the length of its step. The server runs `net.move` for each press and sends snapshots: for every shared entity the changes since the last snapshot that this client has confirmed, in as few bits as `net.toml` allows. A budget per client is filled in order of priority, and what does not fit gains priority for the next time, so everything arrives eventually. The client computes its own figure ahead, repeats the unconfirmed presses after every correction, and shows the others between two snapshots, a little in the past. `net.rewind` puts figures back to what a player saw. A [simulation](simulation.md#several-players) takes another way: `skald_sim::share` writes down which rows of its tables changed and sends the most urgent ones over the reliable stream, five times a second, and a client puts them into its own tables and only runs the clock.

**Rollback.** Everybody computes everything from the same input. While input of others is guessed, a snapshot is kept every three steps: of the scene only what differs from its beginning, of the scripts all tables and captured variables that can be reached. When a guess was wrong, the nearest snapshot before it comes back and the steps are computed again without sound and particles.

Below both, `skald-net` turns messages into packets. It has no threads and no clock: it is given packets and the time, and says what to send. That is why the tests can put it behind a simulated line with loss, delay and changed order, and get the same result every time.

## Work on the processor

Three things in `skald-work` are meant for every part of the engine.

**Measuring.** `part!("physics")` measures the rest of the block it stands in. Parts nest, the same name twice in one parent adds up, and `skald perf cpu`, `skald test`, `--bench` and the search for hitches all read them. On a thread that nobody watches it is one comparison. While `skald perf cores` records, every part is also written down with its beginning, end and core (`skald_work::lanes`), and so is every piece a helper computes. A thread that nobody watches can write its own: `lanes::note_since("cooking", begun)`. A part whose name begins with `wait` counts as waiting.

```rust
use skald_work::part;

part!("poses");              // until the end of this block
let _other = skald_work::enter("faces");   // the same with a value, ends with drop
```

**Spreading.** `rayon` is right for loading, where a job takes milliseconds. Within a frame a job takes microseconds, and a thread that waits for others must not pick up a piece of loading meanwhile. For that there is a small pool of its own, at most seven helpers that stay awake for a moment after each job:

```rust
skald_work::each(len, grain, |k| …);                   // f(k) for all k, `grain` at a time
skald_work::each_with(&mut characters, 1, |k, c| …);   // each gets its own thing, mutably
let (a, b) = skald_work::join(|| …, || …);             // both at the same time
let list = skald_work::gather(len, grain, |range, out| …); // each piece appends to its own list, joined in order
```

All of them return when everything is done, may borrow from the caller, and compute on the calling thread too. Rules that keep the same recording giving the same result: what happens to one thing depends only on that thing and on what nobody changes meanwhile. No random numbers, no sums over all in the order of arrival. Collect results by number and add them up afterwards. Never hold a lock while calling one of them. `skald test` plays each bot on one core, there they run one after the other: a bot and a window must agree anyway.

**Lending.** `Lent<T>` holds something that another thread may work with for a while. The renderer sits in one: `lend(f)` starts `f` with it on a thread of its own, and whoever touches it before `f` is done waits, without any further code. So every command and every change to the renderer stays correct, and only the usual path, where nobody needs it during the step, gains time. That is how [drawing beside the game](performance.md#drawing-beside-the-game) works: the view of the world is collected first, it owns everything it shows, then the game goes on.

## Settings of the player

Options are data. `crates/skald-ui/src/settings/options/*.toml` describes every option with its label, range, cost and its value in each of the five presets, and a game adds its own in the same form. The menu, `skald settings`, the script API and the file on disk all read this one list. An option without a line there does not exist. A scene lays its own values over those five (`settings/scene.rs`). They live in the world of that scene and not in what the player saved, so they are gone with it.

`skald-core` stores values and knows nothing about what they do. Once per frame the engine compares a counter, and only if something changed it translates the values: `skald-render/src/quality` turns them into one `Quality` structure with ray patterns, volume sizes and factors, the sound layer into bus volumes, the window into its mode and size. The shaders for sparse ray patterns are compiled while loading like all others, everything else is a number in the frame's constants. Large images that change their size are created on another thread, and the old ones are destroyed as soon as the card no longer uses them.

Input goes through named actions. Keys and buttons press actions, recordings contain only the actions, so a replay does not depend on how the player arranged the keys. The settings that change the course of a game are stored in the recording as well, and a change during the game is an event in it.

[Recorded motion](motion.md) runs next to it on one common human skeleton of 23 bones. A character that uses it has a base (`PoseSource` in `anim/motion/source.rs`: motion matching, a blend space, one recording, or something written in Rust), on top of it the clip that a script plays, then overlays for parts of the body. Clips of poses are solved as always and read back as bones, so both can lie above or below each other. A change is a cut, and the difference fades out in a critically damped curve. Then feet are locked to the ground and hands to their targets. The result only depends on the inputs and the step, so recordings stay valid. A character without recorded motion takes the old path and pays nothing.

## Hot reload

Dev mode records all input since the game started. What happens on a save depends on the file:

| Changed file | Effect |
|---|---|
| Shader | Compile what includes it beside the running game, then replace the pipelines. See below |
| `materials.toml` | New material table |
| `anims/*.toml` | Replace clips in place, the game carries on |
| Model, texture | Cook on a background thread, then swap |
| Sound | Reload |
| `[env]` in the file of the scene, if no script has read or written the values that changed and `skald set` has tried nothing outside `env` | Take the new values into the running world, the game carries on. What a script has written to other values of `world.env` stays |
| `[sky]`, and `pos`, `rot`, `scale`, `tint`, `glow`, `snow`, `dirt`, `light`, `fire` and `mist` of a thing that is there already, in the file of the scene or in its folder | Take the new values into the running world, the game carries on, unless one of the reasons below speaks against it |
| `biomes/*.toml`, if the scene has no `[nav]` and no `sim` and no script has asked for `world:plants` | Let the new plants grow on the same ground, the game carries on |
| Numbers in the `material` of a `[[ground]]` in the land of the scene, such as `tint` or `rough` | New material table, the land stays as it is and the game carries on |
| Everything else in the game folder | Rebuild the world and replay the input recorded since the last scene change, up to the same moment |

**A value goes into the running world only if the result is the same as after a new start.** Otherwise the world is made again, and the log says why. Reasons are: a script has ever got hold of the thing, or has read or written `world.sky`. The thing is not as the scene has put it, has components, is a character or a car, or is kept in saved games. Characters have looked around by the light of the scene, or something in it can burn. And for a new place: the thing is solid, hangs on another one or carries one, plants grow on it, or a script has asked `world:near` for names. With a new hour the ground stays as wet as it is and dries in the new sun, going back in time computes it anew. Snow, cars and a script that reads `world.weather` need a new world for that. `world/edit/things.rs` and `world/edit/env.rs`.

**Every reload leaves one line in the log.** It begins with `Reloaded:` and names the files, the time of each step, why the world was made again, how long the processor worked and the graphics card was waited for, and how much memory was free. If most of the time was neither work nor the card, it says that Skald waited for the computer.

**Nobody waits for the pictures of `skald change` except `skald change`.** After a change of scenes, scripts, prefabs or `materials.toml` the new state is shown at once. The old world, or the old values, are kept until the next change, and the command takes both pictures from them. If the game has gone on meanwhile, it is played again up to the moment of the change for these pictures, and then goes on where it was. Where the old state cannot be kept, the picture before is taken first: shaders, models, textures, movements, landscapes, and everything while less than 2 GB of memory are free. `dev/photos.rs`

**New shaders are made beside the running game.** The graphics driver may need minutes for one program. Meanwhile the old programs, materials and world stay, and every command is answered. Everything that was saved with the shader and needs it is held back and goes in at once when all programs are there: shaders, `materials.toml` and what follows them. If only shaders are held back, scenes, scripts and sounds still go in at once. A file saved again replaces the programs nobody needs any more. `skald change` waits up to 45 seconds and then says under `waiting` which programs are missing. `skald perf` waits up to 90 seconds, because the times of the old shader help nobody. It and `look` also give a file saved just before 50 milliseconds to be noticed. All other answers carry `waiting` too, so that nobody takes the old picture for the new one. `Renderer::look_ahead` makes the programs, `dev/hold.rs` holds the files back.

What `skald eval` ran is played again as well. What `skald set` tried is not: a saved file wins over it (`Replay::tried` marks such a line, `Replay::drop_tried` empties it when files were saved). Going back in time, recordings and the reload after a model has been cooked keep it.

The replay may take up to five seconds of computing time. If it takes longer, the scene starts from the beginning, and as long as there are more than twice as many frames as were possible then, the next change does not try it again. If a file has an error, the last working state keeps running.

## Sound

The game decides in every frame what is heard and how: `skald-core/src/audio` keeps a list of all sounds, sorts them by loudness and priority, and lets only the most important ones become voices. The rest keep their place in time and cost nothing but a counter. `skald-core/src/acoustics` follows rays through the colliders and derives the room, echoes and obstacles from them.

The mixer runs on the thread of the sound device in blocks of at most 256 samples. It gets changes through a ring buffer, allocates nothing and waits for nobody. Files are unpacked on another thread. Every voice has a filter of three bands for obstacles and air, a delay for its distance, and up to six echoes. All voices share three halls (networks of 16 delay lines with their own decay for three bands), of which two fade into each other while the listener changes rooms.

Films, tests and `skald listen` run the same mixer without a device, step by step with the game.

## Assets and formats

Source files are looked up in the game folder, then in `cache/art`, then in `assets`. Cooked files are in `cache/cooked/<game>` if they come from the game folder, otherwise in `cache/cooked`. A cooked file is reused as long as the format version, size and modification time of its source match. When an update changes the rules for models, `skald build` and whatever draws a model cook it once more. `skald check` reads only names and sizes and is content with the older one.

### `.skraw`: source mesh

A simple format for generators. `art/skraw.py` writes it from numpy arrays, `skald import` from models of other programs. All numbers are little-endian.

| Part | Type |
|---|---|
| Magic | `SKRW` |
| Header length | `u32` |
| Header | JSON: `verts`, `tris`, `materials`, `bones`, `skinned`, and optionally `tangents` and `morphs` |
| Positions, normals | `f32 × 3` per vertex each |
| UV | `f32 × 2` per vertex |
| Colour | `u8 × 4` per vertex |
| Joints, weights | `u8 × 4` per vertex each, only if `skinned` |
| Indices | `u32 × 3` per triangle |
| Material index | `u32` per triangle |
| Tangents | `f32 × 4` per vertex, only if `tangents` is true: direction, and ±1 for the handedness |
| Points of the morph targets | `u32` per vertex, only with `morphs`: which point it belongs to, 0xffffffff = never moves. Vertices that differ only in UV or normal share one. |
| For each morph target | `u32` per entry: the point. Then `f32 × 3` per entry: shift. Then `f32 × 3` per entry: change of the normal |

`tangents` is false if it is missing. The cooker then computes tangents from the UVs. The import stores them, so that normal maps from other tools look as intended.

`morphs` is a list of `{ name, count }`, `count` being the number of entries.

A bone is `{ name, parent, pos, rot }` relative to its parent, `rot` being a quaternion in x, y, z, w order. Parents come before their children. Coordinates are metres, right-handed, y up; characters face −z.

The colour channels have fixed meanings:

| Channel | Meaning |
|---|---|
| R | Ambient occlusion. It also takes away direct light where that arrives at a flat angle: with the sun 25° above level ground, nothing of it is left below 0.45. For a darker colour use B or a tint |
| G | Snow. 5–255 forces snow, 0–4 means sheltered and keeps the spot free. On terrain: ground layer `b`. |
| B | Random variation. On terrain: packed snow. |
| A | Mask of material layer `b`, or wind strength for plants. On terrain: glow of the ground layer. |

### `.skm`: cooked mesh

First a sum of the whole content, then a head that is read at once: description, the tree over the cluster groups, the coarse clusters that always stay in memory, and a table. Behind it lie the pages and the parts of the ray tracing mesh, each compressed with zstd on its own and read when it is needed. Characters keep their shared vertices and are loaded whole. Optional blocks with a name can follow, a reader ignores those it does not know.

### Textures: PNG to `.skt`

A texture set is a group of square or rectangular PNGs with power-of-two sizes in a `textures` folder, all the same size:

| File | Content |
|---|---|
| `<set>_base.png` | Colour, sRGB |
| `<set>_norm.png` | Normal map |
| `<set>_orm.png` | Occlusion, roughness, metalness |
| `<set>_height.png` | Height |
| `<set>_alpha.png` | Optional shape for `cutout` and decals: white stays, black is a hole. An alpha channel in `<set>_base.png` is not read |
| `<set>_mask.png` | Optional mask for glow and special materials |

Cooking packs them into three block-compressed textures with mips: BC7 for colour and height, BC5 for normals, BC7 for occlusion, roughness, metalness and mask. Detail lost from normals in smaller mips is added to the roughness, which keeps distant surfaces from sparkling.

### Height map

`SKHF`, then `u32` n, `f32` first coordinate, `f32` step, then n × n `f32` heights indexed as `x · n + z`.

### Shipped games

`skald build` creates a folder with an executable built without the dev tools, the game's text files, the compiled shaders and the cooked assets the game refers to. All of them are in a few [pack files](shipping.md#pack-files). `skald.pack` is a small text file that tells the executable which game to start and which packs belong to it.

The engine reads files only through `skald-files`. In the project that means loose files. In a finished game the same paths lead into the packs.

A pack reads its blocks from anything that has the trait `Bytes`. `Pack::open` takes a file on the disk. It opens the file up to 16 times and every thread keeps its own handle, because Windows lets only one reader at a time use a handle. `Pack::from_bytes` takes a source of your own, for a computer without a disk. Nothing ever asks it for the whole pack: a small file costs the blocks it is in.

Such a game does not have to wait for all packs. `Packs::awaiting` knows from `skald.pack` what will come, `files::add` puts a pack in while the game runs, and the next read finds what is in it. Later packs win. Readers never wait for that. A scene in several parts appears when the last one is there, and `files::has_scene("cave")` says whether everything it needs has arrived.

### Files of the player

Saved games, the profile, settings, `store`, the player's key and the seats in shared games go through `files::user`: `read`, `write`, `rename`, `remove`, `list` and `hold`, which opens a file that no other window may use meanwhile. Usually that is the disk, and `write` returns when the file has reached it.

`files::user::on` puts another `Drive` in its place. `Shelf` is one in memory: it begins with the files it is given and tells a listener every change, in order, so that somebody else can keep them. The listener must not use the shelf itself. Names on it have no colon and no backslash, and `user_dir` answers with the plain id of the game.
