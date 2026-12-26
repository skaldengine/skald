# Characters that think

Characters find their way, notice things, and decide what to do. Three layers, each usable without the next:

| Layer | What it does | Where |
|---|---|---|
| Ways | A navigation mesh from terrain and colliders, `e:go_to(goal)` | [`[nav]`](#nav-in-the-scene-file), [`nav`](#nav-in-scripts) |
| Senses | Sight, hearing, memory: who knows what about whom | [`e:senses`](#senses) |
| Behaviour | Guard, fighter, archer, beast, pack, [boss](bosses.md), [companion](companions.md), [villager](villages.md), civilian, trader, or your own, from a [text file](#behaviour-as-a-text-file) or a script | [`skald/ai`](#behaviour-skaldai) |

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
skald ai why guard            # the answer in a few sentences
skald ai who guard            # all options with score and reason, and the last decisions
skald ai squads               # who does what for whom, see Squads
skald ai opinions hero        # who likes the hero and what they remember, see Residents
skald ai load                 # decisions and searches in the last second
skald ai show paths,senses    # draw it into the picture. Also: mesh, places, cover, all, off
skald ai mesh                 # size of the mesh, build time, tiles from the cache
```

`skald ai why` is the place to begin. It names the enemy and how it knows about it, what it does and for what reason, its task in the [squad](squads.md), and up to three things it could have done instead, with the reason why not:

```json
{ "name": "raider2", "why": [
  "raider2 has been combat for 9 s.",
  "Its enemy is hero: sees it, 14 m away, by sight.",
  "It does 'fight > take position' for 1.4 s: moves up under cover.",
  "The squad 'raiders' is in the state 'fight'. Its own task: advance, its turn to move, the others shoot.",
  "The others: raider1 cover, raider3 cover.",
  "Not 'use cover' (0.00): leaves the cover, it is its turn to move."
] }
```

`skald ai who` answers with the options as they were rated the last time, for example `strike 0: waits for a turn` or `circle 0.5: waits for an opening`. The reasons are the second value that `want` returns, so your own options explain themselves too. If the option that runs is a [`[[do]]`](#do) of a text file, `at` names the file and the line, for example `minds/captain.toml:14`. Every option from a text file has its own `at`, and `file` is the file of the whole mind.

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
| short posts and hooks towards a wall | [Cover](#cover): green to look over, yellow to look past, blue neither |

## `[nav]` in the scene file

The mesh is built when the scene is prepared, on all cores, and kept in `cache/cooked`. A tile whose terrain and colliders did not change is read from there. In a finished game the mesh is already in the packs.

| Key | Default | Meaning |
|---|---|---|
| `area` | around everything fixed | `[x, z, x, z]`, the rectangle that gets a mesh |
| `around` | 0 | Metres. The mesh [travels](#a-mesh-that-travels) with cameras and players instead of lying on a rectangle. Not together with `area` |
| `margin` | 8 | Border around everything fixed if `area` is missing |
| `cell` | 0.16 | Precision in metres. Smaller takes longer to build. |
| `ignore` | `[]` | Names, models or tags of fixed things that are in nobody's way |
| `sun` | 1 | How much sun or moonlight counts when somebody is looked for. Pictures show the moon far brighter than it is: 0.2 to 0.3 makes a night one can hide in. |
| `day` | 0 | Seconds a day lasts for everybody who lives [by the clock](residents.md#the-clock). 0: the time of `[sky]`, or the clock stands |
| `hour` | that of `[sky]`, or 12 | Hour at which the scene begins, for the same clock |

`skald check` reports doors without an entity and links that are not on the mesh. For a `[[nav.spot]]` nobody can stand at it names file, line and the nearest free place.

While the game runs, the mesh follows the world: a fixed collider that moves, breaks, appears or disappears, and zones that come and go, rebuild the tiles they touch in the background. Heavy rubble of a [building](physics.md#buildings) counts once it lies still. Other loose bodies and characters do not change the mesh, characters walk around them.

### A mesh that travels

A rectangle is enough for a fort, a village or a map. In a large [landscape](land.md) it is not: a square kilometre has 3,900 tiles, every one of them built at the start and kept in memory. There the mesh goes along instead:

```toml
[nav]
around = 120      # 32 to 400 metres
```

Tiles of 16 m exist this far around every camera and every [player](networking.md), and 40 m around every other visible character. New ones are built in the background, the nearest to somebody who watches first, and those everybody left go. After a hard cut of the camera the next 48 m are there at once, at the start everything. There are never more than about 2,000 tiles: beyond that, characters far away from everybody have none.

`e:go_to` also takes places where there is no mesh yet. The character walks towards them as far as the mesh reaches and looks again when the mesh has come along.

In a [landscape](land.md) it knows the way beforehand: from a rough plan of the whole land, one point every 32 m (in lands over 5 km fewer), it learns where the ground is too steep for its `slope`, where the water is deeper than its `wade`, and where roads and their bridges lead across. It takes a detour over a bridge two kilometres away, prefers roads a little, and swims where `costs = { deep = 3 }` allows it. The plan is made once at the start, one for each size with a `slope` or `wade` of its own, and knows only the land: a wall of the scene across the whole way stops the character with `"blocked"`, as does a goal nobody can reach.

In a scene without a landscape it only knows the direction, and tries up to 50 degrees to either side of the straight line. For a walk around something wide give it places on the way, one after the other.

What scripts ask about places outside, they learn nothing about: `nav:spot` and `nav:path` return nil, `nav:reach` false, `nav:random` only finds places inside. `skald check` cannot try spots and links that lie outside at the start.

With `model = "rollback"` in [`net.toml`](networking.md) the mesh would be a different one on every computer, so it stays where the figures began the round. Give such a map an `area`. `skald ai mesh` counts the tiles, `skald ai show mesh,paths` draws them, `skald recipe hiking` is a scene to try it in.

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
| `locked` | false | No way leads through until a script calls `nav:lock(name, false)`, or until the door is smashed or removed |
| `hours` | always | `[8, 19]`: unlocked only between these hours, locked for the rest of the day. Whoever has the [key](residents.md#doors-with-hours) gets through at any time |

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

#### `[[nav.spot]]`

Somebody who uses a spot has one of its places until they leave. [Residents](residents.md) spend their day at spots.

| Key | Default | Meaning |
|---|---|---|
| `kind` | required | What it is for, any word, such as work, sleep or trade |
| `pos` | required | Where one stands or sits |
| `yaw` | 0 | Which way one looks |
| `name` | none | For somebody whose own place this is, and for scripts |
| `places`, `ring` | 1, 0 | So many at the same time, in a circle of this radius around `pos`, facing it |
| `stay` | `[6, 16]` | Seconds, from and to |
| `clip` | none | Animation while it is used |
| `begin`, `finish` | none | Animations before and after it, such as sitting down and getting up. Whoever is startled skips `finish` |
| `tool` | none | Model they hold meanwhile. List it under `preload` in `game.toml` |
| `bone` | `"hand"` | Where the tool is: the right hand, `hand_left` for the left one, or the name of a bone |
| `open` | always | `[8, 19]`: nobody uses it outside these hours, also past midnight |
| `only` | everybody | Names, minds or teams that may use it (texts) |
| `inside` | false | It is behind a front door that does not open: whoever uses it cannot be seen until they come out |
| `tags` | none | For scripts (texts) |

Costs can also be changed for one walk: `e:go_to(p, { costs = { swamp = 1, water = 10 } })`. These names always exist: `ground` (1), `water` (3), `deep` (0, water deeper than `wade`), `door` (1.5) and `jump`, metres added for every jump, below 0 = never. 0 = no way leads there.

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
| `nav.agents` | The sizes there are meshes for, a list of `{ name, radius, height }`. Without a mesh it is empty |
| `nav:path(a, b, { agent, costs })` | `{ points, length, whole }` or nil. `whole = false`: it ends as close as possible |
| `nav:outline(a, b)` | Points of a long way over a [landscape](land.md) after its rough plan, also where a [mesh that travels](#a-mesh-that-travels) is not at the moment. Nil without such a mesh, or if no way leads there |
| `nav:next(a, b)` | The next place to head for on the way from a to b, for things that move themselves. `skald/beast` and `skald/pack` use it, so packs run around walls in every scene with a mesh. |
| `nav:reach(a, b)` | Is there any way? Fast. Only over the mesh that is there, see [A mesh that travels](#a-mesh-that-travels) |
| `nav:spot(p)` | Nearest place on the mesh, or nil |
| `nav:walk(a, b)` | Straight ahead from a to b: where it ends, and whether something was in the way: a wall, an edge, a locked door, deep water |
| `nav:random(p, radius)` | A random place that can be reached from p |
| `nav:danger(p, radius, cost, secs)` | Everybody avoids this circle for a while. Defaults 5 and 4 s |
| `nav:door(name)` | `{ open, locked, pos, entity }` |
| `nav:open(name, from)`, `nav:close(name)`, `nav:lock(name, on)` | `open` holds it open until `close`. A locked door stays shut, and `open` returns false |
| `nav:spots(kind)` | All `[[nav.spot]]`, or those of one kind |
| `nav:fly(a, b)` | Points through the air space, and whether they reach the goal |
| `nav:clear(a, b)` | Can something fly straight from a to b? |
| `nav:noise(p, radius, who, { kind })` | Make a noise that can be heard this far in the open |
| `nav:light(p)` | How bright is it there? 0 to 1 |
| `nav:cover({ … })` | Places behind something, see [Cover](#cover) |
| `nav:sees(a, b)` | Nothing solid between two points. [Clear glass](#senses) does not count |
| `nav:friends(a, b)` | From now on these two teams do not mind each other |
| `nav:foes(a, b)` | Do these two teams fight each other? |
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

### Cover

```lua
nav:cover()                                -- once at the start, so that nobody waits for it later
local c = nav:cover({ from = e.pos, against = foe, radius = 12, shoot = true })[1]
if c then e:go_to(c.pos) end
```

Walls, crates, barrels, corners and door frames are found by themselves, no `[[nav.spot]]` is needed: along every edge of the mesh something solid has to stand at the height of the shoulders of somebody who crouches. That is measured once for the whole mesh, and after that only for tiles that are built anew, one per frame, for example where a wall broke. A scene in which nobody asks measures nothing. Cars that stand still are looked at when somebody asks. Loose things do not count, because a kick moves them, and neither do things in `ignore`.

| Option | Default | |
|---|---|---|
| `from` | | Who looks for it, a place |
| `against` | | Whom it has to protect from: an entity, a place, or a list of them |
| `radius` | 14 | m around `from`. A way of twice that length is the most |
| `near` | 4 | Nothing closer to an enemy than this, m |
| `shoot` | false | Only places from where one can look out: over it or past it |
| `apart` | | A list of places that are taken |
| `count` | 1 | How many answers at most |

The answer is a list, best first: `{ pos, dir, low, left, right, score }`. `dir` points at the thing that protects. `low`: one can shoot over it standing and has to crouch behind it. `left`, `right`: one step to this side, facing the thing, and the view past it is free.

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

Seeing takes time: a value from 0 to 1 grows with distance, angle, light, movement and with how much of the body is visible. Rays go to head, chest and legs, so a low wall hides who crouches. They pass up to four panes of [clear glass](transparency.md#glass) if the pane is a thing of its own with no other material: `rough` below 0.25 and `haze` below 0.4. From 0.35 on somebody is `"suspicious"`, at 1 `"spotted"`. Light is measured where the body is, from the lamps, fires, sun or moon of the scene, and lamps behind a wall do not count. With [`[sky]`](weather.md#sky) that is the light of the hour, a closed cover of clouds takes the sun away, and the fog of the [weather](weather.md#states) shortens the view like that of `[env]`.

Steps and hits make noise by themselves: sneaking 2 m, walking 5 m, running 15 m, times `noise`. Sound goes through doorways and around corners, and somebody who hears it turns to the opening it came through. Hearing alone makes suspicious, never `"spotted"`.

| Method | Meaning |
|---|---|
| `e:knows(other)` | `{ who, aware, level, seen, pos, vel, since, how, light, part }` or nil. `pos` is the last known place, `how` is `"sight"`, `"sound"` or `"told"` |
| `e:known(most)` | The same for everybody it knows about, most important first: spotted, in sight, near. With `most` only so many, which is much cheaper in a battle |
| `e:tell(other, pos, aware, ago)` | Let it know about somebody. With `ago` it has known for that many seconds, and no event is sent |
| `e:forget(other)` | Without `other`: everybody |
| `e.team` | Its team in the eyes of the others, `""` = nobody minds it. Can be set |
| `e.watched` | Metres to the nearest camera, or on a server to the nearest character of a player |
| `e.key` | The name under which a save finds it again, or nil |
| `e.lit` | How bright is it here? For a stealth display |

Events: `suspicious`, `spotted`, `lost`, `calm` and `heard` with `who`, `by`, `pos`.

## Behaviour: `skald/ai`

`ai.update(dt)` once per frame in `tick`. With `skald/combat`, fighters made by the archetypes are updated there too. A second call in the same frame does nothing. In a network game only the server thinks, so events of this page arrive only in the script of the server. It cannot be used under [rollback](networking.md), where every machine computes everything.

### Behaviour as a text file

`minds/<name>.toml` in the folder of the game says who somebody is, and a thing in the scene names the file. No script is needed.

```toml
# minds/captain.toml
like = "guard"              # an archetype, or another file of this folder
team = "fort"
squad = "yard"
hp = 110
speed = 4.3
drop = ["retreat"]          # options of the archetype it does without
[[attacks]]
clip = "slash"
damage = 13
reach = [0.8, 1.9]
[tactics]
flankers = 1
morale = 0.3
rally = "bell"
[clips]
calm = "stand"
combat = "fight"
hurt = "hit"
death = "die"
[[do]]                      # one more option
what = "fetch_help"
at = "alarm"
hurt = 0.5
```
```toml
# scenes/yard.toml
[[object]]
name = "captain"
character = "soldier"
pos = [2, 0, 5]
mind = { is = "captain", route = ["gate", "well", [3, 0, 4]] }
```

A file takes everything from the one it is like; tables are mixed, lists replaced, `[[do]]` and `drop` are added to. Places are three numbers, the name of a thing or the name of a `[[nav.spot]]`. All files of the folder are checked as soon as one is used, and an unknown key is an error with the name of the file.

`mind` takes `is`, `team`, `squad`, `hp`, `route`, `post`, `yaw`, `home`, and in `set = { … }` everything else a file may say. From a script it is `ai.make(e, "captain", { route = { … } })`.

As soon as one mind comes from a file, players without a team belong to `"player"`, so that somebody notices them. A player with the part [`health`](building-blocks.md#health) is hurt by blows and arrows too.

#### `minds/<name>.toml`

These keys go with every archetype. Those of the [archetype](#archetypes) itself, like `route` or `attacks`, stand beside them.

| Key | Default | Meaning |
|---|---|---|
| `like` | nothing but the blocks | An archetype or another file: `"guard"`, `"melee"`, `"archer"`, `"beast"`, `"pack"`, `"civilian"`, `"villager"`, `"trader"`, `"boss"`, `"companion"` |
| `team` | nobody minds it | Everybody of another team is an enemy |
| `friends` | none | Teams that it leaves alone, and they it (texts) |
| `squad` | none | Those with the same word call and help each other |
| `hp` | 60 | Health of whoever fights |
| `poise`, `poise_regen` | 20, 8 | How much it takes before it stumbles, and how fast that comes back |
| `search`, `lose` | 20, 3.5 | Seconds it searches, and seconds out of sight until it begins to |
| `every` | 0.25 | Seconds between two decisions |
| `home` | where it stands | A place it stays near or comes back to |
| `law` | none | It is a witness: seconds it remembers a [crime](villages.md#crimes) |
| `reports` | false | It does not shout but [runs for help](residents.md#running-for-help) |
| `ties` | none | A table: whom it likes and whom not, see [Likes and dislikes](residents.md#likes-and-dislikes) |
| `remembers` | 12 with `law` or `ties` | How many deeds of others it [remembers](residents.md#what-people-remember) |
| `keys` | none | Names of doors with [hours](residents.md#doors-with-hours) it can always open (texts) |
| `far` | 0 | Metres from every camera at which only [where it would be](residents.md#far-away) is worked out. 0: never |
| `help` | none | Kind of spot it runs to when it is alone, to call the others |
| `drop` | none | Options of the archetype it does without (texts) |
| `data` | none | Starting values of `me.data` |

#### What a blow needs

`attacks` names a clip, and a clip alone only looks like a blow. Three things make it hit:

- **When.** The clip in `anims/` has the [events](animation.md#events) `on` and `off`: only between them does it hurt. `free` says from when the next blow may begin.
- **With what.** The character holds a [weapon](scene-format.md#characters) with a `blade`, or the attack names a `bone` and a `radius` in metres: a fist, a paw, a jaw.
- **Whom.** The other one has `hurt` in its character file, the parts of its body that can be hit, and [`health`](building-blocks.md#health).

```toml
# anims/wanderer.toml, below the key of the clip [strike]
event = [{ t = 0.20, name = "on" }, { t = 0.40, name = "off" }, { t = 0.60, name = "free" }]
```
```toml
# minds/captain.toml
like = "guard"
[[attacks]]
clip = "strike"
damage = 13
reach = [0, 1.3]            # metres between the two at which it begins
bone = "hand_r"             # without a weapon: this bone hits
radius = 0.4
```

[Your first character](first-character.md) builds such a blow from the first pose to the opponent who strikes back. All keys of an attack: [`skald/combat`](scripting.md#skaldcombat).

#### `[tactics]`

| Key | Default | Meaning |
|---|---|---|
| `flankers` | 1 | How many go around the enemy |
| `morale` | 0 | If only this share is left, they fall back. 0: they fight to the last |
| `rally` | home of the first | Where they gather |
| `regroup` | 15 | Seconds until they dare again |
| `together` | false | Nobody strikes before the one who goes around is in place |
| `advance` | 0 | Archers move up from cover to cover, one while the others shoot, to this distance from the enemy, m. 0: they stay at the distance they like |

One member is enough to say it for the whole squad. What comes of it is in [Squads](squads.md).

#### `[clips]`

For characters without a script.

| Key | Default | Meaning |
|---|---|---|
| `calm` | none | Pose outside a fight. Needed if there is a `combat` |
| `combat` | none | Pose while it fights or searches |
| `hurt` | none | It stumbles |
| `death` | none | It falls and stays there |
| `talk` | none | It says something to somebody it [met](villages.md#talking) |

#### Blocks

| `what` | Keys |
|---|---|
| `patrol`, `post`, `roam` | `route`, `speed`, `wait` · `at`, `yaw` · `home`, `radius`, `speed`, `rest` |
| `follow` | `who` (a name or `"leader"`), `right`, `back`, `speed`, `run`, `far` |
| `routine`, `use` | `plan = [[6, "work"], [21, "sit"]]` · `spot`, `far`, `speed`, `stay = [from, to]` |
| `tend`, `report` | `stall`, `open = [8, 19]`, `greet`, `lines`, `yaw`, `refuses` · `speed`, see [Residents](residents.md) |
| `investigate`, `search`, `stalk` | `speed`, `stay` · `speed`, `walk` · `speed` |
| `flee`, `run_away` | `safe`, `shy`, `speed`, `scream`, `call` · `brave`, `together`, `speed` |
| `fetch_help`, `fall_back` | `at`, `loud`, `alone`, `far`, `speed`, `secs` · `speed` |
| `chat`, `take_shelter`, `keep_away` | `chance` · `shelter`, `speed` · `far`, `speed`, see [Villages](villages.md) |
| `play` | `clip`, `secs`, `speed`, and `sends`, an event for your script with `me`, `who` and `foe` |
| In a fight: `strike`, `close_in` | `attacks`, `combo`, `rest` · `reach`, `speed`, `walk`, `walk_below` |
| `circle`, `surround`, `flank` | `range = [from, to]`, `speed`, for `circle` also `flank`, for `flank` also `reach` |
| `retreat` | `below`, `speed` |
| `shoot`, `take_position`, `use_cover`, `keep_watch` | `bow`, `arrow`, `speed`, `stay`, for `use_cover` also `duck` |

#### `[[do]]`

Every block also takes:

| Key | Default | Meaning |
|---|---|---|
| `what` | required | The block: `"patrol"`, `"post"`, `"roam"`, `"follow"`, `"routine"`, `"tend"`, `"investigate"`, `"search"`, `"flee"`, `"fetch_help"`, `"fall_back"`, `"stalk"`, `"run_away"`, `"chat"`, `"take_shelter"`, `"keep_away"`, `"report"`, `"play"`, `"use"`, `"strike"`, `"close_in"`, `"circle"`, `"surround"`, `"flank"`, `"retreat"`, `"shoot"`, `"take_position"`, `"use_cover"`, `"keep_watch"` |
| `want` | its own | A fixed score. Idle things have 0.3, the shop 0.4, looking for somebody 0.65, a fight 0.85 |
| `when` | always | Only in these moods: `["calm", "suspicious", "searching", "combat"]` (texts) |
| `hurt` | 1 | Only below this share of health |
| `near`, `beyond` | any distance | Only if the enemy is closer, or further away, than this, in metres |
| `hours` | always | Only at this time of `ai.spots.hour`: `[22, 4]` |
| `needs` | none | Only while these [switches](building-blocks.md#switch) are on (texts) |
| `cooldown`, `lock` | 0, 0 | Seconds before it is possible again, and in which nothing interrupts it |
| `name` | that of the block | Two blocks of the same kind need different names. The name of an option of the archetype replaces it |
| `fight` | as the table above says | true: one of the choices inside the fight, false: beside it |

### Archetypes

| | Options |
|---|---|
| `ai.guard(e, o)`, `ai.melee(e, o)` | `route = { … }` or `post`, `yaw`, otherwise it stays where it stands; `attacks` as in [`skald/combat`](scripting.md#skaldcombat) with `reach = { from, to }`; `speed`, `walk`, `combo`, `rest = { from, to }`, `ring`, `retreat` |
| `ai.archer(e, o)` | `arrow` (model), `bow = { clip, at, damage, speed, range, every, spread }`, `post` or `route`, `stay = true` keeps the post, `cover = true` shoots from behind things: it waits where the enemy cannot see it, steps out, looses one arrow and goes back. `duck`: clip behind low things, without it only high ones count |
| `ai.beast(e, o)` | `attacks`, `home`, `roam`, `brave` (share of health at which it runs) |
| `ai.pack(e, o)` | As a beast, with a `squad` of its own. The first one leads, the others follow. They close a ring around the prey, and who stands behind it snaps first. The more are near, the braver each one is; when four of ten are left, they leave |
| `ai.boss(e, o)` | Patterns of blows, phases, answers, see [Boss fights](bosses.md) |
| `ai.companion(e, o)` | Follows a player, fights beside it, takes orders, see [Companions](companions.md) |
| `ai.civilian(e, o)` | `plan = { { 6, "work" }, { 12, "talk" }, { 21, "sit" } }`, `safe` (kind of spot to hide at), `shy`, `call` (metres in which its own people hear it and come) |
| `ai.villager(e, o)` | A civilian who talks to others, goes under a roof in the rain and remembers thieves, see [Villages](villages.md) |
| `ai.trader(e, o)` | `stall` (kind or name of a spot, `"trade"`), `open = { 8, 19 }`, `greet` (metres), `lines = { greet = { … }, bye = { … } }`, `refuses` (sells nothing to those it [likes less](residents.md#likes-and-dislikes)), after closing time `plan`; `safe`, `call` |

All of them: `team`, `friends`, `hp`, `poise`, `squad`, `tactics`, `senses`, `search` (seconds), `lose` (seconds until it searches for somebody out of sight, 3.5), `data`, `help = "alarm"` (alone it first runs to a spot of this kind and calls everybody within 70 m), `options`, a list of further options of your own, `fight`, the same inside the fight, and `drop`, names of options it does without.

A trader does not open a shop by itself. While somebody stands in front of the stall, `me.guest` is that person, and `me.open` says whether it is open at all:

```lua
on("ai:greet", function(ev) print(ev.who.name, "says", ev.line) end)
function tick(dt)
    local me = ai.of(world:find("maris"))
    if me and me.open and me.guest and input:pressed("use") then open_shop() end
end
```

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
| `me.role`, `me.task` | Its [task in the squad](squads.md#tasks): `"press"`, `"flank"`, `"advance"`, `"cover"`, `"hold"`, `"withdraw"` or nil, and the reason for it in words |
| `me.foe` | What it knows about the most important enemy, as from `e:knows`, or nil |
| `me:reach(goal, options, max)` | `e:go_to` and wait. true when it got there |
| `me:turn_to(p, rate)`, `me:scan(secs)` | Turn, look around |
| `me:seek(options)` | [`nav:seek`](#finding-a-good-place-navseek), but waits a few frames when many minds search at once |
| `me.slow` | 1, or how many times less often it thinks because it is far from every camera. Multiply your own `wait` with it |

`ai.parts` has the options of the archetypes: `patrol(route)`, `post(pos, yaw)`, `investigate()`, `search()`, `close_in{ reach }`, `strike(attacks)`, `circle{ range }`, `retreat{ below }`, `flee{ safe }`, `routine(plan)`, `roam{ home }`, `follow{ who }`, `chat{ chance }`, `take_shelter{ shelter }`, `keep_away{ far }`, `flank{ range }`, `fall_back()`, `fetch_help{ at }`, `stalk()`, `run_away{ brave }`, `report{ speed }`, `surround{ range }`, `shoot(bow, o)`, `take_position(bow, o)`, `use_cover(bow, o)`, `keep_watch()`, `tend{ open }`.

As scripts, minds reload while the game runs.

### Squads and turns

`squad = "yard"` puts characters into a squad. Who spots an enemy calls, and those within 30 m know a moment later. `ai.squad("yard"):formation("wedge", { gap = 1.5, speed = 2 })` makes the others follow the first: `"column"`, `"line"`, `"wedge"` or `{ { right, back }, … }`.

In a fight they divide the work: some press, one goes around, archers shoot for those who run, and when the enemy is lost everybody searches somewhere else. [Squads](squads.md) describes the tasks, what they call to each other and how to set it, with [`[tactics]`](#tactics) or `ai.squad("yard", { flankers = 2, morale = 0.4 })`.

Not everybody attacks at once: `ai.limit` says how many may, see [Turns](squads.md#turns).

`ai.alarm(me, radius)` tells everybody of its team in this circle where the enemy is.

### Spots and routines

`ai.spots.hour` is the time of day, `ai.spots.day` the length of a day in seconds. In a scene with `[sky]` the hour is that of the sun, see [The clock](residents.md#the-clock). `ai.spots.add{ kind, pos, … }` adds a spot from a script, `use = function(me, spot)` replaces the animation by a behaviour.

An entry of a `plan` may name a place that belongs to this character alone, `{ 22, "sleep", "bed_3" }`: there it stays until something else is due. Without the name it takes the nearest free spot of the kind and changes to another one after the seconds in `stay`. Only of the kind `sleep` nobody changes: whoever lies down stays until the plan says something else, also past midnight. Entries for certain days, for rain or by chance are in [The plan of a day](residents.md#the-plan-of-a-day).

### Events

`emit` from the module, received with `on`: `ai:level` (`me`, `level`, `was`, `foe`), `ai:hm` (noticed something), `ai:call` (calls the squad), `ai:fight`, `ai:loose` (arrow leaves the bow), `ai:shot` (arrow hits something fixed), `ai:scream`, `ai:say` ([what they call](squads.md#what-they-call) to each other), `ai:alarm` (reached the bell, `heard`: how many know now), `ai:broken` (the squad falls back), `ai:greet` and `ai:bye` (a trader, `by`, `line`), `ai:fallen` (was dead in the save that is being loaded), and those of a [boss](bosses.md#events), a [companion](companions.md#events) and a [village](villages.md#events). All with `me` and `who`. Play voices and sounds there.

### Saves

Minds are part of a [save](saving.md): mood, what they know about whom and where, health, the place it is using, what it [remembers](residents.md#what-people-remember), and the numbers, texts and booleans in `me.data`. The script or the scene makes them again as always, and each one goes on where it was. Whoever was dead gets `ai:fallen` instead of `death`, so that nothing is counted twice; with `clips.death` it lies down by itself. That holds for characters with a key, `e.key`.

The same goes for a [zone](scene-format.md#zone-parts-of-a-large-world) that the camera leaves and comes back to: the dead stay dead and the hurt stay hurt, only the search for somebody is over. An enemy that a script removes in the middle of a fight, or that goes with its zone, is forgotten, and whatever was being done about it ends.

## Cost

Measured on the fort of the lab, 13 characters: 0.10 ms per tick for walking and 0.30 ms for posing. 200 walking characters take 0.52 ms.

Characters look ten times per second, in turns, and only at enemies within range, so the cost grows with who can meet whom and not with how many there are. With more than 24 enemies within range a character looks at the nearest 12 every time and at the others in turns, so somebody far away in a battle is noticed up to a second later. Finding cover is the dearest single thing a mind does, and it does it once per hiding place. Minds that look for a place at the same moment take turns: at most four such searches run in one frame.

A mind decides four times per second, a [villager](villages.md) twice. Far away it does so less often, because nobody can tell: whoever is calm and more than 30 m from every camera decides up to six times less often, the further the less, and whoever is not calm a third as often from 60 m on. A noise, a blow or an enemy in sight wakes it at once. A squad plans twice per second, beyond 60 m every one and a half seconds. `skald ai load` counts what is left:

```json
{ "minds": 200, "slowed_down": 160, "only_computed": 0, "decisions": 210, "searches": 3, "searches_delayed": 0 }
```

This example shows the format. It is not a benchmark.
