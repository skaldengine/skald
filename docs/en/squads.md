# Squads

Characters with the same `squad` act together: they share what they know, divide the work, wait for each other, call out what they do, and look for a lost enemy in different places. It works with every [archetype](ai.md#archetypes) that fights, from a text file or from a script.

```toml
# minds/raider_archer.toml
like = "archer"
team = "raiders"
squad = "raiders"
cover = true                # shoots from behind things
arrow = "arrow"
[bow]
clip = "shoot"
at = 0.55
[tactics]
advance = 9                 # moves up from cover to cover, to 9 m from the enemy
morale = 0.4                # falls back when only 40 percent are left
```

The scene `koepfe_trupp` of the lab shows all of it, `skald recipe koepfe_trupp` prints it.

A squad needs nothing but the word: `squad = "raiders"` in two minds is one. Without it everybody fights alone, which is right for animals, for a duel, and for guards who are meant to be lured away one by one. A [boss](bosses.md) with helpers needs no squad either: turns are shared with everybody who has the same enemy.

## Step by step

Take two fighters that work alone, as in [Characters that think](ai.md), and three archers.

| Step | Add | What you see |
|---|---|---|
| 1 | `squad = "raiders"` in every mind | One sees you, and half a second later all within 30 m come. One of the fighters walks around you |
| 2 | `cover = true` for the archers | They stand behind things and step out to shoot |
| 3 | `[tactics]` with `advance = 9` | One archer runs to the next cover, the others shoot, then the next one runs |
| 4 | `together = true` | The fighters in front wait until the one at your side has arrived |
| 5 | `morale = 0.4`, `rally = [0, 0, -12]` | When two of five are left, they run to that place and come back after 15 s |
| 6 | `on("ai:say", …)` in the script | They can be heard doing it |

Between two steps let them fight against a player who does not strike back, and read `skald ai squads`:

```json
{ "squads": [ { "name": "raiders", "state": "fight", "waits": false, "members": [
  { "name": "raider1", "role": "press", "task": "is closest and keeps the enemy busy", "level": "combat", "doing": "fight > circle" },
  { "name": "raider2", "role": "flank", "task": "goes around while others press", "level": "combat", "doing": "fight > flank" },
  { "name": "raider3", "role": "cover", "task": "covers raider4", "level": "combat", "doing": "fight > shoot" }
] } ] }
```

## What they agree on

[`[tactics]`](ai.md#tactics) in a mind belongs to its whole squad, so one member is enough to say it. From a script it is `ai.squad("raiders", { advance = 9, together = true })`.

| Key | Without it | With it |
|---|---|---|
| `flankers` | One goes around | So many go around. 0: nobody does |
| `together` | Everybody strikes as soon as there is a turn | Nobody strikes before somebody stands at the side of the enemy |
| `advance` | Archers stay at the distance they like | Archers move up one after the other, to this distance in metres |
| `morale`, `rally`, `regroup` | They fight to the last | Too many losses, and they fall back to `rally` for `regroup` seconds |

All keys with their defaults are listed under [`[tactics]`](ai.md#tactics). What two members say differently, the one who joins last decides. Without `rally` they gather where the first one of the squad was at the start, without `regroup` for 15 s. `advance` needs [cover](ai.md#cover), which is looked for once when the squad comes into being.

The share for `morale` is counted from everybody who ever joined and did not leave on purpose. When the time to regroup is over, those who are left are the new whole.

## Tasks

Whoever fights in a squad has a task, `me.role`. It is given out anew every four to seven seconds, and at once when somebody joins, falls or arrives. `me.task` is the reason, in words.

| `me.role` | Who | What |
|---|---|---|
| `"press"` | The closest, as many as may strike at once | Attacks from the front and keeps the enemy busy |
| `"flank"` | The next `flankers` ones. Among archers alone, one at a time | Walks around the enemy and comes from the side |
| `"advance"` | One archer at a time, with `advance` | Runs to the next cover that is closer |
| `"cover"` | The other archers | Shoot faster but less exactly, so that the one who runs gets through |
| `"hold"` | Everybody else | Waits in a circle |
| `"withdraw"` | Everybody, when too many fell | Falls back to the others |

The reasons in `me.task` are fixed sentences: `is closest and keeps the enemy busy`, `goes around while others press`, `waits for room at the front`, `its turn to move, the others shoot`, `covers raider4`, `is alone`, `has an enemy of its own`, `falls back while the others shoot`, `searches an area of its own`, `finds no way around`.

Whoever goes around takes the side on which it already stands. Two who go around take different sides. It walks between 3 and 7 m from the enemy until it stands more than 80° away from the front.

### One runs, the others shoot

With `advance` the archer whose turn it is asks for cover, the nearest one who shoots answers, and when it has arrived the next one goes. It takes a place behind something if there is one from which it can shoot, and otherwise simply comes closer, at most 12 m at once. An archer with `stay = true` never runs, but gives cover to the others.

Two never run to the same place: whoever is on the way counts as standing where it wants to go.

### Nobody before the flank

With `together` those in front keep their distance until the flank is in place. They stop waiting when seven seconds have passed, when the enemy comes closer than 2 m, or when one of them is hurt. After that it takes at least 20 seconds until they wait again.

### Falling back

Archers do not all turn their backs at once: one half shoots while the other half runs, and every four seconds or so they change. Fighters without a bow run at once. At the rally point they wait until `regroup` is over, and then count again from those who are left.

## Searching

When the enemy is out of sight for longer than `lose` seconds, the squad divides the surroundings of the last place it was seen into areas about 9 m apart. Each member takes one of its own, first those in the direction in which the enemy ran and those that cannot be seen from there. What somebody looks into while walking past is done for everybody. When all areas are clear, the search goes one ring further out, up to about 36 m. It ends after `search` seconds.

If one of them sees the enemy again, all within 30 m know where it is. Whoever hears something new begins the search anew at that place. Somebody without a squad searches in the same way, alone.

The search is not all-knowing: areas that somebody running with 4.5 m/s cannot have reached yet come later. An area counts as clear when somebody walks past within 6 m and can see it.

## What they call

Everything they tell each other is an event for the game. Hang voices, subtitles or gestures on it:

```lua
local LINES = { ["cover me"] = "Cover me!", ["covering"] = "Go, go!", ["man down"] = "They got one of us!" }
on("ai:say", function(ev)
    local line = LINES[ev.what]
    if line then print(ev.who.name, "to", ev.to and ev.to.name or "all", line) end
end)
```

| `what` | When |
|---|---|
| `"flank left"`, `"flank right"` | It goes around the enemy |
| `"cover"` | It begins to shoot for the others |
| `"moving up"` | It is its turn to move up |
| `"cover me"` | It runs now. `to`: whom it asks |
| `"covering"` | The answer. `to`: who asked |
| `"in place"` | The one that moved up has arrived, the next one may go |
| `"now"` | The waiting is over, usually because the flank is in place |
| `"man down"` | One of them fell. `pos`: where |
| `"spread out"` | They begin to search |
| `"clear"` | Nobody is in this area. `pos`: where. At most every five seconds |
| `"fall back"` | Too many fell |
| `"alarm"` | It runs to the bell |

Every event also has `me`, `who` (the entity), `foe` (the enemy, if there is one) and `squad` (the name). Your own options call with `ai.say(me, "reloading")`; `{ to = other, pos = place, quiet = 5 }` as the third value says to whom and where, and keeps the squad from calling the same again for five seconds.

Further events of a squad:

| Event | When | Values besides `me` and `who` |
|---|---|---|
| `ai:call` | Somebody has seen an enemy and calls. At most every four seconds | `foe`, `squad` |
| `ai:broken` | Too many fell | `squad` |
| `ai:alarm` | Somebody with `help` has reached the bell | `pos`, `heard`: how many know now |

In `ai:say` the value `squad` is the name, in the two events above it is the squad itself, with `squad.name`, `squad.list` and `squad.state`.

## Turns

Not everybody attacks at once. `ai.limit` says how many may, per enemy: `{ melee = 2, ranged = 2, charge = 1 }`. The others circle and wait. Between the blows of two attackers against the same enemy there are at least `ai.gap = { melee = 0.6, ranged = 0.5 }` seconds, so that both can be dodged.

Your own options ask with `ai.ask(me, foe, "melee", priority)`, which is true while they have the turn. When the blow begins, `ai.hold(me)` keeps the turn however long it takes, `ai.space(me, foe, "melee")` waits for the gap, and `ai.free(me)` in `exit` gives the turn back.

| Function | |
|---|---|
| `ai.ask(me, foe, kind, priority)` | Asks, and is true as long as it has the turn. Ask again every time in `want`: a request counts for 0.6 s, a turn for at least 1.2 s |
| `ai.hold(me)` | Keeps it until `ai.free`, for a blow that takes longer |
| `ai.space(me, foe, kind)` | Waits inside `run` until the last blow of another one is `ai.gap` old, 3 s at most |
| `ai.free(me)` | Gives it back. Always in `exit`, otherwise the others wait |

Turns are handed out every 0.1 s to whoever has the highest priority. Each second of waiting adds 0.25, so that nobody waits for ever. A kind of your own works at once, with one turn at a time until `ai.limit.grab = 2` says more.

```lua
ai.limit.melee = 1                 -- a duel with an audience
ai.gap.melee = 1.2                 -- and more time between two blows
```

These numbers hold for everybody in the scene, so set them in its script. Make them part of the difficulty: two at once is demanding, three is hard to survive without a way to hit several.

## Walking in formation

`ai.squad("yard"):formation("wedge", { gap = 1.5, speed = 2 })` makes the others follow the first: `"column"`, `"line"`, `"wedge"` or `{ { right, back }, … }`.

| Value | Default | |
|---|---|---|
| `gap` | 1.5 | Metres between two |
| `wide` | none | For `"column"`: two side by side, this far to each side |
| `speed` | 2.4 | m/s, at most |

It is an order for one moment, not a state: after a fight, or when the leader falls, give it again. A squad on patrol that keeps its shape gives the first one a `route` and calls `formation` when `ai:level` goes back to `"calm"`:

```lua
local ai = require("skald/ai")
local function line_up() ai.squad("yard"):formation("column", { gap = 1.8 }) end
function start() go(function() wait(0.5) line_up() end) end
on("ai:level", function(ev)
    if ev.level == "calm" and ev.me.squad and ev.me.squad.name == "yard" then line_up() end
end)
```

Without a script the block [`follow`](ai.md#blocks) in a `[[do]]` does it, with a place for each one behind the leader.

## Asking why

```sh
skald ai why raider2          # in sentences: enemy, what it does and why, task, who else is there, what it did not do
skald ai squads               # every squad: state, members with their tasks, how much is searched
```

A squad is in one of the states `"calm"`, `"fight"`, `"search"` and `"withdraw"`. The same from a script: `ai.why(name)` and `ai.squads()`.

## Worked example: a camp

Five raiders around a fire. Two fighters hold the front, three archers move up, and a fighter who meets you alone runs to the bell first.

```toml
# minds/raider.toml
like = "melee"
team = "raiders"
squad = "raiders"
hp = 50
help = "bell"               # whoever is alone runs to the bell first
[tactics]
flankers = 1
together = true
morale = 0.4
rally = [0, 0, -14]
regroup = 20
[clips]
calm = "stand"
combat = "fight"
hurt = "hit"
death = "die"
[[attacks]]
clip = "slash"
damage = 12
reach = [0.8, 1.9]
```
```toml
# scenes/camp.toml, add at the end
[nav]
[[nav.spot]]
name = "bell"
kind = "bell"
pos = [6, 0, -14]
clip = "ring"
[[entity]]
name = "raider1"
character = "raider"
pos = [-2, 0, -4]
parts.mind = { is = "raider" }
[[entity]]
name = "raider2"
character = "raider"
pos = [2, 0, -4]
parts.mind = { is = "raider" }
[[entity]]
name = "archer1"
character = "archer"
pos = [-6, 0, -8]
parts.mind = { is = "raider_archer" }
[[entity]]
name = "archer2"
character = "archer"
pos = [6, 0, -8]
parts.mind = { is = "raider_archer" }
[[entity]]
name = "archer3"
character = "archer"
pos = [0, 0, -11]
parts.mind = { is = "raider_archer" }
```
```lua
-- scripts/camp.luau, in addition to what moves the player
local VOICE = {
    ["man down"] = "shout_down", ["fall back"] = "shout_back", ["cover me"] = "shout_cover",
    ["covering"] = "shout_go", ["flank left"] = "shout_left", ["flank right"] = "shout_right",
}
on("ai:say", function(ev)
    local sound = VOICE[ev.what]
    if sound then audio:play(sound, { pos = ev.who.pos }) end
end)
on("ai:alarm", function(ev) audio:play("bell", { pos = ev.pos }) end)
```

What the player hears is what they do. That is the cheapest way to make enemies look clever: a flank that comes without a call feels unfair, with a call it is a warning.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| Everybody attacks at once | They have no `squad` and different enemies, or `ai.limit` was raised. Turns count per enemy |
| Nobody attacks | `together`, and the flank finds no way: after 7 s they begin anyway. If not, `skald ai why` says `waits for a turn`: an option of your own did not call `ai.free` |
| Archers never move up | No `advance`, `stay = true`, or they are nearer than `advance` + 3 m already |
| They run into the open | There is no cover from which they could shoot. `skald ai show cover` draws what the mesh knows |
| The squad runs away at the first loss | `morale` is a share: with two members and 0.5 one death is enough |
| They run to a place behind the enemy | Set `rally`. Without it that is where the first one stood at the start |
| Two camps act as one | They have the same word under `squad`. Every camp needs its own: `parts.mind = { is = "raider", set = { squad = "camp2" } }` |
| Somebody far away does not come | A call reaches 30 m. For more use `help` with a bell (70 m) or `ai.alarm(me, radius)` |

Limits: a squad has one main enemy, the one most of its members fight. Whoever has another one fights alone, with the task `has an enemy of its own`. There are no orders from a leader who gives a plan: tasks follow from where everybody stands. Beyond 60 m from every camera a squad plans every 1.5 s instead of every 0.5 s.
