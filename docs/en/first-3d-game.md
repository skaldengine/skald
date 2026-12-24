# Your first action game

A figure in a ring of standing stones, shades that come at it in three waves, a blow, a dodge, winning and losing. It takes about fifteen minutes and needs nothing but Skald: models and textures come with the new game.

You need `skald` in your terminal, see [Get Skald](getting-started.md#get-skald). If you have never opened a scene or a script before, do [Getting started](getting-started.md#your-first-game) first, it takes about twenty minutes.

The first line of every block says which file it is. Every file is shown whole: where it exists already, replace what is in it. Only once there is something to add at the end of a file, and then its first line says so.

## 1. A new game

```sh
skald new ring
cd ring
skald play
```

That is the game you begin with: a figure in a meadow, seen from behind. Look around, then close it with *Quit* in the menu of Esc.

You will build a second scene beside the one that is there. This file says that the game begins with yours:

```toml
# game.toml
title = "The Ring"
start = "ring"              # scenes/ring.toml
height = "terrain.hgt"      # height map for the ground and for feet, belongs to the model terrain
```

## 2. The place

```toml
# scenes/ring.toml
[env]
sun_angle = 118             # compass direction in degrees
sun_height = 9              # low: evening
sun_color = [1.0, 0.70, 0.43]
sun_strength = 8.5
sun_size = 1.4
moon = false                # these four begin as a winter night if they are missing
aurora = 0.0
snowfall = 0.0
snow_cover = 0.0
sky = 0.9
clouds = 0.42
zenith = [0.055, 0.140, 0.360]
horizon = [0.42, 0.42, 0.48]
fog = 0.004
fog_height = 14
exposure = 1.0
contrast = 1.12
vignette = 0.3
wind = 0.8

[camera]
pos = [0, 2.6, 9]
target = [0, 1.4, 0]
fov = 52

[nav]                       # ways for the shades: metres from x, z to x, z
area = [-26, -26, 26, 26]

[[entity]]
name = "terrain"
model = "terrain"
[[entity]]
name = "mountains"
model = "mountains"
rt = false                  # only a backdrop: casts no shadow and has no reflection

[[entity]]
name = "hero"
character = "wanderer"      # characters/wanderer.toml
pos = [0, 0, 3]
ground = true               # pos counts from the ground
parts.health = { hp = 100, team = "hero", safe = 0.4 }

# The ring of stones. One row, one stone: x, height above the ground, z, degrees
[[place]]
model = "menhir1"
ground = true
collider = { shape = "box", size = [0.42, 1.45, 0.3], offset = [0, 1.45, 0] }
rows = """
 9.0 0  0.0  90
 6.4 0  6.4 135
 0.0 0  9.0   0
-6.4 0  6.4  45
-9.0 0  0.0  90
-6.4 0 -6.4 135
 0.0 0 -9.0   0
 6.4 0 -6.4  45
"""

# Where the shades come from. A thing without a model is only a place
[[entity]]
name = "gate_east"
tags = ["gate"]
pos = [17, 0, 4]
ground = true
[[entity]]
name = "gate_west"
tags = ["gate"]
pos = [-17, 0, 4]
ground = true
[[entity]]
name = "gate_north"
tags = ["gate"]
pos = [4, 0, -17]
ground = true
[[entity]]
name = "gate_south"
tags = ["gate"]
pos = [-4, 0, 17]
ground = true

[[scatter]]                 # grass: random, but always the same
models = ["meadow0", "meadow1", "meadow0"]
count = 1500
seed = 3
radius = [1, 30]
scale = [0.8, 1.35]
spacing = 0.85
clump = 0.35
align = 0.9
max_slope = 34
wind = true
rt = false
[[scatter]]                 # trees around it
models = ["tree0", "tree1", "tree0"]
count = 160
seed = 9
radius = [28, 90]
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

Every scene has a script of the same name. This short one is enough to walk around, it grows in step 5:

```lua
-- scripts/ring.luau
local player = require("skald/player")
player.new(world:find("hero"), { kind = "third" })
```

Now start the game in a way that shows every file as soon as you save it, and leave it open until the end of this page:

```sh
skald dev
```

If you misspell something, the picture keeps running with the last version that worked, and the terminal names the file, the line and what to do.

## 3. Keys

```toml
# input.toml
only = ["sprint"]           # the built-in action this game keeps. Walking, pause and the menus come in addition
[[action]]
name = "jump"
keys = ["Space"]
pad = ["South"]
[[action]]
name = "attack"
keys = ["MouseLeft"]
pad = ["West"]
[[action]]
name = "dodge"
keys = ["MouseRight", "KeyQ"]
pad = ["East"]
[[action]]
name = "use"
keys = ["KeyE", "Enter"]
pad = ["North"]
```

Keys are called after their place on an American keyboard, buttons of a gamepad after their direction. Players can change all of them in the settings of the game.

## 4. Movements and an opponent

A movement is a list of poses with a time in seconds. The engine makes everything between them, and walking and running by itself. `stand` is there already, the other three are new:

```toml
# anims/wanderer.toml
# Axes: x right, y up, forward is negative z. More: skald docs animation
[stand]
loop = true
key = [
  { t = 0.0, hips = [0, -0.02, 0], hips_rot = [-4, 0, 0], spine = [2, -1, 0], chest = [2, 0, 0], hand_l = [-0.27, -0.50, -0.08], hand_r = [0.27, -0.50, -0.06], elbow_l = 12, elbow_r = 12, foot_l = [-0.12, 0, -0.05, 12], foot_r = [0.12, 0, 0.06, -16], knees = [5, 7], grip = [0.3, 0.3] },
  { t = 2.0, hips = [0, -0.024, 0], chest = [2, 1.5, 0], hand_l = [-0.275, -0.49, -0.085], hand_r = [0.275, -0.49, -0.065] },
  { t = 4.0, hips = [0, -0.02, 0], chest = [2, 0, 0], hand_l = [-0.27, -0.50, -0.08], hand_r = [0.27, -0.50, -0.06] },
]
[lurk]                      # how a shade stands
loop = true
key = [
  { t = 0.0, hips = [0, -0.10, 0], spine = [0, -14, 0], chest = [0, -12, 0], head = [0, 18, 0], hand_l = [-0.24, -0.38, -0.26], hand_r = [0.24, -0.34, -0.30], elbow_l = 26, elbow_r = 26, foot_l = [-0.15, 0, -0.10, 12], foot_r = [0.15, 0, 0.12, -14], knees = [10, 10], grip = [0.15, 0.15] },
  { t = 0.9, hips = [0, -0.12, 0], chest = [4, -14, 0], hand_l = [-0.26, -0.34, -0.28] },
  { t = 1.8, hips = [0, -0.10, 0], chest = [0, -12, 0], hand_l = [-0.24, -0.38, -0.26] },
]
[strike]                    # the blow of both. It lands after 0.3 seconds
upper = true                # only from the hips up: the legs go on walking
key = [
  { t = 0.0, spine = [0, -14, 0], chest = [0, -12, 0] },
  { t = 0.20, ease = "raus", spine = [-22, 0, 0], chest = [-24, 4, 0], hand_r = [0.40, 0.12, 0.05], elbow_r = 40 },
  { t = 0.32, ease = "rein", spine = [16, -22, 0], chest = [22, -18, 0], hand_r = [-0.06, -0.24, -0.58] },
  { t = 0.75, spine = [0, -14, 0], chest = [0, -12, 0], hand_r = [0.24, -0.34, -0.30] },
]
[fall]
key = [
  { t = 0.0 },
  { t = 0.22, ease = "raus", hips = [0, -0.10, 0.12], spine = [0, 16, 0], chest = [6, 20, 0], head = [0, 20, 0], hand_l = [-0.42, -0.10, -0.16], hand_r = [0.44, -0.06, -0.12] },
  { t = 0.62, ease = "rein", hips = [0, -0.76, 0.30], hips_rot = [8, 78, 0], spine = [0, 4, 0], chest = [4, 4, 0], head = [14, 4, 0], hand_l = [-0.52, -0.10, 0.06], hand_r = [0.56, 0.02, 0.04], exact = 1, foot_l = [-0.16, 0.05, -0.52, 14], foot_r = [0.20, 0.03, -0.46, -20] },
  { t = 0.74, hips = [0, -0.79, 0.32] },
]
```

`raus` and `rein` are two of the [German words](getting-started.md#german-words-you-will-meet) in the formats: ease out and ease in.

The shade is the same model as the hero:

```toml
# characters/shade.toml
model = "wanderer"
anims = "wanderer"          # anims/wanderer.toml
idle = "lurk"
radius = 0.30
height = 1.8
weight = 60
print = [0, 0, 0]           # no footprints
```

What makes it a shade are two other surfaces. **Add** these lines at the end of `materials.toml` and leave the rest of that file as it is:

```toml
# materials.toml, add at the end
[shade_body]
grain = true
a = { set = "wood", size = 0.35, tint = [0.20, 0.17, 0.17], rough = 0.8 }
emissive = [0.45, 0.05, 0.012]     # a little ember, so that one sees them in the dusk
[shade_cloak]
a = { set = "cloth", size = 0.16, tint = [0.60, 0.03, 0.02] }
emissive = [1.1, 0.06, 0.015]
cloth = true
two_sided = true
```

## 5. The rules

Everything that happens is in this file. Read it from top to bottom, it is in the order in which you would explain the game to somebody.

```lua
-- scripts/ring.luau
local player = require("skald/player")
local health = require("skald/health")
local spawn = require("skald/spawn")
local phase = require("skald/phase")
local score = require("skald/score")
local board = require("skald/board")
local menu = require("skald/menu")

-- The numbers of the game. Change them first
local WAVES = { 3, 5, 7 } -- shades in each wave
local BLOW = { damage = 34, reach = 2.1, every = 0.6 } -- of the hero: metres, seconds
local SHADE = { hp = 60, damage = 10, reach = 1.25, every = 1.3 }

local hero = world:find("hero")
local me = player.new(hero, {
    kind = "third",
    move = { speed = 3.2, sprint = 1.6, jump = 5.4, dash = { speed = 11, wait = 0.9 } },
    view = { dist = 4.4, pitch = 14 },
})
local shades = {} -- what each shade remembers
local number, wave, cool = 0, nil, 0

local function again() world:load("ring") end

-- The hero strikes ------------------------------------------------------------
local function strike()
    cool = BLOW.every
    hero:play("strike")
    go(function() -- go() runs beside the rest of the game, so it may wait
        wait(0.3)
        for _, e in world:all("shade") do
            local to = flat(e.pos - hero.pos)
            local far = vector.magnitude(to)
            if far < 0.01 or far > BLOW.reach then continue end
            local dir = to / far
            if vector.dot(dir, dir_of(hero.yaw)) < 0.4 then continue end -- not in front of the hero
            local hit = { by = hero, dir = dir, push = 4 }
            if health.hurt(e, BLOW.damage, hit) > 0 then
                cam:shake(0.15)
                fx:burst({ kind = "funke", pos = e.pos + UP * 1.2, count = 20, vel = dir * 3, spread = 2.5,
                    size = 0.012, life = 0.5, gravity = 6, color = { 8, 3, 1, 1 } })
            end
        end
    end)
end

-- A shade ---------------------------------------------------------------------
local function shade(pos)
    local e = world:spawn({
        character = "shade",
        pos = pos,
        tags = { "shade" },
        paint = { wood = "shade_body", cloak = "shade_cloak" }, -- other surfaces than the model has
        parts = { health = { hp = SHADE.hp, team = "shades" } },
    })
    shades[e] = { speed = rand(2.6, 3.6), think = 0, blow = 0 }
    tween(0.7, function(k) if e.alive then e.dissolve = 1 - k end end) -- it appears softly
    return e
end
local function hunt(e, s, dt)
    s.think -= dt
    s.blow -= dt
    if s.think <= 0 then
        s.think = 0.3 -- looking for a way three times a second is enough
        e:go_to(hero, { speed = s.speed, near = SHADE.reach * 0.8, turn = 420, accel = 9 })
        e:look(hero)
    end
    if me.dead or s.blow > 0 or dist(e.pos, hero.pos) > SHADE.reach then return end
    s.blow = SHADE.every
    e:play("strike")
    go(function()
        wait(0.3) -- time to dodge
        if not e.alive or health.of(e).dead or dist(e.pos, hero.pos) > SHADE.reach * 1.2 then return end
        health.hurt(hero, SHADE.damage, { by = e, dir = vector.normalize(flat(hero.pos - e.pos)), push = 3 })
    end)
end

-- One phase after the other ---------------------------------------------------
local game
game = phase.new({
    ready = {
        secs = 3,
        next = "wave",
        start = function() board.banner("The Ring", 3, { small = "Hold out until the shades are gone" }) end,
    },
    wave = {
        start = function()
            number += 1
            wave = spawn.wave({ what = shade, count = WAVES[number], every = 0.8, at = "gate", radius = 1.5 })
            board.banner(`Wave {number}`, 1.6)
        end,
        tick = function(g)
            if wave.done then g:go(if number == #WAVES then "over" else "rest", true) end
        end,
    },
    rest = {
        secs = 4,
        next = "wave",
        start = function() health.heal(hero, 30) end,
    },
    over = {
        still = true, -- the hero stands
        start = function(_, won)
            wave:stop()
            board.banner(if won then "The ring is quiet" else "The shades have won", 3)
        end,
        tick = function(g)
            if g.t > 1.5 and input:pressed("use") then again() end
        end,
        draw = function(g)
            if g.t > 1.5 then board.press("use", "Play again") end
        end,
    },
}, "ready")

on("died", function(ev)
    local e = ev.who
    e:play("fall", { hold = true })
    if e == hero then
        game:go("over", false)
        return
    end
    shades[e] = nil
    score.add("beaten", 1)
    e:halt()
    e.solid = false
    go(function()
        wait(1.2)
        tween(1, function(k) if e.alive then e.dissolve = k end end)
        wait(1)
        if e.alive then e:remove() end
    end)
end)
on("hurt", function(ev)
    if ev.who == hero then cam:shake(0.4) end
end)

-- The engine calls these two for every picture --------------------------------
function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again }) end
    cool -= dt
    if input:pressed("attack") and cool <= 0 and not me.dead and not me.still then strike() end
    for _, e in world:all("shade") do
        if shades[e] then hunt(e, shades[e], dt) end
    end
