# Building blocks

Most games need the same twenty things: a figure that moves, a camera, doors, coins, checkpoints, a countdown, a score. They are part of the engine, small, and independent of each other. Take one, take ten, or write your own beside them.

There are two sorts:

- **Parts** hang on a thing in the scene and are written in TOML: `parts.door = { move = [0, 3, 0] }`. No script is needed.
- **Modules** are called from a script: `local view = require("skald/view")`.

Nothing here costs anything in a scene that does not use it. Which blocks a kind of game wants is on the page [Which kind of game](kinds-of-games.md).

## Parts

```toml
[[entity]]
name = "plate"
model = "plate"
pos = [0, 0, 4]
parts.switch = { by = "weight" }

[[entity]]
name = "gate"
model = "gate"
collider = { shape = "mesh" }
parts.door = { move = [0, 3, 0], secs = 1.2, needs = ["plate"] }
```

Whoever stands on the plate opens the gate. A thing can have several parts, one of each kind. An unknown part or key is an error with the name of the thing.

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

### In scripts

```lua
local parts = require("skald/parts")
local door = parts.of(world:find("gate"), "door")
door:open()
parts.add(world:spawn{ model = "coin", pos = p }, "pickup", { score = "coins" })
```

| | |
|---|---|
| `parts.of(e, name)` | The part, or nil. `e` may also be a name |
| `parts.add(e, name, options)` | Give a thing a part. Returns it |
| `parts.remove(e, name)` | |
| `parts.all(name)` | Every part of this kind in the scene |
| `parts.kinds()` | Names of all kinds there are |

`e.parts` is what the scene file says, as a table. With `world:spawn{ parts = { … } }` a new thing has its parts at once.

### A part of your own

`scripts/parts/<name>.luau` makes `parts.<name>` work in every scene:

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

| Member | |
|---|---|
| `keys` | Options with their defaults. Their type is the type that is allowed. `parts.need("vector")` in place of a default makes a key required: `"number"`, `"string"`, `"boolean"`, `"vector"`, `"list"`, `"table"`, `"any"` |
| `new(e, o)` | Called once, returns a table or nil |
| `tick(self, dt)`, `draw(self)` | Optional, every frame |
| `removed(self)` | The thing or the part is gone |
| `state(self)`, `restore(self, v)` | Optional: what a [saved game](saving.md) should remember, anything JSON can express |

Packages bring parts in the same way, see [Packages](packages.md).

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
| `key` | `""` | Item from [`skald/bag`](quests.md) that `use` asks for. `locked` = text shown without it |
| `near` | 0 | Opens by itself when a player is this close |
| `auto` | 0 | Closes after so many seconds |
| `sound` | `""` | Played when it starts to move |

`door:open()`, `door:close()`, `door:toggle()`, `door.on` (wants to be open), `door.k` (0 closed, 1 open), `door.locked`. Event `door_moved`: `who, on`.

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
| `sends` | `""` | Name of an event for the script |

`switch.on`, `switch:set(on)`. Event `switched`: `who, on, by`. `parts.on("plate")` asks by name.

### use

| Key | Default | |
|---|---|---|
| `text` | `"Use"` | Beside the key symbol |
| `reach` | 1.9 | Distance in metres |
| `hold` | 0 | The key has to be held for so many seconds |
| `offset` | `[0, 0, 0]` | Where the symbol stands |
| `sends` | `""` | Name of an event for the script |
| `once` | false | |

One thing at a time offers itself: the nearest one the player looks at. Scripts add a function: `parts.add(e, "use", { text = "Talk", run = function(who) … end })`. Event `used`: `who, by`.

### trigger

| Key | Default | |
|---|---|---|
| `size` | `[1, 1, 1]` | Half extents of the box, turned with the thing |
| `radius` | 0 | A ball in place of the box |
| `who` | `"player"` | `"player"`, a tag, a name, or `"any"` |
| `once` | false | |
| `sends` | `""` | Name of an event: `on("boss_wakes", function(ev) … end)` |

`trigger.on`, `trigger.inside` (list). Events `entered`, `left`: `who, by`.

A trigger needs no model: an entity with `parts` alone is fine.

### pickup

