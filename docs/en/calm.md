# A calm picture

A still picture can be perfect and the film of it unbearable: leaves boil against the sky, far edges crawl, a rock changes its shape at once. `skald calm` measures that. It moves the camera along fixed paths, takes out the movement that belongs there, and says how much unrest is left, in what, and where it comes from.

```sh
skald --game klamm calm                                # all paths, one line each
skald --game klamm calm kronen --without all           # and what each cause adds
skald --game klamm calm kronen --crop 600,100,320,240  # six frames in a row beside how they should look
```

Use it when somebody says "it flickers" and a still picture looks fine, before and after you change grass, trees or a shader, and before a release. It answers a question about movement. For one still picture against another there is [`skald compare`](testing.md), for the upscaler alone [`skald upscale`](upscaling.md#compare-for-yourself), and for a single thing that jumps in an animation [`skald strip`](seeing.md#judging-a-movement).

The command starts a renderer of its own without a window. It needs a graphics card, but no dev mode, and nothing in the game changes.

## The first path

The command needs to know where to move the camera. In a game made with `skald new`, with its scene `start`, write this file:

```toml
# calm.toml
[[path]]                    # slowly along the path, grass at the feet
name = "walk"
scene = "start"
at = 1.5
cam = [0, 1.6, 24]
target = [0, 1.6, 0]
walk = [0, 0, 1.5]
```

```sh
skald calm
```

After a minute or two there are two lines. The numbers are an example, yours are others:

```json
{"flicker_percent": 0.24, "blink_percent": 0.07, "pops_percent": 0.11, "detail_percent": 97.2, "psnr_db": 36.1,
 "worst_frame": [12, 0.31], "gpu_ms": 7.9, "lists_percent": 41, "dry_flicker_percent": 0.24, "path": "walk",
 "restless": [["meadow0", 31.4, 52.8], ["tree0", 9.7, 24.1], ["sky", 27.0, 3.3]], "reference_lod": 0.7}
{"mean": {"paths": 1, "flicker_percent": 0.24, "dry_flicker_percent": 0.24, "blink_percent": 0.07, "detail_percent": 97.2}}
```

Read them in this order:

1. `restless` names who is to blame: the grass covers 31 % of the picture, but causes 53 % of the unrest.
2. Open `cache/calm/walk_map.png`. The bright spots are where it flickers.
3. `skald calm walk --without all` says which part of the renderer does it, see [Causes](#causes).
4. Change one thing, run the same command, compare `flicker_percent`. If `detail_percent` went down with it, you have only made the picture softer.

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
| `worst_frame` | Number of the frame with the most change, from 0, and its flicker in percent. A level of detail that switches shows up here |
| `restless` | The eight models with the most unrest, and `sky` and `water`: name, share of the picture, share of the unrest, both in percent |
| `lists_percent` | How full the lists of visible clusters were at most. Above 100 something is missing in the picture |
| `reference_lod` | Permitted geometry error of the reference in pixels. It gets coarser until everything fits into the lists |
| `gpu_ms` | Time of the whole frame. Only useful if nothing else uses the card |

Pictures go to `cache/calm`: `<path>.png` is the last frame, `<path>_ref.png` how it should look, `<path>_map.png` shows the unrest as light on it, `<path>_strip.png` six frames in a row with the reference above, `<path>_strip_<cause>.png` the same without a cause. Look at them. A number does not see that a tree has lost its shape.

`skald upscale` has a `flicker_percent` too. It compares without moving the frame before along, so the two cannot be compared with each other.

The interface is left out, and so are blur by depth of field, the sway of a camera held in the hand and its roll as soon as a path moves the camera itself: they would be counted as unrest.

### What the numbers mean

There is no limit above which a picture is bad. Three uses make sense:

- **Before and after.** The same path, the same `--size`, `--fps` and `--passes`, once before a change and once after. Differences below what the line `again` shows under `changed_by` are chance.
- **Between things.** `restless` compares the parts of one picture with each other. A model with 5 % of the picture and 40 % of the unrest deserves a look, whatever the total is.
- **Between frames.** A `worst_frame` far above the mean is a jump, not a flicker: something switched there. Look at the strip around that frame.

`flicker_percent` high and `blink_percent` nearly half of it or more: noise that comes and goes from frame to frame. `flicker_percent` high and `blink_percent` low: shapes or edges that change and stay changed. `pops_percent` high and `flicker_percent` low: a few points that flash, usually sparkles on shiny things.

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

The line of a cause looks like this, with `meaning` in words:

```json
{"flicker_percent": 0.13, "blink_percent": 0.05, "pops_percent": 0.04, "detail_percent": 97.0, "psnr_db": 36.6,
 "worst_frame": [7, 0.17], "gpu_ms": 9.8, "lists_percent": 88, "path": "walk", "without": "shapes",
 "meaning": "models as fine as in the reference", "dry_flicker_percent": 0.13, "share_percent": 46}
```

### From the cause to the remedy

| Large share | What it means | What to do |
|---|---|---|
| `shapes` | Something switches or simplifies its geometry where one sees it | More levels for the model, or a finer one. For a player: `graphics.geometry` one step higher |
| `leaves` | Cut-out leaves smaller than a pixel | Fewer and larger leaves in the distance, `far` for grass that nobody misses there |
| `noise`, `indirect` | Light from few rays | More and larger lamps instead of one tiny one, and [`graphics.indirect`](settings.md#all-keys) one step higher |
| `reflections` | Shiny, rough surfaces far away | A higher `rough`, less `wet`, a finer pattern that fades with distance |
| `resolution`, `upscaler` | Too few pixels for the detail | A better mode of the [upscaler](upscaling.md#modes) |
| `sharpening` | Edges are drawn harder than they are | `picture.sharpness` lower |
| `wind` | Things that move by themselves in front of a fine background | Less `wind` in `[env]`, or accept it: a wood in a storm is not calm |
| `particles` | Many small bright ones | Larger and fewer, softer `fade` |
| `foam`, `water_rays` | Water in the sun | Compare `dry_flicker_percent` instead. Water that glitters is meant to |
| none, all small | The unrest comes from the content | Look at `restless`, then at [Your own things](#your-own-things) |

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

| Key | Default | Meaning |
|---|---|---|
| `name` | required | For the command line and the names of the pictures |
| `scene` | required | A scene of the game |
| `at` | 0 | Seconds of game time before the path begins. Give fades and falling things time to end |
| `eval` | `""` | Luau that runs before it starts: move the hero, open a door, set the weather |
| `bot` | – | A bot from `bots/` plays along |
| `cam` | camera of the game | Metres |
| `target` | view of the game | Metres. With `cam` alone the direction of the game's camera stays |
| `fov` | that of the game | Degrees |
| `look` | `[0, 0]` | Degrees to the right and up, once at the start |
| `walk` | `[0, 0, 0]` | Metres per second to the right, up and ahead, level, whatever `look` says |
| `turn` | `[0, 0]` | Degrees per second to the right and up |
| `still` | false | Nothing sways in the wind |

As soon as one of `cam`, `target`, `look`, `walk` and `turn` is there, the path moves the camera and the game no longer does. With none of them you see what the player sees, usually together with a `bot`.

Choose paths that a player really takes, and one for each kind of trouble. Five are enough for most games:

```toml
# calm.toml
[[path]]                    # grass and stones at the feet
name = "walk"
scene = "forest"
at = 1.5
eval = "world:find('hero').pos = v3(0, 0, 20)"
walk = [0, 0, 1.5]
[[path]]                    # everything moves across the picture
name = "turn"
scene = "forest"
at = 1.5
turn = [28, 0]
[[path]]                    # leaves against the sky
name = "crowns"
scene = "forest"
at = 1.5
look = [0, 24]
walk = [0.4, 0, 1]
turn = [3, 4]
[[path]]                    # the far view, standing still: only what moves by itself
name = "view"
scene = "forest"
at = 1.5
cam = [-6, 2, 20]
target = [-1, 5, -30]
walk = [0, 0, 0]
[[path]]                    # a real fight, filmed by the camera of the game
name = "fight"
scene = "arena"
at = 4
bot = "arena"
```

`--frames 20` at 60 fps is a third of a second, so a `walk` of 1.5 covers half a metre. To catch a level of detail that switches somewhere on the way, take `--frames 90` or walk faster.

### Options

| Option | Default | |
|---|---|---|
| `PATH…` | all | Names from `calm.toml` |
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
- A thing you place with a script in every frame: set `pos`, do not remove it and spawn it again. A new thing has no frame before.
- A lamp that flickers on purpose is unrest as well. `eval` can set its `power` for the measurement.

## Time and memory

A path is drawn for the reference with 33 passes for each of its frames at full resolution, then once as the player sees it. Each cause costs one more ride. Causes that change what is to be seen (`indirect`, `reflections`, `fog`, `hair`, `particles`, `wind`, `foam`, `water_rays`) need a reference of their own as well. `--without all` therefore takes several times as long as the plain command: name the causes you suspect. A smaller `--size 1280x720` is faster, but only compare numbers of the same size.

## When something is wrong

| Message | Why | What to do |
|---|---|---|
| `The game has no calm.toml with camera paths, see: skald docs calm` | There is no such file | [The first path](#the-first-path) |
| `calm.toml has no path 'crown'. Available: walk, crowns` | A typing mistake | One of the names in the list |
| `Cause 'leafs' does not exist. Available: shapes, leaves, …` | The same for `--without` | See [Causes](#causes) |
| `The scene has too many clusters for a complete reference. Try a smaller --size` | Even with a coarser reference not everything fits into the lists of the card | `--size 1280x720` |
| `lists_percent` above 100 | The player's picture lacks something as well | Fewer or simpler models in view, see [Limits](performance.md#fixed-limits) |
| Every run gives another number | Few `--passes`, or a script that takes the time from somewhere other than the engine | 32 passes or more, `rand` and `time.now` |
| `gpu_ms` changes from run to run | Something else uses the card | Close it. The other numbers are not affected |
| The strip is missing | It is only made with `--crop x,y,w,h` | Take the place from `_map.png` |

What it cannot see: anything slower than its few frames, such as light that wanders over a minute, a picture that is calm and wrong, and flicker of the screen itself. It judges brightness, not colour: an edge that changes from red to a green of the same brightness counts as calm.

## See also

- [Upscaling](upscaling.md): the part of the picture that has the largest say in this
- [Performance](performance.md): the shortcuts behind `savings`, and what each costs
- [Seeing](seeing.md): all other ways to look at a game without playing it
- [When something goes wrong](troubleshooting.md): other faults of the picture
