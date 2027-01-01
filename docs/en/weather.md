# Sky and weather

Two tables in a scene turn on what `[env]` alone does not have:

- **`[sky]`** calculates the sky from the atmosphere. One number, the time of day, moves sun, moon and stars and gives every light its colour.
- **`[weather]`** adds clouds you can fly through, rain, snow, hail, sand, lightning, wind and rainbows, and makes the ground wet, white and dry again.

Take `[sky]` when the time of day matters or changes, or when you want a believable sun without choosing colours. Stay with the [`[env]`](scene-format.md#env-light-weather-look) of the scene when the light is composed by hand for one picture that never changes: a stage, a menu, a painted dusk. Drizzle on one spot of the scene is not weather but an [effect](effects.md), and mist over a pond is a [`[[mist]]`](scene-format.md#mist-spray-and-haze).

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

The game `lab` shows everything in one scene, a day in a minute: `skald --game lab play --scene sky`.

## A day with a shower

A complete scene for a game made with `skald new weathergame`. Replace what is in these two files:

```toml
# scenes/start.toml
[env]
snow_cover = 0              # these two begin as a winter night if they are missing
snowfall = 0
fog = 0.0006
contrast = 1.12

[sky]
time = 6.5
day = 172
speed = 2                   # two game hours per minute

[weather]
state = "fair"
[weather.sounds]
rain = "synth:rain"         # no files needed
wind = "synth:wind"

[camera]
pos = [2.6, 2.2, 27]
target = [0, 1.6, 12]
fov = 52

[[object]]
name = "terrain"
model = "terrain"
[[object]]
name = "mountains"
model = "mountains"
rt = false
[[object]]
name = "hero"
character = "wanderer"
pos = [1.2, 0, 21]
ground = true
```

```lua
-- scripts/start.luau
local player = require("skald/player")
player.new(world:find("hero"), { kind = "third" })

go(function()
    wait(30)
    world.weather:set("rain", 20)
    wait(80)
    world.weather:set("fair", 20)
end)
```

The sun stands low and yellow behind the hills and climbs. After half a minute the wind rises, then clouds come up from the side the wind blows from, then it rains: the path darkens, the figure begins to shine, puddles gather in the hollows. When the sky opens again and the sun is not too high, there is a rainbow opposite it. A game day takes twelve minutes.

Step by step from here, each with one line you can try while `skald dev` runs:

| Try | What you see |
|---|---|
| `skald set sky.time 19.5` | The sun is about to set: red light, long shadows |
| `skald set sky.time 23` | Stars and Milky Way, the moon if it is up |
| `skald set weather.state storm` | A storm at once, without its front |
| `skald set weather.snow_depth 0.2` | 20 cm of snow on everything that faces up, melting |
| `skald variants sky.time 5,8,12,17,20` | One picture for each hour, side by side |

## `[sky]`

| Key | Default | Meaning |
|---|---|---|
| `time` | 10 | Solar time in hours, 0 to 24. At 12 the sun stands highest. |
| `day` | 172 | Day of the year, 1 to 365. Sets the path of the sun, the stars of the season, the colour of leaves. |
| `latitude` | 47 | Degrees north, negative in the south |
| `north` | 270 | Where north is, measured like `sun_angle`: 270 is −z, forward |
| `speed` | 0 | Game hours per minute, 0 = time stands still |
| `moon_phase` | from `day` | 0 new moon, 0.25 first quarter, 0.5 full moon. By itself there are twelve moons a year, the first new moon on day 6. |
| `haze` | 1 | Dust and moisture in the air: whiter horizon, redder sunsets. Above 1 the sun gets a halo and a soft edge |
| `ozone` | 1 | Makes the twilight blue |
| `stars` | 1 | Brightness of stars and Milky Way |
| `sun`, `moon` | 1 | Brightness of their light |
| `sun_size` | 0.6 | Diameter in degrees. A larger sun gives softer shadows. |
| `moon_size` | 1.1 | Diameter in degrees, about twice the real one |
| `altitude` | 600 | Metres above the sea at y = 0. Higher places have a darker sky. |
| `adapt` | 1 | How much the eye gets used to dusk and night. 0 leaves the night really dark. |

The light has no steps: the sun fades where it really sets, clouds and high peaks glow for some minutes longer, and the moon takes over once the sun has left them too.

`[sky]` replaces these keys of `[env]`: `sun_angle`, `sun_height`, `sun_color`, `sun_strength`, `sun_size`, `moon`, `zenith`, `horizon`, `sky_image`, `sky_turn`, `clouds`, `aurora`. The others still apply: `exposure` is multiplied by the adaptation of the eye, and `sky` is the brightness of the sky and its light: more than 1 brightens the shade, less than 1 also dims sun and moon. `sun_disc` is the brightness of the disc of the sun alone: 0 takes it away and leaves the light, the moon stays. Lower `sky` to 0 where a tunnel leaves the daylight behind: the sun, the haze of the weather and the adaptation of the eye fade with it, so nothing jumps when the next scene has no sky at all.

Distant things fade into the colour of the air in front of them. That needs no key and no fog. It grows with the distance up to 48 km, what lies farther away looks as if it were there.

### When the sun rises

`time` is the time of the sun, not of a clock on the wall: noon is always the highest point, there is no summer time and no time zone. Sunrise, sunset and the height at noon follow from `day` and `latitude`:

| `latitude` | `day = 15` | `day = 80` | `day = 172` | `day = 355` |
|---|---|---|---|---|
| 0 | 6:00 to 18:00, 69° | 6:00 to 18:00, 90° | 6:00 to 18:00, 67° | 6:00 to 18:00, 67° |
| 35 | 7:03 to 16:59, 34° | 6:00 to 18:01, 55° | 4:50 to 19:11, 78° | 7:11 to 16:50, 32° |
| 47 | 7:37 to 16:24, 22° | 6:00 to 18:02, 43° | 4:10 to 19:51, 66° | 7:51 to 16:10, 20° |
| 60 | 8:46 to 15:15, 9° | 6:00 to 18:03, 30° | 2:46 to 21:15, 53° | 9:15 to 14:46, 7° |
| −35 | 4:58 to 19:02, 76° | 6:01 to 18:00, 55° | 7:11 to 16:50, 32° | 4:50 to 19:11, 78° |

Two things for the eye: a long golden afternoon needs a high latitude or a winter day, in summer near the equator the sun drops within minutes. And in the north the sun at noon stands behind a player who looks north.

After sunset the light goes on. Until the sun is 3.2° below the horizon its last light counts, for high clouds and peaks. Then the moon takes over and reaches its full light at 8° below. The stars begin at 4° and are all there at 14°. The moon rises about as many hours after the sun as its phase says: at 0.5, full, it rises at sunset and stands highest at midnight. At 0.25 it is up in the evening, at 0.75 in the morning. A night with `moon_phase = 0` has nearly no light but the stars and your lamps.

With `speed`, a whole day takes `24 / speed` minutes: 12 at `speed = 2`, a minute at 24. At midnight `day` goes on by one, and after 365 comes 1. Clouds hurry along when the time does.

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

```toml
[weather.sounds]
rain = "synth:rain"
hail = "synth:rain"
wind = "synth:wind"
thunder = "thunder"            # skald sound new thunder --like thunder
```

`[weather]` takes over some keys of `[env]`:

- `clouds`, `snow_cover` and the falling flakes of `snowfall` have no effect. `snowfall` only sets how fast tracks fill up.
- The wind makes the waves of a [`sea`](scene-format.md#a-sea-made-by-the-wind): it takes about a minute to follow a new state.
- `wind` is a factor on the wind of the state: 1 leaves it as it is, 0 makes it calm.
- Thin clouds in front of the sun make its disc dimmer and dissolve its edge into a soft glow. Under a clear sky it stays sharp.
- The fog of the state is added to `fog`, and thick clouds raise `exposure` a little.

A [landscape](land.md#regions) can give each of its regions a weather of its own. On a split screen every picture then shows the weather around its own camera.

### Valley fog and snow line

Three keys belong to the shape of your land, so measure it first: `skald query` shows the height of the camera, and `y` in `[camera]` is the same number.

```toml
[weather]
state = "fair"
cloud_base = 420               # the peaks at 500 m stick into the clouds
bank_level = 12                # the river lies at y = 8: the fog fills the valley and ends below the village at 60
bank_height = 25
morning_mist = 0.02            # gathers by itself in clear, calm nights
snow_line = 380                # white above, green below
```

`bank_level` and `bank_height` only say where the fog bank lies. That there is one comes from the state (`mist` has `bank = 0.022`) or from `morning_mist`. The mist of the morning needs a wind below 6 m/s, is thickest below 1.5 m/s, gathers from dusk on, is densest while the sun rises and is gone when the sun stands 28° high. A closed cover of clouds leaves 30 % of it.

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

With `world.weather:set("rain", 40)` this is the order: the wind changes between 2 and 24 seconds, the clouds between 10 and 34, lightning between 14 and 32, and what falls begins after 22 seconds and is all there after 40. The other way round, what fell has stopped after 24 of the 40 seconds. If another state is set in between, it goes on from what the sky looks like at that moment.

Call `:set` once, not in every frame: each call begins the change anew, and one that is repeated for ever never arrives.

A mistyped state is an error when the scene starts, and it names all that exist: `weather: there is no state 'stormy'. Available: gale, clear, fair, …`. The same goes for an unknown value in a state of your own.

### What gets wet and white

- The engine looks at the scene from the direction of the rain. What lies under a roof, a bridge or a tree stays dry and free of snow. This follows moving things as well: a driving car keeps its seats dry. Exact are up to twelve moving things at a time with a radius of 0.4 to 9 m within 32 m of the camera; anything else that moves is followed within half a second. The lab scene `sky_roof` shows it.
- A plant is no roof: leaves and twigs let 45% through. Below a crown the ground gets damp instead of wet, and at 20 cm of snow it carries a thin, patchy cover, at 3 cm none. A plant is what moves in the wind, so a tree set down as a single thing needs [`wind = true`](scene-format.md#entity-a-thing), otherwise it keeps everything off like a house. What lies below a house, a shed or a car stays dry below a tree as well. More than about 26 m away from the camera only what is at least 2 to 4 m above the ground counts, and between 150 and 240 m that ends as well. On cards [without rays](graphics-cards.md#optional-features) a plant is still a roof, exactly where its leaves are.
- What the camera does not show, with [`cam:hide`](scripting.md) or `unseen`, is still a roof: a house whose roof is hidden stays dry inside. If a thing is only there for reflections, such as a dome around a car, give it [`shelter = false`](scene-format.md#entity-a-thing). Otherwise everything below it is dry, and its rim is a sharp line on a wet road that moves along with it.
- Rain darkens porous surfaces and makes them shine, runs down steep rock and gathers in hollows of the terrain: puddles stand where water would stand. Nothing has to be marked for that.
- Characters get wet and dry one by one, and faster in the wind. `ent.wet` reads and sets it. Wading makes them wet as well.
- Snow lies on what faces up, drifts away from the wind and is pushed aside by feet. It melts when no snow falls, faster in the sun and in rain.
- The `snow` of an entity still adds to it. The material key `snow` limits how much stays, `0` keeps glass and hot things clear.
- The ground of a [landscape](land.md) gets white in the same way, to the horizon: slopes from about 45 degrees on carry less and less of it, in patches, and from 60 degrees on none. What lies under a roof and the bed of a lake or river stay free, and `snow = 0` in the `material` of a [`[[ground]]`](land.md#ground) keeps that kind of ground clear. A road with a `surface` is a thing and asks its own material, its painted edges ask the ground. The snow has no thickness there: the land does not rise, so that roads and shores stay where they are. Distant woods become only half white, and `snow_line` leaves the ground of a landscape alone, for that give a `[[ground]]` a height in its `where`.
- The material key [`rain`](scene-format.md#materials) says how much a surface takes part, from 1, the default, down to 0.

A material with `rain = 0` looks in the rain as it does when it is dry. A road whose pictures already show it wet needs that, or it gets wet twice, too dark and too shiny:

```toml
# materials.toml
[wet_road]
a = { set = "asphalt_wet", size = 3 }
rain = 0
```

| | With `rain = 0` |
|---|---|
| Darker colour, more shine, water that runs down, drops on [paint](materials.md#car-paint) and [glass](transparency.md) | gone |
| Puddles and the rings of drops in them | gone |
| Falling rain and its splashes, also on this surface | stay |
| Snow | stays, the key `snow` is for that |
| Water from [wading](#what-gets-wet-and-white), from the shore, from a waterfall, damp from [`[env.contact]`](materials.md#contact-with-the-ground) | stays |
| Layers with the condition [`wet`](materials.md#layers) | stay, they ask for the weather and not for the surface |
| Grip of tyres | stays: a wet road is slippery, however it looks |

Values in between take a share of all that. The ground of a [land](land.md) always gets wet, because several of its materials lie over each other there: `rain` in a `[[ground]]` is an error. Roads of a land that have a `surface` are things with a material of their own and obey it.

How long it takes with `pace = 1`:

| | |
|---|---|
| Everything is wet | 10 s in `rain`, 6 s in `storm`, 22 s in `drizzle` |
| Puddles are full | 52 s in `rain`. In `drizzle` they stop at a third |
| Dry again | 1 to 4 minutes, the ground in full sun and wind first |
| Puddles are gone | 2 to 7 minutes |
| Things look white | about 40 s in `snow`: 5 cm are enough to cover them. 10 cm after 80 s |
| 60 cm of snow, the most there is | 8 minutes in `snow`, 4½ in `blizzard` |
| 5 cm melt | 25 to 80 s: fast in the sun and in rain, slow at night |

`pace = 0.2` makes all of that five times slower, for a game in which weather lasts an hour. `melt = 0` keeps what fell, `pace = 0` freezes the ground as it is.

`wet`, `puddles` and `snow_depth` also work in good weather. A street after the rain is `state = "fair"` with `wet = 0.8` and `puddles = 0.9`, but it dries: set `pace = 0` if it is to stay for a picture.

### Flying through clouds

The clouds are a volume between `cloud_base` and `cloud_top`, and the camera may go anywhere: under them, into them, above them. Inside, the view ends after some tens of metres and shreds pass by one by one. Things in a cloud lose the sun step by step, above it they stand in full light, and the clouds below show in reflections.

Rain, snow and hail, their sound, the drops on the lens and the haze of the state end halfway up the layer, above it there is clear sky.

```lua
local rough = world.weather:cloud(plane.pos)   -- 0 to 1
cam:shake(rough * 0.05)
```

`:cloud` calculates the same clouds as the picture, without the finest shreds, so it gives the same answer in a recording and without a graphics card. One call costs some microseconds: ask for a few places per frame, not for hundreds. The scene `sky_flight` of the game `lab` follows a flying serpent from above the clouds down to the valley and back.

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

### Lightning

The number in `lightning` is flashes per minute on average, the pauses are random. Two of three flashes come in the direction the camera looks, 700 to 5900 m away. Six of ten reach the ground, the others light up a cloud from inside. Each has two to four strokes and lights the land like a very strong lamp far away.

Thunder follows with the speed of sound, 343 m/s: 3 seconds for a kilometre. The event `lightning` comes with the flash, the event `thunder` when it is heard, with a `volume` of 1 up to about 1.3 km that falls to 0.33 at 7.4 km.

`world.weather:strike(pos)` always reaches the ground at `pos`. What stands within 2.5 m and is made of a material that [`burns`](materials.md#fire) catches fire. It works in every state, also under a blue sky:

```lua
-- The old tree is hit as soon as somebody comes near in a storm
if not store.tree_hit and world.weather.state == "storm" and dist(hero.pos, tree.pos) < 25 then
    store.tree_hit = true
    world.weather:strike(tree.pos)
end
```

### Weather that changes by itself

The engine does not choose the weather. A few lines do, and because `rand` comes from the engine, a recording and a saved game see the same:

```lua
-- scripts/start.luau
-- What may follow, and how likely it is compared to the others
local NEXT = {
    fair = { cloudy = 3, windy = 1, clear = 2 },
    clear = { fair = 3, mist = 1 },
    mist = { fair = 1 },
    windy = { cloudy = 2, fair = 1 },
    cloudy = { rain = 2, overcast = 2, fair = 2 },
    overcast = { drizzle = 2, rain = 1, cloudy = 1 },
    drizzle = { rain = 1, cloudy = 2 },
    rain = { storm = 1, drizzle = 2, cloudy = 2 },
    storm = { rain = 1, cloudy = 1 },
}
local function choose(from)
    local all = 0
    for _, k in from do all += k end
    local x = rand(0, all)
    for name, k in from do
        x -= k
        if x <= 0 then return name end
    end
    return "fair"
end
go(function()
    while true do
        wait(rand(120, 300))
        world.weather:set(choose(NEXT[world.weather.state] or NEXT.fair), 45)
    end
end)
```

### Day and night in the game

What people do at which hour is a matter for [Residents](residents.md#the-clock), and guards see less by night without a line of script ([Characters that think](ai.md)). Lamps that go on at dusk need the height of the sun, not the hour, so that it fits every season:

```lua
-- scripts/start.luau
local lamps = world:all("street_lamp") -- everything with this tag
local full = {}
for _, e in lamps do full[e] = e.power end

function tick(dt)
    -- 1 when the sun is 5 degrees below the horizon, 0 when it stands 3 degrees above
    local height = math.deg(math.asin(world.sky.sun.y))
    local night = smooth((3 - height) / 8)
    for _, e in lamps do
        e.power = full[e] * night
        e.glow = night
    end
end
```

For a jump, to the next morning for example, make it dark first: `fade_to(0, 1)`, then `world.sky.time = 7` and `world.sky.day += 1`, then `fade_to(1, 1)`, all inside `go(function() … end)`.

On the command line: `skald set sky.time 19.5`, `skald set weather.state storm`, `skald set weather.wet 1`. `skald state` shows the readings.

## Check it

`skald state` shows what holds at this moment, in every scene that has the tables:

```json
{
  "scene": "start",
  "time_of_day": 8.42,
  "weather": {
    "state": "rain", "progress": 0.71, "rain": 0.19, "snow": 0.0, "hail": 0.0, "sand": 0.0,
    "clouds": 0.88, "lightning": 0.0, "wind_speed": 4.6, "wet": 0.06, "puddles": 0.0,
    "snow_depth": 0.0, "open": 1.0
  }
}
```

`open` is 0 when the camera stands under a roof. `skald look --at hero` shows the drops and the shine, `skald step --seconds 60` lets a minute pass at once: that is the quick way to full puddles. A bot can test it as well:

```lua
-- bots/rain.luau
-- scene: start
-- time: 180
return function()
    if world.weather.puddles > 0.5 then pass("it rained long enough for puddles") end
    return {}
end
```

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `this scene has no [weather] table` or `this scene has no [sky] table` | A script asks for something the scene does not turn on | Add the table, it may be empty |
| `sky.tme does not exist. Available: …` | A typing mistake in `world.sky.tme` or `skald set sky.tme` | The list has all keys |
| `world.weather.rain cannot be set. Allowed: wet, puddles, snow_depth. Everything else comes from the state, change it with world.weather:set(name, seconds)` | What falls belongs to the state | A state of your own with `rain = 0.3` |
| The weather never changes | `:set` is called in every frame and begins anew each time | Call it when something happens, or compare with `world.weather.state` first |
| `sun_height` or `clouds` in `[env]` do nothing | `[sky]` and `[weather]` took them over | `sky.time`, `weather.state`, see the lists above |
| A mood does not change the light of the sun | The same | Change `world.sky.time`, or do without `[sky]` in this scene |
| Under a roof the figure still gets wet, the lens gets drops, `open` is 1 | For these a ray looks up for something solid, 40 m far. The roof is only a picture | Give the roof a [collider](scene-format.md#entity-a-thing) |
| Rain and wind are silent | `[weather.sounds]` is empty | `rain = "synth:rain"` |
| No rainbow | The sun is higher than 42° or below the horizon, it is a night with a moon, or the clouds are still closed | A lower sun: morning, evening, winter |
| Snow is gone at once | `melt` in the sun, or a high `pace` | `melt = 0.2`, `pace = 0.3` |
| Snow lies on a lamp or a fire | Everything that faces up gets white | `snow = 0` in its [material](scene-format.md#materials) |
| Trees are brown in spring | `sky.day` is before 78 or after 250 | Another `day`, `autumn = 0`, or `evergreen = true` in the material |
| The night is too bright | The eye adapts, up to 4.6 times | `adapt = 0.4`, or a new moon with `moon_phase = 0` |

What it cannot do: there is one weather for the whole scene, unless the scene stands on a [landscape](land.md#regions) with regions. Clouds are heaps, layers and towers, not a shape you draw. There is no flood: puddles fill hollows, but the level of a [`[[water]]`](scene-format.md#water-rivers-lakes-waterfalls) stays where a script puts it. Snow gets 60 cm deep at most, and characters walk through it, not on it.

## Cost

On cards [without mesh shaders and rays](graphics-cards.md#optional-features) sky, fog and clouds are drawn in a [cheaper way](architecture.md#sky-fog-and-clouds-without-rays): clouds stand behind everything, change with a delay of a few seconds and have no beams of light below them. Rain, snow and wet ground are the same, but lamps do not light the drops, and a roof of glass keeps no rain out. The numbers below are for the full way.

Measured on an Intel Arc A750 in the game `klamm` with an output of 2560×1440, rendered at 1720×964:

| | ms |
|---|---|
| Atmosphere: sky map, air in front of distant things | 0.4 |
| Clouds, their maps and their shadows | 0.35 to 0.55 |
| Map of what lies under a roof, only while something falls, is wet or carries snow | 0.1 |
| Laying air and clouds over the picture | 0.15 |
| Falling rain and splashes | 0.05 |
| Everything together, against the same scene with a photographed sky | about 1 in the sun, 0.9 to 1.5 in the rain |

Clouds cost nothing while there are none: with `clouds = 0`, `cirrus = 0` and `bank = 0` the passes `clouds` and `cloud maps` are left out, and clouds that come later grow as always. The state `clear` has thin veils, `cirrus` 0.15, and a fog bank is drawn by the same passes even when the ground lies above it. So set all three to 0 in a state of your own where neither can be seen.

A flight through the clouds costs more, because they fill the picture and are close. In the lab scene `sky_flight` at the same size the pass `clouds` takes 2.3 ms above them, 3.6 ms inside and 0.8 and 1.7 ms at two other places of the flight, in a frame of 10 to 15 ms.

The rain costs more than its drops because wet things shine: puddles up to their rim and smooth films get a reflection ray each. Rough wet rock under the open sky does without one. `graphics.weather` lowers the quality of clouds and the number of drops, see [Settings](settings.md). `skald perf` lists the passes `air`, `far air`, `clouds`, `cloud maps`, `shelter`, `tracks+sky` and `particles`.

## See also

- [`[env]`](scene-format.md#env-light-weather-look): the keys that stay yours, and the light of a scene without `[sky]`
- [The picture](picture.md): exposure, colour and moods on top of the weather
- [Surfaces with history](materials.md): dirt, wear, and what burns
- [Sound](sound.md): how rain sounds in a room with an open window
- [Cars](cars.md) and [Racing](racing.md): grip on a wet road
- [Planes](planes.md): flying through all this
