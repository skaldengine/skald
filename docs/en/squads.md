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

## What they agree on

[`[tactics]`](ai.md#tactics) in a mind belongs to its whole squad, so one member is enough to say it. From a script it is `ai.squad("raiders", { advance = 9, together = true })`.

| Key | Without it | With it |
|---|---|---|
| `flankers` | One goes around | So many go around. 0: nobody does |
| `together` | Everybody strikes as soon as there is a turn | Nobody strikes before somebody stands at the side of the enemy |
| `advance` | Archers stay at the distance they like | Archers move up one after the other, to this distance in metres |
| `morale`, `rally`, `regroup` | They fight to the last | Too many losses, and they fall back to `rally` for `regroup` seconds |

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

## Turns

Not everybody attacks at once. `ai.limit` says how many may, per enemy: `{ melee = 2, ranged = 2, charge = 1 }`. The others circle and wait. Between the blows of two attackers against the same enemy there are at least `ai.gap = { melee = 0.6, ranged = 0.5 }` seconds, so that both can be dodged.

Your own options ask with `ai.ask(me, foe, "melee", priority)`, which is true while they have the turn. When the blow begins, `ai.hold(me)` keeps the turn however long it takes, `ai.space(me, foe, "melee")` waits for the gap, and `ai.free(me)` in `exit` gives the turn back.

## Walking in formation

`ai.squad("yard"):formation("wedge", { gap = 1.5, speed = 2 })` makes the others follow the first: `"column"`, `"line"`, `"wedge"` or `{ { right, back }, … }`.

## Asking why

```sh
skald ai why raider2          # in sentences: enemy, what it does and why, task, who else is there, what it did not do
skald ai squads               # every squad: state, members with their tasks, how much is searched
```

A squad is in one of the states `"calm"`, `"fight"`, `"search"` and `"withdraw"`. The same from a script: `ai.why(name)` and `ai.squads()`.
