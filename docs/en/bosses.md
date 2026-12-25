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

Two bosses, or a boss with helpers, share turns like any [squad](squads.md#turns): never more than `ai.limit.melee` strike at once.

For an ordinary enemy use `like = "melee"` or `"guard"`: a boss with one attack and no phases is the same with more to write. For somebody whom no table describes there are [options of your own](ai.md#your-own-options), and a boss can have them too, as `[[do]]` blocks.

## Step by step

The smallest boss is a file with one blow. Take a character that has the clips, such as the rival of [Your first character](first-character.md), and give it another mind:

```toml
# minds/warden.toml, the smallest one
like = "boss"
hp = 300
[[attacks]]
clip = "slash"
damage = 18
reach = [0.8, 2.4]
```

It walks up, strikes, leaves an opening of 0.8 to 1.8 s, circles, and strikes again. Then add in this order, and play after every step:

| Step | Add | What changes for the player |
|---|---|---|
| 1 | `[tell]` with `least` | Every blow can be seen coming for at least this long |
| 2 | A second attack with a longer `tell` and `warn` | One blow to dodge, with a circle on the ground |
| 3 | `[[pattern]]` with two or three rhythms | The player learns them, and the pause at the end becomes the moment to strike |
| 4 | `beyond` and `chase` in a pattern | Keeping away is no longer safe |
| 5 | `[[react]]` to `"heal"` and `"flee"` | Drinking in front of it is punished |
| 6 | A second `[[phase]]` with `below = 0.5` | The fight turns when half of it is done |
| 7 | `leash` and `resets` | Running away begins the fight again |

What it does when nothing else is said: it has 60 health, runs with 4.4 m/s, sees 150° wide and 32 m far, and circles between 0.5 and 2.5 m outside of its longest blow. During an opening it does not follow anybody who is closer than 9 m.

## Attacks

`[[attacks]]` are those of [`skald/combat`](scripting.md#skaldcombat) with `reach = [from, to]`. The marker `on` in the clip says when a blow begins to hurt. Three more keys:

| Key of an attack | Meaning |
|---|---|
| `name` | What patterns call it. Without it, the name of the clip. The same clip can be two attacks, a fast and a slow one |
| `tell` | Seconds from the first movement until it hurts, at least. Without it, `least` of [`[tell]`](#tell) |
| `warn` | Radius of a circle on the ground that fills up until the blow lands |

If the clip has no marker `on`, nobody knows when it begins to hurt: no time to read can be promised, no circle is drawn, and `ai:tell` carries no `secs`. Put `events` into the clip, see [Animation](animation.md).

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

Before each blow the boss turns to the enemy with up to 420° per second, runs until 85 % of the reach is left, and gives up when the enemy is still more than 0.8 m out of reach after `chase` seconds. While it waits inside a pattern it turns with 160° per second, which is slow enough to get behind it.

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

Passing into a phase refills its [poise](scripting.md#skaldcombat), forgets a pending answer and is followed by 0.3 s of calm. `clip` may take 15 s at most, then the fight goes on. If no `clip` is given, the new numbers hold at once and nothing is seen: use at least `sends` to change light or music.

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

How the four words are measured:

| `to` | Counts when |
|---|---|
| `"heal"` | The health of its enemy rises by more than 4 % of the maximum between two decisions. Slow healing does not count |
| `"flee"` | The enemy moves away from it with more than 1.2 m/s, for `secs` |
| `"behind"` | The enemy is within 6 m and more than 110° away from its nose, for `secs` |
| `"hits"` | `count` hits within 3 s. After the answer the count begins anew |

The `cooldown` begins when the thing happens, also if `chance` decides against an answer. An answer that cannot begin within 1.5 s of its moment, because a blow or a stagger takes longer, is dropped. There is never more than one waiting.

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
| `ai:tell` | `me, who, foe, attack, secs, act`: it draws back, `secs` until it hurts. nil if the clip has no marker `on` |
| `ai:phase` | `me, who, foe, phase, number, was` |
| `ai:reset` | `me, who`: it went home and is whole again |

In a network game bosses think on the server, and `sound`, `effect` and the circle of `warn` play only there. Pass them on so that every player gets the warning, here with a [message](networking.md#messagename-remote-calls) `warning` that takes `args = ["position"]`:

```lua
local net = require("skald/net")
on("ai:tell", function(ev) net.send_near(ev.who.pos, 60, "warning", ev.who.pos) end)
```

## From a script

`ai.boss(e, o)` takes the same as a table: `ai.boss(e, { team = "temple", hp = 900, attacks = { … }, pattern = { … }, phase = { … } })`. `me.boss.at` is the number of the phase.

## Worked example: a boss room

The door falls shut, a bar shows the health, helpers come in the second phase, and if the player falls everything begins again. The mind is the file at the top of this page with `leash` and `resets`.

```toml
# scenes/temple.toml, add at the end
[[entity]]
name = "gate"
model = "gate"
pos = [0, 3.5, 6]
collider = { shape = "box", size = [1.5, 1.5, 0.2], offset = [0, 1.5, 0] }
```

```lua
-- scripts/temple.luau, in addition to what moves the player
local ai = require("skald/ai")
local combat = require("skald/combat")
local warden, gate = world:find("warden"), world:find("gate")
local shown = 0

local function shut(on)
    local from, to = gate.pos.y, if on then 0 else 3.5
    go(function()
        tween(if on then 0.5 else 1.5, function(k) gate.pos = v3(0, from + (to - from) * k, 6) end)
    end)
end

on("ai:level", function(ev)
    if ev.who == warden and ev.level == "combat" then shut(true) end
end)
on("fury", function(ev)
    cam:shake(0.5)
    for k, x in { -4, 4 } do
        world:spawn({
            name = "acolyte" .. k, character = "acolyte", pos = v3(x, 0, -10),
            parts = { mind = { is = "acolyte" } },
        })
    end
end)
on("ai:reset", function(ev)
    if ev.who == warden then shut(false) end
end)
on("death", function(ev)
    if ev.f.e == warden then shut(false) end
end)

function draw()
    local f, me = combat.of(warden), ai.of(warden)
    if not f or not me or me.level ~= "combat" then return end
    local w, x, y = 800, ui.width / 2 - 400, ui.height - 90
    shown += (f.hp / f.max_hp - shown) * math.min(1, time.dt * 6)
    ui:rect(x, y, w, 12, { 0, 0, 0, 0.6 }, 3)
    ui:rect(x, y, w * shown, 12, { 0.75, 0.12, 0.08, 1 }, 3)
    ui:text(x, y - 12, "The Warden", { size = 26 })
end
```

The `acolyte` has a mind of its own, `like = "melee"`, and the same `team` as the boss. Both share the turns to strike: with the default limit of two, the player never faces three blows at the same time.

## Checking it

```sh
skald check                    # reads every file in minds/, no GPU
skald ai who warden            # phase, patterns, time to read every blow
skald ai why warden            # the same moment in sentences
```

The `boss` part of the answer has this shape:

```json
"boss": {
  "phase": "calm", "doing": "hammer",
  "patterns": [
    { "name": "double", "at": "minds/warden.toml:36", "why": "possible" },
    { "name": "hammer", "at": "minds/warden.toml:39", "why": "cooling down for 3.2 s" }
  ],
  "attacks": [ { "name": "cut", "tell": 0.5 }, { "name": "slam", "tell": 0.9 } ]
}
```

To look at one moment without playing up to it, change its health and go on:

```sh
skald eval "require('skald/combat').of(world:find('warden')).hp = 400"
skald eval "require('skald/ai').notice(world:find('hero'), 'heal')"
```

The second line only does something while the boss is fighting with the hero. A [bot](testing.md) can keep the promise of `least` for you, by looking at every `ai:tell` in the script of the scene and failing if `secs` is too small.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| It stands in front of the player and does nothing | `skald ai who warden`: `no pattern for 3.1 m` means that every pattern has a `near` that is too small. `leaves an opening` is the pause, `waits for a turn` is the [squad](squads.md#turns) |
| Blows end in the air | `reach` in the file is longer than the weapon. Look at the moment of `on` with `skald strip` |
| It always does the same | Only one pattern fits the distance, or the others are cooling down. `patterns` in the answer above says it |
| It looks as if it moved under water before a blow | `least` or `tell` is much longer than the clip takes. Make the drawing back longer in the clip, then it is not stretched |
| The second phase never begins | `below` is a share: 0.5, not 50 |
| It goes home in the middle of the fight | It or its enemy is more than `leash` metres away from the place where the boss stood in the scene |
| It never answers | `near` and `beyond` do not fit, or it fell for it less than `cooldown` seconds ago. `history` in `skald ai who` has an entry `react` for every answer |
| It is hurt during its roar | `guarded = false`, or the phase has no `clip` |

| Message, after the file and the line | What to do |
|---|---|
| `there is no attack 'cutt'. There are: cut, slam` | `moves` uses `name`, and without one the name of the clip |
| `moves needs at least one attack: cut, slam` | There are only pauses in it |
| `near has to be more than beyond` | Without `near` it is the reach of the first attack. A `beyond` above that needs a `near` |
| `two attacks are called 'slash'. Give each a name of its own` | The same clip twice, without `name` |
| `there are two patterns of this name` | |
| `the fight begins with the first phase, it has no 'below'` | |
| `needs 'below', the share of health at which it begins` | Every phase but the first |
| `below has to be less than 0.5 and more than 0` | Phases stand in the order of the fight |
| `patterns: there is no 'rage'. There are: double, hammer, rush` | |
| `a phase needs a pattern with want above 0` | All its patterns are only for answers |
| `with: there is no pattern 'rush'. There are: …` | A `[[react]]` names a pattern, not an attack |

## What it cannot do

- A pattern consists of blows and pauses. Jumps, thrown things and places where the ground burns come from a script that listens to `ai:tell` or `sends`, or from an [ability](abilities.md) in a `[[do]]`.
- One mind has one enemy at a time. With several players it fights the one it knows best, see [`team`](ai.md#mindsnametoml).
- Creatures without a human skeleton fight with the same file, as long as their clips have the marker `on` and the attack names a [bone](beasts.md).

A boss costs as much as any other mind, see [Cost](ai.md#cost).