end
function draw()
    board.bar(health.of(hero).k, { at = "bottom left", text = "Health", low = 0.35 })
    board.count(score.get("beaten"), { at = "top right", text = "beaten" })
    board.keys({ { "move", "Walk" }, { "attack", "Strike" }, { "dodge", "Dodge" }, { "sprint", "Run" } }, { secs = 14 })
end
```

Save it, and the shades come. Two blows beat one, whoever stands behind you hits you, and a dodge at the right moment saves you.

Now try what makes a game yours: seven shades in the first wave, a reach of 3 metres, `push = 9`. Save, and play on.

## 6. A bot that tests it

A bot is a player made of a few lines. It goes to the nearest shade and strikes, and tells whether the game still works after your next change:

```lua
-- bots/ring.luau
-- scene: ring
-- time: 90
local health = require("skald/health")
local hero = world:find("hero")
local beaten = 0
on("died", function(ev)
    if ev.who == hero then fail(`the hero fell after {beaten} shades`) end
    beaten += 1
    if beaten == 3 then pass("the first wave is beaten") end
end)
return function()
    local best, far = nil, 100
    for _, e in world:all("shade") do
        local d = dist(e.pos, hero.pos)
        if d < far and not health.of(e).dead then best, far = e, d end
    end
    if not best or far < 0.01 then return {} end
    -- Like a stick: relative to the camera
    local to, ahead = flat(best.pos - hero.pos) / far, vector.normalize(flat(cam.target - cam.pos))
    return {
        x = vector.dot(to, vector.cross(ahead, UP)),
        y = vector.dot(to, ahead),
        attack = far < 1.9 and math.floor(time.now * 4) % 2 == 0, -- press and let go
    }
