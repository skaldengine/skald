# A calm picture

A still picture can be perfect and the film of it unbearable: leaves boil against the sky, far edges crawl, a rock changes its shape at once. `skald calm` measures that. It moves the camera along fixed paths, takes out the movement that belongs there, and says how much unrest is left, in what, and where it comes from.

```sh
skald --game klamm calm                                # all paths, one line each
skald --game klamm calm kronen --without all           # and what each cause adds
skald --game klamm calm kronen --crop 600,100,320,240  # six frames in a row beside how they should look
```

## How it measures

Every path is played twice with the same recording. The first time every frame is drawn at full resolution and averaged from 32 passes, without upscaling, sharpening and noise: that is how it should look. The second time it is drawn as the player sees it. The difference between both is the error of a frame.

A constant error is not unrest. So the error of the frame before is moved along with the surface, by the renderer's own motion vectors, and subtracted. What remains, seen with eyes that blur two pixels, is flicker.

| Value | |
|---|---|
| `flicker_percent` | Mean change of the error from frame to frame, in percent of full brightness. Lower is calmer |
| `dry_flicker_percent` | The same without water. Water moves by itself, so its number is always high. Compare this one |
| `blink_percent` | The part of it that is taken back in the next frame. High with noise, low with shapes that switch |
| `pops_percent` | Pixels that jump by more than 6 percent of full brightness from one frame to the next |
| `detail_percent` | Contrast between neighbouring pixels compared with the reference. If it falls together with the flicker, the picture has only become softer |
| `psnr_db` | Closeness to the reference in decibels, higher is better |
| `worst_frame` | The frame with the most change. A level of detail that switches shows up here |
| `restless` | The models with the most unrest, and `sky` and `water`: name, share of the picture, share of the unrest, both in percent |
| `lists_percent` | How full the lists of visible clusters were at most. Above 100 something is missing in the picture |
| `reference_lod` | Permitted geometry error of the reference in pixels. It gets coarser until everything fits into the lists |
| `gpu_ms` | Time of the whole frame. Only useful if nothing else uses the card |

Pictures go to `cache/calm`: `<path>.png` is the last frame, `<path>_ref.png` how it should look, `<path>_map.png` shows the unrest as light on it, `<path>_strip.png` six frames in a row with the reference above, `<path>_strip_<cause>.png` the same without a cause. Look at them. A number does not see that a tree has lost its shape.

`skald upscale` has a `flicker_percent` too. It compares without moving the frame before along, so the two cannot be compared with each other.

## Causes

`--without` switches causes off one at a time and measures again. `share_percent` is how much calmer the picture gets without it. The shares do not add up to 100: two causes can hide each other.

| `--without` | |
|---|---|
| `shapes` | Models as fine as in the reference. A high share means: leaves, stones and edges are drawn in a coarser shape that does not sit where the true one is |
| `leaves` | The edges of leaves and needles stand still instead of being scattered anew in every frame |
| `fade` | Levels of detail change at once instead of fading. The share should be negative |
| `growth` | Leaves and blades double at once when the level of detail changes, instead of growing into it. The share should be negative |
| `pictures` | Distant trees stay meshes instead of becoming [pictures](land.md#distant-trees). The share should be negative: a picture has mipmaps, a crown of leaves smaller than a pixel has none |
| `lift` | Rays from distant characters start right at their surface. The mesh for rays is coarser there and a few frames old, so they would hit it and the character would be full of dark dots. The share should be negative |
| `shine` | Surfaces that curve within a pixel stay as glossy as from nearby: scales, rivets and edges sparkle in the distance. The share should be negative |
| `kept` | The graphics card keeps nothing from the frame before: every thing is sent again and the world for rays is built anew instead of being adapted. The share should be close to zero |
| `glass` | Every pixel of glass is traced in full, without its [shortcuts](transparency.md#shortcuts) |
| `savings` | None of the [shortcuts](performance.md#shortcuts) of the renderer, those of glass included |
| `noise` | Four rays per pixel instead of one: shadows, indirect light and reflections, and glass without its shortcuts |
| `resolution` | Drawn at full resolution |
| `upscaler` | FSR instead of Skald's own |
| `sharpening` | No sharpening |
| `indirect`, `reflections`, `fog`, `hair`, `particles`, `wind`, `foam` | Without them. The reference is drawn without them too |
| `water_rays` | Sun and mirror image on water without scattered rays, in the reference too |

A negative share means that the picture is calmer with it.

After the causes the normal picture is measured once more, the line with `again`. `changed_by` is how far it is from the first time. Shares below that are chance, and if `gpu_ms` changed, something else used the card.

## Paths

`calm.toml` in the folder of the game:

```toml
[[path]]
name = "crowns"
scene = "forest"
at = 1.5                # seconds into the scene
eval = "hero.pos = v3(0, 0, 20)"   # optional, before it starts
bot = "walk"            # optional: a bot plays, the camera of the game films
cam = [-6, 2, 20]       # where the camera stands. Without it: where the game has it
target = [-1, 5, -30]   # what it looks at
look = [0, 24]          # turned from there, degrees to the right and up
walk = [0.4, 0, 1]      # metres per second to the right, up and ahead
turn = [3, 4]           # degrees per second to the right and up
fov = 50
still = true            # no wind
```

Without `walk` and `turn` the camera of the game stays in charge. `walk = [0, 0, 0]` holds it still.

| Option | Default | |
|---|---|---|
| `--without` | | Causes to switch off, separated by commas, or `all` |
| `--frames` | 20 | Frames to compare. 30 more run before them |
| `--fps` | 60 | |
| `--size` | `1920x1080` | Output |
| `--set KEY=VALUE` | | Setting of the player, for example `graphics.preset=low` |
| `--passes` | 32 | Passes for the reference. With fewer the reference itself is restless: the same path in Klamm gave 0.54 percent with one pass, 0.26 with 8 and 0.20 with 48. Only compare runs with the same number, and do not trust shares below 30. With 1 only `gpu_ms` counts: the reference may then be incomplete |
| `--crop x,y,w,h` | | Part of the picture for the strip |
| `-o` | `cache/calm` | Folder |

## Your own things

If something restless is your own:

- Thin geometry in the distance: give the model levels, or `far` if it does not matter there.
- A thing that shows one of several poses, like the wings of a distant bird: change its `model` instead of hiding one thing and showing another. Then the engine knows where it was a frame ago.
- A pattern in a shader that is finer than a pixel: let it fade to its mean before that. In a [shader of the game](shaders.md) `p.pixel()` is the width of a pixel in metres: `lerp(pattern, .5, saturate(p.pixel() * per_metre * 2))`. In the shaders of the engine `vnoise_seen` and `fbm_seen` do it by themselves.
- A surface that moves by itself has to write where it was, see [Upscaling](upscaling.md#for-new-passes-and-shaders).
