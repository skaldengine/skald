# Boss fights

A boss is a mind from a text file, like every other [character that thinks](ai.md#behaviour-as-a-text-file). `like = "boss"` gives it what makes such a fight: combinations of blows with pauses, phases, answers to a player who heals or runs, and blows that can be read before they land.

```toml
# minds/warden.toml
like = "boss"
team = "temple"
hp = 900
poise = 80
leash = 26                  # metres from home, further than that it goes back
resets = true               # and the fight begins again
[clips]
calm = "stand"
combat = "fight"
hurt = "stagger"
death = "die"
[tell]
least = 0.5                 # nobody has less time than this to see a blow coming

[[attacks]]
name = "cut"
clip = "slash"
damage = 18
reach = [0.8, 2.4]
turn = 300
[[attacks]]
name = "slam"
clip = "overhead"
damage = 40
reach = [1, 3]
tell = 0.9                  # this one is announced longer
warn = 3                    # with a circle on the ground

[[pattern]]
name = "double"
moves = ["cut", 0.25, "cut"]
[[pattern]]
name = "hammer"
moves = ["cut", 0.5, "slam"]
cooldown = 5
pause = [1.4, 2.2]          # a long opening afterwards
[[pattern]]
name = "rush"
moves = ["slam"]
beyond = 4
near = 11
chase = 2.5
cooldown = 7

[[phase]]
name = "calm"
patterns = ["double", "hammer"]
[[phase]]
name = "fury"
below = 0.5
clip = "roar"
sends = "fury"
pace = 0.6
speed = 1.15

[[react]]
to = "heal"
with = "rush"
chance = 0.8
[[react]]
to = "flee"
with = "rush"
```
```toml
# scenes/temple.toml
[[entity]]
name = "warden"
character = "warden"
pos = [0, 0, -8]
parts.mind = { is = "warden" }
```

The scene needs a [`[nav]`](ai.md#nav-in-the-scene-file) table. All keys of [`minds/<name>.toml`](ai.md#mindsnametoml) work here too, and those of a guard: `route` or `post`, `yaw`, `walk`, `speed` (metres per second when it runs), `stalk` (when it walks up), `ring`. Further [`[[do]]`](ai.md#do) blocks can be added, `drop` takes one away: `"pattern"`, `"react"`, `"change phase"`, `"close in"`, `"circle"`, `"go home"`, `"investigate"`, `"search"`.

| Key of the file | Default | Meaning |
|---|---|---|
| `rest` | `[0.8, 1.8]` | Seconds it leaves an opening after a pattern without a `pause` of its own |
| `leash` | none | Metres from `home`. If it or its enemy is further away, it goes home |
| `resets` | false | At home it is healed, and the first phase begins again |

Two bosses, or a boss with helpers, share turns like any [squad](ai.md#squads-and-turns): never more than `ai.limit.melee` strike at once.

## Attacks

`[[attacks]]` are those of [`skald/combat`](scripting.md#skaldcombat) with `reach = [from, to]`. The marker `an` in the clip says when a blow begins to hurt. Three more keys:

| Key of an attack | Meaning |
|---|---|
| `name` | What patterns call it. Without it, the name of the clip. The same clip can be two attacks, a fast and a slow one |
| `tell` | Seconds from the first movement until it hurts, at least. Without it, `least` of [`[tell]`](#tell) |
| `warn` | Radius of a circle on the ground that fills up until the blow lands |

## `[[pattern]]`

What it does in one go. Without any, each attack is a pattern of its own.

| Key | Default | Meaning |
|---|---|---|
| `name` | required | Phases and reactions call it by this name |
| `moves` | required | Names of attacks, and numbers: seconds it waits in between, with its eyes on the enemy |
| `near` | reach of the first attack | Only if the enemy is closer than this, in metres |
| `beyond` | 0 | Only if the enemy is further away than this |
| `want` | 1 | How often it is picked compared with the others. 0: never by itself, only as an answer |
| `cooldown` | 0 | Seconds until it can be picked again |
| `pause` | `rest` of the file | `[from, to]`, seconds of opening afterwards |
| `chase` | 0.8 | Seconds it runs after the enemy before each blow that would not reach. If that is not enough, the pattern ends |

One pattern is not picked twice in a row as long as another one is possible. If none fits the distance, the boss walks up; while it waits it circles. A stagger, a new phase or an answer ends a pattern between two blows, never within one.

## `[[phase]]`

In the order of the fight. The first one has no `below`.

| Key | Default | Meaning |
|---|---|---|
| `name` | its number | For events and `skald ai who` |
| `below` | required for all but the first | Share of health at which it begins, 0.5 = half. A blow that takes it through two phases plays only the last |
| `patterns` | all | Names of the patterns of this phase (texts) |
| `clip` | none | Plays when the phase begins |
| `guarded` | true | Nothing hurts it during that clip |
| `base` | that of `clips` | Pose in the fight from now on |
| `sends` | none | Event for your script, with `me`, `who`, `foe`: call helpers, change the music |
| `pace` | 1 | Factor for all pauses. 0.6: less time to breathe |
| `speed` | 1 | Factor for the speed of its blows. The time to read them stays at least that of `[tell]` |
| `power` | 1 | Factor for its damage |

The phase is part of a [save](saving.md) and does not begin a second time after loading.

## `[[react]]`

| Key | Default | Meaning |
|---|---|---|
| `to` | required | `"heal"`: its enemy gets back more than 4 % health at once. `"flee"`: it runs away. `"behind"`: it stands behind the boss. `"hits"`: it hits several times within 3 s. Any other word comes from a script |
| `with` | required | The pattern it answers with |
| `after` | `[0.2, 0.5]` | Seconds until it answers. People need 0.2 s to notice something, a boss that is faster feels like a machine |
| `chance` | 1 | 0.5: every second time |
| `cooldown` | 6 | Seconds in which it does not fall for the same thing again |
| `near`, `beyond` | any distance | Only if the enemy is closer, or further away, in metres |
| `secs` | 1 for `flee`, 0.6 for `behind` | How long it has to go on |
| `count` | 3 | How many `hits` |

The heal is noticed when the health rises. To answer the moment a player reaches for the bottle, tell the bosses that fight with it. The same works for everything of your own:

```lua
ai.notice(hero, "heal")
ai.notice(hero, "reload")       -- [[react]] to = "reload"
```

## `[tell]`

A fight is fair when every blow can be seen coming. If the clip of a blow is faster than `least`, the boss draws back more slowly and then strikes at full speed. More than 2.5 times slower it never gets. If that is not enough, it holds the raised weapon for the rest of the time, also in a phase with a higher `speed`.

| Key | Default | Meaning |
|---|---|---|
| `least` | 0.45 | Seconds from the first movement until it hurts. Below 0.3 only luck helps, 0.8 and more is for the blows that hurt most |
| `sound` | none | Plays when it draws back |
| `effect` | none | An [effect](effects.md) at its chest at that moment |
| `color` | `[3.2, 1.0, 0.35, 0.7]` | Color of the circle from `warn` |

`skald ai who warden` lists under `boss` the phase, every pattern with the reason why it is possible or not, and every attack with the seconds there are to read it. `at` is the file and line of the pattern, phase or reaction that runs.

## Events

| Event | Fields |
|---|---|
| `ai:tell` | `me, who, foe, attack, secs, act`: it draws back, `secs` until it hurts. nil if the clip has no marker `an` |
| `ai:phase` | `me, who, foe, phase, number, was` |
| `ai:reset` | `me, who`: it went home and is whole again |

In a network game bosses think on the server, and `sound`, `effect` and the circle of `warn` play only there. Pass them on so that every player gets the warning, here with a [message](networking.md#messagename-remote-calls) `warning` that takes `args = ["position"]`:

```lua
local net = require("skald/net")
on("ai:tell", function(ev) net.send_near(ev.who.pos, 60, "warning", ev.who.pos) end)
```

## From a script

`ai.boss(e, o)` takes the same as a table: `ai.boss(e, { team = "temple", hp = 900, attacks = { … }, pattern = { … }, phase = { … } })`. `me.boss.at` is the number of the phase.
