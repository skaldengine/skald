# Sky and weather

Two tables in a scene turn on what `[env]` alone does not have:

- **`[sky]`** calculates the sky from the atmosphere. One number, the time of day, moves sun, moon and stars and gives every light its colour.
- **`[weather]`** adds clouds you can fly through, rain, snow, hail, sand, lightning, wind and rainbows, and makes the ground wet, white and dry again.

Each works without the other. `[weather]` also works under the painted sky of `[env]` and under a photograph (`sky_image`). A scene without these tables looks as before and pays nothing.

```toml
[sky]
time = 17.5            # half past five in the afternoon
day = 285              # 12 October
latitude = 47
speed = 1              # one game hour per minute

[weather]
state = "fair"
cloud_base = 600
```

```lua
world.weather:set("storm", 40)     -- a storm rises, in 40 seconds it is here
world.sky.time = 6                 -- or straight to the morning
```

The game `labor` shows everything in one scene, a day in a minute: `skald --game labor play --scene himmel`.

## `[sky]`

| Key | Default | Meaning |
|---|---|---|
| `time` | 10 | Solar time in hours, 0 to 24. At 12 the sun stands highest. |
| `day` | 172 | Day of the year, 1 to 365. Sets the path of the sun, the stars of the season, the colour of leaves. |
| `latitude` | 47 | Degrees north, negative in the south |
| `north` | 270 | Where north is, measured like `sun_angle`: 270 is −z, forward |
| `speed` | 0 | Game hours per minute, 0 = time stands still |
| `moon_phase` | from `day` | 0 new moon, 0.25 first quarter, 0.5 full moon. By itself there are twelve moons a year, the first new moon on day 6. |
| `haze` | 1 | Dust and moisture in the air: whiter horizon, redder sunsets |
| `ozone` | 1 | Makes the twilight blue |
| `stars` | 1 | Brightness of stars and Milky Way |
| `sun`, `moon` | 1 | Brightness of their light |
| `sun_size` | 0.6 | Diameter in degrees. A larger sun gives softer shadows. |
| `moon_size` | 1.1 | Diameter in degrees, about twice the real one |
| `altitude` | 600 | Metres above the sea at y = 0. Higher places have a darker sky. |
| `adapt` | 1 | How much the eye gets used to dusk and night. 0 leaves the night really dark. |

The light has no steps: the sun fades where it really sets, clouds and high peaks glow for some minutes longer, and the moon takes over once the sun has left them too.

`[sky]` replaces these keys of `[env]`: `sun_angle`, `sun_height`, `sun_color`, `sun_strength`, `sun_size`, `moon`, `zenith`, `horizon`, `sky_image`, `sky_turn`, `clouds`, `aurora`. The others still apply: `exposure` is multiplied by the adaptation of the eye, and `sky` is the brightness of the sky and its light: more than 1 brightens the shade, less than 1 also dims sun and moon. Lower `sky` to 0 where a tunnel leaves the daylight behind: the sun, the haze of the weather and the adaptation of the eye fade with it, so nothing jumps when the next scene has no sky at all.

Distant things fade into the colour of the air in front of them. That needs no key and no fog.

## `[weather]`

| Key | Default | Meaning |
|---|---|---|
| `state` | `"fair"` | Weather at the beginning |
| `cloud_base`, `cloud_top` | 900, 3000 | Height of the clouds, y in metres. Low values hang them into mountains. The layer is always at least 100 m thick. |
| `wind_angle` | 24 | Where the wind blows to, measured like `sun_angle` |
| `bank_level`, `bank_height` | 0, 30 | Fog bank in a valley: it is dense up to about the height y `bank_level`, its frayed top reaches up to 1.5 × `bank_height` above that, and it fills the valley down to 4 × `bank_height` below |
| `morning_mist` | 0 | Density the fog bank gathers by itself in a calm, clear night, `0.02` is thick. The morning sun, wind and clouds dissolve it. Needs `[sky]`. |
| `wet`, `puddles` | 0 | At the beginning, 0 to 1. A scene that starts in the rain is wet from the start. |
| `snow_depth` | 0 | Snow at the beginning, in metres, at most 0.6 |
| `pace` | 1 | How fast things get wet, dry and white. With 1, rain wets everything in about ten seconds and fills puddles in about 50. Afterwards the ground dries in one to four minutes and puddles in two to seven, fastest in sun and wind. |
| `melt` | 1 | How readily snow melts, 0 = never |
| `snow_line` | none | Above this height y there is always snow |
| `autumn` | from `sky.day` | Colour of leaves, 0 green to 1 brown. By itself they turn from day 250 to 305 and are green again on day 78, half a year later in the south. Materials with `evergreen = true` keep theirs. |
| `sand_color` | `[0.86, 0.62, 0.38]` | Colour of a sandstorm |
| `lens` | 0.6 | Drops on the lens when the camera stands in the rain, 0 = none |
| `rainbow` | 1 | Strength of the rainbow. It appears by itself when a low sun shines while rain is still falling opposite. |

