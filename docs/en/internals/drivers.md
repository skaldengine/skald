# Drivers and the GPU layer

`crates/skald-gpu` and rules that hold for every shader. How the layer is built is in [Architecture](../architecture.md#the-gpu-layer).

## Things the Intel compiler gets wrong

All of them were found on an Arc A750 with Windows and driver 101.9150. The shader is valid each time and other compilers accept it. Do not "simplify" these places.

| What | What happens | What is done instead | Where |
|---|---|---|---|
| A pointer is cast and then moved: `(Cluster*)(d + a) + b` | Reads the wrong thing and crashes on it | The pointer stays at the beginning of its memory, only numbers move, and the cluster comes out as a value | `shaders/cluster.slang` |
| A pointer to `MeshCorner`, or a moved pointer that is read several times | The same | The index moves, not the pointer | `shaders/cluster.slang` |
| `p + i` into an array of structs of 24 or 36 bytes, written to in several branches afterwards | The compiler crashes | The address is computed by hand | `shaders/hair_types.slang` |
| `g = pc.beams + n`, then `g[1]` | The compiler crashes at the second access | Always write `pc.beams[n + 1]` | `shaders/glass_net.slang` |
| A field is read through a pointer with a running index | The compiler crashes | The four conditions stand there one by one | `shaders/material_stack.slang` |
| A running index into the push constants | Writes into pictures of others | One by one, no loop | `shaders/geometry_resolve.slang` |
| Three calls of the large material function | Half a minute of compiling | One loop with one call | `shaders/geometry_resolve.slang` |
| `discard` before the corner values are read | The read is moved behind the discard, where the values are garbage on thin triangles | Everything is read first, `discard` stands at the very end | `shaders/geometry_draw.slang` |
| The second place in the array `TLAS` | Read wrongly | Further ray tracing worlds are reached by their address | `crates/skald-gpu/src/rt/world.rs` |
| Pipelines are made while another thread reads the pipeline cache out | Crash, although Vulkan allows both at once | A lock: who compiles reads, who stores writes | `crates/skald-gpu/src/pipeline/make.rs` |
| A type of a pointer is announced with `OpTypeForwardPointer` and used before the struct it points to, which is how slangc writes nearly every shader with a pointer | Crash while the first pipeline is made, or `SUCCESS` with an empty pipeline. Reported by others for the 11th to 14th generation (IGCIT 1144, shader-slang/slang 7961) | Types are put in order while a shader is loaded, an empty pipeline is an error | `crates/skald-gpu/src/pipeline/order.rs` |
| The device is lost at the first `ui.slang` of a running 2D game, Intel UHD 0x9A78, driver 101.7095 | **Not proven:** the driver may fetch `pc.f->…` and `pc.frames[…]` ahead although the condition around them is false, and both were 0 there. The validation layer finds nothing wrong | No address in the push constants is 0: `never_null` puts the address of 64 KB of zeros there. A shader cannot ask whether a pushed address is `nullptr`: it is always there. Ask for something in it that is never 0 otherwise, such as `sk.face->slot != nullptr` or `sk.fur->dt > 0`. `skald-render/tests/pushed.rs` looks for the wrong question. Addresses inside a buffer are not filled, there `nullptr` stays right | `crates/skald-gpu/src/pipeline/pushed.rs` |
| The same place again, now with nothing empty in the push constants | **Not proven, two suspects.** `ui.slang` follows addresses in the pixel shader with an index that changes inside a draw call, which `editor_ui.slang` never does, and that one runs. And the picture it draws onto is the only one in a 2D frame that a compute shader has written before: storage and color attachment at once | The plain way (`Menus::Plain`): `ui_plain.slang` reads memory only in the vertex shader, one draw call for each kind and texture, no derivatives. `Picture` keeps two images, one that is computed and one that is drawn onto, with a copy between them. `SKALD_PLAIN=0` brings the old way back. If the card is lost there as well, `crash/ways.rs` notes the next way: `ui_bare.slang`, which hands on as little as `editor_ui.slang`, then a picture that the processor paints and a compute shader lays over | `frame/ui/plain.rs`, `bare.rs`, `painted.rs`, `frame/picture.rs` |
| `SHADER_STORAGE_WRITE` as the source of a barrier | What was written through pointers is not flushed, and the next step sometimes reads old data | The barrier names all memory writes | `crates/skald-gpu/src/cmd/sync.rs` |

`skald doctor --try` makes one small pipeline in many ways, each in a process of its own (`crates/skald-gpu/src/trial/`). A new suspect is one more line in `ways.rs`. `skald-try.exe` in the folder of a whole Skald does more: it draws a small 2D game and the editor, empties the shaders of single steps (`trial/kinds.rs`), rewrites the SPIR-V of all of them (`trial/change.rs`), and also tries every folder in `ways/` beside it that holds other versions such as `ui_fs.spv`. What makes everything work ends up in `spirv-that-works`. It rests 20 seconds after every lost device, because Windows gives up after five restarts of the driver in a minute.

A crash is described without a dump: `crates/skald-gpu/src/fault.rs` names module and offset and walks up the stack. The struct for `MiniDumpWriteDump` is packed to 4 bytes; without that every `crash.dmp` is empty.

## Shader compiling

- **Large compute steps ask for 8 lanes** on Intel. The driver compiles each for 8, 16 and 32, and takes the 8 in the end because the registers do not suffice (with 16 the frame takes twice as long). Asking for 8 at once saves a third of the time. Small steps are often faster when wide, so the driver decides there. `pipeline/build.rs`
- **The largest pipelines start first, on threads of their own.** If they came last, or one after the other on one thread, all other cores would wait for them. The shared threads are not used, because world and models wait for those at the start. `pipeline/mod.rs`
- **Code that is only there costs time.** It is not enough that a branch is not taken. This is why there are several versions of the same step:

  | Code | Cost where nothing uses it | Where |
  |---|---|---|
  | Coat, `fabric`, further layers | 0.2 ms | `shaders/material_pixel.slang` |
  | Decals and the blend into the ground | 1.2 ms | `shaders/material_pixel.slang` |
  | Shaders of the game that rays can hit | Light in a wood 5.6 instead of 3.5 ms | `shaders/own_rays.slang` |
  | A loop around one ray, even with one turn | That ray costs two to three times as much | `shaders/rt_sparse.slang` |

- **Numbers in a `switch` have no gaps.** Some drivers work for minutes on a selection with gaps. The number of a shader of the game on the card is its place plus one, and the shaders for materials, water and decals come first. `crates/skald-render/src/own/mod.rs`
- **A game's material shader stands only where a material needs it.** The driver inlines every shader at every call and compiles it anew each time. `crates/skald-render/src/own/on.rs`
- **Measuring a first start** needs `SKALD_COLD=1`. Drivers keep a cache of their own that belongs to all programs and that nobody can empty. Each shader gets a constant nobody reads: the same program for the card, a new one for the driver. `pipeline/cold.rs`
- **The pipeline cache is written beside the old file and then renamed.** Half a file after a crash would make the driver compile everything again. `pipeline/make.rs`
- **Every pipeline is registered, also those that are built late**, because `skald build` packs only what is registered. `pipeline/mod.rs`

## Frames, queues, memory

- **Barriers without work between them are collected** and become one command. Each single one costs the driver microseconds and makes the card wait once more. `cmd/sync.rs`
- **`ALL_COMMANDS` does not include the processor.** Whatever it reads after a frame needs `HOST` in the barrier. `device/upload.rs`, `cmd/sync.rs`
- **Render targets belong to the first queue alone.** Shared ones cannot be compressed on some cards. Buffers can be shared for free. `device/image.rs`, `device/buffer.rs`
- **New memory is not empty.** Where the processor reads before the card wrote for the first time, the buffer is cleared. `device/buffer.rs`
- **The head start of a frame grows after every miss** and shrinks to a half within about a second. When Windows wakes the thread too late, the card runs out of work, one frame comes late and the next right behind it. `device/margin.rs`
- **Asking Windows for the used graphics memory is slow**, so one answer is valid for a while. `device/memory.rs`
- **When the card is full, memory comes from the computer.** That is slow, but the game goes on until textures and meshes made room. `device/memory.rs`
- **Bottom level structures are built in small groups.** Before they are compacted they need much memory for a short time. `rt/fixed.rs`
- **Refitting instead of building** costs a fraction, needs an earlier build and gets worse with large movements. `rt/dynamic.rs`
- **Each triangle reports once per ray** (`NO_DUPLICATE_ANY_HIT`), or glass counts twice. `rt/mod.rs`
- **The surface of the window can be lost**, for example when the driver restarts. It is made anew. `swapchain/surface.rs`

## Choosing a card

- Windows offers the same card twice when a driver only translates to Direct3D. The driver of the maker wins. `device/card.rs`
- Linux offers the processor as a card, with all memory of the computer as graphics memory. It comes last. `device/card.rs`
- To have an extension does not mean to have every feature in it. Both are asked. `device/card.rs`, `device/features.rs`
- A card can do each property of a picture and still refuse them together. Then only trying it out answers the question. `device/able.rs`
- MoltenVK is only listed when the instance asks for portability drivers, and insists on its extension at the device. `device/instance.rs`, `device/features.rs`
- Guests such as XeSS and DLSS may ask for extensions. If the device cannot be made with them, it is made without them: no guest stops the game. `device/guest.rs`

## Finding a crash of the driver

`SKALD_STEPS=1` makes the card write the number of each step before it begins, with or without the validation layer. After a lost device `crash/watch-steps` asks for the same in the next three starts, because a player cannot set a variable. `draw` is the beginning of any pass that draws, `menu` the texts and displays of a game, `interface` the panels of the editor, `window` the copy into the window. Other copies have no name: they hide behind the last step. All steps run strictly one after the other then, so missing barriers no longer show. `SKALD_LOG=debug` names the pipeline the driver was working on. `device/trail.rs`, `crates/skald-cli/src/logger.rs`

`SKALD_LOSE="menu 1"` plays a card that stops working: after 120 steps of that name, drawn with at most that [way of menus](../graphics-cards.md#menus-in-a-simple-way), every question to the card is answered with a lost device. So `SKALD_LOSE="menu 1"` dies until the way is 2, and `SKALD_LOSE="sprites 3"` dies in every way with another cause. Only a step called `menu`, or the draw right after it, counts against the menus: the scope `ui` is there without any menu too, and before `menu` had a name the panels of the editor stood behind it. `device/lose.rs`, `crash/ways.rs`, `scripts/lost.py`

## Libraries bound by hand

| Library | Bound from | State |
|---|---|---|
| Intel XeSS 3.0 | `xess.h`, `xess_vk.h` | In use. Runs on every card, faster with XMX. `upscale/xess_api.rs` |
| NVIDIA Streamline 2.14 (DLSS) | `sl*.h`. Every struct begins with a pointer to the next, an identifier and a version | **Never ran on an NVIDIA card.** Any error falls back to the engine's own method. `upscale/dlss.rs`, `dlss_api.rs` |
| AMD FSR 3.1.4 | Translated to Slang from the MIT sources | In use. RCAS is missing on purpose, sharpening happens for all methods in the same place. `shaders/fsr_*.slang` |
