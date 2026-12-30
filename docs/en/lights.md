# Lights

Every lamp casts traced shadows, shows in reflections and draws its shape into fog. There can be thousands of them. The keys on this page belong into the `light` of an [object](objects.md): a lamp alone is an object with nothing but a place and a `light`, a lantern has a model as well. In a scene of [the older form](objects.md#beside-the-old-form) they stand in `[[light]]` or in the `light` of an `[[entity]]`.

For the sun, the moon and the sky use [`[env]`](scene-format.md#env-light-weather-look) or [`[sky]`](weather.md#sky), for a burning fire [`[fire]`](scene-format.md#fire), which brings its own lamp, and for a spark or an explosion the `light` of an [effect](effects.md). How bright the picture as a whole is, is a matter of [exposure](picture.md).

## The first lamp

Three steps, in a new game with a flat floor and a cube:

```sh
skald new lamps --kind empty
cd lamps
skald dev
```

That game begins on a sunny day, and a lamp of 20 is invisible against a sun of 8 and a bright sky. So make it night first. Change these lines of `[env]` in the scene:

```toml
# scenes/start.toml, in [env]
sun_strength = 0.3
sun_color = [0.55, 0.70, 1.0]
sky = 0.12
clouds = 0.1
zenith = [0.004, 0.008, 0.020]
horizon = [0.010, 0.016, 0.030]
exposure = 1.4
```

The cube is now a dark shape on a dark floor. Add a lamp at the end of the same file:

```toml
# scenes/start.toml, at the end
[[object]]
name = "lamp"
pos = [1.2, 1.6, 1.0]
light = { kelvin = 2700, power = 20, range = 12 }
```

A warm pool of light appears on the floor and the cube throws a soft shadow away from it. The lamp itself is not to be seen: a `light` is only the light, the lantern around it is a model. Now try one change after the other, each is visible as soon as the file is saved:

| Change | What you see |
|---|---|
| `radius = 0.02` | A hard edge on the shadow |
| `radius = 0.6` | The shadow is sharp only where the cube nearly touches the floor, and dissolves further away |
| `kind = "spot"` and `outer = 20` | A round spot straight below the lamp, because `dir` points down unless you say otherwise |
| `target = [0, 0.9, 0]` with it | The cone turns to the cube |
| `curve = "candle"` | The light trembles like a flame |
| `fog = 0.03` in `[env]` | The cone stands in the air as a beam |

A script finds the lamp by its name, `world:find("lamp")`, and an object below another one moves along with it: `name = "cube/lamp"` is a lamp that the cube carries, its `pos` counts from the cube.

The source is at the origin of the object. `light = { pos = [0, 0.4, 0], … }` puts it higher, for the flame in a lantern that stands on its foot.

## Which lamp for what

```toml
[[object]]                      # a projector
name = "projector"
pos = [0, 14, -38]
[object.light]
kind = "spot"
target = [0, 7, -30]
outer = 11
texture = "rose"                # lights/rose.png
power = 9000
range = 60

[[object]]                      # a paper screen that glows
model = "screen"
pos = [3.5, 0, -8]
light = { kind = "rect", pos = [0, 1, 0], dir = [0, 0, 1], size = [1.1, 1.9], kelvin = 2600, power = 5 }

[[object]]                      # a lantern: its glowing panes are the lamp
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
| `"mesh"` | Everything that glows on the model of the object | |

A mesh light takes its colour and strength from `emissive` of the material and the `glow` of the object, so changing `glow` changes both. `power` and `color` only multiply it, by default with 1. The model needs a material with `emissive` when it is loaded. Characters cannot be mesh lights, but they can carry an object that is one. Without `light`, glowing parts still brighten their surroundings through indirect light. That costs nothing extra, but it is noisy when the glowing part is small and bright.

The glowing parts of a model are gathered into at most 128 pieces, and every one shines from its own place. That is enough for the panes of a lantern or the letters of a sign. A chandelier with hundreds of small bulbs in one model is better lit by a few point lights.

A rough guide:

| You want | Take |
|---|---|
| A candle, a bulb, a torch, a glow in a corner | `"point"` |
| A torch in the hand, a headlight, a stage light, light through leaves | `"spot"`, with a picture for the leaves |
| A window by day seen from inside, a screen, a lit sign, soft light for a face | `"rect"` |
| A round paper lamp, the opening of a tunnel | `"disc"` |
| A neon tube, a light strip | `"tube"` |
| A lantern whose own panes should shine and be seen in reflections | `"mesh"` |

## Keys

| Key | Default | Meaning |
|---|---|---|
| `kind` | `"point"` | See above |
| `pos` | `[0, 0, 0]` | Metres, from the origin of the object. In the older form, and in `world:spawn` of a script, the default is `[0, 1, 0]`, and in `[[light]]` it is the place in the world. In a [2D scene](2d.md) two numbers, a third is the height in front of the plane |
| `dir` | `[0, -1, 0]` | Where it shines, of any length but 0. The direction turns with the object. |
| `target` | – | Instead of `dir`: a point in the world it aims at. It is a place in the world, so the lamp keeps aiming at it while the thing moves |
| `roll` | 0 | Turns rectangles, rods and pictures around `dir`, in degrees. Without it, the width is horizontal. A rod with `roll = 90` stands upright. |
| `color` | `[1, 0.45, 0.14]` | Linear RGB. White for mesh lights and with `kelvin`. |
| `kelvin` | 0 | Colour temperature, 1000 to 20000: 1900 candle, 2700 light bulb, 6500 daylight, 10000 blue sky. `color` then acts as a filter. |
| `power` | 10 | See [Strength](#strength) |
| `unit` | `"power"` | `"power"`, `"lm"`, `"cd"` or `"nits"` |
| `radius` | 0.15 | Size of the source in metres. Larger gives softer shadows. |
| `range` | 18 | Metres. Beyond this distance the light has no effect. It fades out towards it, so half the range is still nearly untouched |
| `inner`, `outer` | 0.6 × `outer`, 35 | Edges of the cone in degrees, counted from its middle, `outer` between 1 and 179. Setting `inner` gives a cone to other kinds as well. |
| `size` | `[1, 1]` | See above |
| `texture` | `""` | A picture or a profile, see [Pictures and profiles](#pictures-and-profiles) |
| `channels` | `[]` | See [Channels](#channels) |
| `two_sided` | false | Rectangles and discs shine to both sides |
| `visible` | automatic | Draw the glowing surface itself. On for rectangles, discs and rods, off for the rest. With `false` the camera does not see it, but paint, metal, wet stone and glass still mirror its shape, as with a soft box in a photo studio |
| `shadow` | true | `false`: shines through everything. For a faint fill light, never for a main lamp: it lights the room behind the wall as well |
| `gap` | 0 | Nothing closer to the source than this casts a shadow. For lamps inside a housing that is not transparent. |
| `fog` | 1 | Strength in fog, 0 = no visible beam |
| `flicker` | 0 | Simple unsteadiness, 0.1 = slight: the strength swings by up to this share, about twice and four times a second. It works together with `curve` |
| `curve` | – | See [Change over time](#change-over-time) |

## Strength

`power` is the light that arrives at a distance of one metre in the direction of `dir`. A camp fire has 14, a candle about 0.1 to 0.5 depending on how dark the scene is. With another `unit` the number comes from the real world, and 1 `power` corresponds to 10 candela:

| `unit` | Meaning | Example |
|---|---|---|
| `"lm"` | Luminous flux of the whole lamp. A narrower cone makes it brighter. | Candle 12, light bulb 800, stage light 10000 |
| `"cd"` | Luminous intensity along `dir` | Candle 1, car headlight 30000 |
| `"nits"` | Luminance of the glowing surface. A larger surface gives more light. | Screen 300, lit paper lantern 2000 |

Light grows weaker with the square of the distance: a lamp of 20 gives 20 at one metre, 5 at two and 0.8 at five. Close to the source it stops growing, because the source has a size: at the distance `radius` it is half of what a tiny source would give.

What the units become, for those who want to calculate:

| `unit` | `kind` | `power` that comes out |
|---|---|---|
| `"cd"` | all | value / 10 |
| `"lm"` | `point` | value / 125.7 (a whole sphere) |
| `"lm"` | `spot` | value / (10 × solid angle of the cone, its soft edge counted by 13/35) |
| `"lm"` | `rect`, `disc` | value / 31.4, with `two_sided` / 62.8 |
| `"lm"` | `tube` | value / 98.7 |
| `"nits"` | `rect` | value × width × height / 10 |
| `"nits"` | `disc` | value × π × diameter² / 40 |
| `"nits"` | `tube` | value × length × 2 × `radius` / 10 |
| `"nits"` | `point`, `spot` | value × π × `radius`² / 10 |

A light bulb of 800 lm is `power` 6.4 as a point. The same 800 lm in a cone with `outer = 20` are more than twenty times as bright inside it. With a unit other than `"power"` the colour does not change the brightness: a red and a white lamp of 800 lm look equally bright to the eye. With `"power"` they do not, there a darker `color` is a weaker lamp.

Real numbers only pay off when everything in the scene has them, the sun included. In a night scene that is exposed for candles, a stage light of 10000 lm is a white hole. Most scenes are easier to build with `"power"` and the eye.

## Pictures and profiles

Files in `lights/` of the game folder or of `cache/art`, named without their ending:

- `lights/<name>.png` with an edge of 256, 512, 1024 or 2048 pixels. In front of a spot light it works as a projector: stained glass, leaves, blinds. On a rectangle it is the glowing picture itself. A spot light shows the largest circle inside the picture, the square corners are cut off by the cone.
- `lights/<name>.ies`: the measured light distribution of a real lamp, as manufacturers offer them (LM-63, type C, `TILT=NONE`). The brightest direction counts as 1, so the strength still comes from `power`. Give the lamp a wide cone, for example `outer = 89`, so that it does not cut the profile off.

They are loaded at the start of the game. Restart the dev mode after you add or change one. If both exist under one name, the profile wins.

The picture is multiplied with the colour of the lamp, so a coloured window wants `color = [1, 1, 1]` or a `kelvin`; the default colour is the orange of a fire. `roll` turns the picture around the beam. A small `radius` keeps it sharp: with `radius = 0.06` the tracery of a window can be read on the floor, with 0.4 it is a blur of colours.

## Channels

Numbers from 1 to 8 decide which lamp lights which thing. An object listens to `channels = [1]` unless it says otherwise, and a lamp without `channels` lights everything. So a rim light for the hero alone has `channels = [2]`, and the hero `channels = [1, 2]`. Lamps with channels still appear in fog. Switch that off with `fog = 0`. Skin and hair always listen to channel 1 only. For a light that goes with a figure there is [`[key_light]`](picture.md#key_light-light-that-follows-a-figure).

```toml
[[object]]                      # hears both channels
name = "statue"
model = "statue"
pos = [5.3, 0, -15]
channels = [1, 2]

[[object]]                      # a cold rim from behind that meets the statue and not the wall
name = "rim"
pos = [2.4, 3.2, -13.4]
[object.light]
kind = "spot"
target = [5.3, 1.2, -15]
outer = 26
channels = [2]
color = [0.35, 0.62, 1.0]
power = 16
range = 9
fog = 0
```

A `[fire]` has `channels` too. Skin next to a real flame soon looks orange, because the light of a fire is very saturated and the eye gets used to it. A second fire in the same place without a flame of its own gives people a paler light, and both flicker alike:

```toml
[fire]                          # the flame, and its light on the ground
pos = [0, 0, -2]
channels = [2]
color = [1.6, 0.5, 0.17]

[[object]]                      # the same light for everything on channel 1, less saturated
pos = [0, 0, -2]
fire = { bright = 0, color = [1.6, 0.65, 0.35], fog = 0, channels = [1] }

[[object]]
name = "ground"
model = "ground"
channels = [2]
```

Channels cost nothing. Use them for the one thing that has to stand out, and not to repair a scene whose lamps reach too far: a smaller `range` or a wall is the honest cure there.

## Change over time

`curve` multiplies the strength:

| `curve` | |
|---|---|
| `"candle"` | Calm flame that twitches now and then: 5 % up and down, now and then a dip of up to a third. The source sways by a few millimetres |
| `"torch"` | Restless flame, which also moves a little: between about 0.65 and 1.25, the source wanders by 3 to 5 cm, so the shadows move |
| `"broken"` | Loose contact: on most of the time, then some dropouts down to 8 % |
| `"pulse"` | Slow breathing between 0.2 and 1, one breath takes 4 seconds |
| `"beacon"` | One flash per second, over after 0.12 seconds |
| `[[0, 1], [4, 0.6], [8, 1]]` | Your own: `[second, factor]`, repeated after the last point. At least two points, the first at second 0, each later than the one before |

Every lamp runs with its own offset, except with points of your own. So a row of torches is never in step, and a row of lamps with the same points always is: that is how the lights of a runway or an alarm work.

Between two points the value goes in a straight line, and factors above 1 are allowed. An alarm that swells for half a second and is dark for as long:

```toml
curve = [[0, 0], [0.5, 1.6], [0.55, 0], [1.1, 0]]
```

If the last value is not the same as the first, the lamp jumps when it begins again.

## In scripts

```lua
lantern:light{ kind = "spot", outer = 30, power = 40 }  -- change some keys, or add a lamp
local now = lantern:light()                             -- a table with all keys, nil without a lamp
lantern:light(false)                                    -- remove it
lantern.power = 0                                       -- off, but still there
hero.channels = { 1, 2 }
lantern:attach(hero, "hand_r")                          -- carry it
```

**Write `pos` into a lamp that a script makes.** Without it, the lamp of `world:spawn{ light = { … } }`, and the one that `e:light{ … }` or `e.power` gives to a thing that had none, sits 1 m above the origin of the thing, as in the older form of a scene. `attach` moves the thing, and the lamp stays 1 m above it. A lamp made with `e:add("light", { … })` sits at the origin.

```lua
local tail = world:spawn{
    light = { kind = "rect", pos = v3(0, 0, 0), dir = v3(0, 0, 1), size = { 0.3, 0.1 }, color = { 1, 0, 0 }, power = 5 },
}
tail:attach(car, nil, v3(0.6, 0.8, 2.1))               -- the lamp is where the offset says
```

The table changes only the keys that are in it. `lantern:light{ kind = "point" }` on a lamp that had `outer` and `texture` keeps both. Setting `lantern.power` on a thing without a lamp gives it one with the defaults.

A script and `skald set` reach a lamp by the name of its object. Neither can reach a `[[light]]` of the older form, which has no name for them.

A light switch, complete. The lamp fades instead of jumping, the pane of its model with it:

```toml
# scenes/start.toml, at the end
[[object]]
name = "ceiling"
pos = [0, 2.6, 0]
light = { kind = "disc", pos = [0, 0, 0], size = [0.5, 1], kelvin = 3000, power = 12, range = 10 }
```

```lua
-- scripts/start.luau, at the end
local ceiling = world:find("ceiling")
local ON = 12 -- the power in the scene
local lit = true
local function switch()
    lit = not lit
    local from, to = ceiling.power, if lit then ON else 0
    tween(0.15, function(k) ceiling.power = from + (to - from) * k end)
end
go(function() -- runs beside the rest of the game, so it may wait
    while true do
        wait(4)
        switch()
    end
end)
```

The loop stands for whatever should switch it, usually a key or one of the [parts](building-blocks.md) like a lever or a plate.

`skald query <name>` shows position, direction, cone and size of a thing's lamp, `skald query lights` those of all lamps that stand alone in the scene.

## Fog and dust

Beams become visible in [fog](scene-format.md#env-light-weather-look) and [`[[mist]]`](scene-format.md#mist-spray-and-haze). A box of thin, even mist (`density = 0.01`, `clumps = 0.3`) makes a room feel full of air without hiding its far end. `env.dust` and `dust` on a mist add motes that light up only where light falls.

Three things decide whether a beam is seen: enough haze, a lamp much brighter than the haze around it, and something that cuts the light into shapes. A point light in fog is a glowing ball. The same lamp behind a window with bars is a fan of beams. With `fog` of the lamp you turn the beam up and down without touching the light on the floor: 0 for a fill light that nobody should notice, 1.5 to 3 for a searchlight.

`fog_far` sets how far the shafts reach. The volume always has the same number of cells, so a larger value makes nearby shafts softer. 60 to 120 suits most scenes.

## Cost

The time does not depend much on the number of lamps, because every pixel sends one shadow ray towards one of them. What counts is how many reach the same place: up to twelve are weighed exactly, beyond that the engine draws lots and learns from neighbouring pixels and earlier frames which lamps matter. So keep `range` as small as it looks right. Two thousand candles with a range of 5 m are fine, two thousand with a range of 50 m are noisy.

`skald perf` shows the number of burning lamps under `lights`. The limit is 16384, beyond that the farthest stay dark. At most 48 glowing surfaces are drawn at once, the largest on screen first.

What makes light cheap and quiet:

- a `range` that ends where the light is no longer noticed. For a candle that is 4 to 6 m, for a street lamp 15
- a `radius` like the real source. A tiny, very bright lamp in a glossy room makes hard sparkles
- one lamp for a cluster of bulbs, not one for each
- `power = 0` for lamps that are off. They are not counted at all

To judge noise, compare with a picture that is not denoised but averaged over many frames:

```sh
skald --game lab shot --scene light --at 1 -o a.png                    # as the player sees it
skald --game lab shot --scene light --at 1 --reference 2000 -o ref.png # the same moment without noise
```

In dev mode `skald set quality.reference true` and `skald look --frames 2000` do the same. The average starts again whenever the camera moves.

Averaged pictures made on an Intel card before 23 December 2026 cannot be trusted: they showed the light of the view that was on the screen before the averaging began. Make them again with the commands above. Pictures from `skald compare` are not affected, they are denoised like the game.

## A room at night, worked through

A hall with four kinds of lamp, as a real game would combine them. The order is the order in which to build it, look at the picture after each step:

```toml
# scenes/hall.toml, the lamps only
# 1. The mood: moonlight through the windows. Everything else is measured against it
[env]
sun_angle = 192
sun_height = 40
sun_color = [0.55, 0.72, 1.0]
sun_strength = 2.6
moon = true
aurora = 0
snowfall = 0
snow_cover = 0
sky = 0.5
fog = 0.003
fog_height = 30
fog_far = 60
exposure = 1.7

# 2. Thin haze, so that the light has something to stand in
[[mist]]
shape = "box"
pos = [0, 5.2, -15]
size = [4.9, 5.4, 15]
clumps = 0.35
density = 0.012
dust = 0.28

# 3. The main light, warm against the cold moon: paper screens along one wall
[[object]]
name = "screen"
model = "screen"
pos = [3.55, 0, -7.7]
rot = [-104, 0, 0]
light = { kind = "rect", pos = [0, 1.07, 0], dir = [0, 0, 1], size = [1.1, 1.9], kelvin = 2600, power = 5, range = 12 }

# 4. Something that moves: a tube with a loose contact far at the back
[[object]]
name = "tube"
pos = [-3.4, 1.06, -18.4]
[object.light]
kind = "tube"
dir = [1, 0, 0]
roll = 90
size = [1.6, 1]
radius = 0.016
color = [0.45, 0.35, 1.0]
power = 3.5
range = 11
curve = "broken"
```

One strong direction, one warm and one cold colour, darkness between them. A room in which every corner is lit looks flat, however good the lamps are. If a corner is too dark to play in, put a weak lamp there that has a reason: a candle, a gap in the door.

The scene `light` of the game `lab` in the repository of the engine shows every kind of lamp of this page in one hall, with a stained glass projector, measured profiles and a lantern in the hand.

## Check your lamps

```sh
skald look --debug 4         # only the light that arrives, without the colours of the surfaces
skald query lights           # every [[light]]: kind, pos, range, power, unit, direction and cone
skald query lamp             # the lamp of one thing
skald eval "return world:find('lamp'):light()"   # all its keys
skald perf                   # how many are on, how many reach the picture
```

Beside the scene, the camera and the counts, the answer of `skald query lights` has this list:

```json
{
  "lights": [
    { "kind": "spot", "pos": [2.4, 3.2, -13.4], "range": 9, "power": 16, "unit": "power",
      "dir": [0.749, -0.517, -0.413], "inner": 15.6, "outer": 26, "radius": 0.15 }
  ]
}
```

To try a value without opening the file, `skald scene set lamp light.power 12` writes it into the scene and the dev mode shows it at once.

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| No light at all | The scene is bright and exposed for the sun | Look with `--debug 4`. If the lamp shows there, lower `sun_strength` and `sky` or raise `power` |
| No light, also not with `--debug 4` | The source sits inside a model without gaps, or 1 m above the thing because `pos` was left out | Move `pos`, or give it a `gap` as large as the housing |
| The glow in fog, or the reflection on a wet road, stands above the lamp | A script made the lamp without `pos`, so it sits 1 m above the thing it is attached to. What seems to be the lamp is only the glowing model | `pos = v3(0, 0, 0)` in the `light`. `skald query NAME` shows where the lamp is |
| The light goes through a wall | `shadow = false` at the lamp, `rt = false` at the wall, or a `gap` that reaches through it | Remove the key, make `gap` smaller |
| The light ends in a visible edge | `range` is too small for this `power` | Raise `range`, or lower `power` |
| The light is orange although nothing says so | That is the default of `color` | `kelvin = 4000`, or `color = [1, 1, 1]` |
| Grain that swims in dark corners | Many lamps with a large `range` reach the same place, or a small part of a model glows brightly without being a lamp | Smaller `range`; give the glowing thing a `light` |
| A profile or picture looks cut off | The cone is narrower than the picture | A larger `outer`, 85 to 89 for `.ies` |
| The lamp shines in the picture as a white plate | Rectangles, discs and rods draw themselves | `visible = false` |
| The reflection in the eye or in water shows no lamp | Points and spots are not drawn | `visible = true`, or a model that glows |

Messages, word for word, and what they want:

| Message | |
|---|---|
| `there is no picture lights/rose.png or .ies. Available: {…}` | The file is missing or was added while the dev mode was running. The list shows what was found at the start |
| `kind = "mesh" only works in the light of an entity with a model` | A character or an object without `model` cannot be a mesh light |
| `a mesh light takes its strength from the material, remove unit` | Change `emissive` of the material or `glow` of the thing |
| `outer has to be between 1 and 179 degrees` | The cone is counted from its middle: 90 is already half of everything |
| `kelvin has to be between 1000 and 20000` | 0 switches it off |
| `curve needs at least two points and starts at second 0`, `the seconds in curve have to rise` | See [Change over time](#change-over-time) |
| `channels are numbers from 1 to 8` | Channels have no names |
| `a light picture needs an edge of 256, 512, 1024 or 2048 pixels, it has 800×600` | Square, and one of these sizes |
| `only IES files with TILT=NONE can be read, this one has TILT=…`, `only photometric type C can be read, this file has type …` | Another file of the manufacturer, or export it again from a tool for IES files |

## Where to go on

- [Exposure, colour, lens](picture.md): how bright the whole picture is, and moods for day and night
- [`[[mist]]`](scene-format.md#mist-spray-and-haze) and [indoor areas](scene-format.md#indoor-houses-and-caves), where the sky does not reach
- [Your first place](first-place.md): a clearing from nothing, by day and by night
- [Performance](performance.md) when the frame takes too long