`[weather.sounds]` names loops for `rain`, `hail`, `wind` and a single sound for `thunder`. Their volume follows the weather and drops under a roof, thunder comes late by its distance. In a scene with [`[sound] space`](sound.md#sound-in-a-scene), rain, hail and wind reach a room only through its openings, and rocks and walls throw the thunder back. `synth:rain` and `synth:wind` need no file and follow the strength of the weather. Without an entry they are silent.

`[weather]` takes over some keys of `[env]`:

- `clouds`, `snow_cover` and the falling flakes of `snowfall` have no effect. `snowfall` only sets how fast tracks fill up.
- The wind makes the waves of a [`sea`](scene-format.md#a-sea-made-by-the-wind): it takes about a minute to follow a new state.
- `wind` is a factor on the wind of the state: 1 leaves it as it is, 0 makes it calm.
- The fog of the state is added to `fog`, and thick clouds raise `exposure` a little.

A [landscape](land.md#regions) can give each of its regions a weather of its own. On a split screen every picture then shows the weather around its own camera.

### States

`clear`, `fair`, `cloudy`, `overcast`, `mist`, `windy`, `drizzle`, `rain`, `storm`, `hail`, `snow`, `blizzard`, `sandstorm`.

A state of your own names the one it is based on and what is different:

```toml
[weather.states.gale]
base = "storm"
wind = 20
lightning = 2
```

`base` is one of the thirteen above. Without it the state starts from `clear`, whose values are the defaults here:

| Value | Default | Meaning |
|---|---|---|
| `clouds` | 0 | Part of the sky they cover, 0 to 1 |
| `kind` | 0.5 | 0 closed layer, 0.5 heaps, 1 thunderstorm towers |
| `density` | 1 | How dark they are |
| `cirrus` | 0.15 | Thin veils high up |
| `rain`, `snow`, `hail`, `sand` | 0 | How much of it falls or blows, 0 to 1 |
| `wind`, `gust` | 2, 0.35 | m/s, and the part of it that comes in gusts |
| `haze` | 1 | Factor on `sky.haze` |
| `fog` | 0 | Added to `env.fog` |
| `bank` | 0 | Density of the fog bank, `0.02` is thick |
| `lightning` | 0 | Flashes per minute |

What the others set. An empty field is as in `clear`:

| State | `clouds` | `kind` | `density` | `cirrus` | Falls | `wind` | `gust` | `haze` | `fog` | Also |
|---|---|---|---|---|---|---|---|---|---|---|
| `fair` | 0.46 | | | 0.28 | | 2.5 | | | | |
| `cloudy` | 0.62 | | | 0.5 | | 3.5 | | 1.3 | | |
| `overcast` | 0.86 | 0.22 | 0.9 | 0.4 | | 3 | | 1.8 | 0.0008 | |
| `mist` | 0.45 | 0.1 | 0.6 | | | 0.8 | | 3 | 0.003 | `bank` 0.022 |
| `windy` | 0.4 | | | 0.6 | | 9 | 0.8 | | | |
| `drizzle` | 0.86 | 0.22 | 0.9 | 0.4 | `rain` 0.28 | 2.5 | | 2.4 | 0.0022 | |
| `rain` | 0.95 | 0.35 | 1.2 | 0.4 | `rain` 0.65 | 5 | | 2.6 | 0.003 | |
| `storm` | 0.92 | 0.85 | 1.5 | 0.7 | `rain` 1 | 11 | 0.8 | 3 | 0.004 | `lightning` 9 |
| `hail` | 0.92 | 0.85 | 1.5 | 0.7 | `hail` 1, `rain` 0.35 | 11 | 0.8 | 3 | 0.004 | `lightning` 5 |
| `snow` | 0.86 | 0.22 | 0.9 | 0.4 | `snow` 0.55 | 1.6 | | 2.4 | 0.0035 | |
| `blizzard` | 1 | 0.22 | 0.9 | 0.4 | `snow` 1 | 14 | 0.7 | 5 | 0.022 | |
| `sandstorm` | | | | 0 | `sand` 1 | 15 | 0.6 | 9 | 0.028 | |

A new state comes as a front: wind first, then the clouds from upwind, then the rain. When it leaves, the rain stops first and the sky opens behind it.

### What gets wet and white

- The engine looks at the scene from the direction of the rain. What lies under a roof, a bridge or a tree stays dry and free of snow. This follows moving things as well: a driving car keeps its seats dry. Exact are up to twelve moving things at a time with a radius of 0.4 to 9 m within 32 m of the camera; anything else that moves is followed within half a second. The lab scene `himmel_dach` shows it.
- Rain darkens porous surfaces and makes them shine, runs down steep rock and gathers in hollows of the terrain: puddles stand where water would stand. Nothing has to be marked for that.
- Characters get wet and dry one by one, and faster in the wind. `ent.wet` reads and sets it. Wading makes them wet as well.
- Snow lies on what faces up, drifts away from the wind and is pushed aside by feet. It melts when no snow falls, faster in the sun and in rain.
- The `snow` of an entity still adds to it. The material key `snow` limits how much stays, `0` keeps glass and hot things clear.

### Flying through clouds

The clouds are a volume between `cloud_base` and `cloud_top`, and the camera may go anywhere: under them, into them, above them. Inside, the view ends after some tens of metres and shreds pass by one by one. Things in a cloud lose the sun step by step, above it they stand in full light, and the clouds below show in reflections.

Rain, snow and hail, their sound, the drops on the lens and the haze of the state end halfway up the layer, above it there is clear sky.

```lua
local rough = world.weather:cloud(plane.pos)   -- 0 to 1
cam:shake(rough * 0.05)
```

`:cloud` calculates the same clouds as the picture, without the finest shreds, so it gives the same answer in a recording and without a graphics card. One call costs some microseconds: ask for a few places per frame, not for hundreds. The scene `himmel_flug` of the game `labor` follows a flying serpent from above the clouds down to the valley and back.

## In scripts

| `world.weather` | |
|---|---|
| `:set(state, seconds?)` | A new state rises, in 30 seconds by default. 0 switches at once. |
| `:strike(pos)` | Lightning strikes here, now |
| `:cloud(pos)` | How dense the clouds are at a place: 0 clear air, 1 deep inside. For turbulence, hiding, sound. |
| `.state`, `.progress` | Name of the state, and how far it has come, 0 to 1 |
| `.rain`, `.snow`, `.hail`, `.sand`, `.clouds`, `.lightning` | What is falling at this moment |
| `.wind`, `.wind_speed` | Wind as a vector, and its strength in m/s |
| `.wet`, `.puddles`, `.snow_depth` | State of the ground, can also be set |
| `.open` | How much sky is above the camera: 1 outside, 0 under a roof |

`world.sky.<key>` reads and sets every key of `[sky]`. `world.sky.sun` is the direction to the sun, its `y` is negative at night.

```lua
on("lightning", function(e) end)   -- e.pos, e.distance, e.ground: whether it reached the ground
on("thunder", function(e)          -- e.pos, e.distance, e.volume
    if e.volume > 0.6 then cam:shake(0.2) end
end)

if world.sky.sun.y < 0 or world.weather.rain > 0.3 then lantern.power = 8 end
```

Wind also pushes plants, cloth, fog, smoke, particles, clouds, planes and, once it is more than a breeze, [boats](scene-format.md#boats-and-things-that-float). `world:wind(pos)` says what blows at a place. Everything random comes from the engine, a recording rains the same way again.

On the command line: `skald set sky.time 19.5`, `skald set weather.state storm`, `skald set weather.wet 1`. `skald state` shows the readings.

## Cost

Measured on an Intel Arc A750 in the game `klamm` with an output of 2560×1440, rendered at 1720×964:

| | ms |
|---|---|
| Atmosphere: sky map, air in front of distant things | 0.4 |
| Clouds, their maps and their shadows | 0.35 to 0.55 |
| Map of what lies under a roof, only while something falls, is wet or carries snow | 0.1 |
| Laying air and clouds over the picture | 0.15 |
| Falling rain and splashes | 0.05 |
| Everything together, against the same scene with a photographed sky | about 1 in the sun, 0.9 to 1.5 in the rain |

A flight through the clouds costs more, because they fill the picture and are close. In the lab scene `himmel_flug` at the same size the pass `clouds` takes 2.3 ms above them, 3.6 ms inside and 0.8 and 1.7 ms at two other places of the flight, in a frame of 10 to 15 ms.

The rain costs more than its drops because wet things shine: puddles and smooth films get a reflection ray each. Rough wet rock under the open sky does without one. `graphics.weather` lowers the quality of clouds and the number of drops, see [Settings](settings.md). `skald perf` lists the passes `air`, `far air`, `clouds`, `cloud maps`, `shelter`, `tracks+sky` and `particles`.
