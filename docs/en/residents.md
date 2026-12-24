# Residents of an open world

People who have a day of their own, whether somebody watches or not: they get up, open the shop, eat, talk, go home when it rains and lock the door at night. They remember who robbed or helped whom, tell each other, and treat the player accordingly. Far away only where they would be is worked out, and whoever comes back finds them exactly there.

All of it belongs to [villagers and traders](villages.md) and to every other [mind from a text file](ai.md#behaviour-as-a-text-file). Each piece works on its own, and what no key asks for costs nothing.

```toml
# minds/smith.toml
like = "villager"
team = "village"
friends = ["player"]
reports = true              # runs to the watch instead of shouting
far = 200                   # beyond 200 m from every camera only worked out
keys = ["smithy_door"]
plan = [
    [6, "work", "anvil"],
    [12, "eat"],
    { hour = 13, kind = "work", place = "anvil" },
    { hour = 13, kind = "eat", weather = "rain" },
    { hour = 19, kind = "talk", place = "tavern", days = [6, 7] },
    [22, "sleep", "smith_home"],
]
[ties]
ada = 0.6                   # likes her
player = -0.1               # does not trust strangers
[lines]
greet = ["Morning."]
greet_liked = ["Good to see you!"]
greet_theft = ["Keep your hands where I can see them."]
```
```toml
# scenes/village.toml
[nav]
day = 1200                  # a day lasts 20 minutes
hour = 7
[[nav.door]]
name = "smithy_door"
hours = [6, 19]
[[nav.spot]]
name = "anvil"
kind = "work"
pos = [4, 0, 2]
tool = "hammer"
clip = "hammering"
begin = "pick_up"
only = ["smith"]
[[nav.spot]]
name = "smith_home"
kind = "sleep"
pos = [6, 0, 9]             # before the front door
inside = true
```

The scene `koepfe_leben` of the lab shows all of it but the doors, `skald recipe koepfe_leben` prints it.

## The clock

Everybody lives by one clock, `ai.spots.hour`. What drives it, first match:

1. `day` in [`[nav]`](ai.md#nav-in-the-scene-file) or `ai.spots.day`: the seconds a day lasts.
2. The time of [`[sky]`](weather.md), so that people get up with the sun you see. That ends when a script sets `ai.spots.hour`, and does not begin if `[nav]` has an `hour`.
3. Nothing. The clock stands until a script sets it.

| `ai.spots` | Meaning |
|---|---|
| `hour`, `day` | Time from 0 to 24, and length of a day in seconds |
| `date` | Which day it is, 1 is the first. It goes up whenever the hour begins again from a smaller number |
| `week`, `weekday()` | Days of a week, 7, and which one it is today, 1 to 7 |
| `rate` | Hours per second at the moment, read only |

When the player sleeps until morning, put the clock forward while the picture is dark. The sun goes along, and everybody with a plan is where that hour finds them:

```lua
ai.skip_to(7)
```

If a script sets the hour itself, only those with [`far`](#far-away) are moved. `ai.arrange()` does it for the others.

Hour and date are part of a [save](saving.md).

## The plan of a day

The last entry whose hour has come and that fits today is what somebody does. An entry is `[hour, kind]`, `[hour, kind, place]` or a table:

| Key | Default | Meaning |
|---|---|---|
| `hour` | required | From when on |
| `kind` | required | Kind of [spot](ai.md#navspot) |
| `place` | none | Name of a spot of its own, where it stays until something else is due |
| `days` | every day | Days of the week, `[6, 7]` |
| `weather` | any | `"rain"`: only in bad weather, `"fine"`: only otherwise. What counts as bad is in [Weather](villages.md#weather) |
| `chance` | 1 | On so many days out of 1. Whoever goes today goes all day, also after loading |

Put special entries after the usual one of the same hour. One entry without `days`, `weather` and `chance` has to be there. If everything of a kind is taken or closed, people stroll around until something is free.

## Places

[`[[nav.spot]]`](ai.md#navspot) says who may use it (`only`), when (`open`), what they hold (`tool`) and how they sit down and get up (`begin`, `finish`). A place at a spot is taken from the moment somebody sets out for it.

`inside = true` is a house without an inside: put `pos` before the front door. Whoever uses it is gone until they come out, bothers nobody, cannot be hurt, sees no crime and is safe from enemies.

### Doors with hours

A [`[[nav.door]]`](ai.md#navdoor) with `hours = [6, 19]` is locked for the rest of the day, and nobody finds a way through it. The event `ai:door` tells a script. `keys = ["smithy_door"]` in a mind opens it at any time, and it closes behind them. Whoever is still inside at closing time needs a key as well, so let `open` of the spots inside end a little earlier.

## What people remember

Everybody with `law`, `ties` or `remembers` keeps in mind what others did: the twelve deeds that count most. A villager has `law` from the beginning.

| Deed | Worth | How it comes about |
|---|---|---|
| `theft`, `assault` | −0.4, −0.6 | By themselves, see [Crimes](villages.md#crimes) |
| `murder` | −1.2 | One of them is killed by somebody who was no enemy |
| `defence` | 0.25 | A player kills an enemy of theirs |
| `trespass`, `help`, `gift` | −0.15, 0.3, 0.2 | A script says so |

```lua
ai.deed(hero, "gift", { whom = ada })                -- good or bad, how many saw it
ai.crime(hero, { what = "trespass", pos = gate.pos, of = "village" })   -- and the watch comes
```

`ai.deed` takes `whom` (to whom it happened), `pos` (where, if not at the one who did it) and `of` (only this team). As with a crime, somebody has to see it. What happened to somebody they like weighs more, to somebody they dislike less.

When two [talk](villages.md#talking), the one who speaks passes on the most important thing the other does not know yet. It counts a little less, depends on how much they trust the one who tells it, and goes from mouth to mouth three times at most. The event `ai:gossip` says who told whom about what. With time everything fades.

### `people.toml`

Changes the built-in deeds or adds others. The file stands beside `game.toml` and is not needed.

```toml
[deed.theft]
worth = -0.6
[deed.fixed_the_well]
worth = 0.5
fades = 30
```

### `[deed.<name>]`

| Key | Default | Meaning |
|---|---|---|
| `worth` | −0.3 | By how much they like somebody less or more for it |
| `spreads` | 0.6 | How much they like to talk about it, 0 to 1. 0: they keep it to themselves |
| `fades` | 4 | Days until it counts half |
| `fine` | 20 | What it costs to be forgiven, for `ai.fine` |

## Likes and dislikes

How somebody thinks of somebody goes from −1 to 1: what `[ties]` says, plus everything they remember.

```toml
[ties]              # the name comes first, then the mind, then the team
ada = 0.6
wolf_hunter = 0.2
player = -0.1
```

| From a script | |
|---|---|
| `ai.opinion(ada, hero)` | What she thinks of the hero |
| `ai.standing(hero, "village")` | The reputation: the mean of everybody of this team who is there |
| `ai.fine(hero, "village")` | What it costs to be forgiven for everything they know |
| `ai.settle(hero, "village")` | Paid: nobody looks for the hero any more, and the memories count a quarter. Gives back the sum |

In conditions of [conversations](dialogue.md) and [quests](quests.md) the player is always meant: `opinion("ada") > 0.3`, `standing("village") < 0`, `wanted()`, `fine_of("village")`, and as an instruction `settle("village")`.

What people say follows from it. For each occasion in `[lines]` there may be further lists: `greet_theft` for somebody they remember for that, `greet_liked` from 0.25 on, `greet_disliked` from −0.25 down. The same goes for `bye`, `refuse` and `talk`. A villager with `greet` in `[lines]` looks at a player who passes by and says it, without stopping.

A trader with `refuses = -0.5` sells nothing to somebody it likes no more than that: `ai:refuse` comes instead of `ai:greet`, and `me.guest` stays nil.

## Running for help

A witness with `reports = true` does not shout. It runs to the nearest of its people who has `law` and can fight, otherwise to a spot of the kind `alarm`, and only when it arrives the culprit is wanted. Whoever stops it on the way gets away with it. Those who fight themselves act at once. The event `ai:report` tells when it sets out.

## Far away

`far = 200` in a mind: beyond 200 m from every camera, or from every player on a server, its body is hidden and stands still, and once per second is worked out where it would be: which entry of the plan is due, which free spot it would take, how far it has come on its way there, along the real way through the world. As soon as somebody comes closer than 85 percent of that distance it goes on from there, sitting where it would sit and walking where it would walk. A patrol with a `route` goes on along its route.

The same rule decides where people are when the scene begins, when their [zone](scene-format.md#zone-parts-of-a-large-world) comes back and when the clock is put forward: at their place, or on the way if they would not have arrived yet.

- Take a distance at which nobody sees them vanish: 150 to 250 m on open ground, less in a city.
- Only whoever is calm and does what the plan says is hidden. A fight, a chase, somebody on the way to report and a [companion](companions.md) stay.
- Far away nobody sees crimes or passes on news.
- Two ways per frame are searched at most, the others wait a moment.

`skald ai load` counts them as `only_computed`.

## Asking about it

```sh
skald ai why ada              # with the plan, the place, and what she remembers
skald ai opinions hero        # who likes the hero, who knows what, reputation per team
skald eval "ai.spots.hour = 21.9"
```

## Events

| Event | When | Values |
|---|---|---|
| `ai:shop` | a trader opens or closes the stall | `me`, `who`, `open` |
| `ai:greet`, `ai:bye`, `ai:refuse` | a player comes, goes, or gets nothing | `me`, `who`, `by`, `line`, `opinion` |
| `ai:door` | a door is unlocked or locked by the clock | `name`, `open`, `who`: the door |
| `ai:deed` | `ai.deed` was called, or an enemy was killed for them | `who`, `what`, `whom`, `seen` |
| `ai:gossip` | somebody told somebody else | `me`, `who`, `to`, `about`, `name`, `what` |
| `ai:report` | a witness runs for help | `me`, `who`, `by`, `what`, `to` |

What everybody remembers, where they are and how long they stay is part of a [save](ai.md#saves).
