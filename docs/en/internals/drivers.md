# Drivers and the GPU layer

`crates/skald-gpu` and rules that hold for every shader. How the layer is built is in [Architecture](../architecture.md#the-gpu-layer).

## Things the Intel compiler gets wrong

All of them were found on an Arc A750 with Windows and driver 101.9150. The shader is valid each time and other compilers accept it. Do not "simplify" these places.

| What | What happens | What is done instead | Where |
|---|---|---|---|
| A pointer is cast and then moved: `(Cluster*)(d + a) + b` | Reads the wrong thing and crashes on it | The pointer stays at the beginning of its memory, only numbers move, and the cluster comes out as a value | `shaders/cluster.slang` |
| A pointer is moved, cast to another struct, and a field is read at once: `((Queue*)(px + n))->n` | The driver dies with an access violation while it makes the program, in a step named `vk-buffer-access-adapter`. That comes before it optimizes, so neither fewer lanes nor making it without optimization helps. The same program without the cast is made and draws the same picture. Harmless in programs that run: a cast of a pointer that was only loaded, a moved one that is read as a whole (`after`), one that a condition chooses first (`own_gather`), an address computed as a number (`row_as`) | The number is read from the array itself: `px[n + 3]`. What lies behind a list gets a pointer of its own instead, such as `mist_map` in `Frame`. The paper renderer refuses every program with this chain, also those made for the shaders of a game | `shaders/geometry_own.slang`, `paper/reach/code.rs` |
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
| The shader of a ground writes `s.normal` in three branches, one inside the other, each time the same value | Single pixels at flat angles get another normal and mirror the sky: white dots in rows. Written once at the end, they are gone, limits on colour and derivatives change nothing. **Read, not proven:** the SPIR-V hands the right value through all branches, so it must get lost in the driver | The check behind it, `own_safe`, has no branches of its own any more, which leaves two fewer behind those of the game. Whether that suffices is not measured. The guide tells games to write the normal once | `shaders/own_material.slang` |
| The device is lost at the first `ui.slang` of a running 2D game, Intel UHD 0x9A78, driver 101.7095 | **Not proven:** the driver may fetch `pc.f->…` and `pc.frames[…]` ahead although the condition around them is false, and both were 0 there. The validation layer finds nothing wrong | No address in the push constants is 0: `never_null` puts the address of 64 KB of zeros there. A shader cannot ask whether a pushed address is `nullptr`: it is always there. Ask for something in it that is never 0 otherwise, such as `sk.face->slot != nullptr` or `sk.fur->dt > 0`. `skald-render/tests/pushed.rs` looks for the wrong question. Addresses inside a buffer are not filled, there `nullptr` stays right | `crates/skald-gpu/src/pipeline/pushed.rs` |
| The same place again, now with nothing empty in the push constants | **Not proven, two suspects.** `ui.slang` follows addresses in the pixel shader with an index that changes inside a draw call, which `editor_ui.slang` never does, and that one runs. And the picture it draws onto is the only one in a 2D frame that a compute shader has written before: storage and color attachment at once | The plain way (`Menus::Plain`): `ui_plain.slang` reads memory only in the vertex shader, one draw call for each kind and texture, no derivatives. `Picture` keeps two images, one that is computed and one that is drawn onto, with a copy between them. `SKALD_PLAIN=0` brings the old way back. If the card is lost there as well, `crash/ways.rs` notes the next way: `ui_bare.slang`, which hands on as little as `editor_ui.slang`, then a picture that the processor paints and a compute shader lays over | `frame/ui/plain.rs`, `bare.rs`, `painted.rs`, `frame/picture.rs` |
| The same pattern in 3D, found by reading, never seen to fail | `materials` computed `hdr`, then `stars`, `water` and `particles` painted onto the same picture | With `Menus::Plain` and without rays `materials` computes a picture of its own (`Inner.made`), which is copied into `hdr`. `motion` and `mask` only ask for the uses that they have. A paper test refuses pictures with both uses | `frame/targets/mod.rs`, `frame/raster/shade.rs`, `paper/scenes.rs` |
| A `[[screen]]` of a game asks for normals or colours on a card without rays, found by reading, never seen to fail | The numbers of the missing pictures were 0. Place 0 of the table is a 3D picture and was read as a flat one, which is undefined and may lose the card | Missing pictures are `NONE`, `own_screen.slang` asks for it and takes what is there instead, normals and roughness come from `surface` | `frame/targets/rays.rs`, `own_screen.slang` |
| One more number in the `Values` of a shader that only a lamp wears | **The instruction at fault is not known.** Fine white dots and strokes on the ground far from any lamp: roughness near 0, colour and depth right. The step of the landscape held every shader of the game then. With 12 and with 13 numbers its SPIR-V differs in six instructions, all in the branch of the lamp, which no pixel of the ground enters. The damage lies on every fourth row of the computed picture, so it follows the threads of a group and not the data. Suspected, not proven: counted in the SPIR-V, up to 256 numbers are alive at once for each pixel, more than the usual 128 registers hold with 8 lanes, so the driver has to move some to memory | The step of the landscape has a text of its own with the shaders of its grounds and the decals. Whatever a thing wears, also with `move`, leaves that program the same byte for byte. The steps that draw things still hold all shaders of things: if strokes show up there, count the rows modulo 4 and 8 first | `crates/skald-render/src/own/part.rs`, test `one_more_number_on_a_thing_leaves_the_step_of_a_land_alone` |
| `SHADER_STORAGE_WRITE` as the source of a barrier | What was written through pointers is not flushed, and the next step sometimes reads old data | The barrier names all memory writes | `crates/skald-gpu/src/cmd/sync.rs` |

### The steps of a frame on Intel UHD, read

On December 26, 2026 every step of the simple way was compared with what lost the card in the menus, in the code and in the SPIR-V of 84 entry points. Only a lit 2D game has run on the real card, up to its menus. No 3D scene has.

- `flat_paint` reads memory by address in the pixel shader, uses uneven indices, derivatives and `discard`, and it ran. So these alone do not lose the card, and the picture that is computed and then drawn onto stays the strongest suspect. `ui.slang` also announces 64 bit numbers and samples with a level of its own choice. Not proven.
- The largest shaders are `shade_plain` and `shade_rich`: 932 to 1,100 KB, 134 to 157 loops, 465 to 539 texture reads, in one command over the whole picture. If one command takes longer than about two seconds, Windows resets the card. The time on the real card is not measured. The pixel shader of the water has 106 KB and 14 loops, all with a fixed end.
- `cast` in `flat_light.slang` was the only loop without a fixed end: a position that is no number could have turned it billions of times and written outside its row. Now it ends after `RAYS` turns and stays in the row.
- Effects, added the same day, were held against the same list. `haze_bend` computed onto the picture that everything is drawn onto. With pictures kept apart that image has no storage view any more, so the first effect with `haze` or `shock` would have ended the game on Intel inside a processor. Without rays `bent_fs` draws it now. `fire_seen` and the recorded smoke walk with a step of their own through a box: a wide, low fire took hundreds of steps, a box of no height would never have ended. Without rays they take at most twice their steps, and at least a millimetre each. The 64 pictures of smoke were made in the frame of the first puff, over two billion reads in one submission. In a running game without rays the first frame makes the 16 for young smoke, each further one 8, with fewer reads. Not measured on the real card.
- The first measurement of the quality drew small cards with `high`, the heaviest pictures of all. It begins with `low` there and only goes on to `high` when `low` is within the time.

Others work around these on Intel under Windows, and the simple way uses none of them: 16 bit numbers in shaders ([ANGLE](https://issues.angleproject.org/issues/440941211)), a running index into a vector of booleans and copying several layers from a buffer at once (`PhysicalDeviceVk.cpp` of Dawn), `robustness2` with old drivers ([wgpu](https://github.com/gfx-rs/wgpu/issues/4599)).

`skald doctor --try` makes one small pipeline in many ways, each in a process of its own (`crates/skald-gpu/src/trial/`). A new suspect is one more line in `ways.rs`. `skald-try.exe` in the folder of a whole Skald does more: it draws a small 2D game and the editor, empties the shaders of single steps (`trial/kinds.rs`), rewrites the SPIR-V of all of them (`trial/change.rs`), and also tries every folder in `ways/` beside it that holds other versions such as `ui_fs.spv`. What makes everything work ends up in `spirv-that-works`. It rests 20 seconds after every lost device, because Windows gives up after five restarts of the driver in a minute.

A crash is described without a dump: `crates/skald-gpu/src/fault.rs` names module and offset and walks up the stack. The struct for `MiniDumpWriteDump` is packed to 4 bytes; without that every `crash.dmp` is empty.

## What Vulkan in the processor gets wrong

llvmpipe of Mesa, read in the source of 26.3.3 and met in `skald shot` on GitHub:

| What | What happens | What is done instead | Where |
|---|---|---|---|
| A value is read through an address that is the same for all pixels, in a branch that is not taken: `sea ? l->ocean->height : 0` | Crash if the address is 0. `visit_load_global` in `lp_bld_nir_soa.c` reads without asking who is active, short branches are carried out without a jump, and so is the rest of a loop after its last turn, also `for (i = 0; i < n; i++) list[i]` with `n` = 0 | No address is 0. An empty list is one empty entry with a count of 0, something missing is an empty block with a number beside it that says so: `moves` for moving water, `sea` for the open sea | `frame/water/swash.rs`, `water_live.slang`, `water_types.slang` |

An address that differs from pixel to pixel is safe there, so most shaders never met this. `scripts/ci/draw_water.py` draws every kind of water that way, see `water.yml`. An Arc A750 drew a lake from below without a crash and without a message of the validation layer. But a driver may read ahead as well, see the row about `never_null` above.

## Shader compiling

- **The package has the shaders that are loaded, not the ones that stand in a file.** `skald shaders` once looked for entries in the text of each file and overlooked what a file gets by including another. `glass.slang` or `geometry.slang` hold no entry themselves, so 138 of the 319 programs of an empty 3D game were missing in the package, all of glass, culling, water, `develop`, effects and smoke among them, and 135 parts such as `glass_shade_shade_glass` came along that nothing loads. The hash in the name covers the file and what it includes, so the part is no stand-in for the whole. The compiler is in the package, so everything worked, but the first start or the first `skald build` had to compile them (27 s for the empty game on 16 threads). A finished game was never without them: `skald build` always asked the renderer. Now both do: `Renderer::every_shader` and the window of the editor. A program that is registered only while drawing would be missed again: `comes_along` in `skald-render/src/paper/ship.rs` compares after all pictures of all played cards. `crates/skald-cli/src/tools/shaders.rs`
- **Large compute steps ask for 8 lanes** on Intel. The driver compiles each for 8, 16 and 32, and takes the 8 in the end because the registers do not suffice (with 16 the frame takes twice as long). Asking for 8 at once saves a third of the time. Small steps are often faster when wide, so the driver decides there. `pipeline/build.rs`
- **A fixed table is moved out of the function while a shader is loaded.** `slangc` 2026.24.2 gives every read of `static const … TABLE[…]` with a changing index a variable of its own and fills it with the whole table right before, at each optimization level ([slang 14739](https://github.com/shader-slang/slang/issues/14739), open). `tables_once` makes one `Private` variable of them that begins with the table (`Initializer`) and is marked `NonWritable`. It touches only an array that is filled once, as a whole, with a constant, and then only read. Files that are already compiled need no second run.

  | Who | What it does with a table | Where that is written |
  |---|---|---|
  | SPIR-V 1.4 | Allows `NonWritable` on `Private` and `Function`: "This helps identify lookup tables" | [Specification](https://registry.khronos.org/SPIR-V/specs/unified1/SPIRV.html), changes for 1.4 |
  | Conformance tests | Every driver with SPIR-V 1.4 has to compute this very form correctly | `spirv1p4/nonwritable/private_nonwritable.amber` in VK-GL-CTS |
  | NVIDIA | 62.52 ms with a copy at each read, 0.13 ms with one `Private` variable (two tables of 256 `vec3`) | [ANGLE 93dfda3c](https://chromium.googlesource.com/angle/angle/+/93dfda3c5783389e379730ee6458f6e530281b95) |
  | Mesa for Intel and AMD | Constant data of the shader from more than 32 or 16 bytes on, in both forms | `nir_opt_large_constants.c` |
  | AMD, driver of its own | A variable that only constants are stored in becomes a global constant | `LowerConstImmediateStore.cpp` in LLPC |
  | Intel under Windows | Not published. With a copy at each read it does not find out by itself: a table of 256 and five small ones cost 0.6 to 3.5 ms | Measured on an Arc A750, see below |

  Two test materials with a table of 256 and five of 6 to 24 entries, `materials` and the whole frame in ms, driver 101.9150, 1080p. The first two rows come from files that a script rewrote by the same rule. The last two are `tables_once` itself, measured beside a program without it:

  | Material | A copy at each read | An initializer in `Function` | One `Private` variable | Formulas instead of tables |
  |---|---|---|---|---|
  | Reads the tables everywhere | 12.89, frame 17.11 | 5.29, frame 9.48 | 4.24, frame 8.49 | 3.48, frame 7.76 |
  | Reads them in one stripe of 16, returns before that elsewhere | 5.64, frame 9.88 | 5.08, frame 9.32 | 4.11, frame 8.42 | |
  | Everywhere, `tables_once` | 12.83, frame 17.05 | | 4.32, frame 8.57 | |
  | One stripe of 16, `tables_once` | 5.60, frame 9.85 | | 4.21, frame 8.52 | |

  The pictures are the same. In a large scene without tables in shaders of the game nothing changes (21.88 and 21.84 ms). `denoise` takes 0.03 ms longer in the two test materials with the `Private` form, but not because of it: its files hold no table and are the same to the byte, and it takes as long with the formulas, where no form of a table is in the material. Why it does is not known.

  An initializer in `Function` would be valid too, but every function that is not inlined would keep a copy of its own. A buffer would work with every driver, but its address differs in each start, so the driver would compile everything anew each time. `pipeline/tables/`
- **The largest pipelines start first, on threads of their own.** If they came last, or one after the other on one thread, all other cores would wait for them. The shared threads are not used, because world and models wait for those at the start. `pipeline/mod.rs`
- **Code that is only there costs time.** It is not enough that a branch is not taken. This is why there are several versions of the same step:

  | Code | Cost where nothing uses it | Where |
  |---|---|---|
  | Coat, `fabric`, further layers | 0.2 ms | `shaders/material_pixel.slang` |
  | Decals and the blend into the ground | 1.2 ms | `shaders/material_pixel.slang` |
  | Tar over the cracks of a road, layers that end | 0.2 ms | `resolve_fine` in `shaders/geometry_resolve.slang` |
  | Mirrors that see far, with the ground of a land in full | Not measured yet | `shaders/rt_mirror.slang` |
  | Shaders of the game that rays can hit | Light in a wood 5.6 instead of 3.5 ms | `shaders/own_rays.slang` |
  | A loop around one ray, even with one turn | That ray costs two to three times as much | `shaders/rt_sparse.slang` |

- **Numbers in a `switch` have no gaps.** Some drivers work for minutes on a selection with gaps. The number of a shader of the game on the card is its place plus one. First come the ones that rays see, sorted by name alone, then water and decals, then the ones that keep out of rays, then the rest, and last those that no material uses. So neither a new shader for a road nor another use of an old one moves a number that a program with rays knows. Where the numbers of a place have gaps nevertheless, it asks for them one after the other with `if`. `crates/skald-render/src/own/mod.rs`, `own/text/game.rs`
- **A game's material shader stands only where a material needs it.** The driver inlines every shader at every call and compiles it anew each time. The step of a landscape once held every shader of the game. On a map with twelve of them, four on the ground, 37 % of its 546 KB belonged to walls, roads and grass, and it always had the code for decals and the ground plan, another 12 %. Now it holds the shaders of the grounds alone, and there is a second one with decals and plan for scenes that have either. How much time that saves is not measured yet. `crates/skald-render/src/own/on.rs`, `Soil` in `frame/pipes.rs`
- **A program knows only the shaders it can reach.** One text with all shaders of the game once was part of every program. In a game with 13 shaders a material began to use one of them, a road with `#pragma rays plain`. No shader had changed, but it moved to another number, and `lighting`, `lighting_clear`, `shade_glass`, `cache_update` and `volume_update` were compiled anew, although all of them leave such a shader out while they run: 252 s on an Arc A750 with seven programs side by side. Two new shaders that were saved meanwhile moved the numbers again, and everything came a second time. Now there are six texts: for rays, for the program that draws glass and veils, for the passes that draw things, for the step of a landscape, for effects and steps of the game (which trace rays too), and one with everything that only checks the spelling. `crates/skald-render/src/own/part.rs`
- **A veil is drawn by a program that traces rays.** That is why `#pragma rays plain` was once refused on veils: they would have been drawn nowhere. Four of them kept the code of all shaders in every program with rays of a racing game, 0.3 ms in `light (rt)` and 0.5 ms for the frame (Arc A750, 1288 × 724). `glass.slang` now has a text of its own that knows them (`Part::Glass`), only `find` and `shade_glass` take it when no other shader is seen by rays, and `own_veil` leaves them out for a ray that goes on from there. Plain veils have the first numbers behind water and decals, so that a new road does not move them. `crates/skald-render/src/own/part.rs`
- **Programs are made ahead.** `Pipelines::fork` with the new shaders makes them on threads of their own, `store` lays them down, and the next `refresh` takes what fits by its text. Who installs a change therefore needs to know nothing about it, and what was forgotten is only slower, never wrong. If two threads want the same program, the second waits and takes it from the cache of the driver. So does one that looked there too early and comes when the first has just finished. `pipeline/ready.rs`, `pipeline/once.rs`, `crates/skald-render/src/ahead.rs`
- **Measuring a first start** needs `SKALD_COLD=1`. Drivers keep a cache of their own that belongs to all programs and that nobody can empty. Each shader gets a constant nobody reads: the same program for the card, a new one for the driver. `pipeline/cold.rs`
- **A one-time command takes a pool of its own if the usual one is in use.** Otherwise a menu would stand still while the 3D side builds its first structure beside it. `device/upload.rs`
- **A driver that dies names the program itself.** Each thread keeps the line about what it has the driver make ready before it asks, and after a crash only appends it to `pipelines.careful`: no memory, no lock, nothing another thread could hold. If a thread died that never made a pipeline, such as a helper of the driver, all that were running are noted, and one of them counts only when it was there twice. A crash in the code of the engine blames nobody. Making everything without optimization, as before, was no way out: a compiler that died at `resolve_own_bare` on an Arc A750 died there again after 112 seconds of it. `pipeline/note.rs`, `care.rs`
- **The pipeline cache is written beside the old file and then renamed.** Half a file after a crash would make the driver compile everything again. `pipeline/make.rs`
- **Every pipeline is registered, also those that are built late**, because `skald build` packs only what is registered. `pipeline/mod.rs`

## Frames, queues, memory

- **Barriers without work between them are collected** and become one command. Each single one costs the driver microseconds and makes the card wait once more. `cmd/sync.rs`
- **`ALL_COMMANDS` does not include the processor.** Whatever it reads after a frame needs `HOST` in the barrier. `device/upload.rs`, `cmd/sync.rs`
- **Render targets belong to the first queue alone.** Shared ones cannot be compressed on some cards. Buffers can be shared for free. `device/image.rs`, `device/buffer.rs`
- **New memory is not empty.** Where the processor reads before the card wrote for the first time, the buffer is cleared. `device/buffer.rs`
- **The head start of a frame grows after every miss** and shrinks only when ten seconds passed without one. When Windows wakes the thread too late, the card runs out of work, one frame comes late. The one after it sleeps all the same, counted from the moment the late one was sent off. Without that sleep it would follow after 3 ms, and the next would wait for two. `device/rest/margin.rs`, `device/rest/planner.rs`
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

`SKALD_LOSE="menu 1"` plays a card that stops working: after 120 steps of that name, drawn with at most that [way of menus](../graphics-cards.md#menus-in-a-simple-way), every question to the card is answered with a lost device. So `SKALD_LOSE="menu 1"` dies until the way is 2, and `SKALD_LOSE="sprites 3"` dies in every way with another cause: first the [extras](../graphics-cards.md#what-lost-the-card-is-left-out) are left out, then the quality goes down, then the step is only named. Which step belongs to which part is in `skald-render/src/view/frill.rs`; a new step that is not listed there lowers the quality. A compute step without a name of its own is called like its function in the shader, so two parts must not use the same name: that is why the one for the trees is `shrink_sheet`. Only a step called `menu`, or the draw right after it, counts against the menus: the scope `ui` is there without any menu too, and before `menu` had a name the panels of the editor stood behind it. `device/lose.rs`, `crash/ways.rs`, `crash/frills.rs`, `scripts/lost.py`

## Libraries bound by hand

| Library | Bound from | State |
|---|---|---|
| Intel XeSS 3.0 | `xess.h`, `xess_vk.h` | In use. Runs on every card, faster with XMX. `upscale/xess_api.rs` |
| NVIDIA Streamline 2.14 (DLSS) | `sl*.h`. Every struct begins with a pointer to the next, an identifier and a version | **Never ran on an NVIDIA card.** Any error falls back to the engine's own method. `upscale/dlss.rs`, `dlss_api.rs` |
| AMD FSR 3.1.4 | Translated to Slang from the MIT sources | In use. RCAS is missing on purpose, sharpening happens for all methods in the same place. `shaders/fsr_*.slang` |
