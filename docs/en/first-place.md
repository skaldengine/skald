# Your first place

A clearing with a hut, a fire and a well. You make the models, the surfaces and the sounds on your own computer with one command each, put them where they belong, and light them: a low sun with haze first, then a night with a moon, a fire and two lanterns. It takes about twenty minutes and needs nothing but Skald.

You need `skald` in your terminal, see [Get Skald](getting-started.md#get-skald). If you have never opened a scene or a script before, do [Getting started](getting-started.md#your-first-game) first. This page has no opponents and no goal. For those there is [Your first action game](first-3d-game.md), and the place you build here can become its stage.

The first line of every block says which file it is and where the text belongs. If it names only the file, replace everything in it, or make the file if there is none.

## 1. A new game

```sh
skald new clearing
cd clearing
skald play
```

A figure in a meadow, seen from behind. Look around, then close the game with *Quit* in the menu of Esc.

You build a second scene beside the one that is there. This file says that the game begins with yours:

```toml
# game.toml
title = "The Clearing"
format = 2                  # the scenes are made of objects
start = "clearing"          # scenes/clearing.toml
height = "terrain.hgt"      # height map for the ground and for feet, belongs to the model terrain
```

## 2. The empty ground

A scene is a list of things, each an **object**, and a description of the light. Begin with the ground, the mountains behind it and the figure:

```toml
# scenes/clearing.toml
[env]
sun_angle = 118             # where it stands: 0 = to the right (+x), 90 = behind you (+z), 270 = ahead (-z)
sun_height = 40             # degrees above the horizon
sun_color = [1.0, 0.92, 0.80]
sun_strength = 8.5
moon = false                # these four begin as a winter night if they are missing
aurora = 0.0
snowfall = 0.0
snow_cover = 0.0
sky = 1.0
clouds = 0.3
zenith = [0.055, 0.140, 0.360]
horizon = [0.42, 0.42, 0.48]
fog = 0.0
exposure = 1.0

[camera]
pos = [2.6, 2.4, 13]
target = [0, 1.2, 0]
fov = 52

[[object]]
name = "terrain"
model = "terrain"
[[object]]
name = "mountains"
model = "mountains"
rt = false                  # only a backdrop: casts no shadow and has no reflection

[[object]]
name = "hero"
character = "wanderer"      # characters/wanderer.toml
pos = [0.6, 0, 9]           # metres: right, up, back
ground = true               # up counts from the ground
```

Every scene has a script of the same name. This one lets you walk and opens the menu:

```lua
-- scripts/clearing.luau
local player = require("skald/player")
local menu = require("skald/menu")

player.new(world:find("hero"), {
    kind = "third",
    move = { speed = 1.9, sprint = 2.75, jump = 5.4, accel = 16, stop = 20 },
    view = { dist = 3.6, pitch = 10 },
})

function tick(dt)
    if input:pressed("pause") then menu.pause() end
end
```

Now start the game in a way that shows every file as soon as you save it, and leave it open until the end of this page:

```sh
skald dev
```

You stand on a bare green plain under a noon sun. The ground is flat for 10 metres around the middle of the world and rises to hills behind that. Everything you build goes onto the flat part.

## 3. Things to put there

Models come out of rules, with collision, surfaces and light. Open a second terminal in the folder of the game and type these. Each takes a moment:

```sh
skald model new hut --like hut --wear 0.6 --seed 3
skald model new door --like door --wear 0.5
skald model new table --like table
skald model new lantern --like lantern
skald model new lamp_post --like lamp_post
skald model new campfire --like campfire
skald model new log --like log
skald model new bench --like bench
skald model new woodpile --like woodpile
skald model new well --like well
skald model new fence --like fence
skald model new bush --like bush
```

`--like` names a kind in stock, `skald model list` shows all of them. `--wear` goes from 0, new, to 1, about to fall apart. Another `--seed` gives another piece of the same kind. See [Models in stock](models.md).

Each command wrote a model into `models/` and a file into `prefabs/`. A **prefab** is a thing with everything that belongs to it: what one bumps into, the candle of a lantern, the hinge of a door. An object becomes a copy of it with `prefab = "well"`.

The hut is hollow and has an opening for the door. Things that always stand together go into a prefab of your own, so that you can move them as one:

```toml
# prefabs/home.toml
# The hut with what is in it. Its front looks to negative z
[[object]]
name = "hut"
prefab = "hut"
[[object]]
name = "door"
prefab = "door"             # into the opening of the front wall, on the floor
pos = [-0.93, 0.14, -2.25]
[[object]]
name = "table"
prefab = "table"
pos = [1.3, 0.14, 1.2]
[[object]]
name = "lantern"
prefab = "lantern"
pos = [1.3, 0.90, 1.2]      # on the table

[[indoor]]                  # in this box there is no light of the sky, except through door and windows
pos = [0, 2.4, 0]
size = [5.8, 5.0, 5.0]
```

Now the yard. Add this at the end of the scene:

```toml
# scenes/clearing.toml, add at the end
# ---------------- The yard
[[object]]
name = "home"
prefab = "home"
pos = [-5.2, 0, -4.2]
rot = [220, 0, 0]           # turned until the door looks to the fire
ground = true
[[object]]
name = "campfire"
prefab = "campfire"
effect = { name = "campfire", scale = 0.7 }   # embers, sparks and smoke of its own
[[object]]
name = "log"
prefab = "log"
pos = [2.1, 0, 0.2]
rot = [78, 0, 0]
[[object]]
name = "bench"
prefab = "bench"
pos = [-1.9, 0, 0.9]
rot = [60, 0, 0]
[[object]]
name = "woodpile"
prefab = "woodpile"
pos = [0.4, 0, -6.0]
rot = [-15, 0, 0]
[[object]]
name = "well"
prefab = "well"
pos = [5.2, 0, -3.2]
rot = [25, 0, 0]
[[object]]
name = "lamp_post"
prefab = "lamp_post"
pos = [2.4, 0, 6.0]

# One row, one piece: x, height above the ground, z, degrees
[[place]]
prefab = "fence"
ground = true
rows = """
8.6 0 -5.2 90
8.6 0 -1.2 90
8.6 0  2.8 90
6.6 0 -7.2  0
"""
[[place]]
prefab = "bush"
ground = true
rows = """
-8.8 0  0.6   0
-8.1 0  2.1  70
 3.5 0 -7.9 140
"""
```

Save, and the yard stands there. The fire burns already. Walk to the hut and press E at the door: it opens, because the prefab `door` knows how. Inside it is darker than outside, and light falls through the windows.

The numbers are metres from the middle of the world, `rot` is in degrees. If you prefer the mouse, `skald edit` opens the [editor](editor.md) on the same files. Only one of both runs at a time: close `skald dev` first.

## 4. Grass and trees

Nobody places 1500 tufts of grass by hand. `[[scatter]]` strews them at random, but always in the same way:

```toml
# scenes/clearing.toml, add at the end
# ---------------- Scattered things. avoid: x, z and radius of places that stay free
[[scatter]]
models = ["meadow0", "meadow1", "meadow0"]
count = 1500
seed = 3
radius = [1.4, 32]
avoid = [[-5.2, -4.2, 3.9], [5.2, -3.2, 1.2], [0.4, -6.0, 1.0]]
path = [[0, 1], [0.4, 6], [0.6, 12], [-0.6, 21], [-2.2, 28], [-0.3, 40]]
path_width = 1.6
scale = [0.8, 1.35]
spacing = 0.85
clump = 0.35
align = 0.9
max_slope = 34
wind = true
rt = false
[[scatter]]
models = ["rock0", "rock1", "rock2"]
count = 60
seed = 5
radius = [11, 70]
path = [[0.6, 9], [-0.6, 21], [-2.2, 28], [-0.3, 40]]
path_width = 3.0
scale = [0.25, 1.7]
sink = 0.22
align = 0.6
tilt = 14
spacing = 1.6
clump = 0.4
collide = 0.75
[[scatter]]
models = ["tree0", "tree1", "tree0"]
count = 230
seed = 9
radius = [14, 100]
path = [[0.6, 9], [-0.6, 21], [-2.2, 28], [-0.3, 48]]
path_width = 6.0
scale = [0.75, 1.45]
sink = 0.1
align = 0.0
tilt = 3
spacing = 3.4
clump = 0.6
max_slope = 38
wind = true
collide = 0.3
```

Now it is a clearing: a wood all around, a way in from the south, high grass where nobody walks. `avoid` keeps the grass out of the hut. `seed = 10` for the trees gives another wood. The other keys are in [`[[scatter]]`](scene-format.md#scatter-many-copies).

## 5. Surfaces

The path is brown earth, and the door has the same grey wood as the walls. Two surfaces from stock change that:

```sh
skald material new path --like gravel --wear 0.5
skald material new door_red --like wood_painted --color 0.30,0.04,0.03 --wear 0.7
```

Each wrote pictures into `textures/` and a table into `materials/`. The numbers of `--color` are red, green and blue from 0 to 1.

The ground is made of three layers: `a` is the grass, `b` lies where the model of the terrain has a path, `c` shows on steep slopes. Give `b` the new pictures:

```toml
# materials.toml, instead of the section [ground]
[ground]
special = "terrain"
a = { set = "grass", size = 2.0, depth = 0.02 }
b = { set = "path", size = 1.2, depth = 0.04 }      # one picture covers 1.2 m, its stones stand up to 4 cm high
c = { set = "rock", size = 4.0 }

```

For the door, swap a surface for this one thing. The boards of all stock models are called `timber`, and the wing of the door is a thing of its own with the name `door_leaf`:

```toml
# prefabs/home.toml, directly below pos = [-0.93, 0.14, -2.25]
set.door_leaf.paint = { timber = "door_red" }
```

The hinges stay iron, the boards are red with chipped paint, and the path crunches underfoot, at least for the eye. More on layers, wear and dirt: [Surfaces with history](materials.md).

## 6. Sun and haze

A picture gets its depth from the light. The sun of step 2 stands high and is nearly white: short shadows, flat grass. Replace the light with a late afternoon:

```toml
# scenes/clearing.toml, instead of the section [env]
[env]
sun_angle = 25              # from the right: things have a bright and a dark side
sun_height = 14             # low: long shadows, light through the grass
sun_color = [1.0, 0.68, 0.40]
sun_strength = 8.5
sun_size = 1.4              # a larger sun has softer shadows
moon = false
aurora = 0.0
snowfall = 0.0
snow_cover = 0.0
sky = 0.9
clouds = 0.42
zenith = [0.055, 0.140, 0.360]
horizon = [0.46, 0.42, 0.44]
fog = 0.006                 # haze: each tree farther back is a little paler
fog_height = 10             # and it lies low
exposure = 1.0
contrast = 1.12
vignette = 0.3
wind = 0.8

```

Four of these numbers do most of the work. Try them one after the other, save, and look:

| Key | Try | What you see |
|---|---|---|
| `sun_height` | 5, 14, 40 | Evening, afternoon, noon. The colour does not follow by itself: a lower sun wants a warmer `sun_color` |
| `sun_angle` | 25, 90, 270 | Light from the right, from behind you, against you. With the sun behind you everything is lit and flat, from the side things have shape, against the light they are dark with a bright edge |
| `fog` | 0.002, 0.006, 0.02 | A clear day, haze with shafts of light between the trees, thick mist |
| `exposure` | 0.7, 1.0, 1.4 | Darker and brighter as a whole. Last, when the rest is right |

You need not write a file to try a number. While dev mode runs, `skald set env.fog 0.02` in the second terminal does it at once, and `skald variants env.fog 0.003,0.006,0.012` makes one picture of each. What pleases you goes into the file.

## 7. Night

A **mood** is a file with other values for the same keys. Everything it does not name stays as it is in the scene. This one turns the afternoon into a night with a moon:

```toml
# moods/night.toml
sun_angle = 230             # with moon = true the sun is the moon. It stands behind the hut
sun_height = 34
sun_color = [0.56, 0.70, 1.0]
sun_strength = 0.9
moon = true
sky = 0.32
clouds = 0.25
zenith = [0.010, 0.018, 0.046]
horizon = [0.030, 0.046, 0.085]
exposure = 2.0
vignette = 0.42
[meter]                     # the eye of the camera adapts to the dark: here only a little
strength = 0.3
max = 1.3
[grade]
shadows = { color = [0.86, 0.98, 1.16], saturation = 0.8 }
highlights = { color = [1.06, 1.0, 0.90] }
```

A key changes between the two:

```toml
# input.toml, add at the end
[[action]]
name = "night"
keys = ["KeyN"]
pad = ["North"]
```

And small lights that wander over the grass, but only at night. An effect is a list of sources of particles, this one has a single source:

```toml
# effects/bugs.toml
# Fireflies: slow lights that come and go
range = 45                  # metres: farther from the camera none are made
[[emitter]]
name = "lights"
look = "glow"               # a round spot of light
rate = 6                    # new ones per second
area = [5, 0.6, 5]          # half the edges of the box they come from
at = [0, 1.0, 0]            # its middle
spread = 0.2                # metres per second in any direction
life = [5, 10]              # seconds, from and to
size = [0.007, 0.011]       # metres
color = [1.6, 3.4, 0.35, 1] # above 1 it glows
colors = [[0, 0, 0, 0, 1], [0.15, 1, 1, 1, 1], [0.3, 0.02, 0.02, 0.02, 1], [0.5, 1, 1, 1, 1], [0.65, 0.02, 0.02, 0.02, 1], [0.85, 1, 1, 1, 1], [1, 0, 0, 0, 1]]
fade = [0.05, 0.1]
drag = 1.4
wind = 0.05
swirl = 0.9                 # and they curve
swirl_size = 1.1
```

`colors` is the blinking: the first number of each entry is the share of a life, the others multiply `color`. They light up three times.

An effect needs a thing it belongs to. This one has no model, it is only a place:

```toml
# scenes/clearing.toml, add at the end
# ---------------- Night
[[object]]
name = "bugs"
pos = [4.5, 0, 3.5]
ground = true
effect = { name = "bugs", rate = 0 }    # 0: none by day, the script turns them on
```

The script puts it together. The lanterns burn only at night, and the picture goes dark for a moment while the light changes, so that nobody sees the sun jump:

```lua
-- scripts/clearing.luau
local player = require("skald/player")
local board = require("skald/board")
local menu = require("skald/menu")

player.new(world:find("hero"), {
    kind = "third",
    move = { speed = 1.9, sprint = 2.75, jump = 5.4, accel = 16, stop = 20 },
    view = { dist = 3.6, pitch = 10 },
})

-- Lamps with their power at night
local lamps = {
    { e = world:find("lamp_post"), power = 9 },
    { e = world:find("lantern"), power = 5 },
}
local busy = false

local function set_night(on)
    -- Without a name: back to the light of the scene
    world:mood(if on then "night" else nil, 0)
    for _, l in lamps do
        l.e.power = if on then l.power else 0
        l.e.glow = if on then 1 else 0
    end
    fx:rate(world:find("bugs"), if on then 1 else 0)
end

local function change()
    if busy then return end
    busy = true
    go(function() -- go() runs beside the rest of the game, so it may wait
        fade_to(0, 0.8)
        set_night(world.mood_name ~= "night")
        fade_to(1, 0.8)
        busy = false
    end)
end

function start()
    set_night(false)
end
function tick(dt)
    if input:pressed("pause") then menu.pause() end
    if input:pressed("night") then change() end
end
function draw()
    board.keys({ { "move", "Walk" }, { "use", "Open" }, { "night", "Day or night" } }, { secs = 14 })
end
```

Press N. The fire now lights the bench and the front of the hut, its light flickers on the logs, and behind the window stands the lantern. Walk into the wood and look back: the warm spot in the cold blue is what makes the place one to go to.

Three things to try, all of them in [Lights](lights.md) and [The picture](picture.md):

- `sun_strength = 0.3` in `moods/night.toml`: a night without much of a moon, the fire alone carries the picture.
- `power = 30` for the lamp post: too much, and the fire loses. The brightest light is where people look first.
- `exposure = 3` in the mood: the night is brighter, but no longer dark. More light in a few places is better than more of it everywhere.

## 8. Sound

So far the place is silent. The sounds come from stock as well:

```sh
skald sound new forest_day --like forest_day
skald sound new forest_night --like forest_night
skald sound new fire --like fire
skald sound new owl --like owl
skald sound new step --like steps
```

The last one is a set: steps on twelve grounds, and [`sound/step.toml`](making-sounds.md#what-arrives-in-the-game) says which one belongs to which.

```toml
# scenes/clearing.toml, add at the end
# ---------------- Sound
[sound]
space = true                # walls hide sounds, and rooms echo
[[sound.ambience]]
sound = "forest_day"
outside = true              # indoors it comes through door and windows
when = { night = [0, 0.5] } # only while the value "night" lies in between
[[sound.ambience]]
sound = "forest_night"
outside = true
when = { night = [0.5, 1] }
[[sound.emitter]]
sound = "fire"
pos = [0, 0.3, 0]
```

`night` is a value of your game. The script sets it, and until then it is 0. Add this line to `set_night`:

```lua
-- scripts/clearing.luau, directly below world:mood(if on then "night" else nil, 0)
    audio:set("night", if on then 1 else 0)
```

Steps, and an owl that nobody can predict:

```lua
-- scripts/clearing.luau, above function start()
on("step", function(e)
    audio:hit("boot", e.pos, clamp(e.force, 0, 1), { pos = e.pos })
end)
go(function()
    while true do
        wait(rand(8, 20))
        if world.mood_name == "night" then
            audio:play("owl", { pos = v3(rand(-20, 20), 7, -22) })
        end
    end
end)

```

Turn away from the fire and it moves to the other ear. Go into the hut and close the door behind you: the wood outside becomes dull. Your steps are soft on the grass and hard on the floor of the hut. More in [Sound](sound.md), and music for it in [Sounds and music in stock](making-sounds.md#music).

## 9. A bot that tests it

A bot is a player made of a few lines. This one walks to the fire, makes it night, and tells whether that still works after your next change:

```lua
-- bots/clearing.luau
-- scene: clearing
-- time: 60
local hero = world:find("hero")
local goal = v3(0.3, 0, 2.4) -- before the fire
return function()
    if world.mood_name == "night" then
        if world:find("lamp_post").power <= 0 then fail("it is night, but the lamp is dark") end
        pass("it is night at the fire")
    end
    local to = flat(goal - hero.pos)
    local far = vector.magnitude(to)
    if far < 0.6 then return { night = math.floor(time.now * 2) % 2 == 0 } end -- press and let go
    -- Like a stick: relative to the camera
    local dir, ahead = to / far, vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(dir, vector.cross(ahead, UP)), y = vector.dot(dir, ahead) }
end
```

```sh
skald check           # is everything there, and does every scene start?
skald test clearing   # let the bot play, without a window
```

`skald test` without a name also runs the two bots of the meadow, which is still in `scenes/start.toml`. When you no longer want it, delete `scenes/start.toml`, `scripts/start.luau`, `bots/walk.luau`, `bots/climb.luau`, `pictures.toml` and `playtest.toml`.

Two more commands help with a place. They need dev mode, which is still running: `skald inspect` finds what floats, what is stuck in something else and what is much too dark, with a proposal for each. `skald perf` says what the picture costs, pass by pass.

## 10. The finished game

```sh
skald build
```

This makes the folder `dist/The Clearing`. Start `The Clearing.exe` in it. [Shipping a game](shipping.md) has the rest: icon, version, licences.

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| The terminal names a file and a line | A typing mistake. The last version that worked keeps running | Compare the line with the block here, save again |
| `there is no mood 'night'` | The file has another name or lies in another folder | `moods/night.toml` |
| Night, but the whole picture is grey instead of dark | The meter of the camera makes up for the dark | `[meter]` with `max = 1.3` has to be in `moods/night.toml` |
| Grass grows through the floor of the hut | You moved the hut, but not its circle in `avoid` | Give both the same x and z |
| The lamps stay dark | `lamp_post` or `lantern` has another `name` in the scene or in `prefabs/home.toml` | The names in `world:find` and in the files have to be the same |
| A thing hangs in the air or is sunk behind the clearing | There are hills, and `pos` counts from the zero of the world | `ground = true` |
| No sound | The volume in the settings of the game, or the sound was never made | Esc, *Settings*. `skald check` names a sound that is missing |

## What next

| You want | |
|---|---|
| other models, or some of your own | [Models in stock](models.md), [Models from other programs](importing.md) |
| a real landscape with a river | [Landscapes](land.md) |
| rain, a storm, a day that passes by itself | [Weather](weather.md) |
| dust in the light, mist over the ground, magic | [Effects](effects.md), [mist](scene-format.md#mist-spray-and-haze) |
| somebody who lives in the hut | [Residents](residents.md), [Dialogue](dialogue.md) |
| something to fight | [Your first action game](first-3d-game.md) |
| to know why your picture looks as it does | [The picture](picture.md), [Lights](lights.md) |
