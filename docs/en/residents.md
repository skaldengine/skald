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

A person who only stands at one place needs none of this: a clip in the scene and the part [`use`](building-blocks.md#use) are enough. Guards and enemies have [archetypes of their own](ai.md#archetypes), but `far`, `keys`, `ties` and `remembers` work for them too.

## Step by step

Begin with one person, one spot and a short day. With `day = 240` an hour lasts ten seconds, and a whole day four minutes.

```toml
# minds/ada.toml
like = "villager"
team = "village"
plan = [[6, "work"], [20, "sleep"]]
```
```toml
# scenes/village.toml, add at the end
[nav]
day = 240
hour = 5
[[nav.spot]]
kind = "work"
pos = [4, 0, 2]
[[nav.spot]]
kind = "sleep"
pos = [6, 0, 9]
inside = true
[[entity]]
name = "ada"
character = "ada"
pos = [0, 0, 3]
parts.mind = { is = "ada" }
```

| Step | Add | What you see |
|---|---|---|
| 1 | as above | Ada walks to the house and is gone. Around six they come out, stand at the first spot, and go home at eight in the evening |
| 2 | `clip` and `tool` at the spot | They hammer instead of standing there, with a hammer in the hand |
| 3 | `greet` in `[lines]`, and `on("ai:greet", …)` in the script | Ada looks at a player within 3.5 m and has something to say, once a minute at most |
| 4 | `hp = 30` and `friends = ["player"]` | Strike them, and you are [wanted](villages.md#crimes) |
| 5 | `reports = true`, and a guard with `law` | Now Ada has to reach the guard first |
| 6 | `far = 200` | Nothing. `skald ai load` says that somebody is only computed when you walk away |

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

What moves the clock and what does not:

- Whoever sets `hour` to a smaller number has begun the next day. A clock does not go backwards.
- Whoever sets it forward by more than 0.4 hours more than would have passed has skipped time: those with `far` are where that hour finds them.
- `ai.skip_to(7)` at three in the afternoon goes to the next morning, at five in the morning to seven of the same day.
- When rain begins, bad weather holds from a strength of 0.25 on and ends below 0.1, so that nobody runs in and out in a drizzle.

```sh
skald eval "return { require('skald/ai').spots.hour, require('skald/ai').spots.date }"
```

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

Each person begins an entry of the plan a little early or late, by up to half of [`spread`](villages.md#keys) hours, always by the same time. Before the first hour of the day the last entry of the day before still holds: whoever has `[22, "sleep"]` as the last line sleeps after midnight too.

What decides which spot somebody takes, among those within 80 m of the right kind: the nearest one. The one used last counts as 25 m further away, one where somebody already stands and has room for more as 12 m closer. A name in the plan reaches 500 m.

```toml
# minds/ada.toml, a richer plan
plan = [
    [6, "work"],
    [12, "eat"],
    [13, "work"],
    { hour = 13, kind = "talk", days = [7] },                    # every seventh day off
    { hour = 13, kind = "fish", weather = "fine", chance = 0.3 },  # about every third day
    [20, "sit"],
    [22, "sleep", "bed_ada"],
]
```

## Places

[`[[nav.spot]]`](ai.md#navspot) says who may use it (`only`), when (`open`), what they hold (`tool`) and how they sit down and get up (`begin`, `finish`). A place at a spot is taken from the moment somebody sets out for it.

`inside = true` is a house without an inside: put `pos` before the front door. Whoever uses it is gone until they come out, bothers nobody, cannot be hurt, sees no crime and is safe from enemies.

### Doors with hours

A [`[[nav.door]]`](ai.md#navdoor) with `hours = [6, 19]` is locked for the rest of the day, and nobody finds a way through it. The event `ai:door` tells a script. `keys = ["smithy_door"]` in a mind opens it at any time, and it closes behind them. Whoever is still inside at closing time needs a key as well, so let `open` of the spots inside end a little earlier.

### Shops

`like = "trader"` stands at the stall during `open` and lives by `plan` afterwards.

| Key | Default | Meaning |
|---|---|---|
| `stall` | `"trade"` | Kind or name of the spot. Without such a spot the stall is where the trader stood at first |
| `open` | always | `[from, to]`, hours. May go past midnight |
| `greet` | 3.5 | Metres from which a customer is greeted. They count as gone 1.5 m further out |
| `refuses` | none | Sells nothing to somebody it likes no more than this |
| `lines` | none | `greet`, `bye`, `refuse`, also with `_liked`, `_disliked` and `_theft` behind it |
| `yaw` | as in the scene | Where it looks while nobody is there |
| `call` | 30 | Metres in which its people hear it when it is attacked |
| `safe`, `shy`, `speed` | none | How it flees, as for a [civilian](ai.md#archetypes) |

Fields of the mind for your script: `me.open`, `me.guest` (the customer, nil if there is none or if it refuses).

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

A witness sees 25 m far and 80° to each side, within 3 m also behind its back. Walls hide a deed. What happened to the witness itself counts 1.3 times, what happened to somebody it likes with 1 up to 1.6 times, to somebody it cannot stand as little as 0.2 times. Hearsay counts between 0.4 and 1 of that, by how much they like the one who tells it. After `fades` days it counts half, after twice as many a quarter. When more than `remembers` deeds come together, the least important one is forgotten.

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

Errors of this file: `people.toml: [deed.theft] has to be a table`, `people.toml: [deed.theft]: fades has to be more than 0 days`, and for a wrong name in a script `there is no deed 'gfit'. Add [deed.gfit] to people.toml. There are: assault, defence, …`. A crime may have any name: without a section of its own it has the defaults of the table.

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

Which line is chosen: first the one for the deed that counts most, then the one for how it likes the other, then the plain one. A line may be a list, one of which is taken, or a single text.

## Running for help

A witness with `reports = true` does not shout. It runs to the nearest of its people who has `law` and can fight, otherwise to a spot of the kind `alarm`, and only when it arrives the culprit is wanted. Whoever stops it on the way gets away with it. Those who fight themselves act at once. The event `ai:report` tells when it sets out.

It looks for help within 120 m, runs with 4.4 m/s, and gives up after 60 s. If it cannot get there after three tries, or if there is neither a guard nor an `alarm` spot, it shouts where it stands. Then everybody of its team within 40 m who has `law` knows the culprit.

## Far away

`far = 200` in a mind: beyond 200 m from every camera, or from every player on a server, its body is hidden and stands still, and once per second is worked out where it would be: which entry of the plan is due, which free spot it would take, how far it has come on its way there, along the real way through the world. As soon as somebody comes closer than 85 percent of that distance it goes on from there, sitting where it would sit and walking where it would walk. A patrol with a `route` goes on along its route.

The same rule decides where people are when the scene begins, when their [zone](scene-format.md#zone-parts-of-a-large-world) comes back and when the clock is put forward: at their place, or on the way if they would not have arrived yet.

- Take a distance at which nobody sees them vanish: 150 to 250 m on open ground, less in a city.
- Only whoever is calm and does what the plan says is hidden. A fight, a chase, somebody on the way to report and a [companion](companions.md) stay.
- Far away nobody sees crimes or passes on news.
- Two ways per frame are searched at most, the others wait a moment.

`skald ai load` counts them as `only_computed`.

Before a script moves a resident by hand, look at `me.trip`: it is there while somebody is only computed. `me.hidden` is true for somebody inside a house or far away.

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

## Worked example: a thief, a guard and a shop

A village with a smith, a guard and a trader. The player can steal a loaf, is reported, and can pay for it.

```toml
# minds/guard.toml
like = "guard"
team = "village"
friends = ["player"]
law = 90
hp = 80
route = [[0, 0, 0], [10, 0, 0], [10, 0, 10]]
[[attacks]]
clip = "slash"
damage = 12
reach = [0.8, 1.9]
```
```toml
# minds/baker.toml
like = "trader"
team = "village"
friends = ["player"]
law = 60
reports = true
open = [8, 18]
refuses = -0.2
plan = [[0, "sleep"], [18, "talk"], [22, "sleep"]]
[lines]
greet = ["Fresh bread!"]
greet_disliked = ["What do you want?"]
bye = ["Come back soon."]
refuse = ["Not for thieves."]
```
```toml
# scenes/village.toml, add at the end
[[entity]]
name = "loaf"
model = "bread"
pos = [5, 1, -7]
tags = ["village"]          # belongs to them: taking it is theft
parts.pickup = {}
```
```lua
-- scripts/village.luau, in addition to what moves the player
local ai = require("skald/ai")
local hero = world:find("hero")
local bubble = {}
store.coins = store.coins or 50

local function says(who, line)
    if line then bubble[who.id] = { who = who, line = line, till = time.now + 3 } end
end
for _, name in { "ai:greet", "ai:bye", "ai:refuse", "ai:talk" } do
    on(name, function(ev) says(ev.who, ev.line) end)
end
on("ai:crime", function(ev) says(ev.who, "Thief!") end)

-- Called when the player speaks to the guard
function pay()
    local sum = ai.fine(hero, "village")
    if sum > 0 and store.coins >= sum then store.coins -= ai.settle(hero, "village") end
end

function draw()
    for id, b in bubble do
        if time.now > b.till or not b.who.alive then
            bubble[id] = nil
            continue
        end
        local x, y, seen = ui:project(b.who.pos + UP * 2.1)
        if seen then ui:text(x, y, b.line, { size = 24, align = 0.5 }) end
    end
end
```

Take the loaf where the baker can see it, and follow them: they run to the guard, and only then the guard comes. Take it while nobody looks, and nothing happens. After `pay()` the baker sells again, because the memory counts only a quarter.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| Nobody moves | No `[nav]`, or the clock stands: neither `day` nor `[sky]`. Look at `ai.spots.rate` |
| They stroll around instead of working | No free spot of this kind within 80 m, or `only` and `open` rule them out. `skald ai why ada` names what is due |
| Everybody goes to the same place | One spot with one place, and the others wait. Raise `places` and give it a `ring` |
| The hammer hangs in the knee | `bone` of the spot, or the origin of the model is not at its grip |
| A thief is not noticed | The team has no `friends = ["player"]` and sees an enemy anyway, the thing lacks the tag, or nobody with `law` saw it. `ai.crime` returns how many did |
| They vanish in front of the camera | `far` is too small for this view |
| A shop never opens | `skald ai why baker`: is there a way to the stall? A door with `hours` and no key? |

| Message | |
|---|---|
| `minds/ada.toml.plan has to be a list of hours and kinds of spots: [[6, "work"], [19, "sit"]], with a name for a place of its own: [22, "sleep", "bed_3"]` | |
| `….plan needs one entry without days, weather and chance, for when none of the others fits` | |
| `….plan[4]: weather has to be "rain" or "fine", not "snow"` | Snow counts as rain |
| `….plan[4]: days are numbers, 1 is the first` | |
| `….ties.ada has to be a number from -1 (hates) to 1 (likes)` | |

Limits: residents have no needs such as hunger or money, only a plan. They do not buy from each other. Whoever is only computed takes the way without looking at doors that opened or closed meanwhile. For thousands of people there is [simulation](simulation.md).