| Key | Default | |
|---|---|---|
| `score` | `""` | Counter in [`skald/score`](#skaldscore) that goes up. `worth` = by how much, 1 |
| `item` | `""` | Item for [`skald/bag`](quests.md). `count` = 1 |
| `heal` | 0 | Health it gives back. It stays where it is while nobody needs it |
| `reach` | 0.9 | |
| `pull` | 0 | Flies to a player who is this close |
| `back` | 0 | Comes back after so many seconds, 0 = never |
| `spin`, `float` | 90, 0.08 | Degrees per second, metres up and down |
| `sound`, `color` | `""`, gold | Sound, and colour of the sparks |

Event `picked`: `who, by`.

### health

| Key | Default | |
|---|---|---|
| `hp` | 100 | |
| `shield` | 0 | Taken first. `regen`: per second, `after`: seconds without a hit until it begins. Regenerates the shield, without one the health |
| `team` | `""` | Members of a team do not hurt each other |
| `safe` | 0 | Seconds nothing can hurt it after a hit |
| `gone` | −1 | Seconds after death until the thing disappears, −1 = never |

```lua
local health = require("skald/health")
health.hurt(e, 25, { by = me, pos = hit.pos, dir = dir, kind = "bullet" })
on("died", function(ev) print(ev.who.name, "was beaten by", ev.by) end)
```

| | |
|---|---|
| `health.of(e)` | `hp, max, shield, team, dead, k` (0 to 1), nil without health |
| `health.hurt(e, amount, { by, pos, dir, kind, push })` | Returns what got through. Fighters of [`skald/combat`](scripting.md#skaldcombat) are hurt through their own rules |
| `health.heal(e, amount)`, `health.kill(e, by)`, `health.reset(e)` | |
| `health.near(pos, radius, amount, { by, kind, push })` | Explosion: full in the middle, nothing at the edge, walls protect |
| `health.before(f)` | `f(hit)` may change `hit.amount` before it counts, or set it to 0: armour, zones, difficulty |

Events `hurt` (`who, by, amount, pos, dir, kind`), `healed` (`who, amount`), `died` (`who, by, kind`).

### hurt

| Key | Default | |
|---|---|---|
| `amount` | 10 | Per touch, or per second with `steady = true` |
| `size`, `radius` | as `trigger` | |
| `who` | `"any"` | |
| `push` | 0 | Throws back, m/s |
| `needs` | `[]` | Only while these switches are on |
| `beat` | – | `[on, off, start]` in seconds: spikes that come and go. `move` = where the thing is while it is off |

### checkpoint and spawn

`parts.checkpoint = { radius = 2 }` remembers the place for the player who touches it. `glow = [0, 3]` shows it. `parts.spawn = { team = "red" }` is a place to begin, looking where the thing looks.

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
| `spawn.wave{ what, count, every, at, radius, together }` | Bring in many. `what` = keys for `world:spawn` or a function that returns an entity. `at` = tag of the places or a point. Returns a wave: `alive`, `left`, `done`, `list` |

Event `checkpoint`: `who, by`.

### mover

| Key | Default | |
|---|---|---|
| `path` | required | Points relative to where the thing stands: `[[0, 0, 0], [4, 0, 0], [4, 3, 0]]` |
| `speed` | 2 | m/s. Or `secs` for the whole way |
| `wait` | 1 | Seconds at each point |
| `loop` | false | From the last point straight to the first. Otherwise there and back |
| `soft` | true | Starts and stops gently |
| `needs` | `[]` | Only runs while these switches are on |
| `start` | 0 | Head start in seconds |
| `face` | false | Looks where it goes |

Characters on it ride along.

### spin and bounce

`parts.spin = { speed = 90, float = 0.1, every = 3 }`: degrees per second, height of the floating in metres, seconds for one up and down. `parts.bounce = { up = 11, push = [0, 0, 0], reach = 0.8 }`: upward speed in m/s.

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

Fields `me.e`, `me.move`, `me.view`, `me.input`, `me.active` (false = stands still, for menus and scenes). `player.list` holds all of them, `player.of(e)` finds one, `player.near(pos)` the nearest. Parts that say "player" mean these.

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
| `m:push(v)` | Throw the figure: explosions, springs, blows |
| `m.state` | `"ground"`, `"air"`, `"crouch"`, `"slide"`, `"wall"`, `"dash"` |
| `m.side` | At a wall: −1 = left, 1 = right |

Event `moved`: `who, what, speed`, with `what` one of `jump`, `land`, `slide`, `wall`, `dash`, `crouch`, `stand`.

For climbing, ropes and swimming put [`skald/traverse`](traversal.md) in its place.

## skald/view

Cameras. Each is an object that belongs to one figure and one part of the screen.

```lua
local view = require("skald/view")
local v = view.new("top", hero, { dist = 16, pitch = 58 })
function tick(dt) v:tick(dt, input) end
```

| Kind | Options and defaults |
|---|---|
| `first` | `height` 0.93 (eyes, share of the height), `fov` 74, `bob` 1, `lean` 0.35 m to the side, `low` −85, `high` 85 |
| `third` | `dist` 4.2, `height` 1.45, `side` 0.35, `fov` 52, `pitch` 12, `low` −25, `high` 62, `zoom` `[2, 7]` with the wheel |
| `shoulder` | As `third` with `dist` 2.4, `side` 0.6. `aim = { dist = 1.3, fov = 38 }` while `v.aiming` |
| `top` | `dist` 17, `pitch` 60, `yaw` 0, `fov` 40, `ahead` 0.18 (how far it leans to the pointer), `turn` false (true: the player may turn it), `zoom` `[10, 26]` |
| `side` | `dist` 14, `height` 1.6, `fov` 40, `axis` `"x"`, `ahead` 2.2 m, `calm` 1.2 m that a jump may rise before the view follows |
| `over` | For games without a figure: `at`, `dist` 40, `pitch` 55, `zoom` `[8, 90]`, `speed`, `edge` 14 (points from the border where it begins to move, 0 = off), `area` `[x, z, x2, z2]` |
| `orbit` | Around `at`: `dist` 6, `zoom`, `low`, `high`, `idle` = degrees per second when nobody touches it |

| Member | |
|---|---|
| `v:tick(dt, input)` | |
| `v:way(x, y)` | Stick to a direction in the world, as this view sees it |
| `v.yaw`, `v.pitch`, `v.dist`, `v.fov` | |
| `v:kick(up, side)` | Recoil in degrees, which recovers |
| `v:cut()` | Jump to the new place instead of gliding there |
| `v:blend(secs)` | Glide from the present picture |
| `v.target` | A figure, or a list: the view then keeps all of them in the picture |
| `v.cam` | The camera it moves |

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
| `players.start{ most, least, split, join, make, gone }` | `join` = action that lets somebody in (`"use"`). `split = true` divides the screen, `"rows"` or `"columns"` says how. Without it all share one view |
| `players.list` | `{ n, input, cam, device, color, player }` |
| `players.leave(p)` | |
| `p.x, p.y, p.w, p.h` | The part of the screen, in the units of `ui` |

The engine underneath:

| | |
|---|---|
| `input:apart(true)` | From now on every device can be asked for itself. `input` stays all of them together |
| `input:device("pad1")` | Everything `input` can do, for one device: `"keys"`, `"keys2"`, `"pad1"` to `"pad4"`. `connected` and `name` say what is there |
| `keys2 = ["ArrowUp"]` in [`input.toml`](settings.md#keys-inputtoml) | Keys of a second person at the same keyboard |
| `cam:split(n, { layout, gap })` | 1 to 4 pictures. `cam:split(1)` ends it |
| `cam:view(n)` | Camera of picture `n`, with the fields of `cam`. `cam` itself is the first |
| `ui:view(n)` | Its `x, y, w, h` |
| `ui:project(pos, n)` | |

A bot plays several people with `return { x = 1, pad2 = { y = 1, jump = true } }`.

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

## skald/score

```lua
local score = require("skald/score")
score.add("coins", 1)
score.best("lap", 61.4, "low")     -- true if that is a record. It stays stored
```

`score.get(key, who)`, `score.set(key, n, who)`, `score.add(key, n, who)`: `who` is a player or a team, without it the number belongs to all. `score.table(key)` is sorted. `score.record(key)`. `score.clock(name)` is a stopwatch: `start()`, `stop()`, `reset()`, `lap()`, `secs`, `text` (`1:01.40`). Event `score`: `key, value, change, who`.

## skald/pointer

What the mouse points at, or the stick of a gamepad.

`pointer.show(true)`, `pointer.x`, `pointer.y`, `pointer.ray()` (from, direction), `pointer.hit(max)` like `world:ray`, `pointer.ground(y)` (point on a level plane), `pointer.over(tag, reach)` (the thing nearest to it), `pointer.drag` (`x, y, x2, y2` while a frame is drawn), `pointer.box(tag)` (things in the frame when it is let go).

## skald/grid

Games on squares: puzzles, tactics, building.

`grid.new{ size = 1, at = v3(), wide = 10, deep = 10 }` or `grid.read(rows, { ["#"] = "wall" })`. `g:pos(x, z)`, `g:cell(pos)`, `g:get(x, z)`, `g:set(x, z, what)`, `g:inside(x, z)`, `g:find(what)`, `g:way(from, to, free)` (shortest way), `g:mark()` and `g:undo()`.

## skald/board

Displays that fit any game: `board.bar`, `board.count`, `board.hearts`, `board.clock`, `board.cross` (crosshair), `board.banner(text, secs)`, `board.note(text)`, `board.list(rows)`. Colours and font follow `ui.toml` and `board.style`.
