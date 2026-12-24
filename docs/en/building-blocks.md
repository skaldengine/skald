# Building blocks

Most games need the same twenty things: a figure that moves, a camera, doors, coins, checkpoints, a countdown, a score. They are part of the engine, small, and independent of each other. Take one, take ten, or write your own beside them.

There are two sorts:

- **Parts** hang on a thing in the scene and are written in TOML: `parts.door = { move = [0, 3, 0] }`. No script is needed.
- **Modules** are called from a script: `local view = require("skald/view")`.

Nothing here costs anything in a scene that does not use it. Which blocks a kind of game wants is on the page [Which kind of game](kinds-of-games.md). Those for racing, from the workshop to the championship, are in [A racing game](racing-game.md).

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
| [`clip`](#clip) | moves as it was animated in Blender or another program |
| [`mind`](#mind) | thinks for itself: guard, archer, pack, trader, or a file from `minds/` |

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
| `parts.on(name)`, `parts.signal(name, on)` | Is this switch or trigger on? And a signal of your own: every `needs = ["name"]` listens to it like to a switch |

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
| `sound` | `""` | Played when it changes |
| `sends` | `""` | Name of an event for the script |

`switch.on`, `switch:set(on)`. Event `switched`: `who, on, by, name`. `parts.on("plate")` asks by name.

### use

| Key | Default | |
|---|---|---|
| `text` | `"Use"` | Beside the key symbol |
| `reach` | 1.9 | Distance in metres |
| `hold` | 0 | The key has to be held for so many seconds |
| `offset` | `[0, 0, 0]` | Where the symbol stands |
| `sends` | `""` | Name of an event for the script |
| `once` | false | |

One thing at a time offers itself: the nearest one the player looks at. Scripts add a function: `parts.add(e, "use", { text = "Talk", run = function(who) … end })`. With `free = function(who) … end` it only offers itself while that returns true. Event `used`: `who, by`.

In a [2D scene](2d.md) it works the same way, and so does everything that brings a `use` along, such as `offer`. The player is the entity called `hero`, and a figure of `skald/topdown` has to look at the thing. `require("skald/who").of(hero).still = true` holds all offers back, for example while someone talks. `offset` moves only the symbol there, `reach` counts from the foot of the thing: `offset = [0, 2, 0]` puts it above a head.

### trigger

| Key | Default | |
|---|---|---|
| `size` | `[1, 1, 1]` | Half extents of the box, turned with the thing |
| `radius` | 0 | A ball in place of the box |
| `who` | `"player"` | `"player"`, a tag, a name, or `"any"` |
| `once` | false | |
| `sends` | `""` | Name of an event: `on("boss_wakes", function(ev) … end)` |

`trigger.on`, `trigger.inside` (list). Events `entered`, `left`: `who, by, name`, where `who` is the trigger and `by` who came or went.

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

Event `picked`: `who, by, name`.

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
| `health.heal(e, amount)`, `health.kill(e, by, kind)`, `health.reset(e)` | |
| `health.near(pos, radius, amount, { by, kind, push })` | Explosion: full in the middle, nothing at the edge, walls protect |
| `health.before(f)` | `f(hit)` may change `hit.amount` before it counts, or set it to 0: armour, zones, difficulty |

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

`parts.checkpoint = { radius = 2 }` remembers the place for the player who touches it. `glow = [0, 3]` shows it, `sound` is played, `offset` says where one comes back relative to it. `order = 3`: whoever has touched a higher one keeps that. `save = true` also [saves](saving.md).

`parts.spawn = { team = "red" }` is a place to begin, looking where the thing looks.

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
| `start` | 0 | Head start in seconds |
| `face` | false | Looks where it goes |

Characters on it ride along.

### spin and bounce

`parts.spin = { speed = 90, float = 0.1, every = 3 }`: degrees per second, height of the floating in metres, seconds for one up and down. `parts.bounce = { up = 11, push = [0, 0, 0], reach = 0.8 }`: upward speed in m/s. With `sound` it is heard. Event `bounced`: `who, by`.

### clip

Plays an animation of a thing without a skeleton. [`skald import --scene`](importing.md#things-that-move) writes the file and gives the part to everything that moves.

```toml
[[entity]]
name = "house_door"
model = "house_door"
pos = [2, 0, 5]
collider = { shape = "mesh" }
parts.clip = { file = "clips/house", play = "once", use = "Open" }
```

| Key | Default | |
|---|---|---|
| `file` | `""` | File of the game without `.toml`. Needed for everything but characters |
| `track` | `""` | Which thing of the file it moves like. Empty = its own name |
| `clip` | `""` | Which animation, if there are several for this thing. Empty = the first |
| `play` | `"loop"` | `"loop"`: round and round while it is on. `"once"`: forward to the end while it is on, back to the beginning when it is off |
| `speed` | 1 | |
| `start` | 0 | Head start in seconds |
| `use` | `""` | A text such as `"Open"`: the player turns it on and off |
| `near` | 0 | On while a player is this close |
| `needs` | `[]` | On while these switches, triggers or doors are on. `any = true`: one is enough |
| `wait` | false | Only a script turns it on |

Without `use`, `near`, `needs` and `wait` it is on from the start. `clip:set(on)`, `clip:toggle()`, `clip:play(name)` starts from the beginning, `clip.on`, `clip.t` (seconds). Event `clip_done`: `who, clip, on`, at either end of `"once"`.

A [character](own-characters.md) needs no file: `parts.clip = { clip = "wave" }` plays an animation from its `anims/`. One that repeats goes on, any other stays at its end.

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

`parts.mind = { is = "guard", team = "fort", route = [[0, 0, 4], [6, 0, 4]], set = { attacks = [ … ] } }` gives a character a head of its own. `is` is an archetype or a file `minds/<name>.toml`, see [Characters that think](ai.md#behaviour-as-a-text-file). The scene needs a `[nav]` table. Other keys: `squad`, `hp`, `post`, `yaw`, `home`. From a script, `require("skald/ai").of(e)` is the mind from the first frame on.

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

`player.list` holds all of them, `player.of(e)` finds one, `player.near(pos)` the nearest. Parts that say "player" mean these.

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
| `m.state` | `"ground"`, `"air"`, `"crouch"`, `"slide"`, `"wall"`, `"dash"` |
| `m.side` | At a wall: −1 = left, 1 = right |

Clips of the figure named `jump`, `dash`, `land` are played once, `air`, `crouch`, `slide`, `wall` as long as it is in that state. All are optional. For jumps and landings without a clip the engine finds the pose itself.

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
| `cam:view(n):hide(e, on)` | This picture does not show the thing, only its shadow and reflection. What is attached to it goes too |
| `ui:view(n)` | Its `x, y, w, h` |
| `ui:project(pos, n)`, `ui:ray(x, y, n)` | A place in the world in this picture, and back |
| `ui:panel(pos, { view = n })` | A panel in the world for one player. Without `view` all see it, and it turns to each of them |
| `require("skald/panes").each(f)` | Calls `f{ n, cam, x, y, w, h }` for every picture, and what it draws stays inside. Without a split there is one, so a display written this way works in both cases |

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

All in `draw()` take `at`: `"top left"`, `"top"`, `"top right"`, `"center"`, `"bottom left"`, `"bottom"`, `"bottom right"`. Several in one corner stand below each other. `x`, `y` say the place exactly, one of them alone moves it only in that direction, `view = 2` puts it into the second picture of a split screen (without `view` it belongs to the whole screen), and `key` keeps two of the same kind apart. The font follows [`ui.toml`](texts.md#fonts), colours are in `board.style`: `color, dim, accent, bad, back`.

```lua
board.keys({ { "move", "Walk" }, { "look", "Look around" }, { "attack", "Strike" } }, { secs = 14 })
if over then board.press("use", "Play again") end
```

Besides actions, a row knows `move` (the walking keys or the left stick), `sides` (only left and right), `look` (the mouse or the right stick) and `wheel`. A list such as `{ { "turn_left", "turn_right" }, "Turn" }` shows several keys. What has no key on the device in use is left out, and `device = p.input` asks for one player.

A story has its own display with quests and compass, [`skald/hud`](ui.md).
