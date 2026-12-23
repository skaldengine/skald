# Characters that think

Characters find their way, notice things, and decide what to do. Three layers, each usable without the next:

| Layer | What it does | Where |
|---|---|---|
| Ways | A navigation mesh from terrain and colliders, `e:go_to(goal)` | [`[nav]`](#nav-in-the-scene-file), [`nav`](#nav-in-scripts) |
| Senses | Sight, hearing, memory: who knows what about whom | [`e:senses`](#senses) |
| Behaviour | Guard, fighter, archer, beast, civilian, or your own | [`skald/ai`](#behaviour-skaldai) |

A scene without a `[nav]` table has none of this and pays nothing.

```toml
# scenes/yard.toml
[nav]
```
```lua
-- scripts/yard.luau
local ai = require("skald/ai")
local combat = require("skald/combat")

function start()
    combat.fighter(world:find("hero"), { hp = 100, team = "thief" })
    world:find("hero"):profile({ team = "thief" })
    ai.guard(world:find("guard"), {
        team = "fort",
        hp = 60,
        squad = "yard",
        route = { v3(-8, 0, 4), v3(6, 0, 4), v3(6, 0, -9) },
        attacks = { { clip = "stab", damage = 14, poise = 10, reach = { 0.8, 2.4 }, turn = 300 } },
    })
end

function tick(dt)
    ai.update(dt)
end
```

The guard walks the round, looks around, hears the hero, goes and looks, calls the others, fights, loses the hero, searches and gives up.

## Asking why

```sh
skald ai                      # everybody: level, what they do, why
skald ai who guard            # all options with score and reason, and the last decisions
skald ai show paths,senses    # draw it into the picture. Also: mesh, places, all, off
skald ai mesh                 # size of the mesh, build time, tiles from the cache
```

`skald ai who` answers with the options as they were rated the last time, for example `strike 0: waits for a turn` or `circle 0.5: waits for an opening`. The reasons are the second value that `want` returns, so your own options explain themselves too.

| Colour in the picture | Meaning |
|---|---|
| red lines on the ground | Edge of the mesh, nobody gets past it |
| blue, turquoise, purple, orange, yellow | Mesh on ground, shallow and deep water, own zones, doorways |
| orange arcs | Jumps |
| green, red with a post at the goal | Ways, and ways that lead nowhere |
| fans from green to red | Field of view, by how sure they are |
| lines to a person | What they know about it: red while they see it, orange afterwards |
| purple posts | Noises |
| posts from green to red | The last `nav:seek`, good to bad |

## `[nav]` in the scene file

The mesh is built when the scene is prepared, on all cores, and kept in `cache/cooked`. A tile whose terrain and colliders did not change is read from there. In a finished game the mesh is already in the packs.

| Key | Default | Meaning |
|---|---|---|
| `area` | around everything fixed | `[x, z, x, z]`, the rectangle that gets a mesh |
| `margin` | 8 | Border around everything fixed if `area` is missing |
| `cell` | 0.16 | Precision in metres. Smaller takes longer to build. |
| `ignore` | `[]` | Names, models or tags of fixed things that are in nobody's way |
| `sun` | 1 | How much sun or moonlight counts when somebody is looked for. Pictures show the moon far brighter than it is: 0.2 to 0.3 makes a night one can hide in. |

`skald check` reports doors without an entity and spots and links that are not on the mesh.

While the game runs, the mesh follows the world: a fixed collider that moves, breaks, appears or disappears, and zones that come and go, rebuild the tiles they touch in the background. Loose bodies and characters do not change the mesh, characters walk around them.

### `[[nav.agent]]`: sizes

Without any there is one, `human`. Each further one costs its own mesh. A character uses the smallest one it fits into.

| Key | Default | Meaning |
|---|---|---|
| `name` | `"human"` | |
| `radius`, `height` | 0.35, 1.85 | |
| `step` | 0.35 | Highest step |
| `slope` | 46 | Steepest ground in degrees |
| `drop` | 0 | Jumps down from this height |
| `leap` | 0 | Jumps across gaps of this width, measured from where it can stand to where it can stand |
| `climb` | 0 | Pulls itself up onto ledges of this height |
| `wade` | 0.9 | Walks through water of this depth |

With `drop`, `leap` or `climb` above 0, jumps are found by themselves along the edges of the mesh. They are off by default because they need animations, see the event `hop`.

### `[[nav.door]]`

A fixed entity that opens for characters on their way and closes behind them.

| Key | Default | Meaning |
|---|---|---|
| `name` | | Name of the entity |
| `hinge` | `[0, 0, 0]` | The hinge, relative to the entity |
| `swing` | 95 | Degrees. It swings away from whoever comes. 0: a script moves it, see the event `door` |
| `time`, `close` | 0.6, 2.5 | Seconds until it is open, and until it closes again |
| `depth` | 0.6 | How far the ground before and behind it counts as doorway |
| `locked` | false | No way leads through until a script calls `nav:lock(name, false)` |

### `[[nav.zone]]`, `[[nav.link]]`, `[[nav.spot]]`, `[nav.air]`

```toml
[[nav.zone]]                    # ground that costs more or less than other ground
name = "swamp"
points = [[4, 8], [12, 8], [10, 15]]   # corners x, z. Or pos and size
cost = 4                        # per metre. 1 = normal, 0 = nobody walks here

[[nav.link]]                    # a way that nobody walks
from = [3, 0, 5]
to = [3, 4.2, 4.4]
kind = "ladder"                 # or "jump"
both = true

[[nav.spot]]                    # a place where somebody can do something
name = "fire"
kind = "sit"                    # what for, any word
pos = [-4, 0, 2]
ring = 1.7                      # places in a circle around pos, facing it
places = 3
clip = "sit"                    # animation while it is used
stay = [20, 45]                 # seconds, from and to

[nav.air]                       # for things that fly
low = [-60, 2, -60]
high = [60, 40, 60]
cell = 1
radius = 0.8
```

Every entity with a [`ladder`](traversal.md) is a link by itself.

Costs can also be changed for one walk: `e:go_to(p, { costs = { swamp = 1, water = 10 } })`. `water` and `door` always exist.

## Walking: `e:go_to`

```lua
e:go_to(v3(4, 0, 7))                                          -- a place
e:go_to(hero, { speed = 4, near = 2 })                        -- an entity, followed until it is reached
e:go_to({ leader, right = 1, back = 2 }, { speed = 2.4 })     -- a place in a formation
e:halt()
```

| Option | Default | Meaning |
|---|---|---|
| `speed` | 1.4 | m/s. Slower in curves and before the goal |
| `near` | 0.25, entities 1.5 | Close enough |
| `yaw` | | Arrive facing this way |
| `face` | | Keep looking at this entity while walking, for circling |
| `turn`, `accel` | 260, 5 | Degrees per second, m/s² |
| `hold` | false | Stay on the spot afterwards, even when pushed |
| `costs` | | Costs of zones for this walk |
| `agent` | by size | Another `[[nav.agent]]` |

`e.going` is `"waiting"`, `"going"`, `"hopping"`, `"there"`, `"blocked"`, `"stuck"` or nil. `"blocked"` means that there is no complete way; the character then goes as close as it can. The [events](scripting.md#events) `arrived`, `blocked`, `stuck` and `hop` report the same.

Characters keep apart from each other without a script: each one looks a moment ahead and takes its share of the detour. That holds for the player too, who takes no share.

Play the animation for jumps and ladders in `on("hop", …)`: `ev.name` is `"jump"`, `"drop"`, `"climb"` or `"ladder"`, `ev.pos` the far end. The movement along the link happens by itself.

## `nav` in scripts

| Member | Meaning |
|---|---|
| `nav.ready` | Does the scene have a mesh? |
| `nav.busy` | Are tiles being rebuilt? |
| `nav:path(a, b, { agent, costs })` | `{ points, length, whole }` or nil. `whole = false`: it ends as close as possible |
| `nav:next(a, b)` | The next place to head for on the way from a to b, for things that move themselves. `skald/beast` and `skald/pack` use it, so packs run around walls in every scene with a mesh. |
| `nav:reach(a, b)` | Is there any way? Fast |
| `nav:spot(p)` | Nearest place on the mesh, or nil |
| `nav:walk(a, b)` | Straight ahead from a to b: where it ends, and whether something was in the way |
| `nav:random(p, radius)` | A random place that can be reached from p |
| `nav:danger(p, radius, cost, secs)` | Everybody avoids this circle for a while. Defaults 5 and 4 s |
| `nav:door(name)` | `{ open, locked, pos, entity }` |
| `nav:open(name, from)`, `nav:close(name)`, `nav:lock(name, on)` | |
| `nav:spots(kind)` | All `[[nav.spot]]`, or those of one kind |
| `nav:fly(a, b)` | Points through the air space, and whether they reach the goal |
| `nav:clear(a, b)` | Can something fly straight from a to b? |
| `nav:noise(p, radius, who, { kind })` | Make a noise that can be heard this far in the open |
| `nav:light(p)` | How bright is it there? 0 to 1 |
| `nav:sees(a, b)` | Nothing solid between two points. [Clear glass](#senses) does not count |
| `nav:friends(a, b)` | These two teams do not mind each other |
| `nav:show(what)` | As `skald ai show` |

### Finding a good place: `nav:seek`

```lua
local best = nav:seek({
    at = e.pos, radius = 16, step = 2,       -- candidates on the mesh around a place
    from = e.pos,                            -- whoever goes there
    range = { hero, 8, 14, 1 },              -- between 8 and 14 m from the hero
    cover = { hero, 0.8 },                   -- the hero cannot see it
    path = 0.5,                              -- rather a short way
    count = 3,
})
if best[1] then e:go_to(best[1].pos) end
```

Every test gives 0 to 1, times its weight. The answer is a list of `{ pos, score, notes }`, best first; `notes` has the result of each test.

| Test | Good is |
|---|---|
| `range = { goal, from, to, weight }` | a distance in this range |
| `path = weight` | a short way from `from`. What cannot be reached is out |
| `sight = { goal, weight }`, `cover = { goal, weight }` | a free, or a blocked, line of sight |
| `flank = { enemy, weight }` | at the side or behind the enemy |
| `apart = { { places }, distance, weight }` | not close to these |
| `dark = weight`, `bright = weight` | little, or much, light |
| `above = { goal, weight }`, `away = { goal, weight }` | higher, or further away, than here |

Tests that need rays run last and only for candidates that can still win. `points = { … }` rates your own places instead.

## Senses

```lua
e:senses({ team = "fort", fov = 120, range = 26 })   -- nil = no senses
hero:profile({ team = "thief", noise = 0.3, visible = 0.6 })
```

| `e:senses` | Default | Meaning |
|---|---|---|
| `team` | | Notices everybody with a `profile` of another team |
| `fov`, `range` | 120, 26 | Field of view in degrees, distance in good light |
| `close` | 1.6 | Feels everybody this close, even behind the back |
| `hear` | 1 | 0 = deaf |
| `quick` | 1 | How fast it understands what it sees |
| `memory` | 14 | Seconds until it begins to forget |

Seeing takes time: a value from 0 to 1 grows with distance, angle, light, movement and with how much of the body is visible. Rays go to head, chest and legs, so a low wall hides who crouches. They pass up to four panes of [clear glass](transparency.md#glass) if the pane is a thing of its own with no other material: `rough` below 0.25 and `haze` below 0.4. From 0.35 on somebody is `"suspicious"`, at 1 `"spotted"`. Light is measured where the body is, from the lamps, fires, sun or moon of the scene, and lamps behind a wall do not count.

Steps and hits make noise by themselves: sneaking 2 m, walking 5 m, running 15 m, times `noise`. Sound goes through doorways and around corners, and somebody who hears it turns to the opening it came through. Hearing alone makes suspicious, never `"spotted"`.

| Method | Meaning |
|---|---|
| `e:knows(other)` | `{ who, aware, level, seen, pos, vel, since, how, light, part }` or nil. `pos` is the last known place, `how` is `"sight"`, `"sound"` or `"told"` |
| `e:known()` | The same for everybody it knows about, most important first |
| `e:tell(other, pos, aware)` | Let it know about somebody |
| `e:forget(other)` | Without `other`: everybody |
| `e.lit` | How bright is it here? For a stealth display |

Events: `suspicious`, `spotted`, `lost`, `calm` and `heard` with `who`, `by`, `pos`.

## Behaviour: `skald/ai`

`ai.update(dt)` once per frame in `tick`. With `skald/combat`, fighters made by the archetypes are updated there too.

### Archetypes

| | Options |
|---|---|
| `ai.guard(e, o)`, `ai.melee(e, o)` | `route = { … }` or `post`, `yaw`; `attacks` as in [`skald/combat`](scripting.md#skaldcombat) with `reach = { from, to }`; `speed`, `walk`, `combo`, `rest = { from, to }`, `ring`, `retreat` |
| `ai.archer(e, o)` | `arrow` (model), `bow = { clip, at, damage, speed, range, every, spread }`, `post` or `route`, `stay = true` keeps the post |
| `ai.beast(e, o)` | `attacks`, `home`, `roam`, `brave` (share of health at which it runs) |
| `ai.civilian(e, o)` | `plan = { { 6, "work" }, { 12, "talk" }, { 21, "sit" } }`, `safe` (kind of spot to hide at), `shy` |

All of them: `team`, `hp`, `poise`, `squad`, `senses`, `search` (seconds), `data`, and `options`, a list of further options of your own.

### Your own options

A mind is a list of options. A few times per second each one says how much it wants to be next, and why. The best one runs as a coroutine until it ends or another one is clearly better.

```lua
local warm_up = {
    name = "warm up",
    want = function(me)
        return if me.level == "calm" and cold > 0.5 then 0.6 else 0, "it is freezing"
    end,
    run = function(me)
        me:reach(fire.pos, { speed = 1.2, near = 1 })
        me.e:play("warm_hands")
        wait(6)
    end,
    exit = function(me) me.e:stop() end,   -- also when interrupted
    cooldown = 40,
}
ai.guard(e, { …, options = { warm_up } })
ai.mind(e, { team = "wild", options = { warm_up, … } })   -- from nothing
```

| Key of an option | Meaning |
|---|---|
| `name`, `want(me)` | Score 0 to 1 and a reason. 0 = not now |
| `run(me)` | With `wait()`. When it returns, everything is rated again |
| `enter(me)`, `exit(me)` | |
| `lock` | true or seconds: cannot be interrupted |
| `cooldown` | Seconds before it is possible again |
| `options` | Options inside this one, rated only while it runs |

| `me` | Meaning |
|---|---|
| `me.e`, `me.f`, `me.squad`, `me.data` | Entity, fighter, squad, a table for your own values |
| `me.level` | `"calm"`, `"suspicious"`, `"searching"`, `"combat"` |
| `me.foe` | What it knows about the most important enemy, as from `e:knows`, or nil |
| `me:reach(goal, options, max)` | `e:go_to` and wait. true when it got there |
| `me:turn_to(p, rate)`, `me:scan(secs)` | Turn, look around |

`ai.parts` has the options of the archetypes: `patrol(route)`, `post(pos, yaw)`, `investigate()`, `search()`, `close_in{ reach }`, `strike(attacks)`, `circle{ range }`, `retreat{ below }`, `flee{ safe }`, `routine(plan)`.

As scripts, minds reload while the game runs.

### Squads and turns

`squad = "yard"` puts characters into a squad. Who spots an enemy calls, and those within 30 m know a moment later. `ai.squad("yard"):formation("wedge", { gap = 1.5, speed = 2 })` makes the others follow the first: `"column"`, `"line"`, `"wedge"` or `{ { right, back }, … }`.

Not everybody attacks at once. `ai.limit` says how many may, per enemy: `{ melee = 2, ranged = 2, charge = 1 }`. The others circle and wait. Your own options ask with `ai.ask(me, foe, "melee", priority)`, which is true while they have the turn, and give it back with `ai.free(me)`.

### Spots and routines

`ai.spots.hour` is the time of day, `ai.spots.day` the length of a day in seconds; at 0 the clock stands still. `ai.spots.add{ kind, pos, … }` adds a spot from a script, `use = function(me, spot)` replaces the animation by a behaviour.

### Events

`emit` from the module, received with `on`: `ai:level` (`me`, `level`, `was`, `foe`), `ai:hm` (noticed something), `ai:call` (calls the squad), `ai:fight`, `ai:loose` (arrow leaves the bow), `ai:shot` (arrow hits something fixed), `ai:scream`. All with `me` and `who`. Play voices and sounds there.

## Cost

COSTS
