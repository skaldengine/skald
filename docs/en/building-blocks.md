# Building blocks

Most games need the same twenty things: a figure that moves, a camera, doors, coins, checkpoints, a countdown, a score. They are part of the engine, small, and independent of each other. Take one, take ten, or write your own beside them.

There are two sorts:

- **Parts** are [components](objects.md#components) of a thing in the scene and are written in TOML: `door = { move = [0, 3, 0] }`. No script is needed.
- **Modules** are called from a script: `local view = require("skald/view")`.

Take something else when a page of its own covers it: [`skald/combat`](scripting.md#skaldcombat) for swords, [`skald/shooter`](weapons.md) for guns, [`skald/traverse`](traversal.md) for climbing, [`skald/ai`](ai.md) for enemies that think, the package [`platformer`](2d.md#the-package-platformer) and [`skald/topdown`](2d.md#skaldtopdown) for figures in 2D.

Nothing here costs anything in a scene that does not use it. Which blocks a kind of game wants is on the page [Which kind of game](kinds-of-games.md). Those for racing, from the workshop to the championship, are in [A racing game](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md).

## A small level, whole

This is a playable level made of blocks only. It uses the models of `skald new mygame --kind firstperson`. The door opens while something heavy stands on the plate, three crystals want to be collected, and the strip on the floor hurts.

```toml
# scenes/room.toml
[env]
sun_height = 50
sky = 1.0
[camera]
pos = [0, 1.7, 4]
target = [0, 1.6, 0]
[[place]]
model = "floor"
collider = { shape = "box", size = [2.0, 0.15, 2.0], offset = [0, -0.15, 0] }
rows = """
0 0 4
0 0 0
0 0 -4
0 0 -8
0 0 -12
"""
[[object]]
name = "hero"
character = "wanderer"
pos = [0, 0, 4]
health = { hp = 100, regen = 10, after = 4, safe = 0.4 }
[[object]]
name = "plate"
model = "plate"
pos = [1.2, 0, 0]
switch = { by = "weight" }
[[object]]
name = "door"
model = "door"
pos = [0, 0, -6]
collider = { shape = "box", size = [0.92, 1.31, 0.07], offset = [0, 1.31, 0] }
door = { move = [0, 2.5, 0], secs = 0.9, needs = ["plate"], stay = true }
[[object]]
name = "heat"
model = "strip"
pos = [0, 0, -8]
glow = 2
hurt = { amount = 30, steady = true, size = [2, 0.3, 0.4] }
[[place]]
model = "crystal"
pickup = { score = "crystals", pull = 2 }
rows = """
-1 1  2
 1 1 -3
 0 1 -12
"""
```

```lua
-- scripts/room.luau
local player = require("skald/player")
local health = require("skald/health")
local spawn = require("skald/spawn")
local score = require("skald/score")
local board = require("skald/board")

local hero = world:find("hero")
player.new(hero, { kind = "first" })
spawn.home(hero, hero.pos, hero.yaw)
spawn.floor = -5
on("died", function(ev) spawn.back(ev.who, 1.5) end)
on("score", function(ev)
    if ev.key == "crystals" and ev.value == 3 then board.banner("All of them", 3) end
end)

function draw()
    board.bar(health.of(hero).k, { at = "bottom left", text = "Health", low = 0.3 })
    board.count(score.get("crystals"), { at = "top right", icon = "star" })
end
```

`skald play --scene room` starts it. There is no `tick`: the player, the door, the crystals and the health do their work by themselves. `skald check` tells you about a part or a key with a wrong name before you start.

## Parts

```toml
[[object]]
name = "plate"
model = "plate"
pos = [0, 0, 4]
switch = { by = "weight" }

[[object]]
name = "gate"
model = "gate"
collider = { shape = "mesh" }
door = { move = [0, 3, 0], secs = 1.2, needs = ["plate"] }
```

Whoever stands on the plate opens the gate. A thing can have several parts, one of each kind. An unknown part or key is an error with the name of the thing. This page writes the scene with [objects](objects.md), `parts.door` is [the older form](#in-the-older-form).

| Part | A thing with it |
|---|---|
| [`door`](#door) | moves or turns between closed and open |
| [`switch`](#switch) | is on or off: button, lever, pressure plate |
| [`use`](#use) | can be used by a player who stands before it |
| [`trigger`](#trigger) | notices who enters and leaves a space |
| [`pickup`](#pickup) | is collected by touching it |
| [`health`](#health) | can be hurt and can die |
| [`hurt`](#hurt) | hurts whoever touches it |
| [`checkpoint`](#checkpoint-and-spawn) | is where a player continues after dying |
| [`spawn`](#checkpoint-and-spawn) | is a place to begin |
| [`mover`](#mover) | travels along a path: lifts, platforms, patrols |
| [`spin`](#spin-and-bounce) | turns and floats |
| [`bounce`](#spin-and-bounce) | throws up whoever steps on it |
| [`clip`](#clip) | moves as it was animated in Blender or another program |
| [`mind`](#mind) | thinks for itself: guard, archer, pack, trader, or a file from `minds/` |
| [`offer`](#offer) | opens a chest, a trader or a workbench for whoever uses it |
| [`player`](#player) | is steered by whoever plays, and the camera follows it |

### In scripts

```lua
local door = world:find("gate"):get("door")
door:set(true)
world:spawn{ model = "coin", pos = p }:add("pickup", { score = "coins" })
```

| | |
|---|---|
| `e:get(name)` | The component of this thing, or nil |
| `e:add(name, options)` | Give a thing a component. Returns it |
| `e:drop(name)` | Take it away |
| `world:components(name)` | Every component of this kind in the scene, `.object` is the thing it belongs to |
| `signal(name, on)` | A signal of your own: every `needs = ["name"]` listens to it like to a switch |

With `world:spawn{ model = "coin", pickup = { score = "coins" } }` a new thing has its components at once.

### A part of your own

`scripts/components/<name>.luau` is a component like those on this page: [Your own components](objects.md#your-own-components). Packages bring components in the same way, see [Packages](packages.md).

### In the older form

In a file with `[[entity]]` a part is written `parts.door = { … }`, and scripts ask the module `require("skald/parts")` for it. Its options are the same, only `mode` and `begin` of `clip` and `begin` of `mover` are called `play` and `start` there. [Objects](objects.md#from-the-old-form) has a table of both forms.

| | |
|---|---|
| `parts.of(e, name)` | The part, or nil. `e` may also be a name |
| `parts.add(e, name, options)`, `parts.remove(e, name)` | Give a thing a part, take it away |
| `parts.all(name)`, `parts.kinds()` | Every part of this kind in the scene, names of all kinds there are |
| `parts.on(name)`, `parts.signal(name, on)` | Is this switch or trigger on? And a signal of your own |
| `parts.ready(part)` | For parts of your own with a `needs` list: are all the switches on that it wants? Without `needs` always true |
| `parts.named(name, near)` | The thing of this name. If there are several, the one in the same [prefab](scene-format.md#prefab-a-group-of-things-as-one) as the thing `near` |
| `parts.need(what)`, `parts.may(what)` | For the `keys` of a part of your own |

A part of your own is `scripts/parts/<name>.luau`:

```lua
-- scripts/parts/lamp.luau: a lamp that lights up when somebody comes near
local Lamp = { keys = { reach = 4, power = 12 } }     -- every key and its default

function Lamp.new(e, o) return { near = 0 } end       -- may fill in what it wants to remember
function Lamp:tick(dt)                                -- self.e = the thing, self.o = its options
    local hero = world:find("hero")
    local want = if dist(hero.pos, self.e.pos) < self.o.reach then 1 else 0
    self.near = damp(self.near, want, 6, dt)
    self.e.power = self.o.power * self.near
end
return Lamp
```

Besides `new` and `tick` it may have `draw(self)`, `removed(self)`, `state(self)` and `restore(self, v)`: what a [saved game](saving.md) should remember, anything JSON can express. `parts.need("vector")` in place of a default makes a key required, `parts.may("list")` lets it be missing.

### door

| Key | Default | |
|---|---|---|
| `move` | `[0, 0, 0]` | Open = moved by this much, in the axes of the thing |
| `turn` | 0 | Open = turned by so many degrees around its origin |
| `secs` | 0.8 | Time from closed to open |
| `open` | false | Open at the start |
| `needs` | `[]` | Names of switches or triggers. The door is open while all of them are on. `any = true`: one is enough |
| `stay` | false | With `needs`: once open it stays open |
| `use` | `""` | A text such as `"Open"`: the player opens and closes it by hand |
| `key` | `""` | What the player has to [carry](#skaldcarry) for `use`. `locked` = text shown without it |
| `near` | 0 | Opens by itself when a player is this close |
| `auto` | 0 | Closes after so many seconds |
| `sound` | `""` | Played when it starts to move |

`door:set(true)`, `door:set(false)`, `door:toggle()`, `door.open` (wants to be open), `door.k` (0 closed, 1 open), `door.shut`. Event `door_moved`: `who, on`.

### switch

| Key | Default | |
|---|---|---|
| `by` | `"use"` | `"use"`: the player presses it. `"weight"`: on while somebody or something heavy stands on it. `"shot"`: turned by a hit |
| `on` | false | |
| `text` | `"Use"` | For `use` |
| `hold` | 0 | Turns off after so many seconds. 0 = stays, a second press turns it off. `once = true`: only on, never off |
| `reach` | 0.7 | With `weight`: radius |
| `press` | `[0, -0.05, 0]` | How far it moves when it is on. `tilt` = degrees, for a lever |
| `glow` | – | `[off, on]`: glow of the thing |
| `sound` | `""` | Played when it changes |
| `sends` | `""` | Name of an event for the script |

`switch.on`, `switch:set(on)`. Event `switched`: `who, on, by, name, path`. `world:find("plate"):get("switch").on` asks by name.

### use

| Key | Default | |
|---|---|---|
| `text` | `"Use"` | Beside the key symbol |
| `reach` | 1.9 | Distance in metres |
| `hold` | 0 | The key has to be held for so many seconds |
| `offset` | `[0, 0, 0]` | Where the symbol stands |
| `sends` | `""` | Name of an event for the script |
| `once` | false | |

One thing at a time offers itself: the nearest one the player looks at. Scripts add a function: `e:add("use", { text = "Talk", run = function(who) … end })`. With `free = function(who) … end` it only offers itself while that returns true. Event `used`: `who, by`.

In a [2D scene](2d.md) it works the same way, and so does everything that brings a `use` along, such as `offer`. The player is the entity called `hero`, and a figure of `skald/topdown` has to look at the thing. `require("skald/who").of(hero).still = true` holds all offers back, for example while someone talks. `offset` moves only the symbol there, `reach` counts from the foot of the thing: `offset = [0, 2, 0]` puts it above a head.

### trigger

| Key | Default | |
|---|---|---|
| `size` | `[1, 1, 1]` | Half extents of the box, turned with the thing |
| `radius` | 0 | A ball in place of the box |
| `who` | `"player"` | `"player"`, a tag, a name, or `"any"` |
| `once` | false | |
| `sends` | `""` | Name of an event: `on("boss_wakes", function(ev) … end)` |

`trigger.on`, `trigger.inside` (list). Events `entered`, `left`: `who, by, name, path`, where `who` is the trigger and `by` who came or went. For an object below another one, `name` is the last part of its `path`.

A trigger needs no model: an object with only `trigger` and a place is fine.

### pickup

| Key | Default | |
|---|---|---|
| `score` | `""` | Counter in [`skald/score`](#skaldscore) that goes up. `worth` = by how much, 1 |
| `item` | `""` | What the player [carries](#skaldcarry) from then on. `count` = 1 |
| `heal` | 0 | Health it gives back. It stays where it is while nobody needs it |
| `reach` | 0.9 | |
| `pull` | 0 | Flies to a player who is this close |
| `back` | 0 | Comes back after so many seconds, 0 = never |
| `spin`, `float` | 90, 0.08 | Degrees per second, metres up and down |
| `sound`, `color` | `""`, gold | Sound, and colour of the sparks |

Event `picked`: `who, by, name`.

`skald model new coin --like coin` makes a coin that already is one, and `key` and `heart` are [in stock](models.md#what-there-is) too: `prefab = "coin"` and a `pos` are enough.

### health

| Key | Default | |
|---|---|---|
| `hp` | 100 | |
| `shield` | 0 | Taken first. `regen`: per second, `after`: seconds without a hit until it begins. Regenerates the shield, without one the health |
| `team` | `""` | Members of a team do not hurt each other |
| `safe` | 0 | Seconds nothing can hurt it after a hit |
| `gone` | −1 | Seconds after death until the thing disappears, −1 = never |
| `sends` | `""` | Event that it sends as well when it dies: `sends = "lost"` opens a [screen with this event](screens.md#menus-without-a-script) |

A figure also needs `hurt` in its [character file](scene-format.md#characters): the capsules that a blow can hit. Without them it is never struck, and `skald check` says so as soon as somebody attacks.

```lua
local health = require("skald/health")
health.hurt(e, 25, { by = me, pos = hit.pos, dir = dir, kind = "bullet" })
on("died", function(ev) print(ev.who.name, "was beaten by", ev.by) end)
```

| | |
|---|---|
| `health.of(e)` | `hp, max, shield, team, dead, k` (0 to 1), nil without health |
| `health.hurt(e, amount, { by, pos, dir, kind, push, over })` | Returns what got through. `over = true` is for poison and fire: the figure does not flinch, and the seconds of `safe` do not begin. Fighters of [`skald/combat`](scripting.md#skaldcombat) are hurt through their own rules |
| `health.heal(e, amount)`, `health.kill(e, by, kind)`, `health.reset(e)` | |
| `health.near(pos, radius, amount, { by, kind, push })` | Explosion: full in the middle, nothing at the edge, walls protect |
| `health.before(f)` | `f(hit)` may change `hit.amount` before it counts, or set it to 0: armour, zones, difficulty |

`health.near` returns the list of everything it reached. `e:get("health")` has the same fields and `immune`, the seconds in which nothing hurts it.

Events `hurt` (`who, by, amount, pos, dir, kind`), `healed` (`who, amount`), `died` (the same as `hurt`).

### hurt

| Key | Default | |
|---|---|---|
| `amount` | 10 | Per touch, or per second with `steady = true` |
| `size`, `radius` | as `trigger` | |
| `who` | `"any"` | |
| `push` | 0 | Throws back, m/s |
| `needs` | `[]` | Only while these switches are on. `any = true`: one is enough |
| `kind`, `sound`, `offset` | `"trap"`, `""`, `[0, 0, 0]` | What events call it, its sound, where the space is relative to the thing |
| `beat` | – | `[on, off, start]` in seconds: spikes that come and go. `move` = where the thing is while it is off |

### checkpoint and spawn

`checkpoint = { radius = 2 }` remembers the place for the player who touches it. `glow = [0, 3]` shows it, `sound` is played, `offset` says where one comes back relative to it. `order = 3`: whoever has touched a higher one keeps that. `save = true` also [saves](saving.md).

`spawn = { team = "red" }` is a place to begin, looking where the thing looks.

```lua
local spawn = require("skald/spawn")
spawn.floor = -20                              -- who falls below this is dead
on("died", function(ev) spawn.back(ev.who, 1.5) end)
```

| | |
|---|---|
| `spawn.at(e, where, yaw)` | Put somebody at a point, a thing, or the name of a thing |
| `spawn.home(e, pos, yaw)`, `spawn.home(e)` | Set or ask where `e` comes back to |
| `spawn.back(e, secs)` | Bring `e` back there after `secs`, with full health |
| `spawn.best(team, { away = list })` | Place to begin that is farthest from these |
| `spawn.wave{ what, count, every, at, radius, together, ground }` | Bring in many: `count` 5, one `every` 0.8 seconds. `what` = keys for `world:spawn` or a function `f(pos, n)` that returns an entity. `at` = tag of the places or a point, `radius` around it. `together` = at most so many at once. `ground = false`: not down to the ground. Returns a wave: `alive`, `left`, `done`, `list`, `wave:stop()` |

Events `checkpoint`: `who, by, name`, `back`: `who`.

### mover

| Key | Default | |
|---|---|---|
| `path` | required | Points relative to where the thing stands: `[[0, 0, 0], [4, 0, 0], [4, 3, 0]]` |
| `speed` | 2 | m/s. Or `secs` for the whole way |
| `wait` | 1 | Seconds at each point |
| `loop` | false | From the last point straight to the first. Otherwise there and back |
| `soft` | true | Starts and stops gently |
| `needs` | `[]` | Only runs while these switches are on. `any = true`: one is enough |
| `begin` | 0 | Head start in seconds |
| `face` | false | Looks where it goes |

Characters on it ride along.

### spin and bounce

`spin = { speed = 90, float = 0.1, every = 3 }`: degrees per second, height of the floating in metres, seconds for one up and down. `bounce = { up = 11, push = [0, 0, 0], reach = 0.8 }`: upward speed in m/s. With `sound` it is heard. Event `bounced`: `who, by`.

### clip

Plays an animation of a thing without a skeleton. [`skald import --scene`](importing.md#things-that-move) writes the file and gives the part to everything that moves.

```toml
[[object]]
name = "house_door"
model = "house_door"
pos = [2, 0, 5]
collider = { shape = "mesh" }
clip = { file = "clips/house", mode = "once", use = "Open" }
```

| Key | Default | |
|---|---|---|
| `file` | `""` | File of the game without `.toml`. Needed for everything but characters |
| `track` | `""` | Which thing of the file it moves like. Empty = its own name |
| `clip` | `""` | Which animation, if there are several for this thing. Empty = the first |
| `mode` | `"loop"` | `"loop"`: round and round while it is on. `"once"`: forward to the end while it is on, back to the beginning when it is off |
| `speed` | 1 | |
| `begin` | 0 | Head start in seconds |
| `use` | `""` | A text such as `"Open"`: the player turns it on and off |
| `near` | 0 | On while a player is this close |
| `needs` | `[]` | On while these switches, triggers or doors are on. `any = true`: one is enough |
| `wait` | false | Only a script turns it on |

Without `use`, `near`, `needs` and `wait` it is on from the start. `clip:set(on)`, `clip:toggle()`, `clip:play(name)` starts from the beginning, `clip.on`, `clip.time` (seconds). Event `clip_done`: `who, clip, on`, at either end of `"once"`.

A [character](own-characters.md) needs no file: `clip = { clip = "wave" }` plays an animation from its `anims/`. One that repeats goes on, any other stays at its end.

Everything counts from where the thing stands and how it is turned in the scene, so it can be moved to another place. Colliders go along, and characters on them ride along.

A file can be written by hand. Each row of numbers begins with the time:

```toml
[[track]]
thing = "house_door"
clip = "swing"
secs = 1.5
turn = [            # a quaternion: x, y, z, w
  0, 0, 0, 0, 1,
  1.5, 0, 0.7071, 0, 0.7071,
]
# pos = [t, x, y, z, …] in metres, size = [t, factor, …]
```

### mind

`mind = { is = "guard", team = "fort", route = [[0, 0, 4], [6, 0, 4]], set = { attacks = [ … ] } }` gives a character a head of its own. `is` is an archetype or a file `minds/<name>.toml`, see [Characters that think](ai.md#behaviour-as-a-text-file). The scene needs a `[nav]` table. Other keys: `squad`, `hp`, `post`, `yaw`, `home`. From a script, `require("skald/ai").of(e)` is the mind from the first frame on.

### offer

| Key | Default | |
|---|---|---|
| `box` | `""` | Opens this chest, a `[box.<name>]` of [`bag.toml`](#for-role-playing-games) |
| `shop` | `""` | Or this trader, `shops/<name>.toml` |
| `craft` | `""` | Or this workbench: the recipes with `at = "<name>"` |
| `text` | `"Open"`, `"Trade"`, `"Craft"` | Beside the key symbol |
| `reach` | 1.9 | Distance in metres |

One of the first three is needed. It brings a [`use`](#use) along unless the thing has one of its own.

### player

`player = "third"` on a thing with a `character` is all it takes to walk around with it, no script needed. In an empty game *Object, Figure to play* in the editor or [`skald model new hero --like figure`](models.md#a-figure-to-play) makes such a figure.

| Key | Default | |
|---|---|---|
| `view` | `"third"` | `third`, `first`, `shoulder`, `top` or `side`, see [skald/player](#skaldplayer) |
| `speed` | 4.4 | Metres per second |
| `sprint` | 1.55 | How many times faster while `sprint` is held |
| `jump` | 6.4 | Upward speed of a jump, 0 for none |
| `dist` | 0 | Distance of the camera in metres, 0 takes what is usual for the view |

`self.object:get("player").me` in a script is the player of [skald/player](#skaldplayer) with everything it can do. A script that calls `player.new` for the same figure takes over: its options count, the component steps back.

## skald/player

A player is a figure, a way to move, a view, and the devices that control it.

```lua
local player = require("skald/player")
local me = player.new(world:find("hero"), { kind = "first" })
```

| `kind` | View | Moves |
|---|---|---|
| `"first"` | Through the eyes | Strafes |
| `"third"` | Behind the figure | Turns where it goes |
| `"shoulder"` | Close behind the shoulder | Strafes, looks where the camera looks |
| `"top"` | From above | Looks at the pointer or where the right stick points |
| `"side"` | From the side | Along one line, x by default |
| `"fixed"` | You move the camera | Relative to it |

| Option | |
|---|---|
| `move`, `view` | Options of [`skald/move`](#skaldmove) and [`skald/view`](#skaldview) |
| `input`, `cam` | Devices and camera of this player, see [Several players](#skaldplayers) |
| `tick` | false: you call `me:tick(dt)` yourself. Otherwise it runs before the `tick` of the scene |
| `keys` | Other actions of [`input.toml`](settings.md#keys-inputtoml) for `jump`, `sprint`, `crouch`, `dash`, `aim`, `lean_left`, `lean_right`. An action the game does not have is left out, only `dash` then lies on `dodge` |
| `pane` | Number of the picture on a divided screen, 1. `skald/players` sets it |

Fields `me.e`, `me.move`, `me.view`, `me.input`, `me.active` (false = stands still, for menus and scenes), `me.held` (true = somebody else moves the figure, the view goes on), `me.aim` (from above: the point it looks at).

| Member | |
|---|---|
| `me:change(kind, view)` | Another view and the way of moving that belongs to it, in the middle of the game |
| `me:share(other)` | Both in one picture |
| `me:remove()` | The figure stays, but is no longer a player |
| `me:pressed(name)`, `me:down(name)` | Its keys by the names of `keys`: `me:down("sprint")`. False if the game has no such action |
| `me:tick(dt)` | Only with `tick = false` |

`me.kind` is the present kind and `me.yaw` where it looks, nil if it turns where it goes. `player.list` holds all of them, `player.of(e)` finds one, `player.near(pos)` the nearest. Parts that say "player" mean these.

## skald/move

How a figure moves. Every number has a default that feels right for a person of 1.8 m.

```lua
local move = require("skald/move")
local m = move.new(hero, { speed = 5, jumps = 2, slide = true, wall = true })
function tick(dt) m:go(way, dt, { jump = input:pressed("jump"), crouch = input:down("crouch") }) end
```

| Option | Default | |
|---|---|---|
| `speed`, `sprint`, `slow` | 4.4, 1.55, 0.45 | m/s, and factors for sprinting and crouching |
| `accel`, `stop` | 45, 40 | m/s² to start and to stop on the ground |
| `air` | 0.35 | Share of `accel` that is left in the air |
| `turn` | 720 | Degrees per second towards the way. `strafe = true`: looks where it is told instead |
| `gravity`, `fall` | 19, 1.35 | m/s², and how much stronger it is on the way down |
| `jump` | 6.4 | Upward speed. Letting go of the key early makes a lower jump |
| `jumps` | 1 | 2 = one more in the air |
| `late`, `early` | 0.1, 0.13 | Seconds in which a jump still counts after an edge, and already counts before landing |
| `crouch` | 0.6 | Height while crouching, as a share. It stays down where there is no room |
| `slide` | false | Crouch while sprinting. Or `{ speed = 1.35, secs = 0.9 }` |
| `wall` | false | Run along walls: jump at one while moving. Or `{ secs = 1.3, speed = 1.1, up = 2.4 }`. Jump again to push off |
| `dash` | false | Or `{ speed = 16, secs = 0.16, wait = 0.8, air = 1 }` |

| Member | |
|---|---|
| `m:go(way, dt, { jump, held, sprint, crouch, dash, look })` | `way` = direction in the world, length 0 to 1. `held` = the jump key is down. `look` = yaw for `strafe` |
| `m:push(v, up)` | Throw the figure: explosions, springs, blows. With `up` this upward speed replaces the present one |
| `m:reset()` | Stand still, forget jumps and slides |
| `m.o` | The options from the table above. They are read every frame, so a script may change them at any time: `m.o.speed = 7` |
| `m.state` | `"ground"`, `"air"`, `"crouch"`, `"slide"`, `"wall"`, `"dash"` |
| `m.side` | At a wall: −1 = left, 1 = right |

Clips of the figure named `jump`, `dash`, `land` are played once, `air`, `crouch`, `slide`, `wall` as long as it is in that state. All are optional. For jumps and landings without a clip the engine finds the pose itself.

Event `moved`: `who, what, speed`, with `what` one of `jump`, `land`, `slide`, `wall`, `dash`, `crouch`, `stand`.

For climbing, ropes and swimming put [`skald/traverse`](traversal.md) in its place.

### skald/move/feel

The same calculation without a figure and without the world: numbers go in, numbers come out. A network game can run it on the server and on the client and gets the same result on both, see [Moving the own figure](networking.md#moving-the-own-figure).

| | |
|---|---|
| `feel.options(raw, where)` | Checks the options above and fills in the defaults. `where` stands in the error message |
| `feel.fresh(yaw)` | A new state: a table of numbers, texts and true or false |
| `feel.step(s, o, c, w, dt)` | One step, changes `s`. Returns a list of what happened, the `what` of the event `moved` |

`c` is what the player wants: `x`, `z` (direction, length 0 to 1), `jump`, `dash`, `slide` (pressed), `held`, `sprint`, `crouch` (down), `look`. `w` is what the figure feels: `on` (stands), `vy`, `room` (it could stand up), `side` (wall: −1, 1, or 0 for none), `nx`, `nz` (direction away from the wall). Afterwards `s` has `vx`, `vz`, `up` (a new upward speed or nil), `g` (gravity), `low` (height of the outline) and `yaw`.

## skald/view

Cameras. Each is an object that belongs to one figure and one part of the screen.

```lua
local view = require("skald/view")
local v = view.new("top", hero, { dist = 16, pitch = 58 })
function tick(dt) v:tick(dt, input) end
```

| Kind | Options and defaults |
|---|---|
| `first` | `height` 0.93 (eyes, share of the height), `fov` 74, `rush` 5 (degrees wider at full speed), `bob` 1, `lean` 0.35 m to the side, `low` −85, `high` 85 |
| `third` | `dist` 4.2, `height` 1.45, `side` 0.35, `fov` 52, `pitch` 12, `low` −25, `high` 62, `zoom` `[2, 7]` with the wheel |
| `shoulder` | As `third` with `dist` 2.4, `side` 0.6. `aim = { dist = 1.3, fov = 38 }` while `v.aiming` |
| `top` | `dist` 17, `pitch` 60, `yaw` 0, `fov` 40, `ahead` 0.18 (how far it leans to the pointer), `turn` false (true: the player may turn it), `zoom` `[10, 26]` |
| `side` | `dist` 14, `height` 1.6, `fov` 40, `axis` `"x"`, `ahead` 2.2 m, `calm` 1.2 m that a jump may rise before the view follows |
| `over` | For games without a figure: `at`, `dist` 40, `pitch` 55, `zoom` `[8, 90]`, `speed`, `edge` 14 (points from the border where it begins to move, 0 = off), `turn` true (the player may turn it), `area` `[x, z, x2, z2]` |
| `orbit` | Around the figure or `at`: `dist` 6, `zoom` `[2, 14]`, `low` −10, `high` 80, `idle` = degrees per second when nobody touches it, `drag` `"attack"` = action that turns it while the pointer is visible |

| Member | |
|---|---|
| `v:tick(dt, input)` | |
| `v:way(x, y)` | Stick to a direction in the world, as this view sees it |
| `v.yaw`, `v.pitch`, `v.dist`, `v.fov` | |
| `v:kick(up, side)` | Recoil in degrees, which recovers |
| `v:cut()` | Jump to the new place instead of gliding there |
| `v:blend(secs)` | Glide from the present picture |
| `v:go(to, now)` | Only `over`: look at this point |
| `v.target` | A figure, or a list: the view then keeps all of them in the picture |
| `v.cam` | The camera it moves. `cam = false` in the options: it only calculates, for example `v:way` |

Walls between figure and camera bring the camera closer. In `first` the player does not see the own body, but its shadow and mirror image remain.

## skald/players

Two to four people at one screen, each with an own device.

```lua
local players = require("skald/players")
players.start({
    most = 4,
    split = true,
    make = function(p)          -- somebody pressed a button: give them a figure
        local e = world:spawn{ name = "hero" .. p.n, character = "runner", pos = spawn.best("").pos }
        return player.new(e, { kind = "third", input = p.input, cam = p.cam })
    end,
})
```

| | |
|---|---|
| `players.start{ most, least, split, gap, join, make, gone, net }` | `most` 4, `least` 1. `gone(p)` = what happens to the figure of somebody who leaves, without it the figure disappears. `join` = action that lets somebody in (`"use"`). `split = true` divides the screen, `"rows"` or `"columns"` says how. Without it all share one view |
| `net = true` | With [`skald/net`](networking.md#two-people-at-one-computer): the server makes the figures. `make(p)` runs as soon as `p.figure` is there and again for each new one, `p.who` is the player of `skald/net` |
| `players.list` | `{ n, input, cam, device, color, player }` |
| `players.join(device)`, `players.leave(p)` | Without a key press, for tests and menus of your own. `most` counts here too |
| `players.pressed("pause")` | Who has just pressed this. `menu.pause({ by = p })` then belongs to that player |
| `players.ready` | At least `least` people are there |
| `players.colors` | Four colours, `p.color` is one of them |
| `p.x, p.y, p.w, p.h` | The part of the screen, in the units of `ui` |
| `p.canvas` | In a [2D scene](2d.md#several-players-at-one-screen): `canvas` with the camera of this player |

The engine underneath:

| | |
|---|---|
| `input:apart(true)` | From now on every device can be asked for itself. `input` stays all of them together |
| `input:device("pad1")` | Everything `input` can do, for one device: `"keys"`, `"keys2"`, `"pad1"` to `"pad4"`. `connected` and `name` say what is there, `id` is what it was asked for with |
| `keys2 = ["ArrowUp"]` in [`input.toml`](settings.md#keys-inputtoml) | Keys of a second person at the same keyboard |
| `cam:split(n, { layout, gap })` | 1 to 4 pictures. `cam:split(1)` ends it |
| `cam:view(n)` | Camera of picture `n`, with the fields of `cam`. `cam` itself is the first |
| `cam:view(n):hide(e, on)` | This picture does not show the thing, only its shadow and reflection. Everything below it goes too, and with a [car](cars.md) all of its `things`: wheels, windows, wipers, driver and parts. Its lamps go on shining, and smoke, sparks and dust stay. A number from 0 to 1 instead of `true` fades it by this share, 0 = whole, 1 = gone |
| `ui:view(n)` | Its `x, y, w, h` |
| `ui:project(pos, n)`, `ui:ray(x, y, n)` | A place in the world in this picture, and back |
| `ui:panel(pos, { view = n })` | A panel in the world for one player. Without `view` all see it, and it turns to each of them |
| `require("skald/panes").all()`, `.inside(n, f)`, `.narrowest()` | The list of pictures, draw into one of them only, and the width of the narrowest one: as long may a line be that stands in all of them |
| `require("skald/panes").each(f)` | Calls `f{ n, cam, x, y, w, h }` for every picture, and what it draws stays inside. Without a split there is one, so a display written this way works in both cases |

Something between the camera and the car fades the same way. What stands in the way of one player stays whole for the others, and its shadow and its reflections stay whole for everybody. Panes of glass that fade also let more light through in this picture. A thing that is burning away with `dissolve` keeps doing only that.

```lua
local tree, share = world:find("tree"), { 0, 0, 0, 0 }
function on_tick(dt)
    for n = 1, cam.views do
        local eye = cam:view(n)
        local way = players.list[n].player.e.pos - eye.pos
        local far = vector.magnitude(way)
        local hit = world:ray(eye.pos, vector.normalize(way), far)
        local wish = if hit and hit.entity == tree then 0.8 else 0
        share[n] += math.clamp(wish - share[n], -4 * dt, 4 * dt)
        eye:hide(tree, share[n])
    end
end
```

All hear the same speakers. A sound arrives the way the player closest to it hears it, through walls and around corners, with the echo and the reverberation of the place where this player is. [`open` and `depth`](sound.md#values-of-the-game) are measured for everybody: a sound with a `when` plays as soon as it is met for one of them. If one of two players dives, everything sounds half as if under water.

Events `joined`, `gone`: the entry of the list. A bot plays several people with `return { x = 1, pad2 = { y = 1, jump = true } }`.

## skald/phase

What the game is doing just now: waiting, playing, over.

```lua
local phase = require("skald/phase")
local game = phase.new({
    ready = { secs = 3, next = "play" },
    play = { tick = function(g, dt) if done() then g:go("over", "won") end end },
    over = { start = function(g, how) … end, draw = function(g) … end },
}, "ready")
```

Each phase may have `start(g, …)`, `tick(g, dt)`, `draw(g)`, `stop(g)`, `secs` with `next`, and `still = true` (figures of players do not move). `g.name`, `g.t` (seconds in it), `g.left`, `g:go(name, …)`. Event `phase`: `name, before`.

From outside, for example in `skald eval` or in [`playtest.toml`](playtest.md#playtesttoml): `require('skald/phase').is("over")`.

## skald/score

```lua
local score = require("skald/score")
score.add("coins", 1)
score.best("lap", 61.4, "low")     -- true if that is a record. It stays stored
```

`score.get(key, who)`, `score.set(key, n, who)`, `score.add(key, n, who)`: `who` is a player or a team, without it the number belongs to all. What one player gets counts for all together too. `score.table(key)` is a list of `{ who, value }`, the highest first, with `score.table(key, "low")` the lowest. `score.record(key)`, `score.time(secs, digits)` writes `1:01.40`. `score.clock(name)` is a stopwatch: `start()`, `stop()`, `reset()`, `lap()`, `secs`, `text` (`1:01.40`). Event `score`: `key, value, change, who`.

## skald/pointer

What the mouse points at. With a gamepad the right stick moves a pointer of its own.

| | |
|---|---|
| `pointer.show(on)` | Show it. From then on the rest works |
| `pointer.x`, `pointer.y` | In the units of `ui` |
| `pointer.click` | True in the frame in which `pointer.key` (`"attack"`) was let go without drawing a frame |
| `pointer.ground(y)` | Point on a level plane at height `y`, nil above the horizon |
| `pointer.hit(max)` | What it points at, like `world:ray`. `pointer.ray()` returns start and direction |
| `pointer.over(tag, reach)` | The thing with this tag that is nearest to it on the screen, at most `reach` (60) away |
| `pointer.drag` | `x, y, x2, y2` while the player draws a frame. `pointer.frame = false` hides it |
| `pointer.box(tag)` | The things in the frame, in the moment it is let go. Otherwise nil |
| `pointer.pad` | A gamepad moves it |

## skald/grid

Games on squares: puzzles, tactics, building. Cells count from 1, x to the right, z towards the viewer.

```lua
local grid = require("skald/grid")
local g = grid.read({ "#####", "#.@.#", "#####" }, { ["#"] = "wall", ["@"] = "hero" }, { size = 1.5 })
hero.pos = g:pos(3, 2)
```

| | |
|---|---|
| `grid.new{ size, at, wide, deep }` | Empty. `size` 1 m, `at` = middle of the board, 10 by 10 |
| `grid.read(rows, key, options)` | From text, for example from a TOML file with levels |
| `g:pos(x, z)`, `g:cell(pos)` | Cell to place and back. `cell` returns `x, z` |
| `g:get(x, z)`, `g:set(x, z, what)`, `g:inside(x, z)` | `what` is anything, nil = empty |
| `g:find(what)` | List of `{ x, z, what }`, without argument every cell that is not empty |
| `g:way(from, to, free)` | Shortest way as a list of `{ x, z }`, without the start, nil if there is none. `free(x, z, what)` says where one may walk, without it every empty cell |
| `g:reach(from, steps, free)` | Every cell within so many steps as a list of `{ x, z, steps }`, the nearest first, without the start |
| `g:sees(from, to, shut)` | Nothing in the way of a straight look from one cell to the other? `shut(x, z, what)` says what is, without it every cell that is not empty. Corners do not block, and it is always the same in both directions |
| `g:mark(more)`, `g:undo()` | Remember the cells, and get them back. `undo` returns `true, more` or false |

## skald/deck

Piles of cards: draw, play, put aside. When the pile is empty, the dropped cards are shuffled into a new one.

```lua
local deck = require("skald/deck")
local d = deck.new({ "strike", "strike", "guard" })     -- shuffled
d:draw(5)
d:drop(d.hand[1])
```

The piles are lists: `d.pile`, `d.hand`, `d.dropped`, `d.out`. A card is `{ what, n }`, where `what` is yours, a name or a table, and `n` its number in this deck.

| | |
|---|---|
| `d:draw(n, most)` | Draws `n` cards, but never holds more than `most`. Returns the cards, and true if it had to shuffle |
| `d:drop(card)`, `d:drop_all()` | From wherever it is to `dropped`, or the whole hand |
| `d:away(card)` | To `out`: it does not come back |
| `d:take(card)` | Off every pile while it does its work, so that it cannot be drawn by its own effect. Then `drop` or `away` |
| `d:add(what, where)` | A new card on top of `"pile"` or of another one |
| `d:gather()` | All of them back on one shuffled pile |
| `deck.pick(list, n)`, `deck.shuffle(list)` | So many different ones out of any list, for example as a reward. `shuffle` changes the list |

## skald/hand

Cards on the screen, as a fan or side by side. It arranges them, lifts the one that is pointed at, and moves each from the pile and to where it goes when it is played. What a card looks like is up to you.

```lua
local hand = require("skald/hand")
local mine = hand.new({ face = function(card, w, h, k)
    ui:box(0, 0, w, h, { fill = { 0.1, 0.1, 0.12, 1 }, radius = 10 })
    ui:label(w / 2, 20, card.what, { align = 0.5 })
end })
function tick(dt)
    local card = mine:tick(d.hand, dt)
    if card then play(card) end
end
function draw() mine:draw(d.hand) end
```

`face` draws into a box from 0, 0 to `w`, `h`, however the card is turned at the moment. `k` goes from 0 to 1 while it is lifted. A card can be anything that is a table, the same one stays the same card.

| | |
|---|---|
| `mine:tick(list, dt)` | Returns the card that was chosen, otherwise nil: with the mouse and [`pointer.key`](#skaldpointer), or left, right and the action `use` |
| `mine:draw(list)` | What has left the list since the last frame flies away |
| `mine.aim` | The lifted card or nil |
| `mine:where(list, card)` | Point on the screen where the mouse has to be for it. For bots |

| Key of `hand.new` | Default | Meaning |
|---|---|---|
| `face` | required | `function(card, w, h, k)` |
| `x`, `y` | middle, 1130 | Middle of the hand and lower edge of the cards |
| `w`, `h` | 196, 272 | Size of a card |
| `room` | 1180 | Widest the hand may be. Beyond that the cards move together |
| `gap` | -16 | Between two cards, negative: they overlap |
| `turn` | 3.2 | Degrees from card to card, 0 = side by side |
| `big` | 1.3 | Size of the lifted card |
| `use` | `"use"` | Action that chooses besides the mouse |
| `from`, `to` | lower corners | `{ x, y }` where cards come from and go to |

## skald/beat

Anything in time with music: a clock that counts in beats, notes from text, sounds that start to the millisecond, and a judge for keys. Also good for lamps, machines and enemies that move to a beat.

```lua
local beat = require("skald/beat")
local song = beat.new({ bpm = 108, notes = beat.read("1E5 . 2E5 . | 3F5 . 4G5 .", 0.5) })
song:add(beat.read("C3 G2", 2), function(ev, delay)
    audio:play("bass", { pitch = beat.pitch(ev.word, "A2"), delay = delay })
end, 4)                                                       -- again every 4 beats
function tick()
    if input:pressed("lane2") then
        local note, how = song:hit(2)
        if note then audio:play("chime", { pitch = beat.pitch(note.word) }) end
    end
end
```

| | |
|---|---|
| `beat.read(text, step)` | List of `{ at, word, lanes }` and the length in beats. Every word lasts `step` beats, `.` is a rest, bars and line breaks only help the eye. Digits in front are lanes: `14C5` lies on 1 and 4 |
| `beat.pitch(note, base)` | For `audio:play`, if the recording has the tone `base` (`"A4"`). Notes are `C4`, `F#4`, `Bb3` |
| `beat.new{ bpm, notes, … }` | Starts at once. More keys below |
| `song.beat` | Where it is, negative while it counts in. `song:secs(at)` = seconds until that beat |
| `song:add(events, f, every)` | `f(ev, delay)` a moment before each of them. Give `delay` to `audio:play`, then it is exact at any frame rate |
| `song:hit(lane)` | The first open note on this lane, if it is near enough: `note, how, off`. `how` is 1, 2 or 3, see `windows`, `off` seconds beside it, negative = early. Otherwise nil |
| `song:ahead(beats)` | Open notes of the next beats, to draw them |
| `song:start()`, `song:stop()`, `song:close()` | From the beginning, hold, end for good |

| Key of `beat.new` | Default | Meaning |
|---|---|---|
| `bpm`, `beats` | 120, 4 | Tempo, beats per bar |
| `notes` | – | What the player has to hit |
| `lead`, `tail` | 4, 4 | Beats before the first and after the last note |
| `length` | from the notes | Beats until the end. Without notes it goes on until it is stopped |
| `windows` | `{ 0.05, 0.1, 0.15 }` | Seconds a key may be beside the note, for `how` 1, 2, 3 |
| `late` | 0 | Seconds the sound needs to the ear, for example 0.15 with wireless headphones |

Events: `"beat"` `{ n, bar }` on every beat, `"missed"` `{ note }`, `"song_over"`. All of them carry `song`. It runs in game time, so it stands still in a pause and is the same in every recording.

## skald/board

Displays that fit any game. Call them in `draw()`.

```lua
function draw()
    board.bar(me.hp / 100, { at = "bottom left", text = "Health", low = 0.3 })
    board.count(score.get("coins"), { at = "top right", icon = "star" })
end
```

| | |
|---|---|
| `board.bar(k, { text, value, color, low, w, h })` | Below `low` it turns red. What was lost stays bright for a moment |
| `board.count(n, { icon, text, size, color })` | Hops when the number changes |
| `board.hearts(n, most, { size, color })` | Halves too |
| `board.clock(secs, { low, digits, size, bare })` | Red and beating in the last `low` (10) seconds, `low = false`: never. `bare = true` shows only whole seconds: 3, 2, 1 |
| `board.cross{ spread, size, color, dot, hit }` | Crosshair. `hit = true` marks a hit |
| `board.list(rows, { title, w })` | Rows `{ name, value, mark =, color = }` |
| `board.banner(text, secs, { small, color, view })` | Large, for 2 seconds. Call it once, not in `draw` |
| `board.pop(pos, text, { color, size, secs })` | A number or word that rises from a place in the world: damage, points, what somebody gets. Call it once |
| `board.keys(rows, { secs, size, a })` | What the keys do: rows `{ action, text }`, drawn as the keys or buttons of the device in use. Gone after `secs` seconds of the scene |
| `board.press(action, text, { size, a })` | One key and what it does now, at the bottom: "E Play again" |
| `board.note(text, secs, view)` | Short message at the bottom, also once. On a split screen in every picture, or only in `view` |

All in `draw()` take `at`: `"top left"`, `"top"`, `"top right"`, `"center"`, `"bottom left"`, `"bottom"`, `"bottom right"`. Several in one corner stand below each other. `x`, `y` say the place exactly, one of them alone moves it only in that direction, `view = 2` puts it into the second picture of a split screen (without `view` it belongs to the whole screen), and `key` keeps two of the same kind apart. The font follows [`ui.toml`](texts.md#fonts), colours are in `board.style`: `color, dim, accent, bad, back`, and `empty` for lost hearts and the rest of a bar. Text and icons have a dark edge, so that they can be read on snow as well as at night: `board.style.outline = 0.07`, 0 takes it away.

```lua
board.keys({ { "move", "Walk" }, { "look", "Look around" }, { "attack", "Strike" } }, { secs = 14 })
if over then board.press("use", "Play again") end
```

Besides actions, a row knows `move` (the walking keys or the left stick), `sides` (only left and right), `look` (the mouse or the right stick) and `wheel`. A list such as `{ { "turn_left", "turn_right" }, "Turn" }` shows several keys. What has no key on the device in use is left out, and `device = p.input` asks for one player.

A story has its own display with quests and compass, [`skald/hud`](ui.md).

`board.place(o, w, h, at)` is for displays of your own: it returns `x, y` for something `w` wide and `h` high. `o` is the table with `at`, `x`, `y` and `view` as above, the last argument is the corner if `o` has no `at`. Displays in the same corner stack up by themselves.

## skald/who

Who counts as a player. [`skald/player`](#skaldplayer) enters its figures here, and parts and displays ask here. In a game without it the thing called `hero` is the player.

| | |
|---|---|
| `who.all()` | All that are there now, a list of entries `{ e, input, pane, … }` |
| `who.of(e)` | The entry of this figure or nil. Set `still = true` on it to hold its offers back, for example while someone talks |
| `who.near(pos, alive)` | The nearest entry and its distance. `alive = true`: only one that is not dead |
| `who.within(what, pos, radius)` | Things that are meant by a word and stand near: `"player"`, a tag, a name or `"any"` |
| `who.touches(e, pos, radius, half, yaw)` | Does the outline of this thing touch a ball, or a box with the half extents `half` that is turned by `yaw`? |
| `who.add(entry)`, `who.drop(entry)` | For a way to control a figure of your own. The entry needs `e`, `input` and `pane` |

## skald/carry

What a player has with them: the key for a [door](#door), what a [pickup](#pickup) gives. If the game has an [`items.toml`](quests.md#belongings), it is the bag with its limits. Without that file any name will do, and the numbers are in `store.carried`, so they are saved.

```lua
local carry = require("skald/carry")
if carry.has(hero, "iron_key") then door:open() end
```

| | |
|---|---|
| `carry.has(who, item, n)` | Whether this figure has it, `n` = 1 |
| `carry.count(who, item)` | How many |
| `carry.give(who, item, n)` | Returns how many fitted |

## For role-playing games

Bags, trade, crafting, experience and what goes with them. Each module reads one TOML file of the game and does nothing without it. How the files look and how they work together is on the page [Story](quests.md#belongings), this is the list of everything a script can call. All of them keep their state in the [saved game](saving.md) by themselves.

### skald/bag

`items.toml` says what there is, `bag.toml` how much one can carry.

```toml
# bag.toml
weight = 40             # everything together, 0 = no limit
places = 24             # different things, 0 = no limit
money = "coin"          # the item one pays with
slots = ["hand", "body"]
items = { coin = 20 }   # what is in it when a new game begins
[box.cellar]
title = "Cellar"
items = { bread = 3, rope = 1 }
when = "has('cellar_key')"
shut = "It is locked."
```

| | |
|---|---|
| `bag.give(id, n)` | Returns how many fitted, and if not all: `"stack"`, `"places"` or `"weight"` |
| `bag.take(id, n)` | All or nothing, true or false |
| `bag.has(id, n)`, `bag.count(id)` | |
| `bag.use(id)`, `bag.wear(id)`, `bag.drop(id, n)` | Use it, put it on (once more takes it off), throw it away |
| `bag.worn(slot)`, `bag.slots()` | What is worn there, all places in their order |
| `bag.stat(name)` | Sum of a value over everything that is worn |
| `bag.list(kind)` | `{ id, name, text, count, kind, worn, icon }`, by group and name |
| `bag.weight()`, `bag.limit()`, `bag.room(id)` | What it weighs, what can be carried (0 = everything), how many of these still fit |
| `bag.move(to, id, n)`, `bag.fits(add, out)` | Into another bag, returns how many. Would all this fit once `out` is gone? Both are tables `{ wood = 2 }` |
| `bag.of(name, rules)` | Another bag, such as the chest `"cellar"`, with the same functions: `bag.of("cellar"):give("rope", 1)`. A new name makes a new one, `rules` = `{ weight, places }` |
| `bag.mine`, `bag.now()` | The bag of the player at this screen, and the one that is meant at the moment |
| `bag.item(id)`, `bag.name(id)`, `bag.text(id)` | What the file says, and name and text in the present language |

`require("skald/bag/page").open()` shows the bag, `require("skald/bag/chest").open("cellar")` a chest. Events `item`, `bag`, `item_used`, `worn`, `dropped`, `box`.

### skald/craft

```toml
# recipes.toml
[torch]
needs = { wood = 1, tar = 1 }
gives = { torch = 2 }       # without it: one of what the recipe is called
[blade]
needs = { iron = 3 }
tools = ["hammer"]          # has to be there, is not used up
at = "forge"                # only at this workbench
secs = 4
```

| | |
|---|---|
| `craft.make(id, n)` | True, or false and why not |
| `craft.can(id, n, at)` | Would it work? True, or false and one of `"at"`, `"when"`, `"tools"`, `"needs"`, `"stack"`, `"places"`, `"weight"` |
| `craft.most(id)` | How often what one has is enough, at most 99 |
| `craft.list(at)` | What can be made here: `{ id, name, item, group, secs, count, can, why }` |
| `craft.learn(id)`, `craft.knows(id)` | For recipes with `secret = true` |
| `craft.reason(id, why)` | The word from `can` as a sentence for the player |
| `craft.recipe(id)`, `craft.first(id)` | What the file says, and the thing that stands for the recipe |

`require("skald/craft/page").open("forge")` shows the workbench. Events `crafted`, `recipe`.

### skald/shop

```toml
# shops/mara.toml
title = "Mara"
sells = 1.0             # share of the value that she asks for
buys = 0.4              # and that she pays, 0 = she buys nothing
kinds = ["supplies"]    # she only buys these, empty = everything
purse = 60              # her money. Without it there is always enough
restock = 900           # seconds of play until everything is back, 0 = never
[[stock]]
item = "bread"
[[stock]]
item = "rope"
count = 2               # without it they never run out
price = 12              # instead of `value` in items.toml
when = "level() >= 3"
```

| | |
|---|---|
| `shop.open(id)` | Shows the trader |
| `shop.buy(id, item, n)`, `shop.sell(id, item, n)` | True, or false and why not: `"gone"`, `"money"`, `"kind"`, `"needs"`, `"purse"` or what the bag says |
| `shop.price(id, item)`, `shop.pays(id, item)` | What one costs, and what the trader gives for one. `pays` is never more than `price`, and nil for what this trader does not want |
| `shop.stock(id)` | `{ id, name, count, price, kind, icon }`, `count` is nil if they never run out |
| `shop.money(id)`, `shop.desc(id)` | The item one pays with here, what the file says |

Event `traded`: `shop, item, count, money`. `count` is negative when the player sells.

### skald/level, skald/skills, skald/status

| | |
|---|---|
| `level.gain(n)` | Experience. Each new level gives the points and gifts of `experience.toml`, and shows it |
| `level.now()`, `level.xp()`, `level.share()`, `level.cost(n)` | The level, experience since then and what is needed, the same as 0 to 1, what the step from level `n` costs |
| `level.gift(at)` | The sentence that belongs to a level |
| `level.shown = true` | The bar at the bottom stays. Otherwise it appears for 4 seconds when something is added |
| `skills.points(add)` | Points that are left, and add some |
| `skills.can(id)`, `skills.learn(id)` | True, or false and `"points"`, `"skill"`, `"level"` or `"full"` |
| `skills.level(id)`, `skills.stat(name)`, `skills.name(id)`, `skills.list()` | |
| `skills.reset()` | Forget all, the points come back |
| `status.show(e)` | The figure whose [states](abilities.md#buffs) are shown and kept |
| `status.add(name, secs, e, stacks)`, `status.cure(what, e)`, `status.has(what, e)` | Poison it, cure it. `what` is a name or a tag. Without `e` it is the figure of `show` |
| `status.stat(name, base, e)`, `status.list(e)` | A value with all that works at the moment, and everything as `{ id, name, icon, bad, left, share, stacks }` |

| Key of `experience.toml` | Default | |
|---|---|---|
| `first` | 100 | Experience up to level 2 |
| `grow` | 1.25 | Each further level costs so many times more |
| `most` | 50 | Highest level |
| `points` | 1 | Points for skills with each level |
| `[[gift]]` | – | `level`, `text`, `run`: what a level brings |

`require("skald/skills/page").open()` shows the skills as a tree. Events `xp`, `level`, `skill`, `skill_points`.

### skald/map, skald/hints, skald/feats, skald/codex, skald/quick

| | |
|---|---|
| `map.open()`, `map.mini.on = true` | The map of the scene from `maps/<scene>.toml`, large or small in the corner. `map.mini` also has `size` 210, `span` 70 and `corner` `"top right"` |
| `map.reveal(pos, metres)`, `map.explored()`, `map.known(pos)` | Lift the fog around a place, without arguments everywhere; how much has been seen, 0 to 1; is this place known? |
| `map.discover(id)`, `map.discovered(id)`, `map.places()` | Places: `{ id, name, text, pos, icon }` |
| `map.mark(pos)` | Waypoint, also on the compass. nil takes it away |
| `map.has()`, `map.title()`, `map.uv(pos)`, `map.pos(u, v)` | Is there a map, its title, a place as a share of the picture and back |
| `map.redraw()` | Paint it again after the scene has changed |
| `hints.show(id)`, `hints.done(id)`, `hints.known(id)`, `hints.shown()`, `hints.forget()` | Hints that teach the game, from `hints.toml`. What somebody has learned once does not come back, not even in a new game |
| `feats.give(id)`, `feats.has(id)`, `feats.count(id)`, `feats.name(id)`, `feats.list()`, `feats.total()`, `feats.forget()` | Achievements from `feats.toml`. They stay in the profile of the player, not in the saved game |
| `codex.learn(id)`, `codex.knows(id)`, `codex.read(id)`, `codex.list()` | Entries of `codex/` |
| `quick.start("quick")` | Hold the key and choose one of eight things with the mouse or a stick, time runs at 0.15 meanwhile. Needs an action of this name in [`input.toml`](settings.md#keys-inputtoml) |
| `quick.put(i, id)`, `quick.list()`, `quick.has(id)`, `quick.open` | Its places. Empty ones fill with what one has |

Events `place`, `waypoint`, `hint`, `feat`, `codex`, `quick`.

### skald/act, skald/goods, skald/whose

Everything a player does with goods goes through one door, `act.ask`. Alone it happens at once. In a network game the client asks the server with it, and the server checks and answers.

| | |
|---|---|
| `act.ask(name, a, b, n)` | `act.ask("buy", "mara", "rope", 2)`. The names are `use, wear, drop, move, craft, buy, sell, learn`. False and a reason if it does not work, and the event `refused` |
| `act.add(name, f)` | An action of your own `f(text, text, number)` that works in a network game too |
| `act.open(kind, id, e, pos)` | Open a page for whoever this figure belongs to: `"box"`, `"shop"` or `"craft"` |
| `act.why(word)` | The sentence for a reason |
| `goods.start()` | Once at the start of a network game, with `with = ["goods"]` in `net.toml`. Then the server keeps the bag, the skills, the level and the recipes of every player |
| `goods.key(p)`, `goods.reach` | The name under which the server keeps player `p`; from how far away a chest can be used, 6 m |
| `whose.as(name, f, …)` | Run `f` for this player: `whose.as(goods.key(p), bag.give, "wood", 3)` |
| `whose.of(e)`, `whose.figure(name)` | From the figure to the name and back |
| `whose.shared()` | Whether a server keeps the goods. A page must not stop the time then |

Alone there is one name, the empty one, and none of this has to be mentioned.

### skald/hud, skald/journal

| | |
|---|---|
| `hud.show` | `{ objective, toasts, compass, markers, hint }`, each true. Set one to false to switch it off |
| `hud.mark(name, { pos, icon, color, name })` | A marker of your own on compass and screen. `pos` is a place or a thing, nil instead of the table removes it |
| `hud.hint(action, text)` | "E Talk to Mara" at the bottom, as long as it is called every frame |
| `hud.toast(kind, text)` | A message that goes by itself. `kind` is the line above it: `new`, `done` or `failed` for a quest, `item`, `codex`, `recipe`, `place` |
| `journal.open(page)`, `journal.close()`, `journal.shown()` | Pages `quests, bag, craft, skills, map, codex, feats, history`. Only those appear for which the game has something |
| `journal.tabs`, `journal.pages` | Add a page: `table.insert(journal.tabs, { "herbs", function() return "Herbs" end })` and `function journal.pages.herbs() return tree end`, with a tree of [`skald/ui`](ui.md#blocks) |

## Small helpers

| Module | |
|---|---|
| `skald/motion` | Values that move for displays, in real time. `spring(key, target, rate, from)` comes closer to `target` whenever it is asked (`rate` 14), `ease(key, secs, delay)` runs from 0 to 1 in `secs` (0.3), `age(key)` is the seconds since it was first asked for, `mix(a, b, k)` mixes numbers or lists, `forget(key)` begins anew |
| `skald/logic` | Conditions and commands written as text, as in dialogues and quests. `check(text)`, `value(text)`, `run(text)`, and `add(name, f)` makes a function of yours known to all these texts. A package announces its own in a file, see [Words for texts](packages.md#words-for-texts) |
| `skald/glyphs` | [Key symbols](settings.md#key-symbols) |
| `skald/sheet` | Reads a table from a file over default values. `fill(raw, defaults, at, bad, choice)` returns the whole table and calls `bad(text)` for every unknown key, wrong type and word that `choice` does not list. A default `NONE` may be missing, `ANY` takes everything |

```lua
-- scripts/start.luau: a price tag that slides in while somebody stands at the stall
local motion = require("skald/motion")
local hero, stall = world:find("hero"), world:find("stall")
function draw()
    local k = motion.spring("tag", if dist(hero.pos, stall.pos) < 3 then 1 else 0, 12, 0)
    if k > 0.01 then ui:label(ui.width - 260 * k, 200, "Bread  4", { size = 26, alpha = k }) end
end
```

## How to check it

```console
$ skald check                                   # wrong names and keys in every scene
$ skald component list                          # everything a thing can have
$ skald eval "world:find('gate'):get('door'):set(true)"
$ skald describe                                # what stands where, in words
```

| What you see | Why | What to do |
|---|---|---|
| `door has no key 'speed'. Its keys: …` | A key with a wrong name | Take one of the list |
| `there is no component 'dor', did you mean 'door'?` | It is called something else, or your file is not in `scripts/components/` | Compare the names |
| `needs = "plate", but nothing in this scene is called that` | `needs` wants the `name` of the switch, not its model | Give the switch a `name` |
| The door does not open for the player | It has `needs`, and one switch is off. Or `key`, and the bag is empty | `skald eval "return world:find('plate'):get('switch').on"` |
| Nobody can use or collect anything | No player. Without `skald/player` the figure has to be called `hero` | `player.new(…)`, or give it the name |
| A character falls through the platform of a `mover` | The thing has no `collider` | Add one |
| `skald/move needs a character, and 'hero' is none` | `player.new` or `move.new` got a thing without a skeleton | An object with `character = "…"` and the file `characters/….toml`, see [Your first character](first-character.md) |
| `players.start was already called in this scene` | It stands in `tick` | Once, at the top of the file |
| `spawn.best: no entity in this scene has parts.spawn` | There is no place to begin | `spawn = {}` on an object |

## What it costs

Parts run in Luau, each one that has something to do every frame. A door that stands still, a switch or a pickup does little. If hundreds of things only turn and float, let a [prefab with a shader](shaders.md) or an [effect](effects.md) do it, and use `spin` for the few that matter. [`skald perf scripts`](performance.md) shows how much the parts take.

## See also

- [Cookbook](cookbook.md): short finished answers that use these modules
- [Scripting](scripting.md): what the engine itself offers a script
- [Kinds of games](kinds-of-games.md): which modules a new game of each kind begins with