end
```

In a second terminal, in the folder of the game:

```sh
skald check       # is everything there, and does every scene start?
skald test ring   # let the bot play, without a window
```

`skald test` without a name also runs the two bots of the meadow, which is still in `scenes/start.toml`. When you no longer want it, delete `scenes/start.toml`, `scripts/start.luau`, `bots/walk.luau`, `bots/climb.luau`, `pictures.toml` and `playtest.toml`.

## 7. The finished game

```sh
skald build
```

This makes the folder `dist/The Ring`. Start `The Ring.exe` in it. The folder is all that other people need, they do not need Skald. [Shipping a game](shipping.md) has the rest: icon, version, licences.

## What next

| You want | |
|---|---|
| your own figure | `skald import figure.glb`, then `model` in `characters/wanderer.toml`: [Characters of your own](own-characters.md) |
| sounds | put `hit.wav` into `sounds/` and write `audio:play("hit", { pos = e.pos })` beside `cam:shake(0.15)` |
| swords, blocking, combos, a boss | [`skald/combat`](scripting.md#skaldcombat), [Bosses](bosses.md) |
| guns | [Weapons](weapons.md) |
| opponents that guard, search and take cover | [Characters that think](ai.md) |
| doors, coins, switches, checkpoints | [Building blocks](building-blocks.md) |
| to build the place with the mouse | [`skald edit`](editor.md): it reads and writes the same files |
| people who talk, quests | [Dialogue](dialogue.md), [Quests](quests.md) |
