# Cookbook

Short answers to "How do I …". Every recipe is a few lines of Luau or TOML that you copy into your game and change. Use this page when you know what you want and look for the shortest way. To learn how the pieces fit together, begin with [Getting started](getting-started.md), and for every option of a piece follow the link below its recipe.

The first line of each block says which file it belongs to. Some things hold for all of them:

- `start` stands for your scene: `scenes/start.toml` is the scene, `scripts/start.luau` its script.
- The thing called `hero` is the figure of the player, as in `skald new mygame --kind thirdperson`. Models such as `crystal`, `slab` or `crate` stand for yours. So do the names of sounds and characters.
- Most scripts use `on_tick(f)` and `on_draw(f)`. They run beside `tick` and `draw`, so you can put several recipes below each other in one script without them replacing each other. A recipe that begins with `player.new` makes the player of the scene: take one of them, or add its options to the one you have.
- TOML with `[[object]]` goes to the end of the scene file. A table that may exist only once, such as `[env]` or `[sky]`, is perhaps there already: add the lines to it.
- A recipe that asks for a key such as `use`, `attack` or `dash` needs that action in [`input.toml`](settings.md#keys-inputtoml).
- A model that only a script creates must be listed under `preload` in `game.toml`.

With `skald dev` running, save the file and the change is there. `skald check` tells you about a wrong name before you play.

| Topic | |
|---|---|
| [Movement](#movement) | Walking, jumping, breath, mud, falling off |
| [Camera](#camera) | Changing the view, zoom, shaking, showing something |
| [Things and spawning](#things-and-spawning) | Making, finding, removing, carrying |
| [Triggers, doors and platforms](#triggers-doors-and-platforms) | Places that react, keys, lifts |
| [Health and damage](#health-and-damage) | Dying, spikes, explosions, shots |
| [Score and timers](#score-and-timers) | Counting, countdowns, records, rounds |
| [Screens and menus](#screens-and-menus) | Title, pause, bars, messages, options |
| [Sound](#sound) | Places that sound, steps, music |
| [Light and weather](#light-and-weather) | Torches, switches, day and night, rain, fog |
| [Saving](#saving) | Remembering, checkpoints, Continue |
| [Randomness](#randomness) | Chances, places, no repeats |
| [Characters that think](#characters-that-think) | Following, patrolling, noticing, fighting |
| [Physics](#physics) | Crates, hinges, breaking, wind |
| [2D](#2d) | Platform games and games from above |
| [Online](#online) | Joining, sharing, messages |

## Movement

### How do I make a figure walk

```lua
-- scripts/start.luau
local player = require("skald/player")
player.new(world:find("hero"), { kind = "third", move = { speed = 4.4, jump = 6.4 } })
```

`hero` has to be an object with a `character`. Every kind of game with a figure has one, and [an empty game gets one from there](kinds-of-games.md#a-figure-in-an-empty-game).

`skald/player` brings the keys, the way of moving and the camera together and runs by itself every frame. `kind` is also `"first"`, `"shoulder"`, `"top"`, `"side"` or `"fixed"`. All options: [skald/player](building-blocks.md#skaldplayer), [skald/move](building-blocks.md#skaldmove).

### How do I let the figure jump twice and dash

```lua
-- scripts/start.luau
local player = require("skald/player")
player.new(world:find("hero"), {
    kind = "third",
    move = { jumps = 2, dash = { speed = 16, secs = 0.16, wait = 0.8 } },
})
```

```toml
# input.toml, at the end
[[action]]
name = "dash"
keys = ["KeyQ"]
pad = ["East"]
```

`jumps` counts the one from the ground, so 2 leaves one for the air. The dash is off unless `move` has it. Without an action called `dash` it lies on `dodge`.

### How do I make sprinting cost breath

```lua
-- scripts/start.luau
local me = require("skald/player").new(world:find("hero"), { kind = "third" })
local breath, tired = 1, false
on_tick(function(dt)
    local running = me:down("sprint") and vector.magnitude(flat(me.e.vel)) > 1 and not tired
    breath = clamp(breath + (if running then -dt / 5 else dt / 8), 0, 1)
    if breath == 0 then tired = true elseif breath > 0.4 then tired = false end
    me.move.o.sprint = if tired then 1 else 1.55
end)
on_draw(function()
    if breath < 1 then require("skald/board").bar(breath, { at = "bottom", text = "Breath", low = 0.3 }) end
end)
```

`me.move.o` holds the options of [skald/move](building-blocks.md#skaldmove) and is read every frame. `sprint` is a factor on `speed`, and with 1 the key does nothing.

### How do I slow the player down in mud

```toml
# scenes/start.toml, at the end
[[object]]
name = "mud"
pos = [4, 0, 10]
trigger = { size = [3, 1, 3] }
```

```lua
-- scripts/start.luau
local player = require("skald/player")
on("entered", function(ev)
    if ev.name == "mud" then player.of(ev.by).move.o.speed = 1.8 end
end)
on("left", function(ev)
    if ev.name == "mud" then player.of(ev.by).move.o.speed = 4.4 end
end)
```

A [trigger](building-blocks.md#trigger) needs no model, and it sends `entered` and `left` once each, so the speed is set only when something changes. `size` counts from the middle: this one is 6 by 6 m.

### How do I make a jump pad

```toml
# scenes/start.toml, at the end
[[object]]
name = "pad"
model = "slab"
pos = [-3, 0.1, 12]
bounce = { up = 12, push = [0, 0, -4], reach = 0.9 }
```

The part [`bounce`](building-blocks.md#spin-and-bounce) sets the upward speed of every character that steps on it, in m/s. `push` is added sideways for a player, in the axes of the world.

### How do I bring back a player who fell off

```lua
-- scripts/start.luau
local spawn = require("skald/spawn")
spawn.floor = -10
on("died", function(ev) spawn.back(ev.who, 1.5) end)
```

Every player below the height `floor` counts as dead, and `spawn.back` puts the figure to its last [checkpoint](building-blocks.md#checkpoint-and-spawn) after 1.5 seconds, or to where it began if there is none.

### How do I teleport somebody

```lua
-- scripts/start.luau
local spawn = require("skald/spawn")
on("entered", function(ev)
    if ev.name == "portal" then spawn.at(ev.by, "island") end
end)
```

`portal` is an object with a `trigger`, `island` any other one. `spawn.at` takes a place, a thing or its name. For a player it also cuts the camera and forgets the speed, which `e:teleport` alone does not do.

### How do I stop the player for a moment

```lua
-- scripts/start.luau
local me = require("skald/player").new(world:find("hero"), { kind = "third" })
function start()
    go(function()
        me.active = false
        wait(3)
        me.active = true
    end)
end
```

With `active = false` the figure gets no more keys and stands still, while the world goes on. A [menu](settings.md#skaldmenu) does this by itself.

## Camera

### How do I switch between first and third person

```lua
-- scripts/start.luau
local me = require("skald/player").new(world:find("hero"), { kind = "third" })
on_tick(function()
    if input:pressed("view") then me:change(if me.kind == "third" then "first" else "third") end
end)
```

```toml
# input.toml, at the end
[[action]]
name = "view"
keys = ["KeyV"]
pad = ["Select"]
```

`change` swaps the camera and the way of moving that belongs to it, and keeps the direction of view.

### How do I zoom in while aiming

```lua
-- scripts/start.luau
require("skald/player").new(world:find("hero"), {
    kind = "shoulder",
    view = { dist = 2.4, aim = { dist = 1.2, fov = 32 } },
})
```

```toml
# input.toml, at the end
[[action]]
name = "aim"
keys = ["MouseRight"]
pad = ["LeftTrigger2"]
```

The view `shoulder` glides to the values in `aim` as long as the action `aim` is held. For the other kinds of view see [skald/view](building-blocks.md#skaldview).

### How do I shake the camera

```lua
-- scripts/start.luau
on("moved", function(ev)
    if ev.what == "land" then cam:shake(0.15) end
end)
```

`cam:shake` adds to the present view and dies away by itself. A larger number shakes harder, 0.5 is enough for an explosion. The event `moved` comes from [skald/move](building-blocks.md#skaldmove).

### How do I show the player something far away

```lua
-- scripts/start.luau
local camera = require("skald/camera")
local me = require("skald/player").new(world:find("hero"), { kind = "third" })
local function show(e)
    go(function()
        me.active, camera.held = false, true
        camera.shot{ from = e.pos + v3(5, 3, 7), to = e.pos + v3(3, 2, 6), look = e, fov = 40, time = 3 }
        camera.held = false
        camera.take_over(1)
        me.active = true
    end)
end
on("switched", function(ev) if ev.on then show(world:find("gate")) end end)
```

`camera.shot` waits until the three seconds are over, so it has to be inside `go`. `camera.held` keeps the view of the player away from the camera meanwhile, and `take_over` glides back to it in one second. Longer scenes are easier as a [cutscene](cutscenes.md).

### How do I look at a thing from all sides

```lua
-- scripts/start.luau
local eye = require("skald/view").new("orbit", world:find("crystal"), { dist = 4, idle = 12 })
on_tick(function(dt) eye:tick(dt, input) end)
```

The view `orbit` circles a thing. Mouse or stick turn it, the wheel brings it closer, and two seconds after the last touch it goes on turning by itself with `idle` degrees per second.

### How do I keep two figures in the picture

```lua
-- scripts/start.luau
local a, b = world:find("hero"), world:find("rival")
local eye = require("skald/view").new("side", { a, b }, { dist = 9 })
on_tick(function(dt) eye:tick(dt, input) end)
```

The views `third`, `side`, `top` and `orbit` take a list instead of one figure. They look at the middle of all of them. Whoever is removed no longer counts. `side` moves back as the two part.

## Things and spawning

### How do I create a thing from a script

```lua
-- scripts/start.luau
local crate = world:spawn({
    name = "crate",
    model = "crate",
    pos = v3(2, 0, 5),
    collider = { shape = "box", size = { 0.5, 0.5, 0.5 }, offset = { 0, 0.5, 0 } },
})
```

```toml
# game.toml, above the first table
preload = ["crate"]
```

`world:spawn` takes the same keys as an [`[[object]]`](objects.md#keys-of-every-object) of the scene and returns the object. A model that no scene names has to be listed under `preload`, so that nobody waits for it.

### How do I place many things at once

```toml
# scenes/start.toml, at the end
[[place]]
model = "crystal"
pickup = { score = "crystals", pull = 2 }
rows = """
2 0.6 10
4 0.6 8
6 0.6 11  45
"""
```

One line is one thing: x, y, z, and if you like the yaw in degrees. Everything above `rows` holds for all of them. See [`[[place]]`](scene-format.md#place-many-things-one-line-each).

### How do I put things in a circle

```lua
-- scripts/start.luau
local middle, count, radius = v3(0, 0, 0), 12, 5
for i = 1, count do
    local yaw = i / count * 360
    local at = middle + dir_of(yaw) * radius
    world:spawn({ model = "crystal", pos = v3(at.x, world:ground(at.x, at.z) + 0.6, at.z), rot = { yaw, 0, 0 } })
end
```

`dir_of(yaw)` turns an angle into a direction of length 1, and `world:ground` gives the height of the terrain, so the things follow the hill.

### How do I remove something after a while

```lua
-- scripts/start.luau
local function vanish(e, secs)
    go(function()
        wait(secs)
        tween(0.5, function(k) if e.alive then e.dissolve = k end end)
        if e.alive then e:remove() end
    end)
end
vanish(world:find("crystal"), 10)
```

`dissolve` breaks the surface up in patches until nothing is left. Something else may have removed the thing meanwhile, and then every field except `alive` is an error, so ask for it after a wait.

### How do I send enemies in waves

```lua
-- scripts/start.luau
local spawn, board = require("skald/spawn"), require("skald/board")
local ENEMY = { character = "wanderer", tags = { "enemy" }, health = { hp = 30, gone = 2 } }
function start()
    go(function()
        for n = 1, 3 do
            board.banner(`Wave {n}`, 2)
            local wave = spawn.wave{ what = ENEMY, count = 3 + n * 2, every = 0.8, at = v3(0, 0, -20), radius = 6,
                together = 6 }
            wait_for(function() return wave.done end)
            wait(4)
        end
    end)
end
```

`what` holds the keys for `world:spawn`, and `wave.done` is true when all have come and all are dead or removed. `together` holds the next one back while six are there. See [spawn.wave](building-blocks.md#checkpoint-and-spawn).

### How do I find the nearest thing of a kind

```lua
-- scripts/start.luau
local hero = world:find("hero")
on_tick(function()
    local near = world:near(hero.pos, 6, "crystal")[1]
    hero:look(near)
end)
```

`world:near` returns a list that is sorted by distance already, so the first entry is the nearest, or nil. The word may be a tag, a model or a name. Here the hero turns the head to it.

### How do I put something into a hand

```lua
-- scripts/start.luau
local hero = world:find("hero")
local lantern = world:spawn({
    model = "lantern", pos = hero.pos, glow = 1,
    light = { color = { 1, 0.7, 0.35 }, power = 6, range = 9 },
})
lantern:attach(hero, "hand_r")
```

`"hand_r"` is the right hand, `"hand_l"` the left one, and the name of a bone works too. The lamp goes along with the thing. `lantern:detach()` lets go.

## Triggers, doors and platforms

### How do I make something happen when the player gets somewhere

```toml
# scenes/start.toml, at the end
[[object]]
name = "clearing"
pos = [0, 1, -12]
trigger = { size = [4, 2, 4], once = true, sends = "clearing_found" }
```

```lua
-- scripts/start.luau
on("clearing_found", function(ev)
    require("skald/board").banner("The clearing", 3)
end)
```

`sends` names an event of your own, so the script does not have to compare names. `ev.by` is who came in. With `once = true` it works one time only.

### How do I open a door with a button

```toml
# scenes/start.toml, at the end
[[object]]
name = "button"
model = "button"
pos = [1.5, 1.2, -4]
switch = { by = "use", text = "Press", hold = 5 }
[[object]]
name = "gate"
model = "gate"
pos = [0, 0, -6]
collider = { shape = "mesh" }
door = { move = [0, 3, 0], secs = 1.2, needs = ["button"] }
```

A door with `needs` is open as long as all the switches in the list are on, and `hold = 5` turns the button off again after five seconds. Several names mean several buttons, `any = true` means that one is enough. Keys of both: [door](building-blocks.md#door), [switch](building-blocks.md#switch).

### How do I make a door that opens with three coins

```toml
# scenes/start.toml, at the end
[[place]]
model = "crystal"
pickup = { score = "coins" }
rows = """
-3 0.6 2
 3 0.6 1
 3 0.6 -2
"""
[[object]]
name = "gate"
model = "gate"
pos = [0, 0, -6]
collider = { shape = "mesh" }
door = { move = [0, 3, 0], secs = 1.2, needs = ["paid"], stay = true }
```

```lua
-- scripts/start.luau
signal("paid", false)
on("score", function(ev)
    if ev.key == "coins" and ev.value >= 3 then signal("paid", true) end
end)
```

`needs` takes the names of switches and of signals. `paid` is a signal, a switch that only your script turns. The first line says that it exists: without it the door reports that nothing is called `paid`. `stay` keeps the door open. Any other rule works the same way: turn on `paid` when it is met.

### How do I make a door that needs a key

```toml
# items.toml
[cellar_key]
name = "Cellar key"
key = true
```

```toml
# scenes/start.toml, at the end
[[object]]
name = "cellar_key"
model = "knob"
pos = [3, 0.6, 2]
pickup = { item = "cellar_key" }
[[object]]
name = "cellar_door"
model = "door"
pos = [0, 0, -6]
collider = { shape = "box", size = [0.92, 1.31, 0.07], offset = [0, 1.31, 0] }
door = { turn = 95, use = "Open", key = "cellar_key", locked = "It is locked" }
```

The pickup puts the item into the [bag](quests.md#belongings), and the door asks the bag. No script is needed. `key = true` in `items.toml` keeps the player from throwing it away.

### How do I make a platform that moves

```toml
# scenes/start.toml, at the end
[[object]]
name = "raft"
model = "slab"
pos = [0, 0.1, -10]
collider = { shape = "box", size = [0.95, 0.13, 0.95], offset = [0, -0.13, 0] }
mover = { path = [[0, 0, 0], [6, 0, 0], [6, 2, 0]], speed = 1.5, wait = 1 }
```

The points of `path` count from where the thing stands. Whoever stands on the collider rides along. `needs = ["lever"]` lets it run only while a switch is on, which makes a lift that has to be called. See [mover](building-blocks.md#mover).

### How do I make a floor that gives way

```lua
-- scripts/start.luau
on("entered", function(ev)
    if ev.name ~= "loose_slab" then return end
    local slab, home = ev.who, ev.who.pos
    go(function()
        tween(0.6, function(k) slab.pos = home + v3(math.sin(k * 60) * 0.02, 0, 0) end)
        slab:collider(false)
        tween(0.7, function(k) slab.pos = home - UP * 6 * k end)
        slab.visible = false
        wait(3)
        slab.pos, slab.visible = home, true
        slab:collider(true)
    end)
end)
```

The slab is an object with a model, a box as `collider` and `trigger = { size = [1, 0.6, 1] }`. It trembles for 0.6 seconds as a warning, falls, and is back after three seconds. `e:collider(false)` is what lets the player drop.

### How do I let the player use a thing

```toml
# scenes/start.toml, at the end
[[object]]
name = "bell"
model = "crystal"
pos = [2, 0, 4]
use = { text = "Ring", reach = 2, sends = "bell" }
```

```lua
-- scripts/start.luau
on("bell", function(ev) audio:play("bell", { pos = ev.who.pos, range = 80 }) end)
```

The key and the word appear by themselves when the player stands in front of it and looks at it. With `hold = 1.5` the key has to be held for so many seconds. See [use](building-blocks.md#use).

### How do I get to another scene

```lua
-- scripts/start.luau
on("cave_entrance", function()
    store.came_from = "forest"
    change_scene("cave", 1)
end)
```

`cave_entrance` is the event that a trigger sends. `change_scene` fades to black in one second and loads `scenes/cave.toml`. Local variables end with the scene, [`store`](scripting.md#store) is still there: `scripts/cave.luau` reads `store.came_from` to decide where the player stands. For a change without a cut see [Scene changes](scripting.md#scene-changes).

## Health and damage

### How do I give the player health and let them come back

```toml
# scenes/start.toml, a line in the [[object]] called hero
health = { hp = 100, regen = 8, after = 4, safe = 0.5 }
```

```lua
-- scripts/start.luau
local spawn = require("skald/spawn")
on("died", function(ev)
    if ev.who.name == "hero" then spawn.back(ev.who, 2) end
end)
```

`regen` begins four seconds after the last hit. `spawn.back` waits two seconds, puts the figure to its last checkpoint and fills up its health. Keys: [health](building-blocks.md#health).

### How do I make spikes that come and go

```toml
# scenes/start.toml, at the end
[[object]]
name = "spikes"
model = "spikes"
pos = [0, 0, -3]
hurt = { amount = 25, size = [1, 0.4, 1], push = 4, beat = [1.2, 1.8, 0], move = [0, -0.6, 0] }
```

`beat` is the seconds on, the seconds off and the moment in this rhythm where it begins. While they are off, `move` hides them 0.6 m below the floor. For lava use `steady = true` instead of `beat`, then `amount` counts per second. See [hurt](building-blocks.md#hurt).

### How do I make something that heals

```toml
# scenes/start.toml, at the end
[[object]]
name = "medkit"
model = "crystal"
pos = [5, 0.6, 5]
pickup = { heal = 40, back = 20, color = [0.3, 1.0, 0.4] }
```

It stays where it is while the player has full health, and comes back 20 seconds after it was taken.

### How do I let a barrel explode

```toml
# scenes/start.toml, at the end
[[object]]
name = "barrel"
model = "barrel"
tags = ["barrel"]
pos = [3, 0, -8]
collider = { shape = "cylinder", size = [0.35, 0.5], offset = [0, 0.5, 0] }
health = { hp = 20 }
```

```lua
-- scripts/start.luau
local health = require("skald/health")
on("died", function(ev)
    if not table.find(ev.who.tags, "barrel") then return end
    local pos = ev.who.pos + UP * 0.5
    ev.who:remove()
    fx:play("explosion", { pos = pos })
    cam:shake(0.5)
    world:blast{ pos = pos, radius = 5, power = 400 }
    health.near(pos, 5, 80, { by = ev.by, kind = "blast" })
end)
```

`world:blast` pushes loose bodies and characters, `health.near` takes the health: 80 in the middle, nothing at 5 m, and walls protect. Another barrel within reach dies too, so a row of them goes off as a chain.

### How do I make armour or a weakness

```lua
-- scripts/start.luau
local health = require("skald/health")
health.before(function(hit)
    if hit.who.name == "hero" then hit.amount *= 0.5 end
    if hit.who.name == "dragon" and hit.kind == "fire" then hit.amount = 0 end
end)
```

Every function given to `health.before` sees a hit before it counts. `hit` has `who`, `by`, `amount`, `pos`, `dir` and `kind`, and an amount of 0 means that nothing happened.

### How do I show how much damage a hit did

```lua
-- scripts/start.luau
local board = require("skald/board")
on("hurt", function(ev)
    if ev.who.name == "hero" then return end
    board.pop(ev.pos, tostring(math.ceil(ev.amount)), { color = { 1, 0.8, 0.3, 1 }, size = 26 })
end)
```

`board.pop` is called once and lets the number rise and fade by itself. `ev.pos` is where the hit arrived, or the middle of the target if nobody said.

### How do I shoot at what is in the middle of the screen

```lua
-- scripts/start.luau
local health = require("skald/health")
local hero = world:find("hero")
on_tick(function()
    if not input:pressed("attack") then return end
    local dir = vector.normalize(cam.target - cam.pos)
    local hit = world:shoot{ from = cam.pos, dir = dir, range = 80, by = hero }[1]
    fx:tracer{ from = hero.pos + UP * 1.4, to = if hit then hit.pos else cam.pos + dir * 80 }
    if hit and hit.entity then
        health.hurt(hit.entity, 20, { by = hero, pos = hit.pos, dir = dir, kind = "bullet" })
    end
end)
```

`world:shoot` also hits characters, which `world:ray` does not. It hurts nobody by itself, so the damage is a second call. For magazines, recoil and spread take [Weapons](weapons.md).

## Score and timers

### How do I count what was collected

```lua
-- scripts/start.luau
local score, board = require("skald/score"), require("skald/board")
local total = #world:all("crystal")
on("score", function(ev)
    if ev.key == "crystals" and ev.value == total then board.banner("All of them", 3) end
end)
on_draw(function()
    board.count(score.get("crystals"), { at = "top right", text = `of {total}` })
end)
```

The part `pickup` with `score = "crystals"` adds to the counter. `world:all` takes a tag or a model, so `total` stays right when you place more of them.

### How do I end the game when the time is up

```lua
-- scripts/start.luau
local board = require("skald/board")
local left = 60
on_tick(function(dt)
    if left <= 0 then return end
    left -= dt
    if left <= 0 then board.banner("Time is up", 4) end
end)
on_draw(function() board.clock(math.max(left, 0), { at = "top", low = 10 }) end)
```

`dt` is game time, so the clock stands still in a pause. In the last ten seconds it turns red and beats.

### How do I make rounds with a start and an end

```lua
-- scripts/start.luau
local phase, board = require("skald/phase"), require("skald/board")
phase.new({
    ready = { secs = 3, next = "play", still = true,
        draw = function(g) board.clock(g.left, { at = "center", bare = true }) end },
    play = { secs = 60, next = "over",
        tick = function(g) if #world:all("crystal") == 0 then g:go("over", "You did it") end end,
        draw = function(g) board.clock(g.left, { at = "top" }) end },
    over = { still = true,
        start = function(_, how) board.banner(how or "Too late", 4) end,
        tick = function() if input:pressed("use") then world:load(world.scene) end end,
        draw = function() board.press("use", "Play again") end },
}, "ready")
```

Each phase has its own `start`, `tick` and `draw`, so nothing has to ask in which one the game is. `still` holds the figures of the players, and `secs` with `next` goes on by itself. See [skald/phase](building-blocks.md#skaldphase).

### How do I keep a record

```lua
-- scripts/start.luau
local score, board = require("skald/score"), require("skald/board")
local clock = score.clock("run")
clock:start()
on("finish", function()
    local secs = clock:stop()
    local new = score.best("run", secs, "low")
    local small = if new then "A new record" else "Best: " .. score.time(score.record("run"))
    board.banner(score.time(secs), 4, { small = small })
end)
```

`score.best` returns true if the value is better than the old one, and stores it for the next time the game is started. `"low"` means that less is better. `finish` is the event of a trigger at the goal.

### How do I do something every few seconds

```lua
-- scripts/start.luau
go(function()
    while true do
        wait(5)
        fx:play("firework", { pos = v3(rand(-20, 20), 15, -30) })
    end
end)
```

A loop with `wait` inside `go` runs beside everything else and ends with the scene. Without the `wait` the picture would stop: a script that runs for three seconds without a pause is ended with an error.

## Screens and menus

### How do I make a title screen

```lua
-- scripts/start.luau
local menu = require("skald/menu")
local me = require("skald/player").new(world:find("hero"), { kind = "third" })
function start()
    me.active = false
    menu.title({
        title = "The long way",
        items = { { "Begin", function() me.active = true end }, { "Settings", "settings" }, { "Quit", "quit" } },
    })
end
```

The title stands in front of the running scene. An item is a word and a function, or one of the ready ones `"settings"`, `"back"` and `"quit"`. See [skald/menu](settings.md#skaldmenu).

### How do I pause the game

```lua
-- scripts/start.luau
local menu = require("skald/menu")
on_tick(function()
    if input:pressed("pause") and not menu.is_open() then
        menu.pause({ restart = function() world:load(world.scene) end })
    end
end)
```

While the menu is open `time.scale` is 0: every `wait`, every `dt` and every body stands still. The settings of the player are in it already.

### How do I ask the player a question

```lua
-- scripts/start.luau
on("old_bridge", function()
    require("skald/menu").ask({
        title = "The bridge looks rotten",
        text = "Cross it anyway?",
        choices = { { "Cross", function() emit("bridge_crossed", {}) end }, { "Turn back" } },
    })
end)
```

A choice is a word and what it does. One without a function only closes the question.

### How do I show a health bar

```lua
-- scripts/start.luau
local health, board = require("skald/health"), require("skald/board")
local hero = world:find("hero")
on_draw(function()
    local h = health.of(hero)
    if h then board.bar(h.k, { at = "bottom left", text = "Health", low = 0.3 }) end
end)
```

`k` is the share that is left, 0 to 1. `health.of` is nil for a thing without `health`. Everything from [skald/board](building-blocks.md#skaldboard) belongs into `draw` or `on_draw`, except `banner`, `pop` and `note`, which are called once.

### How do I show a mark over a thing

```lua
-- scripts/start.luau
local hero, goal = world:find("hero"), world:find("crystal")
on_draw(function()
    if not goal.alive then return end
    local x, y, seen = ui:project(goal.pos + UP * 1.2)
    if not seen then return end
    ui:text(x, y, `{math.floor(dist(hero.pos, goal.pos))} m`, { size = 24, align = 0.5 })
end)
```

`ui:project` turns a place in the world into a place on the screen, which is always 1080 units high. `seen` is false when the place lies outside the picture or behind the camera.

### How do I show which keys there are

```lua
-- scripts/start.luau
on_draw(function()
    require("skald/board").keys({
        { "move", "Walk" }, { "look", "Look around" }, { "jump", "Jump" }, { "use", "Use" },
    }, { secs = 12 })
end)
```

The symbols follow the device in use and the keys the player has chosen, so do not write "Press E" yourself. After 12 seconds of the scene they are gone.

### How do I add an option to the settings

```toml
# settings.toml
[[group]]
name = "game"
label = "Game"
[[option]]
key = "game.difficulty"
label = "Difficulty"
values = ["easy", "normal", "hard"]
default = "normal"
```

```lua
-- scripts/start.luau
local FACTOR = { easy = 0.5, normal = 1, hard = 1.6 }
require("skald/health").before(function(hit)
    if hit.who.name == "hero" then hit.amount *= FACTOR[settings:get("game.difficulty")] end
end)
```

The option appears on a page of its own and belongs to the player, not to one save. Because it is read at every hit, a change counts at once. More kinds of options: [settings.toml](settings.md#a-games-own-options-settingstoml).

## Sound

### How do I play a sound at a place

```lua
-- scripts/start.luau
on("door_moved", function(ev)
    audio:play("door", { pos = ev.who.pos, vol = 0.8, pitch = rand(0.95, 1.05) })
end)
```

With `pos` the sound comes from there and gets quieter with the distance, without it it is the same everywhere. A pitch that differs a little keeps repeated sounds from sounding like a machine. `skald sound new door --like door_close` makes a file if you have none.

### How do I let a thing sound all the time

```toml
# scenes/start.toml, at the end
[[sound.emitter]]
sound = "synth:fire"
values = [0.35, 0.55, 0.45, 0.4]
on = "torch"
pos = [0, 0.4, 0]
```

Every entity whose name, model or tag is `torch` crackles. `synth:` sounds are [computed](sound.md#computed-sounds) and need no file. More keys: [things that sound](sound.md#soundemitter-things-that-sound).

### How do I hear steps

```lua
-- scripts/start.luau
on("step", function(ev)
    audio:hit("boot", ev.pos, clamp(ev.force, 0, 1), { pos = ev.pos })
end)
```

The event comes whenever a foot touches the ground. `skald sound new step --like steps` writes the sounds for twelve grounds and the rules that choose between them, so grass and stone sound different without another line.

### How do I change the music when enemies are near

```lua
-- scripts/start.luau
local hero, now = world:find("hero"), ""
on_tick(function()
    local want = if #world:near(hero.pos, 15, "enemy") > 0 then "battle" else "calm"
    if want == now then return end
    now = want
    play_music(want, 0.7, 2)
end)
```

`play_music` fades from one looping track to the other in two seconds. For music that changes in time with the beat, write one piece with parts: [Music](sound.md#music).

## Light and weather

### How do I make a torch that flickers

```toml
# scenes/start.toml, at the end
[[object]]
name = "torch"
pos = [1.4, 1.8, 9]
light = { pos = [0, 1, 0], kind = "point", color = [1.0, 0.55, 0.2], power = 14, radius = 0.05, range = 10, curve = "torch" }
effect = "torch"
```

`curve = "torch"` changes the strength and moves the source by a few centimetres, so the shadows move too. Other curves are `"candle"`, `"broken"`, `"pulse"` and `"beacon"`, see [Change over time](lights.md#change-over-time). An entity without a model is fine for this.

### How do I switch a lamp on and off

```toml
# scenes/start.toml, at the end
[[object]]
name = "ceiling"
pos = [0, 2.6, 0]
light = { pos = [0, 1, 0], kind = "point", color = [1.0, 0.85, 0.6], power = 12, range = 10 }
[[object]]
name = "wall_switch"
model = "button"
pos = [1.8, 1.2, 0]
switch = { by = "use", on = true, text = "Light" }
```

```lua
-- scripts/start.luau
local lamp = world:find("ceiling")
on("switched", function(ev)
    if ev.name == "wall_switch" then lamp.power = if ev.on then 12 else 0 end
end)
```

`e.power` is the strength of the lamp of an object, and 0 is dark. Give a lamp that should change a `name`, so that a script can find it.

### How do I let day turn into night

```toml
# scenes/start.toml
[sky]
time = 17
speed = 1
```

```lua
-- scripts/start.luau
local lamps = world:all("street_lamp")
on_tick(function()
    local night = world.sky.sun.y < 0
    for _, e in lamps do e.power = if night then 20 else 0 end
end)
```

`speed` is in game hours per minute. `world.sky.sun` is the direction to the sun, and its `y` is negative when it has set. `[sky]` replaces the sun and the sky of `[env]`, see [Sky and weather](weather.md#sky).

### How do I let it rain after a while

```toml
# scenes/start.toml
[weather]
state = "fair"
[weather.sounds]
rain = "synth:rain"
```

```lua
-- scripts/start.luau
go(function()
    wait(60)
    world.weather:set("rain", 40)
    wait(120)
    world.weather:set("cloudy", 40)
end)
```

The second value is how many seconds the new weather takes to arrive. Wet ground, puddles and drops on the lens come and go by themselves. The names are under [States](weather.md#states).

### How do I make fog thicker in a valley

```lua
-- scripts/start.luau
local hero, thin = world:find("hero"), world.env.fog
on_tick(function(dt)
    local deep = clamp((2 - hero.pos.y) / 6, 0, 1)
    world.env.fog = damp(world.env.fog, thin + deep * 0.03, 0.8, dt)
end)
```

Every value of [`[env]`](scene-format.md#env-light-weather-look) can be read and written while the game runs. `damp` comes closer to the wanted value at the same pace at any frame rate. Here the fog grows below a height of 2 m.

### How do I fade to black and back

```lua
-- scripts/start.luau
on("sleep", function()
    go(function()
        fade_to(0, 1)
        world.sky.time = 7
        wait(0.5)
        fade_to(1, 1.5)
    end)
end)
```

`fade_to` waits until the picture is dark, so nobody sees what jumps in between. A listener cannot wait, that is why it starts a `go`. This one needs a scene with `[sky]`.

## Saving

### How do I remember something for the next time

```lua
-- scripts/start.luau
store.visits = (store.visits or 0) + 1
if store.visits > 1 then require("skald/board").note(`Welcome back, visit {store.visits}`) end
```

[`store`](scripting.md#store) is kept over scenes and after the program was closed. It holds numbers, texts, true, false and tables of them. Write a place as `{ p.x, p.y, p.z }`.

### How do I save at certain places

```toml
# scenes/start.toml, at the end
[[object]]
name = "campfire"
pos = [0, 0, -20]
checkpoint = { radius = 3, save = true, order = 2 }
```

```lua
-- scripts/start.luau
local save = require("skald/save")
on("died", function(ev)
    if ev.who.name == "hero" then save.retry() end
end)
```

The save holds everything that has changed in the scene, not only the place, so `save.retry()` also takes back what happened since. If only the figure should return and the world stay as it is, use `spawn.back` instead. `order` keeps an earlier fire from taking over when the player walks back.

### How do I save by itself every few minutes

```lua
-- scripts/start.luau
local save = require("skald/save")
save.every = 300
save.place = function() return "The forest" end
```

Every 300 seconds the game writes into the automatic slot that was written longest ago, but not during a conversation or a cutscene. `save.place` gives those saves their name in the list. All about it: [Saving](saving.md).

### How do I offer Continue in the title

```lua
-- scripts/title.luau
local menu, save = require("skald/menu"), require("skald/save")
function start()
    local items = { { "New game", function() save.fresh("start") end }, { "Quit", "quit" } }
    local last = save.latest()
    if last then
        table.insert(items, 1, { "Continue", function() save.load(last.slot) end })
    end
    menu.title({ title = "The long way", items = items })
end
```

`save.latest()` is nil if there is no save yet, and then the item is missing. `save.fresh` forgets the story, the bag and what happened in the scenes, then loads the scene. Name entries of your own in `store` that should go too in a list as its second value: `save.fresh("start", { "visits" })`.

## Randomness

### How do I choose at random with different chances

```lua
-- scripts/start.luau
local function choose(chances)
    local all = 0
    for _, c in chances do all += c.k end
    local x = rand(0, all)
    for _, c in chances do
        x -= c.k
        if x <= 0 then return c.what end
    end
    return chances[#chances].what
end
local loot = choose({ { what = "coin", k = 70 }, { what = "potion", k = 25 }, { what = "sword", k = 5 } })
print(loot)
```

The numbers are shares and do not have to add up to 100. `rand` and `math.random` both come from the engine, so a recording of the game chooses the same again.

### How do I put things at random places

```lua
-- scripts/start.luau
local function place(middle, radius)
    for _ = 1, 20 do
        local at = middle + dir_of(rand(0, 360)) * radius * math.sqrt(rand())
        at = v3(at.x, world:ground(at.x, at.z), at.z)
        if #world:overlap{ shape = "sphere", size = { 0.5 }, pos = at + UP * 0.8 } == 0 then return at end
    end
    return middle
end
for _ = 1, 10 do world:spawn({ model = "crystal", pos = place(v3(0, 0, 0), 15) + UP * 0.6 }) end
```

The square root spreads the places evenly over the circle, without it they crowd in the middle. `world:overlap` finds out whether a collider is there already, and after 20 attempts the function gives up. For grass, stones and trees take [`[[scatter]]`](scene-format.md#scatter-many-copies).

### How do I avoid the same thing twice in a row

```lua
-- scripts/start.luau
local deck = require("skald/deck")
local lines = deck.new({ "Nice day.", "Watch your step.", "Have you seen my dog?" })
on("villager", function()
    local card = lines:draw(1)[1]
    require("skald/board").note(card.what, 3)
    lines:drop(card)
end)
```

[skald/deck](building-blocks.md#skalddeck) is a shuffled pile: everything comes once before anything comes again. For three different rewards out of a list, `deck.pick(list, 3)` is enough.

## Characters that think

`e:go_to` and everybody from `skald/ai` need a scene with a `[nav]` table. An empty one is enough: `[nav]`.

### How do I let somebody follow the player

```lua
-- scripts/start.luau
local hero, dog = world:find("hero"), world:find("dog")
on_tick(function()
    local far = dist(hero.pos, dog.pos)
    if far > 4 and dog.going ~= "going" and dog.going ~= "waiting" then
        dog:go_to(hero, { speed = if far > 10 then 5 else 2.4, near = 2 })
    end
end)
```

`go_to` with an entity goes on until it is reached, around walls and other characters, also while the goal moves. The order is given again only after the last one has ended. A companion who also fights is ready-made: [Companions](companions.md).

### How do I let somebody walk a round

```lua
-- scripts/start.luau
local guard = world:find("guard")
local route = { v3(-6, 0, 4), v3(6, 0, 4), v3(6, 0, -6) }
local round = go(function()
    while true do
        for _, at in route do
            guard:go_to(at, { speed = 1.3 })
            wait(0.1)
            wait_for(function() return guard.going ~= "going" and guard.going ~= "waiting" end, 60)
            wait(2)
        end
    end
end)
round.who = guard
```

`wait_for` looks every frame and gives up after 60 seconds, so a blocked door does not end the round. `round.who = guard` ends the loop when the guard is removed.

### How do I let a guard notice the player

```lua
-- scripts/start.luau
local hero, guard = world:find("hero"), world:find("guard")
hero:profile({ team = "thief" })
guard:senses({ team = "fort", fov = 110, range = 18 })
on("suspicious", function(ev) if ev.who == guard then guard:look(ev.pos) end end)
on("spotted", function(ev)
    if ev.who == guard then guard:go_to(ev.by, { speed = 4, near = 1.5 }) end
end)
on("lost", function(ev) if ev.who == guard then guard:halt() end end)
```

Whoever has [senses](ai.md#senses) notices everybody with a `profile` of another team. Distance, light, crouching and noise are counted in, so a dark corner hides without a rule of yours.

### How do I make an enemy that runs at the player

```lua
-- scripts/start.luau
local health = require("skald/health")
local hero, wolf, rest = world:find("hero"), world:find("wolf"), 0
on_tick(function(dt)
    if not wolf.alive then return end
    local way = flat(hero.pos - wolf.pos)
    local far = vector.magnitude(way)
    rest = math.max(rest - dt, 0)
    wolf.vel = if far > 1.3 and far < 15 then way / far * 2.8 else v3()
    if far < 15 then turn(wolf, yaw_to(wolf.pos, hero.pos), 360, dt) end
    if far < 1.5 and rest == 0 then
        rest = 1
        health.hurt(hero, 10, { by = wolf, dir = way / math.max(far, 0.1), push = 5 })
    end
end)
```

This needs no `[nav]`, and that is its limit: it runs straight ahead and stops at walls. Walking and running follow from `vel`, a clip is not needed. `rest` is the second between two bites. The hero needs `health`.

### How do I get a guard without a script

```toml
# scenes/start.toml, at the end
[nav]
[[object]]
name = "captain"
character = "soldier"
pos = [2, 0, -5]
[object.mind]
is = "guard"
team = "fort"
hp = 80
route = [[2, 0, -5], [8, 0, -5]]
set = { attacks = [{ clip = "slash", damage = 12, reach = [0.8, 1.9] }] }
```

The archetype `guard` walks its round, hears, searches, calls others and fights. `slash` has to be a clip of the character, in `anims/`, and its events say [when the blow hits](ai.md#what-a-blow-needs). The player needs `health` to be hurt. More: [Behaviour as a text file](ai.md#behaviour-as-a-text-file).

## Physics

### How do I make a crate that can be pushed

```toml
# scenes/start.toml, at the end
[[object]]
name = "crate"
model = "crate"
pos = [2, 0, 6]
body = { mass = 20 }
collider = { shape = "box", size = [0.5, 0.5, 0.5], offset = [0, 0.5, 0] }
```

A `collider` and a `mass` above 0 make a [loose body](physics.md#loose-bodies). Characters kick light things aside and push heavier ones. From 25 kg on it stops them, and they can stand on it. `size` is half of each edge.

### How do I pick something up and throw it

```lua
-- scripts/start.luau
local hero = world:find("hero")
on_tick(function()
    if not input:pressed("use") then return end
    if hero.holding then
        hero:throw(hero.forward * 7 + UP * 3)
        return
    end
    local item = world:near(hero.pos, 1.6, "can_carry")[1]
    if item then hero:grab(item) end
end)
```

The thing has to be loose and have the tag `can_carry`. Without a bone it floats in front of the chest, `hero:grab(item, { bone = "hand_r" })` puts it into the hand. What is too heavy for the 900 N of the grip slips away and sends `drop`.

### How do I hang a door on hinges

```toml
# scenes/start.toml, at the end
[[object]]
name = "swing_door"
model = "door"
pos = [0, 0.02, -4]
body = { mass = 15 }
collider = { shape = "box", size = [0.92, 1.31, 0.07], offset = [0, 1.31, 0] }
[[joint]]
kind = "hinge"
a = "swing_door"
at = [-0.92, 0, 0]
axis = [0, 1, 0]
limit = [-100, 100]
friction = 4
```

It swings when something pushes against it, a character or an explosion. Without `b` the joint holds on to the world. `at` is the edge of the door in its own axes. The part [`door`](building-blocks.md#door) is the better choice if it should open by a key press.

### How do I break a wall

```toml
# breakables.toml
[wall]
kind = "stone"
pieces = 60
inside = "stone"
```

```lua
-- scripts/start.luau
local wall = world:find("wall")
on("break", function(ev)
    if ev.who == wall and ev.left < 0.5 then require("skald/board").note("The way is free") end
end)
on("bomb", function() wall:smash(wall.pos + UP, v3(0, 0, -400)) end)
```

`[wall]` is the name of the model, which needs a collider in the scene, and `inside` a material of `materials.toml`. After that hard hits break it: falling things, `world:blast` and `e:smash`, which takes a place and a push in Ns. See [Things that break](physics.md#things-that-break).

### How do I make a wind that lifts things

```toml
# scenes/start.toml, at the end
[[volume]]
name = "updraft"
shape = "box"
size = [1.5, 6, 1.5]
pos = [0, 6, -10]
wind = [0, 14, 0]
gravity = [0, -2, 0]
```

A [volume](physics.md#volumes) changes the forces for everything loose inside. `world:volume("updraft").on = false` in a script switches it off, and the events `enter` and `leave` tell who comes and goes.

### How do I let a balloon rise

```toml
# scenes/start.toml, at the end
[[object]]
name = "balloon"
model = "balloon"
pos = [0, 1, 0]
collider = { shape = "sphere", size = [0.3] }
body = { mass = 0.5, gravity = -0.1, drag = 1.2 }
```

`gravity` in a collider is the share of the gravity of the scene, and a negative one points up. `drag` keeps the balloon from getting faster and faster.

## 2D

These belong into a scene with a [`[canvas]`](2d.md#canvas). Places are written `v2(x, y)`, x to the right and y up.

### How do I make a figure that runs and jumps

```toml
# scenes/start.toml, at the end
[[object]]
name = "hero"
sprite = { image = "hero", order = 2 }
pos = [3, 2]
body2d = { kind = "mover", size = [0.7, 1.3] }
```

```lua
-- scripts/start.luau
local hero = require("@platformer").new(world:find("hero"), { speed = 7, height = 2.7, jumps = 2 })
on_tick(function(dt) hero:step(dt) end)
hero:on("land", function(speed) if speed > 12 then cam:shake(0.1) end end)
```

`height` is the height of a jump in metres while the key is held. Running, wall jumps, a dash and the grace after an edge are in it already, and every number can be changed: [the package platformer](2d.md#the-package-platformer).

### How do I make a figure seen from above

```toml
# scenes/start.toml
[canvas]
gravity = 0
[canvas.follow]
who = "hero"
[[layer]]
name = "main"
sort = "y"
```

```lua
-- scripts/start.luau
local hero = require("skald/topdown").new(world:find("hero"), { speed = 5 })
on_tick(function(dt) hero:step(dt) end)
```

Without gravity nothing falls, and `sort = "y"` draws what stands lower on the screen in front, so the hero can walk behind a tree. See [skald/topdown](2d.md#skaldtopdown).

### How do I collect coins in 2D

```toml
# prefabs/coin.toml
[[object]]
tags = ["coin"]
sprite = "coin"
body2d = { kind = "trigger", size = [0.6, 0.6] }
```

```lua
-- scripts/start.luau
local hero, coins = world:find("hero"), 0
on("touch", function(ev)
    if ev.by ~= hero or not table.find(ev.who.tags, "coin") then return end
    coins += 1
    ev.who:remove()
end)
on_draw(function() ui:text(40, 70, `Coins {coins}`, { size = 30 }) end)
```

A body with `kind = "trigger"` stops nobody and reports who enters. With `things = { o = "coin" }` in the [`[[map]]`](2d.md#tiles), every `o` in the rows is a coin.

### How do I let an enemy walk to and fro

```lua
-- scripts/start.luau
on_tick(function()
    for _, e in world:all("slime") do
        local dir = if e.flip then -1 else 1
        local floor = world:ray(e.pos + v2(dir * 0.5, 0.3), v2(0, -1), 0.8)
        if e.wall ~= 0 or not floor then
            e.flip = not e.flip
            dir = -dir
        end
        e.vel = v2(dir * 1.5, e.vel.y)
    end
end)
```

The ray looks down in front of the feet: if it finds no floor, there is an edge. `e.wall` is −1 or 1 while a wall is beside the body. The slime needs a `body` with `kind = "mover"`.

### How do I hit what stands in front of the hero

```lua
-- scripts/start.luau
local who = world:find("hero")
local hero = require("skald/topdown").new(who, {})
on_tick(function(dt)
    hero:step(dt)
    if not input:pressed("attack") then return end
    hero:hold(0.2)
    for _, foe in canvas:within(who.pos + hero.dir * 0.9, v2(1.4, 1.4), "enemy") do
        foe:flash()
        foe:squash(1.3, 0.7)
        cam:shake(0.1)
    end
end)
```

`canvas:within` lists all things with this tag whose body touches a rectangle, here one of 1.4 by 1.4 m in front of the hero. `flash` lights them up in white for 0.12 seconds, and `hold` stops the hero for the blow. How much health they lose is up to you, for example a number in a table.

### How do I make a moving platform in 2D

```toml
# scenes/start.toml, at the end
[[object]]
name = "raft"
sprite = "raft"
pos = [12, 4]
body2d = { kind = "solid", size = [2, 0.4], one_way = true }
```

```lua
-- scripts/start.luau
local raft = world:find("raft")
local home = raft.pos
on_tick(function() raft.pos = home + v2(math.sin(time.now * 0.8) * 3, 0) end)
```

A `solid` body that a script moves carries whoever stands on it. With `one_way` one can jump onto it from below.

### How do I zoom the picture

```lua
-- scripts/start.luau
on("boss_room", function()
    go(function()
        local from = canvas.zoom
        tween(1.2, function(k) canvas.zoom = lerp(from, 0.75, k) end)
    end)
end)
```

At 0.75 one sees a third more in each direction, at 2 half as much. The camera goes on following. `boss_room` is an event of yours.

## Online

All of these need a [`net.toml`](networking.md#nettoml) in the folder of the game. Without a connection the same script runs as if you were alone on your own server. [Your first multiplayer game](first-online-game.md) goes through it step by step.

### How do I give everybody a figure

```toml
# net.toml
players = 8
[thing.runner]
match = "tag:runner"
fields = { score = "0..99" }
```

```lua
-- scripts/start.luau
local net = require("skald/net")
net.on("join", function(p)
    p.figure = world:spawn({ character = "wanderer", pos = v3(p.id * 2, 0, 0), tags = { "runner" } })
end)
net.move(function(e, input, dt)
    local ahead = dir_of(input.yaw)
    e.vel = (ahead * input.y + vector.cross(ahead, UP) * input.x) * 4
    if vector.magnitude(e.vel) > 0.1 then turn(e, yaw_to(v3(), e.vel), 620, dt) end
end)
```

`join` arrives only where the game is decided, so each figure is made once. It appears for everybody because its tag stands in `net.toml`. `net.move` runs on the server and at once on the computer of the player, so nobody waits for an answer. Change only the figure in there.

### How do I give each player a camera

```lua
-- scripts/start.luau
local net, view = require("skald/net"), require("skald/view")
local mine, eye = nil, nil
on_tick(function(dt)
    local e = net.me and net.me.figure
    if e and e ~= mine then
        mine, eye = e, view.new("third", e, { dist = 4.6 })
    end
    if e and eye then eye:tick(dt, input) end
end)
```

`net.me` is the player at this screen, and nil on a server without a picture. The figure can come later than the scene and can be replaced, so the script looks every frame.

### How do I share a score

```toml
# net.toml, at the end
[state]
red = "0..99"
blue = "0..99"
```

```lua
-- scripts/start.luau
local net, board = require("skald/net"), require("skald/board")
on("goal", function(ev)
    if net.server then net.state[ev.team] += 1 end
end)
on_draw(function() board.count(net.state.red, { at = "top left", text = "Red" }) end)
```

Only the program that decides may write `net.state`, everybody can read it. Whoever joins later gets the present value. `goal` is an event of yours with the field `team`, `"red"` or `"blue"`.

### How do I tell everybody that something happened

```toml
# net.toml, at the end
[message.bang]
args = ["position"]
```

```lua
-- scripts/start.luau
local net = require("skald/net")
net.on("bang", function(_, pos)
    fx:play("explosion", { pos = pos })
    audio:play("explosion", { pos = pos, range = 80 })
end)
on("died", function(ev)
    if net.server then net.send("bang", ev.pos) end
end)
```

Effects and sounds are not shared, so the server sends a message and every program makes its own. A message is for what happens once: whoever joins afterwards has missed it.

### How do I let a player ask the server for something

```toml
# net.toml, at the end
[message.open_gate]
from = "client"
rate = 2
[thing.gate]
match = "name:gate"
```

```lua
-- scripts/start.luau
local net = require("skald/net")
on_tick(function()
    if input:pressed("use") then net.send("open_gate") end
end)
net.on("open_gate", function(p)
    local gate = world:find("gate")
    if p.figure and dist(p.figure.pos, gate.pos) < 3 then gate:get("door"):set(true) end
end)
```

The client only says what it wants, and the server checks whether that is allowed. Do not believe a client that says where it is or what it hit. `[thing.gate]` shares the gate, so that the others see it move.

### How do I open my game for others from the menu

```lua
-- scripts/start.luau
local net, menu = require("skald/net"), require("skald/menu")
local function try(f, ...)
    local ok, why = pcall(f, ...)
    if not ok then menu.ask({ title = "That did not work", text = tostring(why), choices = { { "OK" } } }) end
end
local function join()
    menu.enter({ title = "Address of the host", value = "127.0.0.1", done = function(to) try(net.join, to) end })
end
on_tick(function()
    if not input:pressed("pause") or menu.is_open() then return end
    menu.pause({ live = net.online, more = {
        { "Host a game", function() try(net.host, { name = "Friday" }) end },
        { "Join a game", join },
    } })
end)
```

`net.host` turns the running game into a server. `live = net.online` lets the game go on behind the menu, because the others play on. Players on the internet who do not want to touch a router find each other with [rooms](networking.md#rooms).

## How to check a recipe

```console
$ skald check                                      # wrong names and keys, all scenes for 3 seconds
$ skald describe                                   # what stands where, in words
$ skald press use                                  # press a key in the running game
$ skald eval "emit('clearing_found', {})"          # send an event without walking there
$ skald eval "return store"                        # what is remembered
$ skald state                                      # errors and what print wrote
```

| What you see | Why | What to do |
|---|---|---|
| `attempt to index nil with …` | `world:find` returned nil: nothing in the scene has this name | Compare the name in the scene file, or look with `skald describe` |
| Only the last recipe works | Two functions called `tick`, `draw` or `start` in one script: the second replaces the first | Use `on_tick` and `on_draw` as on this page, and one `start` |
| `Unknown action 'view'. Allowed: …` | The game has no such key | Add it to [`input.toml`](settings.md#keys-inputtoml) |
| Pressing `attack` does nothing, without an error | It is a [built-in action](scripting.md#cam-input-time), but `only` in `input.toml` leaves it out | Add it to `only`, or give it an `[[action]]` with keys |
| `attempt to yield` | `wait`, `tween` or `fade_to` in a listener, in `tick` or in `draw` | Put it into `go(function() … end)` |
| Something happens several times at once | `on` subscribes again each time the line runs, for example inside `tick` | Put `on` at the top of the script |

## Where to go on

- [Building blocks](building-blocks.md): the parts and modules used here, with all keys
- [Scripting](scripting.md): every function, property and event
- [Scene and data formats](scene-format.md): every key of a scene
- [Which kind of game](kinds-of-games.md): starting points that can be played at once
