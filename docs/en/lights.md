# Lights

Every lamp casts traced shadows, shows in reflections and draws its shape into fog. There can be thousands of them. The keys on this page work in `[[light]]`, for lamps that stand in the scene, and in the `light` of an [entity](scene-format.md#entity-a-thing), for lamps that move with it.

```toml
[[light]]                       # a projector
kind = "spot"
pos = [0, 14, -38]
target = [0, 7, -30]
outer = 11
texture = "rose"                # lights/rose.png
power = 9000
range = 60

[[entity]]                      # a paper screen that glows
model = "screen"
pos = [3.5, 0, -8]
light = { kind = "rect", pos = [0, 1, 0], dir = [0, 0, 1], size = [1.1, 1.9], kelvin = 2600, power = 5 }

[[entity]]                      # a lantern: its glowing panes are the lamp
model = "lantern"
glow = 1
light = { kind = "mesh", curve = "candle" }
```

## Kinds

| `kind` | Shape | `size` |
|---|---|---|
| `"point"` | A ball of `radius`, shines all around. The default. | |
| `"spot"` | The same ball behind a hood: full light up to `inner`, none from `outer` on | |
| `"rect"` | A glowing rectangle: window, sign, screen | Width and height |
| `"disc"` | A glowing disc | Diameter, the second number is ignored |
| `"tube"` | A glowing rod across `dir`, as thick as twice `radius` | Length, the second number is ignored |
| `"mesh"` | Everything that glows on the model of the entity | |

A mesh light takes its colour and strength from `emissive` of the material and the `glow` of the entity, so changing `glow` changes both. `power` and `color` only multiply it, by default with 1. The model needs a material with `emissive` when it is loaded. Characters cannot be mesh lights, but they can carry an entity that is one. Without `light`, glowing parts still brighten their surroundings through indirect light. That costs nothing extra, but it is noisy when the glowing part is small and bright.

## Keys

| Key | Default | Meaning |
|---|---|---|
| `kind` | `"point"` | See above |
| `pos` | `[0, 1, 0]` | On an entity: relative to it |
| `dir` | `[0, -1, 0]` | Where it shines. On an entity the direction turns with it. |
| `target` | – | Instead of `dir`: a point in the world it aims at |
| `roll` | 0 | Turns rectangles, rods and pictures around `dir`, in degrees. Without it, the width is horizontal. A rod with `roll = 90` stands upright. |
| `color` | `[1, 0.45, 0.14]` | Linear RGB. White for mesh lights and with `kelvin`. |
| `kelvin` | 0 | Colour temperature, 1000 to 20000: 1900 candle, 2700 light bulb, 6500 daylight, 10000 blue sky. `color` then acts as a filter. |
| `power` | 10 | See [Strength](#strength) |
| `unit` | `"power"` | `"power"`, `"lm"`, `"cd"` or `"nits"` |
| `radius` | 0.15 | Size of the source in metres. Larger gives softer shadows. |
| `range` | 18 | Beyond this distance the light has no effect |
| `inner`, `outer` | 0.6 × `outer`, 35 | Edges of the cone in degrees, counted from its middle, `outer` between 1 and 179. Setting `inner` gives a cone to other kinds as well. |
| `size` | `[1, 1]` | See above |
| `texture` | `""` | A picture or a profile, see [Pictures and profiles](#pictures-and-profiles) |
| `channels` | `[]` | See [Channels](#channels) |
| `two_sided` | false | Rectangles and discs shine to both sides |
| `visible` | automatic | Draw the glowing surface itself. On for rectangles, discs and rods, off for the rest. |
| `shadow` | true | |
| `gap` | 0 | Nothing closer to the source than this casts a shadow. For lamps inside a housing that is not transparent. |
| `fog` | 1 | Strength in fog, 0 = no visible beam |
| `flicker` | 0 | Simple unsteadiness, 0.1 = slight |
| `curve` | – | See [Change over time](#change-over-time) |

## Strength

`power` is the light that arrives at a distance of one metre in the direction of `dir`. A camp fire has 14, a candle about 0.1 to 0.5 depending on how dark the scene is. With another `unit` the number comes from the real world, and 1 `power` corresponds to 10 candela:

| `unit` | Meaning | Example |
|---|---|---|
| `"lm"` | Luminous flux of the whole lamp. A narrower cone makes it brighter. | Candle 12, light bulb 800, stage light 10000 |
| `"cd"` | Luminous intensity along `dir` | Candle 1, car headlight 30000 |
| `"nits"` | Luminance of the glowing surface. A larger surface gives more light. | Screen 300, lit paper lantern 2000 |

## Pictures and profiles

Files in `lights/` of the game folder or of `cache/art`, named without their ending:

- `lights/<name>.png` with an edge of 256, 512, 1024 or 2048 pixels. In front of a spot light it works as a projector: stained glass, leaves, blinds. On a rectangle it is the glowing picture itself. A spot light shows the largest circle inside the picture, the square corners are cut off by the cone.
- `lights/<name>.ies`: the measured light distribution of a real lamp, as manufacturers offer them (LM-63, type C, `TILT=NONE`). The brightest direction counts as 1, so the strength still comes from `power`. Give the lamp a wide cone, for example `outer = 89`, so that it does not cut the profile off.

They are loaded at the start of the game. Restart the dev mode after you add or change one.

## Channels

Numbers from 1 to 8 decide which lamp lights which thing. An entity listens to `channels = [1]` unless it says otherwise, and a lamp without `channels` lights everything. So a rim light for the hero alone has `channels = [2]`, and the hero `channels = [1, 2]`. Lamps with channels still appear in fog. Switch that off with `fog = 0`. Skin and hair always listen to channel 1 only.

## Change over time

`curve` multiplies the strength:

| `curve` | |
|---|---|
| `"candle"` | Calm flame that twitches now and then |
| `"torch"` | Restless flame, which also moves a little |
| `"broken"` | Loose contact: on most of the time, then some dropouts |
| `"pulse"` | Slow breathing |
| `"beacon"` | One flash per second |
| `[[0, 1], [4, 0.6], [8, 1]]` | Your own: `[second, factor]`, repeated after the last point. At least two points, the first at second 0, each later than the one before |

Every lamp runs with its own offset, except with points of your own.

## In scripts

```lua
lantern:light{ kind = "spot", outer = 30, power = 40 }  -- change some keys, or add a lamp
local now = lantern:light()                             -- a table with all keys, nil without a lamp
lantern:light(false)                                    -- remove it
lantern.power = 0                                       -- off, but still there
hero.channels = { 1, 2 }
lantern:attach(hero, "hand")                            -- carry it
```

`skald query <name>` shows position, direction, cone and size of a thing's lamp, `skald query lights` those of all `[[light]]` in the scene.

## Fog and dust

Beams become visible in [fog](scene-format.md#env-light-weather-look) and [`[[mist]]`](scene-format.md#mist-spray-and-haze). A box of thin, even mist (`density = 0.01`, `clumps = 0.3`) makes a room feel full of air without hiding its far end. `env.dust` and `dust` on a mist add motes that light up only where light falls.

`fog_far` sets how far the shafts reach. The volume always has the same number of cells, so a larger value makes nearby shafts softer. 60 to 120 suits most scenes.

## Cost

The time does not depend much on the number of lamps, because every pixel sends one shadow ray towards one of them. What counts is how many reach the same place: up to twelve are weighed exactly, beyond that the engine draws lots and learns from neighbouring pixels and earlier frames which lamps matter. So keep `range` as small as it looks right. Two thousand candles with a range of 5 m are fine, two thousand with a range of 50 m are noisy.

`skald perf` shows the number of burning lamps under `lights`. The limit is 16384, beyond that the farthest stay dark. At most 48 glowing surfaces are drawn at once, the largest on screen first.

To judge noise, compare with a picture that is not denoised but averaged over many frames:

```sh
skald --game labor shot --scene licht --at 1 -o a.png                    # as the player sees it
skald --game labor shot --scene licht --at 1 --reference 2000 -o ref.png # the same moment without noise
```

In dev mode `skald set quality.reference true` and `skald look --frames 2000` do the same. The average starts again whenever the camera moves.

Averaged pictures made on an Intel card before 23 December 2026 cannot be trusted: they showed the light of the view that was on the screen before the averaging began. Make them again with the commands above. Pictures from `skald compare` are not affected, they are denoised like the game.
