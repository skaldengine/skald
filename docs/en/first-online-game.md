# Your first multiplayer game

Up to eight people in a meadow. Crystals appear, whoever touches one gets a point, and after 90 seconds the one with the most has won. It takes about fifteen minutes, and at the end you play it in two windows on your own computer, then with somebody else.

You need `skald` in your terminal, see [Get Skald](getting-started.md#get-skald). What is on your computer stays there until step 7: up to then nobody else can join.

If you have never opened a scene or a script before, do [Getting started](getting-started.md#your-first-game) first, it takes about twenty minutes.

Would you rather begin with a finished game for several people, a shooter for two teams with a menu, bots and split screen? [Two of you in five minutes](networking.md#two-of-you-in-five-minutes) starts it. This page builds one from the ground up instead, so that you see how little is behind it.

The first line of every block says which file it is. Every file is shown whole: where it exists already, replace what is in it.

## How it works

There is one script, and it runs in the program of everybody. One of these programs decides: the *server*. It is either one of the players or a program without a picture. The others send it their keys and are told what happened. So that nobody has to wait for an answer from the net to take a step, each program moves its own figure at once, and the server corrects it if it was wrong. The engine does all of that. You only say two things:

- what is shared: in `net.toml`
- what only the server does: behind `if net.server`, and in `net.on("join", …)`

So there are three ways in which something gets from one program to another, and this game uses each of them once:

| | Use it for | Here |
|---|---|---|
| A shared entity, `[thing.…]` | What stands or moves in the world | Figures and crystals |
| A shared value, `[state]` or `fields` | What is true for a while. Whoever joins late sees it too | Time left, points |
| A message, `[message.…]` | What happens once. Whoever is not there yet has missed it | The sparks at a crystal |

Keys are none of the three: the engine sends them by itself.

## 1. A new game

```sh
skald new rush
cd rush
```

```toml
# game.toml
title = "Crystal Rush"
format = 2                  # the scenes are made of objects
start = "rush"              # scenes/rush.toml
height = "terrain.hgt"      # height map for the ground and for feet, belongs to the model terrain
```

## 2. What is shared

```toml
# net.toml
players = 8

[thing.runner]              # everything with the tag "runner" appears on every computer, with its movements
match = "tag:runner"
fields = { score = "0..99" }     # a value of your own, read and written as e.net.score

[thing.gem]
match = "tag:gem"

[state]                     # values that belong to the whole game: net.state.left
left = "0..90"
over = "yes/no"

[message.got]               # something that happens once
args = ["position"]
```

The ranges are not only for order: the engine sends a number between 0 and 99 in seven bits. What stands behind `match` is how the engine recognises an entity, `tag:` is a word that the script gives it in `world:spawn`. An entity that matches nothing exists only in the program that made it.

## 3. The place

```toml
# scenes/rush.toml
[env]
sun_angle = 118             # compass direction in degrees
sun_height = 24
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
fog = 0.0022
fog_height = 14
exposure = 1.0
contrast = 1.12
vignette = 0.3
wind = 0.8

[camera]
pos = [0, 5, 16]
target = [0, 1, 0]
fov = 52

[[object]]
name = "terrain"
model = "terrain"
[[object]]
name = "mountains"
model = "mountains"
rt = false                  # only a backdrop: casts no shadow and has no reflection

# Something to run around. One row, one stone: x, height above the ground, z, degrees
[[place]]
model = "menhir0"
ground = true
collider = { shape = "box", size = [0.5, 1.25, 0.3], offset = [0, 1.25, 0] }
rows = """
 6 0  3  20
-5 0  6  70
-7 0 -4 110
 3 0 -7 160
 0 0  1  90
"""

[[scatter]]                 # grass: random, but the same for everybody
models = ["meadow0", "meadow1", "meadow0"]
count = 1500
seed = 3
radius = [0, 30]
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
radius = [24, 90]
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

What is in this file exists for everybody from the start and needs no line in `net.toml`. There are no figures in it: they come when somebody joins.

## 4. The rules

```lua
-- scripts/rush.luau
local net = require("skald/net")
local view = require("skald/view")
local board = require("skald/board")
local menu = require("skald/menu")

local ROUND = 90 -- seconds, at most what net.toml allows for `left`
local GEMS = 8 -- crystals that lie there at the same time
local FIELD = 12 -- metres from the middle

-- A free place on the ground
local function place()
    local at = dir_of(rand(0, 360)) * FIELD * math.sqrt(rand())
    return v3(at.x, world:ground(at.x, at.z), at.z)
end

-- Only the server -------------------------------------------------------------
local clock = ROUND

-- Somebody is here and wants a figure. The server gives them one, and it appears for everybody
net.on("join", function(p)
    p.figure = world:spawn({ character = "wanderer", pos = place(), tags = { "runner" } })
end)

local function begin()
    clock = ROUND
    for _, p in net.players do
        if p.figure then p.figure.net.score = 0 end
    end
end

local function referee(dt)
    clock -= dt
    if clock < -6 then begin() end -- six seconds to read the table
    net.state.left = math.max(0, math.ceil(clock))
    net.state.over = clock <= 0
    if clock <= 0 then return end
    for _ = #world:all("gem") + 1, GEMS do
        world:spawn({
            model = "crystal",
            pos = place() + UP * 0.6,
            scale = 0.45,
            tags = { "gem" },
            glow = 1.6,
            light = { color = { 0.25, 0.85, 1 }, power = 3, radius = 0.1, range = 5 },
        })
    end
    for _, p in net.players do
        local e = p.figure
        if not e then continue end
        for _, g in world:all("gem") do
            if dist(g.pos, e.pos + UP * 0.8) > 1 then continue end
            e.net.score += 1
            net.send("got", g.pos)
            g:remove()
        end
    end
end

-- Everybody -------------------------------------------------------------------
-- How keys move a figure. The server calls this for all, and each program for its own figure at once.
-- Only read `input` and change the figure in here
net.move(function(e, input, dt)
    local ahead = dir_of(input.yaw) -- where the camera of this player looks
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local size = math.min(vector.magnitude(way), 1)
    if size < 0.1 then
        e.vel = v3()
    else
        turn(e, yaw_to(v3(), way), 620, dt)
        e.vel = vector.normalize(way) * size * (if input:down("sprint") then 5.2 else 3.4)
    end
    if input:pressed("jump") and e.grounded then e.jump = 5.4 end
end)

-- The message of the server: a crystal was taken here
net.on("got", function(_, pos)
    fx:burst({ kind = "sparks", pos = pos, count = 40, vel = UP * 2, spread = 3, size = 0.01, life = 0.7,
        gravity = 4, color = { 0.6, 3, 4, 1 } })
end)

-- The menu of Esc -------------------------------------------------------------
local function trouble(why) menu.ask({ title = "That did not work", text = tostring(why), choices = { { "OK" } } }) end
local function host()
    local ok, why = pcall(net.host, { name = "Crystal Rush" })
    if not ok then trouble(why) end
end
local function join()
    menu.enter({
        title = "Address of the host",
        text = "It is in the menu of the host",
        value = store.address or "127.0.0.1",
        done = function(address)
            store.address = address -- stays saved
            local ok, why = pcall(net.join, address)
            if not ok then trouble(why) end
        end,
    })
end
local function leave()
    net.leave()
    world:load("rush")
end
local function pause()
    local items, note = { { "Resume", "back" }, { "Settings", "settings" }, { "Quit", "quit" } }, nil
    if net.online then
        table.insert(items, 2, { "Leave the others", leave })
        if net.server then note = "Others join at " .. (string.match(net.invite(), "^[^#]+") or "") end
    else
        table.insert(items, 2, { "Host a game", host })
        table.insert(items, 3, { "Join a game", join })
    end
    -- With other people in it, the game does not wait for a menu
    menu.pause({ items = items, live = net.online, note = note })
end
-- The connection ended, or there never was one. The game begins again, alone
net.on("closed", function(why)
    store.trouble = why
    world:load("rush")
end)

-- The engine calls these ------------------------------------------------------
local mine, eye = nil, nil -- the figure at this screen, and its camera

function start()
    if store.trouble then board.note(`The connection ended: {store.trouble}`, 6) end
    store.trouble = nil
end
function tick(dt)
    if input:pressed("pause") and not menu.is_open() then pause() end
    if net.server then referee(dt) end
    local e = net.me and net.me.figure
    if e and e ~= mine then
        mine, eye = e, view.new("third", e, { dist = 4.6, pitch = 14 })
    end
    if e and eye then eye:tick(dt, input) end
end
function draw()
    local rows = {}
    for _, p in net.players do
        if not p.figure then continue end
        table.insert(rows, { p.name, p.figure.net.score, mark = net.me ~= nil and p.id == net.me.id })
        -- The names of the others above their heads
        local x, y, seen = ui:project(p.figure.pos + UP * 2.1)
        if seen and p.figure ~= mine then ui:text(x, y, p.name, { size = 19, align = 0.5, shadow = 1 }) end
    end
    table.sort(rows, function(a, b) return a[2] > b[2] end)
    if net.state.over then
        board.list(rows, { title = if rows[1] then `{rows[1][1]} has won` else "Over" })
    else
        board.clock(net.state.left)
        board.list(rows, { at = "top right", w = 260 })
    end
    board.keys({ { "move", "Walk" }, { "sprint", "Run" }, { "jump", "Jump" }, { "pause", "Host or join" } }, { secs = 14 })
end
```

Start it with `skald dev`. You are alone, and it is a whole game already: without a connection your program is the server and you are its only player. There is no second version of the script for that. Leave it open and try other numbers at the top of the file, every file you save appears at once.

What to see in the script:

| Part | Runs | Why there |
|---|---|---|
| `net.on("join", …)` | On the server, once for each player | Only the server may make things that everybody has. `p.figure` tells the engine whose keys belong to it |
| `referee` | On the server, in every step | Points, time and crystals: one program decides, so nobody can disagree or cheat |
| `net.move` | On the server for all, in each program for its own figure | Called again with old keys when the server corrects a figure, so nothing else may happen in it: no sound, no point, no crystal |
| `net.on("got", …)` | Everywhere | Sparks are only a picture. Each program makes its own |
| `draw` and the camera | Everywhere, each for itself | Nobody else sees them |

### The last ten seconds

A shared value is often all it takes. Every program sees `net.state.left` and counts down by itself, without a message:

```lua
-- scripts/rush.luau, above function tick(dt)
local counted = 0
local function countdown()
    local left = net.state.left
    if left < 1 or left > 10 or left == counted then return end
    counted = left
    board.banner(tostring(left), 0.8)
end
```

```lua
-- scripts/rush.luau, directly below function tick(dt)
    countdown()
```

Somebody who joins with four seconds left sees 4, 3, 2, 1 like everybody else.

## 5. Two windows

Close the game. Open two terminals in the folder of the game. In the first:

```sh
skald play --host --local --size 1280x720 --name Ada
```

`--local` lets in only programs on this computer, so Windows does not ask about the network. In the second:

```sh
skald play --join 127.0.0.1 --size 1280x720 --name Ben --mute
```

Both see both figures, and the table in the corner has two rows. Only the window you clicked last listens to your keys, the other figure stands still meanwhile.

## 6. A test with a bad line

A real line loses packets and takes its time. This bot runs to the nearest crystal. The third line of its head says that four of it play together over such a line:

```lua
-- bots/rush.luau
-- scene: rush
-- net: players=4 loss=5 delay=80 jitter=16
-- time: 80
local net = require("skald/net")
net.on("closed", function(why) fail(`the connection ended: {why}`) end)
return function() -- runs once in every program
    local e = net.me and net.me.figure
    if not e or not net.online then
        if time.now > 20 then fail("no figure after 20 seconds") end
        return {}
    end
    if e.net.score >= 2 then pass("two crystals") end
    local best, far = nil, 100
    for _, g in world:all("gem") do
        local d = dist(flat(g.pos), flat(e.pos))
        if d < far then best, far = g, d end
    end
    if not best or far < 0.01 then return {} end
    -- Like a stick: relative to the camera
    local to, ahead = flat(best.pos - e.pos) / far, vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(to, vector.cross(ahead, UP)), y = vector.dot(to, ahead) }
end
```

```sh
skald check                                     # is everything there, and does every scene start?
skald test rush                                 # do all four get their crystals?
skald net sim --players 8 --loss 5 --delay 120  # the same with eight, in numbers: corrections, bytes per second
```

The last command answers with numbers. Look at how often and how far figures were corrected and at the bytes per second for each player: `budget` in `net.toml` is the most that may be sent. A correction of a few centimetres is nothing anybody sees. If figures are put back by metres, `net.move` does something else on the client than on the server, usually because it reads a variable that only the server sets.

## 7. With somebody else

Everybody needs exactly the same files, otherwise the game says that the other one has another version. Build it and give the others the folder `dist/Crystal Rush`, they do not need Skald:

```sh
skald build
```

One of you presses Esc and chooses *Host a game*. Windows asks once whether the program may be reached from the network: allow it for private networks. After that Esc shows the address. The others choose *Join a game* and type it.

In the same house that is all. Over the internet the host has to forward the UDP port 7461 in the router, or somebody runs the game without a picture on a rented computer: `"Crystal Rush.exe" --server`. [Hosting and finding games](networking.md#hosting-and-finding-games) has the ways without a router.

The new game also brought a meadow of its own. When you no longer want it, delete `scenes/start.toml`, `scripts/start.luau`, `bots/walk.luau`, `bots/climb.luau`, `pictures.toml` and `playtest.toml`.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| "nobody answers at this address" | The host has not chosen *Host a game*, the address is not that of the host, or a firewall is in between. In two windows on one computer the address is `127.0.0.1` |
| "the files of the game differ: both sides need the same version" | Somebody changed a file after the build, or one side was built with another version of Skald. Build again and give everybody the same folder |
| "the package '…' is 1.0.0 here and 1.1.0 on the server: …" | The same for a [package](packages.md#the-same-packages-on-all-sides) of the game |
| "the game is full" | `players` in `net.toml` |
| "that server runs another game", "that server runs an older version of the engine and has to be updated", "that server runs a newer version of the engine, update this game" | Another game answers at this address, or it was built with another version of Skald |
| You see the others, but nobody has a figure at your screen | `p.figure` was not set in `join`, so the engine does not know which figure is yours |
| A thing is only in one window | Nothing in `net.toml` matches it, or it was made outside of `if net.server` |
| Points jump back | A client wrote `e.net.score`. Only the server may change what counts |
| The own figure stutters, the others do not | Something in `net.move` depends on more than `e`, `input` and `dt` |
| A change in `net.toml` does nothing | It counts after the connection has ended and `skald restart` |

## What next

| You want | |
|---|---|
| a list of games to choose from, a waiting room | `net.find`: [Hosting and finding games](networking.md#hosting-and-finding-games) |
| to hit somebody although both see each other a little late | [Hits](networking.md#hits) |
| teams, rounds, flags, bots that fill empty places | [Matches](matches.md) |
| several people at one screen | [`skald/players`](building-blocks.md#skaldplayers) |
| a fighting game, or cars side by side | `model = "rollback"`: [Rollback](networking.md#rollback) |
| the same in 2D | [Moving the own figure in 2D](networking.md#moving-the-own-figure-in-2d) |
| what people built and own is still there tomorrow | [A world that stays](worlds.md) |
| to talk to each other | [Talking](networking.md#talking) |
| to know what a cheater could do | [Safety](networking.md#safety) |
