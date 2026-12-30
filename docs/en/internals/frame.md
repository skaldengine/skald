# The frame

Reasons behind `crates/skald-render` and `shaders/`. The order of the steps and what each does is in [Architecture](../architecture.md#a-frame).

## Both sides have to agree

These pairs compute the same thing twice. Change both or neither.

| Rust | Slang | What breaks otherwise |
|---|---|---|
| `fields/far.rs` | `TALL` in `fields.slang` | Plants thin out at a different distance than they are drawn |
| `frame/figures/need.rs` | `geometry.slang` | A figure is drawn with corners that were not deformed |
| `frame/levels.rs` | `levels.slang` | The change of a level leaves holes |
| – | `hurry` in `mirrored.slang` and `quick` in `taa.slang` | Mirror images smear, or the edges of shiny things are stairs |
| test in `frame/eye.rs` | `drift_of`, `was_deep`, `was_at` in `view.slang` | The test proves nothing about the picture |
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
- **Fields with the same models share one entry about them.** Every `[[scatter]]` once looked up its models and materials in every picture, and again whenever any other model came or went: 3,000 small ones cost 0.9 ms and as many allocations, although nothing changed. The entry is made anew only when models or materials move, and the search for near copies starts again only when it really differs. `fields/makes.rs`
- **When memory is short because of rays or other programs, geometry gets coarser only up to a limit.** The coarsest parts and the pool of pages always stay, so making everything coarser without end would free nothing. `res/stream/mod.rs`

**Models of the material `block` are drawn eight times as exactly as others** (`tune` in `skald-core/src/world/instances.rs`). *Low* allows an error of 5 pixels. A sphere of one metre at eight metres is about 65 pixels wide, and with twelve corners it is only 1.1 pixels off: allowed, but everybody sees it on a plain grey body. The forms have at most 2304 triangles, so there is nothing to save.

## Many lamps

- **The coarsest level of the lamp grid once compared every lamp with each of its 4,096 cells, on the card and in every frame.** 9,210 lamps on a map of 18 x 14 km were nearly 38 million comparisons, several times over in cells that are full. `lamps/bins.rs` now sorts the lamps into the cells of 128 m on the processor. The lists hold the slots in ascending order, so the card adds up and draws lots exactly as before.
- Lamps that reach no cell never get to the card. The first burning lamp of a scene stays all the same, because sparkling snow turns towards it.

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
- **Where a point was needs its depth of then, not only its place in the picture.** Denoiser, memory of the lamps and upscaler compare the depth of the last frame to notice what has just come into view. They used to expect the depth of a point that stands still. A car at 40 m/s with the camera behind it was 0.67 m off per frame, where the denoiser allows about 6 cm: it lost its history in every frame, smooth paint showed one raw ray per pixel and the edges were stairs. So the step of the materials writes `drift`, how much the depth of then differs from that of a point at rest, 0 for all that stands still. It is an image of its own because glass, water and smoke write over the motion, while the depth stays that of the surface behind them. Without rays it is the third number of the motion. `sun_sure` leaves it out on purpose: a moving thing drives through shadows, so it asks with a ray every time. `view.slang`, `material_pixel.slang`
- **A mirror image does not ride along with the surface that shows it.** Once the memory of a moving car worked, the posts of the roadside vanished from its paint: denoiser and upscaler followed the paint, and there a passing post is an outlier of a single frame. `frames_mirrored` says for how many frames an image stays in place, from the way of the surface against a point at rest and the softness of its reflection. The room for that is small on purpose, a thousandth of the height of the picture on a smooth surface: with three thousandths a thin post kept about half its contrast at 57 km/h, and in a simulation a shorter memory made the whole error smaller, not only the smear, at every speed. So long the denoiser remembers it, and where that is short it takes the mean of its neighbours, or the post is torn. The upscaler hears of it through the second number of the mask, but only where the reflection makes up a good part of the light and never at an edge or a crease: those do ride along, and without their memory they are stairs. The same goes for seams, lettering and stripes, which the first version turned into dashes: `drawn_on` looks for another colour or normal within two pixels, because the upscaler takes the strongest mask of its neighbours, and because a seam thinner than a pixel is only there in some places of a frame. Glass writes the same number twice, so the upscaler leaves out what has both. `mirrored.slang`, `composite.slang`, `taa.slang`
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
- **What stands still is not made again, and a stamp says so.** A land has 17,000 pieces of road, and walking over all of them took more time than drawing them. Every object that nothing touched has a number, and the list of the last picture but one still holds its finished entry: same number, same place in the list, nothing to do. So the objects that can keep their entry come first in the list, and what comes and goes with distance behind them, or every lamp that appears would move all the others by one. A new number belongs to every change, also to fresh snow, new models and a scene from the past, where objects are changed without a mark. The table on the card leaves out 256 rows at once by the same numbers, but not while the camera sees through things, because then the flag of a row depends on the camera. `world/slots.rs`, `world/things/still.rs`, `frame/steady.rs`
- **What a mesh wears of the shaders of a game is known per mesh, not looked up per thing.** Every picture used to put each pair of mesh and paint into a list by name, on one core. `own/kept.rs`
- **Hexagonal tiling uses two cells of three** (after Mikkelsen, JCGT 2022): as expensive as two ordinary layers. `material_hex.slang`
- **The rim of a puddle asks for the same reflection as its water.** From the wet ground to the water the roughness passes every value in between. At the middle ones a surface already mirrors strongly at a flat angle, but wet ground under the open sky gets no reflection ray and takes the sky without asking what stands in front of it. Under trees or in a gorge that drew a bright line around every puddle, by calculation about four times as bright as the road and three times as bright as the water. `puddle` therefore marks its pixels with `K_POOL` in the channel of the kinds, in the outer third only a growing share of them, or the change from the sky to the ray would be a dark edge. The mark lies below everything that asks for a kind, so they are shaded like any other surface. `mirrors` in `rt_parts.slang` and `put_lit` in `raster_pixels.slang` read it. `material_weather.slang`
- **Something that covers paint takes it away pixel by pixel.** Paint has two coats and a shading of its own, everything else has one. When a layer covered more than half, the pixel became an ordinary surface at once, but still had part of the metal of the base coat and the roughness of the clear coat: a mirror of chrome. Now `hide` keeps count of what is covered. Above half a growing share of the pixels shows only the cover, without the metal of the paint. `scripts/shader_numbers.py` runs these functions on the processor. `paint_cover.slang`, `material_paint.slang`
- **What rain does not wet keeps its reflection ray.** Wet ground under the open sky does without one up to a certain roughness. A material with `rain = 0` would lose its ray as soon as it rains and change after all. Its pixels carry `K_STAY` in the channel of the kinds, as long as they are of no other kind. `material_weather.slang`, `rt_parts.slang`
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
- **A river is one entry for each 20 cm of its length, and the vertex shader makes the 61 points across from it.** The points used to lie in memory, 2.9 KB for each row: 200 km of river would have needed 2.9 GB. `WRow::vert` in `water/course.rs` and `vert_of` in `water_surface.slang` are the same formula, change both.
- **A river leaves out rows with distance, but hardly ever points across.** Two stretches with different steps along the river share a whole row and fit without a gap. With different steps across they would only fit where the row is straight, which waves prevent. So the step across changes at 400 m, where `displace` has faded to nothing. `frame/water/sight.rs`
- **Water behind a house is found out in the same picture, never in the last one.** The box of every stretch is tested against the depth of this picture once all solid things are drawn, and the waves, the surface and its shading start with numbers the card fills in. Asking what the last picture showed would let water come a picture late when the camera steps around the corner. A stretch counts as hidden only if its nearest corner lies behind the farthest depth of all pixels it touches, one pixel more on every side. The box is looked at in up to 32 steps each way: a stretch of a river is wide and flat, and four large squares around it, enough for a model, reach above the roofs into the sky and hide nothing. Eight steps still missed three of four wide stretches. One read of the depth brings the farthest of four points when it lies on their common corner, so every second step is enough, and the first point that shows water ends it: 1,089 reads for a large stretch cost 0.09 ms, as much as the waves they were to save. `scripts/shader_numbers.py` runs this on the processor with a row of houses, `water_hidden.slang`. A blit takes no number from the card, so the copies of the wave maps still run: 0.2 ms on an Arc A750. Water around the camera and water that moves are never asked. `frame/water/cover.rs`, `water_cover.slang`

## Motion blur

- **A pixel is a share of time, not a mean of what lies around it.** Half of the samples follow the fastest movement nearby and count how long something in front covers the pixel, the other half follow the pixel's own movement and give what is seen the rest of the time. Weights by distance, as in the usual recipe, counted a surface's own samples several times over: a trunk stayed solid up to its outline, and the outline has the steps of the small picture. A background that moved by more than half a pixel even hid the smear completely. `blur_mix.slang`
- **Nothing is reached means the pixel's own color counts, the weight is not left out.** Otherwise the one sample that does hit something decides alone, and the smear turns into dots.
- **Where nothing moves on its own, all samples count the share.** With half of them the smear had eight steps. The offset of a pixel spans the whole gap between two samples of the same kind for the same reason.
- **Depth and motion belong to the small picture, so its shift is added, and the pixel itself takes the nearest of the four depths around it.** The color is already sharp there, and a pixel with the color of the trunk and the depth of the sky stays behind as a dotted seam. `post_blur.slang`
- **`tests/blur.rs` runs `blur_mix.slang` itself in `slangi`, against the mean over time.** The interpreter knows neither `min` nor `length`, so the test brings its own. It also gets the product of a vector and a number wrong from the second part on (`float2(10, 2) * -.9` is `-9, -18` in 2026.24.2), so the test moves only sideways and looks only at red.
- **The picture never learns that a wheel turned by more than 30 degrees.** Motion is a straight line between two places. At 51 m/s a wheel turns by about 140 degrees per frame, the line runs almost through the hub, and tyre and rim become rays. The side comes from the speed of the wheel, because above half a turn two poses alone say it runs backwards. Only the last pose is changed, never the wheel itself. `skald-core/src/cars/spokes.rs`

## Upscaling and shaders of the game

- **The upscaler of the light way reads the small picture once for each tile of 8 × 8 pixels**, colour already converted, and shares it: 128 looks instead of 640 at half the resolution. The result is the same to the last bit, `skald perf savings upscale_group` compares both. A tile covers at most 11 pixels of the small picture as long as that is not larger than the big one, otherwise every pixel looks for itself. `raster_smooth.slang`
- **With effects at `low` the glow leaves out its finest blur.** The last step up, from a quarter to half the size, was the most expensive one. The final step mixes both sizes itself with the same weights, and the first step down takes 4 looks instead of 13. `post_bloom.slang`, `post_final.slang`
- **A step of the game that takes too long gets a smaller picture, at most a few times.** A picture that keeps changing its size is worse than a slow one. `frame/screens/watch.rs`
- **Broken shaders of a game are set aside, the engine draws in their place.** Whoever names one has made no mistake. `own/prove.rs`
- **Errors in generated text are caught before the compiler sees them**, because it would report a line nobody knows. `own/parse.rs`
