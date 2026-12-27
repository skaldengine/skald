# Upscaling and frame generation

Skald draws the picture smaller than the window and works out the missing pixels from the frames before. Four methods can do that. They take the same input, so you can switch between them while the game runs:

```sh
skald settings graphics.upscaler fsr
skald play --set graphics.upscaler=fsr --set graphics.upscale_mode=performance
skald upscale --list          # what works on this computer, and why the rest does not
```

The player finds it in the menu under Graphics, see [Settings](settings.md#quality).

You need this page when a game is too slow or too soft, when you choose the defaults for your players, or when you write a [shader](shaders.md) and it leaves trails. Nothing has to be switched on: every game made with Skald upscales from the first frame, with the engine's own method and a resolution that follows the frame rate. For everything else that costs time, see [Performance](performance.md).

## First steps

Dev mode with `--headless` holds the resolution fixed, so that pictures can be compared. In a window it follows the frame rate as in the game. With one of them running:

```sh
skald settings graphics.upscale_mode native        # every pixel drawn
skald look --at hero --out cache/native.png
skald settings graphics.upscale_mode performance   # half the width and height, a quarter of the pixels
skald look --at hero --out cache/performance.png
skald perf                                         # what each pass takes now
```

In the second picture fine grass and far twigs are a little softer, the rest looks the same. The passes that trace, light and denoise get faster, because they have a quarter of the pixels to do. `upscale` hardly changes, it writes the pixels of the window.

What you want for your players from the first start belongs into the game:

```toml
# settings.toml
[defaults]
"graphics.upscaler" = "fsr"
"graphics.upscale_mode" = "auto"
"picture.sharpness" = 80
```

These are defaults, not rules: whoever changes them in the menu keeps their own. [Settings](settings.md#a-games-own-options-settingstoml) has the rest of that file.

### Which to choose

| Situation | |
|---|---|
| You do not know yet | `skald` with `auto` |
| A calm picture matters more than the last bit of detail: woods, wires, slow camera | `skald` |
| Buildings, machines, hard edges, and the picture looks soft | `fsr`, `quality` |
| Pictures for a shop page | `skald settings graphics.upscale_mode native`, or `skald shot` |
| A weak card | `performance` and `graphics.preset low`. `ultra` is the last resort: a ninth of the pixels |
| A card that has time to spare | `native` smooths without enlarging, then higher [quality](settings.md#quality) |
| A pixel-exact picture in 2D | This page does not apply, see [2D](2d.md) |

| `graphics.upscaler` | | Comes with Skald | Tested |
|---|---|---|---|
| `skald` | The engine's own, the default. The cheapest, and calm on thin things such as grass and wires | yes | Intel Arc |
| `fsr` | AMD FSR 3.1, ported from AMD's source to Slang. A little sharper, 0.2 ms slower, takes more memory | yes | Intel Arc |
| `xess` | Intel XeSS 2 or 3. A neural network, runs on every card and fastest on Intel's | [no](#xess-and-dlss) | **not with the real library** |
| `dlss` | NVIDIA DLSS through Streamline. GeForce RTX only | [no](#xess-and-dlss) | **not at all** |

If the chosen method is missing or fails, Skald's own takes over from the next frame on and a line in the log says why. A game never stops because of it.

## Modes

Every method knows the same five modes. A mode is a share of the output resolution:

| `graphics.upscale_mode` | Share | Drawn at 2560 × 1440 |
|---|---|---|
| `native` | 1.0 | 2560 × 1440, only smoothing |
| `quality` | 0.667 | 1707 × 960 |
| `balanced` | 0.588 | 1505 × 847 |
| `performance` | 0.5 | 1280 × 720 |
| `ultra` | 0.334 | 855 × 481 |

With `auto`, the default, the resolution moves between 45 and 75 % and [follows the frame rate](performance.md#what-the-engine-does-by-itself). With `custom` it is the share in `graphics.resolution`. That works with every method. FSR and Skald's own keep their history when the resolution changes, XeSS and DLSS are started for a range of resolutions.

A smaller share costs detail where there are few frames to learn from: at the edges of fast things, behind something that moves away, and right after a cut. A picture that stands still becomes almost as sharp as `native` after a few frames.

The interface, texts and everything a script [draws](ui.md) are never enlarged. They are drawn at the resolution of the window.


### What to expect

Measured with `skald upscale` at 2560 × 1440 on an Intel Arc A750, against pictures at full resolution averaged from 32 passes. Every scene is in motion:

| | Lab, wires and a turning wheel | Lab, running through grass | Klamm, forest path |
|---|---|---|---|
| `skald`, quality | 26.6 dB, 82 % detail | 27.0 dB, 67 % | 27.5 dB, 81 % |
| `fsr`, quality | 27.2 dB, 91 % | 27.6 dB, 85 % | 26.7 dB, 98 % |
| `skald`, performance | 25.7 dB, 69 % | 26.0 dB, 57 % | 26.2 dB, 74 % |
| `fsr`, performance | 26.0 dB, 76 % | 26.3 dB, 71 % | 25.5 dB, 87 % |

FSR shows more detail everywhere. In dense leaves Skald's own is closer to the reference, because FSR makes them more restless. Both lose parts of a wire that is thinner than a pixel.

What they cost at the same size. Other programs used the card at the same time, so read these as about right, not exact:

| | Time | Extra memory |
|---|---|---|
| `skald` | 1.2 to 1.3 ms | none |
| `fsr`, quality | 1.5 to 1.6 ms | 76 MB |
| `fsr`, performance | 1.5 ms | 45 MB |
| [Frame generation](#frame-generation) | 0.55 ms | 61 MB |

## Compare for yourself

`skald upscale` plays a scene or a bot, draws every frame once per method and once at full resolution with 48 passes, and compares:

```sh
skald upscale --scene upscale --at 2 --modes quality,performance
skald upscale --bot weg --at 40 --crop 900,400,640,400     # a bot of your game
```

It starts measuring once the method really works, and ends with an error if the method gives up. It writes `strip.png`, one row per method and one column per moment, at full size, and one line of JSON per method:

```json
{"run": "fsr quality", "result": {"psnr_db": 27.6, "wrong_percent": 4.812, "flicker_percent": 0.934, "detail_percent": 85.1,
 "upscaler": "fsr", "mode": "quality", "render": [1707, 960], "output": [2560, 1440], "upscale_ms": 1.55, "gpu_ms": 14.2, "extra_mb": 76}}
```

The numbers are an example. Beside `strip.png` there are `reference.png` and one picture for each method and mode, such as `fsr_quality.png`: the last frame. The first row of the strip is the reference.

| Value | |
|---|---|
| `psnr_db` | Closeness to the reference in decibels, higher is better |
| `wrong_percent` | Pixels whose brightness is off by more than a tenth |
| `flicker_percent` | Mean change from frame to frame that the reference does not have |
| `detail_percent` | Contrast between neighbouring pixels compared with the reference. Above 100 means noise or oversharpening |
| `upscale_ms`, `gpu_ms` | Time of the upscaler and of the whole frame |
| `extra_mb` | Memory that only this method needs |

| Option | Default | |
|---|---|---|
| `--list` | | Only list the methods, their modes and whether they work here |
| `--methods` | all that work | `skald`, `fsr`, `xess`, `dlss`, separated by commas |
| `--modes` | `quality,performance` | |
| `--scene NAME` | that of the bot, or the start scene | |
| `--bot NAME` | | A bot from `bots/` plays |
| `--eval CODE` | | Luau that runs before the first frame. May be repeated |
| `--at SECS` | 1 | When the comparison begins |
| `--frames` | 24 | How many frames to compare |
| `--fps` | 60, with `--between` 120 | 20 to 480. Fewer frames per second mean larger steps, which is harder |
| `--size` | `2560x1440` | Output |
| `--crop x,y,w,h` | middle | Part of the picture on the sheet |
| `--shown` | 4 | Moments on the sheet |
| `--passes` | 48 | Passes for the reference |
| `--between` | | Check [frame generation](#frame-generation) instead |
| `-o` | `cache/upscale` | Folder |

How to read the numbers:

- Compare the rows of one run with each other, never with those of another scene.
- `psnr_db` and `detail_percent` pull in different directions. A soft picture is close on average and has little detail, a sharp one with noise the other way round. The better method is the one that is ahead in one and not behind in the other.
- Take a scene in which something moves. Standing still, all methods look alike.
- Then look at `strip.png` at full size. A trail behind an arm costs a hundredth of a decibel and is what everybody sees.

For a comparison of your own game, let a bot walk its worst place:

```sh
skald upscale --bot walk --at 4 --methods skald,fsr --modes quality,balanced,performance --crop 900,500,500,300
```

## Frame generation

```sh
skald settings graphics.frame_generation 1
skald play --set graphics.frame_generation=1
```

Off by default. Between every two drawn frames the graphics card computes one more from their movement, and the window shows both at even distance. The interface of the game is drawn on each of them separately and stays sharp. It works with every upscaler, needs nothing from outside and runs on every card with a second queue that can show pictures. Without one, a line in the log says so and nothing changes.

What it does not do:

- **It does not make the game respond faster.** The drawn frame has to wait for half a frame time so that the computed one can come first. At 60 drawn frames per second that is about 8 ms more between the button and the picture, at 30 about 17 ms, plus the time for computing. Movement looks smoother, it does not feel more direct.
- It is not a cure for a low frame rate. Below about 50 drawn frames per second the errors at the edges of moving things become visible, because they move further from frame to frame.
- Things without movement of their own in the picture, such as particles, smoke, shadows, reflections and light, follow the surface behind them. Between two frames they are blended.

At a cut, when a scene starts and after loading, nothing is computed: there is no frame before that it could start from. When the world is [moved](scene-format.md#zone-parts-of-a-large-world) at the seam between two scenes, the movement is corrected, and it simply continues.

To check it, `skald upscale --between` draws every step for real, then draws only every second one and computes the others, and compares both. `previous_frame_again` and `both_blended` in the result say how far off a picture would be without it. The answer is one line:

| Value | |
|---|---|
| `generated` | The computed frames against the drawn ones of the same moment: `psnr_db`, `wrong_percent`, `flicker_percent`, `detail_percent` as above |
| `previous_frame_again` | The same if the frame before were shown twice, which is what happens without frame generation |
| `both_blended` | The same if both neighbours were laid over each other |
| `drawn_every_second_time` | The drawn frames against themselves: they are not quite equal either, because every second one before them is missing. `generated` cannot be better than this |
| `worst_frame`, `worst_frame_wrong_percent` | Which one was the furthest off |
| `cost` | `gpu_ms` and `extra_mb` |

`drawn.png`, `generated.png` and `blended.png` show the worst frame, `between.png` several in a row.

## Latency

Waiting happens before the input is read, not after it: the engine first waits for the graphics card and the screen, then reads buttons and mouse, calculates the step and draws. With `display.low_latency` (on by default) it also begins each frame as late as possible, so that no finished frame stands in line in front of the graphics card. That is what NVIDIA calls Reflex and AMD calls Anti-Lag, done by the engine itself, without anything from the driver and on every card. NVIDIA's and AMD's own versions are not connected. When the picture is [drawn beside the game](performance.md#drawing-beside-the-game), it waits in the same place for that picture or for the graphics card, whichever is done later.

`skald play --bench 20 --no-vsync` reports `input_to_picture_ms`: the time from reading the input until the graphics card has finished the picture, and with frame generation until it is shown. What the screen and the mouse add cannot be measured by a program.

How much `display.low_latency` gains has not been measured reliably. In a light scene at 720p it was 7.9 instead of 8.3 ms, which is within the noise. It should matter most where the graphics card is the bottleneck.

Waiting as long as possible is only safe if the engine is ready in time. If the operating system wakes it too late, or a step takes longer than the one before, the graphics card runs out of work and the frame is late. So every frame is sent off a little earlier than necessary. This margin follows what really happened:

- Every frame tells how much of the margin it needed. The next ones get the most that any frame of the last ten seconds needed, plus 0.3 ms. The margin is at least 1.5 ms and at most 9.5 ms.
- One late frame is enough for the margin to grow. It shrinks only when ten seconds passed without a frame that needed it.
- For the time of the graphics card the shortest of the last 16 frames counts. If a frame takes longer than that, it only waits a moment. If the engine expected too much, the card would stand still.
- After a late frame the engine counts from the moment that frame was sent off, and sleeps as before. It neither begins the next one at once nor waits for two after that, which would look like a hitch although no time was lost.
- A late frame does not count if the screen or the desktop gave back the picture of the window too late, or if it was later than a whole frame, as after loading. An earlier start would not have helped.

If frames are late five times within ten seconds all the same, low latency steps aside for a minute, as if it were off, and the log says so. If the trouble comes back within five minutes after that, the next pause is twice as long, up to 16 minutes. The setting itself stays as it is.

The rule was tried on invented delays and not yet measured in a game. `SKALD_LATENCY=old` in the environment brings back the earlier one, which started 1 ms earlier after a late frame, took back 1 % with every good one and never stepped aside. `--bench` says under `low_latency` which rule was used and [what it did](performance.md#stutters).

## XeSS and DLSS

These two are closed libraries of Intel and NVIDIA. Skald does not contain them, does not download them and accepts no licence for you:

```sh
powershell -ExecutionPolicy Bypass -File scripts/upscalers.ps1
```

says which files are missing, where they are and which licence applies. Put them into `tools/upscalers/`. In a finished game they belong next to the program. Whoever passes them on has to follow their licences: Intel's allows it together with the licence text, NVIDIA's has further conditions.

Skald loads them only from these two folders and always with the full path. Automatic updates of DLSS over the network are switched off.

**DLSS has never run in Skald.** It is written after NVIDIA's documentation, and the memory layout is checked against the official headers, but there was no GeForce card to try it on. XeSS has been written the same way. The first person with the libraries should expect surprises and compare with `skald upscale --methods skald,xess,dlss`.

FSR 4 exists for Vulkan only as a signed library under a licence of its own and is not connected. XeSS frame generation and XeLL need Direct3D 12.

## When something is wrong

`skald upscale --list` is the first thing to ask. It names each method with its modes, `note` with the version or the origin, and `missing` with the reason why it does not work, `null` if it does:

```json
{
  "id": "xess",
  "label": "Intel XeSS",
  "modes": [["native", 1.0], ["quality", 0.667], ["balanced", 0.588], ["performance", 0.5], ["ultra", 0.334]],
  "frames": [1],
  "note": "libxess.dll is not installed, see: skald docs upscaling.",
  "missing": "libxess.dll is not installed, see: skald docs upscaling."
}
```

`frames` is empty if the card cannot do frame generation.

| What you see | Why | What to do |
|---|---|---|
| `Upscaler 'fsr4' does not exist. Available: skald, fsr, xess, dlss` | A typing mistake in `--methods` | One of the four |
| `Mode 'fast' does not exist. Available: native, quality, balanced, performance, ultra` | The same in `--modes`. `auto` and `custom` are settings, not modes to measure | One of the five |
| `The upscaler 'dlss' does not work here: …` | The library or the card is missing | The text after the colon says which |
| `… is switched off, Skald's own upscaler takes over: …` in the log | The method failed while the game ran | Nothing for the player. Report the reason after the colon |
| `Nothing to compare: name at least one of --methods and --modes` | An empty list | Leave the option out |
| `No frame generation: this graphics card has no second queue that can show pictures` | The card cannot do it | Nothing, the game goes on without |
| A thing leaves a trail | It moves, but writes no movement | [For new passes and shaders](#for-new-passes-and-shaders). In a script: set `pos` instead of making a new thing in each frame |
| A thing jumps and smears for a moment | It was moved a long way within one frame | For the camera say that it is a cut, see [`cam`](scripting.md) |
| Particles and spray are blurred | They have no depth and no movement of their own, so the past counts little there | As wanted. A mode with more pixels helps |
| The picture gets softer now and then | `auto` has lowered the resolution, because the card was too slow | `skald perf` in that place. For a fixed resolution `graphics.upscale_mode quality` |
| Everything flickers in the distance | Things finer than a pixel | [A calm picture](calm.md) |
| `skald set quality.scale 0.5` has gone the next time | It is only for trying out | `graphics.upscale_mode` in `settings.toml` |

## For new passes and shaders

What the upscalers get, all at the internal resolution:

| | |
|---|---|
| Colour | Before exposure and tone curve |
| Depth | Reversed: 1 at the near plane (0.05 m), 0 is the sky |
| Movement | Where the pixel was in the last frame minus where it is now, in parts of the picture, without the jitter of the camera |
| Mask, red | How little the past can be trusted here: particles, spray, foam. 0 to 1 |
| Mask, green | How much of the colour does not belong to the surface that wrote depth and movement: reflections, water, fire. 0 to 1 |

- A surface that moves by itself, such as wind in leaves or a skinned character, has to calculate its place in the last frame and write the difference as movement. Otherwise it leaves a trail.
- A pass that draws something transparent without depth has to add its opacity to the mask. The particle pass has two attachments for that: colour and mask.
- `skald look --debug 9` shows the movement as colour, `--debug 10` what is left when the last frame is moved along. Whatever lights up there has wrong movement, or changes its brightness.
- Menus get the list from `Renderer::upscalers`: name, modes, number of computed frames, and why a method is missing.
