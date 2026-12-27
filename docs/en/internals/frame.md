# The frame

Reasons behind `crates/skald-render` and `shaders/`. The order of the steps and what each does is in [Architecture](../architecture.md#a-frame).

## Both sides have to agree

These pairs compute the same thing twice. Change both or neither.

| Rust | Slang | What breaks otherwise |
|---|---|---|
| `fields/far.rs` | `TALL` in `fields.slang` | Plants thin out at a different distance than they are drawn |
| `frame/figures/need.rs` | `geometry.slang` | A figure is drawn with corners that were not deformed |
| `frame/levels.rs` | `levels.slang` | The change of a level leaves holes |
| `frame/trial.rs` | `T_…` in `common.slang` | `skald calm --without` switches off something else |
| `res/stack.rs` | `material_stack.slang` | Layers of a material read the wrong row |
| `view/air.rs` | `air_types.slang` | Vectors are aligned to 16 bytes there: one field too many silently moves everything behind it |
| `frame/weather/clouds.rs` | `cloud_shade.slang` | The shadow of the clouds jumps |
| `skald-gpu/src/device/bindless.rs` | Samplers in `common.slang` | Wrong sampler |
| `land/look.rs` | `LandLook` in `land_types.slang` | It stands where other things have their list of materials, so it has to begin with the numbers of the materials |
| `letter` in `skald-cli/src/window/canvas.rs` | `letter_edge` in `ui_shapes.slang` | Text of the loading screen looks different without a card, and the test for lost strokes proves nothing |
| `water/sea`, `water/swell.rs` | Same spectrum, same waves | A boat floats on another wave than the one that is drawn |

## Levels of detail

- **A group and what replaces it use the same sphere and the same error.** Only then both come to the same decision and the surface has no cracks. This holds for cooking, culling and the soft change between levels. `geometry_test.slang`, `levels.slang`
- **Blades and leaves do not dissolve, they grow.** Dissolving thin things flickers. `cluster_grow.slang`
- **Figures are culled as a whole**, not by the nodes of their mesh. They bend, and the head of a wolf that runs into the picture would be missing. `geometry_tree.slang`
- **A figure that is suddenly less than half as far away gets its fine level at once**, without the soft change. Rays start only as far off a surface as the level for this distance deviates. A figure that stayed coarse for the 0.15 seconds of the change lay below its own ray mesh in places and got dark patches. `figures/need.rs`
- **A cone of 127 means there is no common direction.** The axis would be 0, and the comparison with NaN differs between drivers. `geometry_cull.slang`
- **The cone is tested in the space of the model.** A flattened stone turns its normals differently from its corners. `geometry_cull.slang`
- **Limits move slowly** (plants in rays, mass of plants, hair, detail). Whatever jumps is seen. Hair goes down quickly and comes back slowly. `fields/near.rs`, `land/plants/edge.rs`, `frame/hair/limit.rs`
- **When memory is short because of rays or other programs, geometry gets coarser only up to a limit.** The coarsest parts and the pool of pages always stay, so making everything coarser without end would free nothing. `res/stream/mod.rs`

**Models of the material `block` are drawn eight times as exactly as others** (`tune` in `skald-core/src/world/instances.rs`). *Low* allows an error of 5 pixels. A sphere of one metre at eight metres is about 65 pixels wide, and with twelve corners it is only 1.1 pixels off: allowed, but everybody sees it on a plain grey body. The forms have at most 2304 triangles, so there is nothing to save.

## Rays

- **The ray mesh of terrain is lowered by its largest error**, distant mountains too. It never sticks out of the drawn surface and throws no false shadows into hollows. `frame/rays/parts.rs`
- **Rays start a little higher than the error of the mesh** (`lift_at`), because the drawn surface deviates as well. `res/stream/rays.rs`, `rays.slang`
- **Small things are left out of ray tracing**: they cost more there than one sees. `view/instance.rs`
- **The remembered light is kept alive only by rays for the picture.** Otherwise the cache keeps itself awake and runs full. `cache_cell.slang`
- **The light pass reads the fog of the last frame**, because the fog of this frame comes after it. This is right: it takes the fog out of the picture of the last frame. Glass and water come later and read the fog of this frame, so in a fast turn through patchy fog they take out slightly too much or too little. `ray_fog.slang`, `glass_fog.slang`
- **A new fog image is cleared to 0 before the light pass reads it**, at the start and after a change of the fog quality. 0 means that no light came through, so `last_seen` refuses for one frame and every hit is shaded anew. `frame/fog.rs`
- **Work lies densely at the beginning of each group of 8 × 8**, so the card has no empty lanes. Leaving out single points saves nothing, it always computes sixteen together. `rt_sparse.slang`, `glass_shade.slang`

## Denoising and stability

- **The thread group of the filter stays below 4 KB** (seven words per point), so that the card runs many at once. `denoise_atrous.slang`
- **Whether a neighbour lies in the same light is decided by the short mean, not by the single ray.** Many dark points would reject the few bright ones, and a room with a small window would become too dark. `denoise_atrous.slang`
- **Light sinks as fast as it rises only when the mean of the last frames is compared.** One frame without a ray through the window does not mean that the light is gone. `denoise_temporal.slang`
- **A NaN starts the exposure anew**, or it stays forever. `expose_meter.slang`
- **What is smaller than a pixel gets paler, not smaller.** This holds for particles, hair, sparks, lines and noise, everything else flickers. `own_specks_step.slang`, `hair_draw.slang`, `flat_air.slang`, `noise.slang`
- **The soft edge of letters, lines and boxes is as wide as a pixel, never as `fwidth` of the distance.** Two neighbours on both sides of a thin stroke are equally far from its middle, so their difference is 0, and a stroke thinner than a pixel vanishes. Whether it happens depends on the row in which the text stands. `radius` of a letter says how much its field rises per unit. Letters are not moved onto whole pixels, moving text would jerk. `ui_shapes.slang`
- **Where the normal turns within a pixel, the surface counts as rougher.** Scales and rivets would flash in the distance. `geometry_resolve.slang`
- **Grids are fixed in the world and wrap at their edge.** If they moved with the camera, light and shadows would crawl. The same for the grid of glow in 2D and the rays of its sun. `lamps/store.rs`, `cloud_shade.slang`, `frame/flat/mod.rs`, `flat_light.slang`
- **When the world is moved, the table of lamps moves along.** Otherwise every lamp counts as moved and everything is noisy again. `lamps/store.rs`
- **Time between two pictures is never exactly 0, except in one moment made of many passes.** Water would flow in it and leaves would have a motion they do not make. `frame/eye.rs`

## Materials and cost

- **Which version of the material step runs depends on what is in the scene**, not on what is in the game. `res/rich.rs`
- **A wiper is no mark.** What it wipes lies on the windscreen as a decal, but only the glass reads it. While it counted as one, every game with such a car drew all surfaces with the step for decals, and the first car stopped the picture until the driver had made two more programs. `Instance::is_marked`
- **A list that stays the same moves to the card at the second time.** What changes in every frame costs nothing extra. `frame/kept.rs`
- **Memory is handed from frame to frame.** Asking for a few MB anew costs more in page faults than filling them. `frame/instances.rs`
- **Hexagonal tiling uses two cells of three** (after Mikkelsen, JCGT 2022): as expensive as two ordinary layers. `material_hex.slang`
- **Roughness, metal and occlusion have half the size of the colour.** Memory is scarce, and one hardly sees it. `res/texture.rs`

## The 2D side and the 3D side

The renderer starts only the side that the first scene needs, a finished game both if it has scenes of both kinds. `sides.rs`, `skald-cli/src/engine/ahead.rs`

- **`Engine::ready_side` starts the side of the current scene before anything is drawn or asked.** It stands at the beginning of `paint` and of the black picture while a scene loads, so every way into a scene goes through it: `world:load`, a saved game, a server that changes the scene, `skald restart`. Starting it only where the frame is recorded was too late: a landscape asks how far grass reaches before that, and `skald film` crashed on the way from a flat menu into a landscape. `engine/side.rs`
- **The black picture while a 2D scene loads is a 2D picture** (`FlatView::empty`). It once was an empty 3D view, so in a window every 2D game built all shaders for 3D at its first change of scene.
- **What a question about 3D can answer without the 3D side, it answers without it.** `grass_near` asks the card, `upscaler` names the usual one.
- **The upscalers are known only once the 3D side is there**, so the chosen size of the picture is applied again after a flat start. `engine/side.rs`
- **The picture for a saved game is asked from the side that draws next**, not from the one that drew last. `Renderer::snap`
- **A window that begins in 2D prepares 3D too**, if the game has scenes in 3D: `ahead::wanted` answers as in a finished game. Otherwise the first change into 3D compiled everything in the main thread, more than 5 minutes behind a black picture on a new computer. Films, pictures and headless runs do not, they often never leave 2D. `engine/ahead.rs`
- **The quality is measured in 3D only, and never on the picture that waits for a scene.** A flat menu took 0.2 ms and chose `ultra` for a race. Until then a guess counts that is not written down: `Saved.guess`. By itself the engine stops at `high`, because an almost empty first scene, such as a car in a menu, is as misleading as a flat one, and nothing tells it from a strong card. `session/detect.rs`
- **The bar of the first start counts seconds, not bytes.** Tracing rays costs the driver up to twenty times as much per kilobyte: by size the bar stood near its end for minutes. The seconds of the long programs come from one start on an Intel Arc A750, `skald-gpu/src/load/shaders.rs`, the rest goes by size, and what is done tells how fast this computer is. The longest programs begin first, because the last one decides when it ends.
- **Behind a flat menu the 3D side is made in a workshop**, `skald-render/src/workshop.rs`. It works with a copy of the list of programs (`Pipelines::fork`), so that a `Pipe` means the same in both, and `absorb` brings the finished ones over. The menu must not register new programs in the meantime; if it did, the work is thrown away and the old way counts, which finds everything in the store of the driver. `Crew` decides how many threads work and how eagerly; `Renderer::hurry` lets all of them loose when somebody waits. A scene in 3D counts as not loaded until the side is there (`Engine::prepares`), and the window shows the loading screen meanwhile. Films, pictures and `skald play` work as before.
- **First the driver is asked what it knows, then the rest is translated.** `FAIL_ON_PIPELINE_COMPILE_REQUIRED` answers at once, so a usual start takes all cores for a moment and only what is really new goes to the calm crew. If a driver never answers yes although the store is not empty, it is not believed, and everything goes through the store as before.
- **What is new gets a store of its own, which is then added to the common one.** Reading the common one while something is translated into it crashed on Intel ([Drivers](drivers.md)), and with eight minutes of work there was no moment to save it. `pipeline/make.rs`
- **Closing the game while the driver works ends the process at once**, after saved games, settings and the store were written. Nothing can stop a driver that translates, and the last program alone takes minutes. `skald-cli/src/leave.rs`
- **Whatever wakes a program names itself**, `Pipelines::wake`. A program that comes late looks like any other pause in a recording, and only reading the code showed that wipers had asked for the decals. `Pipelines::late` lists them for tests.

## Two views of one world

*Scene* and *Game* of the editor share meshes, textures and figures, and each keeps its own memory from picture to picture. The first is in the `Renderer`, the second waits in `Renderer.aside` and is swapped in while it is drawn. `split/aside.rs`

- **Both pictures of one moment have the same number `n`.** `turn_aside(true)` sets it back by one. What is shared between them, such as deformed figures, belongs to this number.
- **A view may only be drawn if its last picture has the other parity.** Images with a history come in pairs, and `n & 1` says which one is written. A view that draws less often would otherwise read the image it is writing. `make_due` moves `n` on, `is_due` asks. The editor puts the picture off instead, see `Views::owe`.
- **Figures take over their pose as the previous one after the last picture, not after the first.** Otherwise the second picture sees no motion. `set_follows` tells the first one that another comes, a split screen does the same with `part.more`. `figures::settle`
- **What measures itself pauses while there are two.** Soft changes of levels and the budget of distant trees assume one camera.
- **There is one gallery with the pictures of a 2D game, the view that is being drawn has it.** Each `Flat` once had its own, and with both views visible every sprite was loaded twice, on an Intel UHD out of the 4 GB that the programs share. `Renderer::share_art` hands it over with every swap.
- **A view nobody sees gives back its images.** It gets them after four pictures in its place, so that a start and a stop do not build them for nothing.

## Glass, water, smoke

- **The glass pass shares at most 16384 bytes in a group**, the least that Vulkan promises. No real card is asked before the shader is compiled, and a shader that fails ends the game while it loads, even without glass in the scene. So `Hazy` keeps its colours as half floats: 16132 bytes instead of 20996, and at most 5 of 255 difference in a pixel. `glass_fog.slang`
- **A colour of split light must not come out of the last picture as it is.** That picture has the fog between camera and point in it, and the glass pass adds that fog once more: crystal in fog became purple. In fog, red and blue are taken from there only if green was too, and then lose the fog together. `colours` in `glass_path.slang`
- **At the highest quality red, green and blue are three looks through the glass**, each with a weight and a lamp of its own. Reading a colour by a number, as in `c[band]`, may cost the driver a lot: written out for red and blue the pass took 7.5 ms, the first way 17. `hazy_red` in `glass_fog.slang`
- **The time of the glass pass depends on how the driver translates it**, not only on what it computes. On an Arc A750 the same picture took between 7.6 and 15.6 ms with small changes of the text. Measure after every change, in a scene without fog too. `glass_shade.slang`
- **Glass that a camera hides is missing for the eye only.** Panes are found by rays, not by the list that draws solid things, so `I_UNSEEN` alone left them in the picture. In the world of glass the bit `SHOWN` stands for "the eye may meet it": the ray from the camera and its way through flat panes ask for this bit, and everything after a bend, every reflection and every shadow ask for all. `frame/rays/mod.rs`, `glass_path.slang`
- **Entry and exit of a body come in any order**, so its length counts with a sign. `glass_light.slang`
- **Haze behind a pane is drawn before the glass**, or the reflection on the pane wobbles too. `frame/effects/haze.rs`
- **Neighbouring tiles of water differ by at most a factor of two**, or there are cracks. `frame/water/tiles.rs`
- **Smoke that flows has a fixed amount of time per frame** and takes a step only when that suffices. Single pictures always compute all steps, so that they look the same every time. `frame/flow/budget.rs`
- **The grid of a fire grows but does not shrink**, there is still smoke in it. The farthest source leaves when it no longer fits: two torches that move apart would stretch it without end. `crates/skald-core/src/fx/flow.rs`
- **The sheltering map of rain uses the wind without gusts.** Otherwise it would have to be measured all the time. `crates/skald-core/src/weather/wind.rs`

## Upscaling and shaders of the game

- **The upscaler of the light way reads the small picture once for each tile of 8 × 8 pixels**, colour already converted, and shares it: 128 looks instead of 640 at half the resolution. The result is the same to the last bit, `skald perf savings upscale_group` compares both. A tile covers at most 11 pixels of the small picture as long as that is not larger than the big one, otherwise every pixel looks for itself. `raster_smooth.slang`
- **With effects at `low` the glow leaves out its finest blur.** The last step up, from a quarter to half the size, was the most expensive one. The final step mixes both sizes itself with the same weights, and the first step down takes 4 looks instead of 13. `post_bloom.slang`, `post_final.slang`
- **A step of the game that takes too long gets a smaller picture, at most a few times.** A picture that keeps changing its size is worse than a slow one. `frame/screens/watch.rs`
- **Broken shaders of a game are set aside, the engine draws in their place.** Whoever names one has made no mistake. `own/prove.rs`
- **Errors in generated text are caught before the compiler sees them**, because it would report a line nobody knows. `own/parse.rs`
