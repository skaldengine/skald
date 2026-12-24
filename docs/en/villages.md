# Villages

People who live somewhere: they work, eat and sleep at their hours, stop for a chat when they meet, go under a roof when it rains, keep away from fights and remember a thief. A villager is a mind from a text file, like every other [character that thinks](ai.md#behaviour-as-a-text-file). Plans for certain days, shops, reputation, and what happens far from the player are in [Residents](residents.md).

```toml
# minds/farmer.toml
like = "villager"
team = "village"
friends = ["player"]
plan = [[6, "work"], [12, "eat"], [13, "work"], [19, "talk"], [22, "sleep"]]
[clips]
talk = "talk"
[lines]
talk = ["Cold today.", "The well is low again."]
```
```toml
# scenes/village.toml
[nav]
[[nav.spot]]
kind = "work"
pos = [4, 0, 2]
clip = "hammer"
[[nav.spot]]
name = "bed_ada"
kind = "sleep"
pos = [-6, 0, 8]
clip = "lie"
[[entity]]
name = "ada"
character = "farmer"
pos = [0, 0, 3]
parts.mind = { is = "farmer", set = { plan = [[6, "work"], [21, "sleep", "bed_ada"]] } }
```

`day = 1200` under `[nav]` makes a day last 20 minutes, and with `[sky]` they live by the sun, see [The clock](residents.md#the-clock). From a script a villager is `ai.villager(e, { … })` with the same keys. The game `labor` has a village of thirty: `skald --game labor play --scene koepfe_dorf`.

Use villagers when people should live side by side and react to each other. For a crowd that only fills a street a [simulation](simulation.md) costs far less, and for one person with a script of their own the [parts](building-blocks.md) are enough.

## Step by step

Three people, one well, one roof. Everything else is added while `skald dev` runs.

**1. They work and talk.** Put three spots into the scene, and the same mind into three entities:

```toml
# scenes/village.toml, add at the end
[[nav.spot]]
kind = "work"
pos = [0, 0, 0]
ring = 1.6                  # three around the well, facing it
places = 3
stay = [20, 40]
[[nav.spot]]
kind = "talk"
pos = [8, 0, 4]
ring = 1.2
places = 4
[[entity]]
name = "ben"
character = "farmer"
pos = [6, 0, -3]
parts.mind = { is = "farmer" }
[[entity]]
name = "cara"
character = "farmer"
pos = [-5, 0, 4]
parts.mind = { is = "farmer" }
```

Two who meet on the way stop, turn to each other and take turns.

**2. They go under a roof.** Build something with a `collider` more than 1.9 m above a spot of the kind `shelter`, then let a storm rise. The scene needs a [`[weather]`](weather.md) table for that:

```sh
skald eval "world.weather:set('storm', 5)"
```

**3. They keep out of trouble.** Start a fight within 14 m: they walk away, turn round and watch. After 8 s without a blow they go back to what they did.

**4. They have something to lose.** `hp = 30` and `friends = ["player"]` in the mind. Strike one of them, and whoever saw it shouts. With a guard that has `law` it becomes a chase.

**5. They know each other.** Names under `[ties]`, news in `me.data.news`, [what they remember](residents.md#what-people-remember).

## Keys

Beside those of [every mind](ai.md#mindsnametoml). `"civilian"` knows the same keys, but does none of this until a key turns it on.

| Key | Default | Meaning |
|---|---|---|
| `plan` | talk all day | Hours and kinds of [spots](ai.md#navzone-navlink-navspot-navair). A third value is the name of a place of its own: `[22, "sleep", "bed_3"]`. [More](residents.md#the-plan-of-a-day): days, weather, chance. There it stays until something else is due. Whoever is at a spot of the kind `sleep` stays until then in any case |
| `spread` | 0.6 | Hours over which the people begin an entry of the plan. Each one is early or late by the same time every day |
| `social` | 0.3 | How often two who pass each other stop and talk, 0 to 1. The one who likes it less decides |
| `shelter` | `"shelter"` | Kind of spot to go to in bad weather. `""`: does not mind the weather |
| `wary` | 14 | Metres it keeps from a fight. 0: does not mind |
| `law` | 60 | Seconds it remembers a crime, see [Crimes](#crimes) |
| `safe`, `shy`, `call`, `speed` | none | How it flees from an enemy, as for a civilian |

`drop = ["chat"]`, `["take shelter"]` or `["keep away"]` in a file leaves out one of these.

What wins when several things are possible at once, from the strongest to the weakest:

| Option | Rating | |
|---|---|---|
| `flee` | 0.9 | An enemy is there |
| `report` | 0.88 | On the way to the watch, only with `reports` |
| `keep away` | 0.7 | Somebody was hurt nearby within the last 8 s |
| `take shelter` | 0.5 | |
| `chat` | 0.42 | |
| `routine` | 0.3 | The plan |

That is why a talk ends when the rain begins. `skald ai who ada` shows the ratings of the moment.

## Talking

Two of a team who come within three metres of each other on their way stop, turn to each other and take turns for 8 to 18 seconds. Afterwards they have had enough for a minute. Whoever talks plays `talk` of `[clips]`, and the event `ai:talk` brings one of the `talk` lines for a bubble or a voice:

```lua
on("ai:talk", function(ev)
    say(ev.who, if ev.topic == "fire" then "Did you hear? The mill burned!" else ev.line)
end)
ai.of(world:find("ada")).data.news = "fire"      -- goes from one to the next
```

`say` stands for whatever your game shows. News is any word in `me.data.news`. Whoever has some passes it on in the next chat, and `topic` says what they talk about.

Whoever does not feel like talking to somebody asks again after 8 s at the earliest, after a talk after 40 to 90 s. Only people who are on their way talk, not those who sit or work. For talks at a table use a spot with several `places`: whoever sits there looks at the others.

## Weather

As soon as rain, snow, hail or sand of the [weather](weather.md#states) is strong enough, everybody looks for a free spot with something solid above it: first one that suits the hour, then one of the kind `shelter`, then any other except those of the kinds `trade` and `alarm`. Whether a spot has a roof is measured, nobody has to write it down. Who finds none goes on as before and tries again later. Roofs need a `collider`.

A free roof is looked for within 120 m, a place of its own from the plan within 500 m. Whoever finds none tries again after 15 to 30 s. They run in with 2.8 m/s. When the plan changes during the rain, they only go out if there is a roof at the new place as well.

## Crimes

Whoever has `law` is a witness. Two things are crimes by themselves:

- `"assault"`: somebody hurts one of them who was not an enemy. For that they need something to lose: `hp = 30` in the file, or the part [`health`](building-blocks.md#health).
- `"theft"`: a player takes a thing with the part [`pickup`](building-blocks.md#pickup) that has the name of the team among its `tags`, such as `tags = ["village"]`.

Everything else says a script:

```lua
ai.crime(hero, { what = "trespass", pos = gate.pos, of = "village" })   -- how many saw it
ai.pardon(hero)                                                         -- let go
```

Somebody has to see it, within 25 m and in front of them or right beside them, and has to live long enough to shout. From then on the culprit is an enemy of everybody but its own team: a guard attacks, a villager runs. That ends `law` seconds after the last witness lost sight of it, with `ai.pardon`, or with its death. What a [companion](companions.md) does counts for the one it follows. With the pardon everybody lets go of each other, companions included. Give guards `law` and `friends = ["player"]` too, or they will not mind what happens.

`of` is the team it concerns, and without it everybody who sees it. Everybody who saw it or heard the shout [remembers](residents.md#what-people-remember) it for days. Who is wanted, and for how long, is part of a [save](saving.md). In a network game this happens on the server, like all thinking, and `ai.crime` on a client returns 0.

The way from the deed to the chase, in numbers:

| | |
|---|---|
| Sees it | Up to 25 m, 80° to each side, within 3 m also from behind. Three witnesses are enough, more are not asked |
| Shouts | After 0.6 to 1.1 s. Whoever is dead or asleep by then does not |
| Is heard | By everybody of the same team with `law`, within 40 m |
| Wanted | `law` seconds from the last moment somebody with `law` saw the culprit |
| Several blows | Count as one assault within 3 s |

Not a crime: hurting an enemy, somebody of the own team, or somebody without a team.

## Events

| Event | When | Values |
|---|---|---|
| `ai:talk` | one of two says something | `me`, `who`, `to`, `line`, `topic` |
| `ai:spot` | somebody begins or ends to use a spot | `me`, `who`, `spot`, `on` |
| `ai:crime` | a witness has raised the alarm | `me`, `who`: the witness. `by`, `what`, `pos` |
| `ai:pardon` | nobody is after them any more | `who`, `what`, `team` |

## Many of them

A villager decides twice per second instead of four times, and looks only ten times per second whether it has arrived. Who meets whom is looked up once per second for all of them together, and so is the weather. People further than 60 m from every camera do not stop to talk. What remains is walking and posing, see [Cost](ai.md#cost). For thousands who only have to look busy use a [simulation](simulation.md).

Give each kind of place enough room: `places` with a `ring` lets several use one spot. Whoever finds everything taken strolls around until something is free.

## Worked example: a market square

Sixteen people from one mind, set apart by `set`, with a script that places them. The square needs fewer lines than a table of entities:

```lua
-- scripts/square.luau
local ai = require("skald/ai")
local NAMES = { "Ada", "Ben", "Cara", "Dov", "Edda", "Finn", "Gisa", "Hal",
    "Ida", "Jon", "Kaja", "Leo", "Mara", "Nils", "Oda", "Per" }

function start()
    for k, name in NAMES do
        local at = nav:spot(dir_of(k * 360 / #NAMES) * 12) or v3()
        world:spawn({
            name = name, character = if k % 2 == 0 then "farmer" else "weaver", pos = at,
            parts = { mind = { is = "farmer", set = { social = 0.2 + 0.05 * (k % 8), wary = 10 + k % 6 } } },
        })
    end
    -- One of them knows something. By the evening the whole square does
    ai.of(world:find("Ada")).data.news = "fire"
end

on("ai:talk", function(ev)
    if ev.topic == "fire" then audio:play("gasp", { pos = ev.who.pos, volume = 0.4 }) end
end)
```

List both characters under [`preload`](scene-format.md) in `game.toml`, because only the script creates them. `skald ai list` then has a line for everybody, and this counts who has heard it:

```sh
skald eval "local n = 0 for _, m in require('skald/ai').all() do local me = require('skald/ai').of(world:find(m.name)) if me.data.news == 'fire' then n += 1 end end return n"
```

## Checking it

```sh
skald check                    # keys and clips of every mind
skald ai list                  # one line for everybody: level, what they do, why
skald ai why ada               # what the plan says, at which spot
skald ai load                  # decisions and searches in the last second
```

To see a whole day in a minute, set `day = 60` under `[nav]` for a while. A [bot](testing.md) can wait for `me.at_spot`, which is the spot somebody uses right now, and compare its `kind`.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| They never talk | `social` is too low, they are not of the same `team`, they never meet within 3 m, or you look from more than 60 m |
| They talk, but nothing is shown | `ai:talk` is only an event. Show `ev.line` in your script |
| They stand in the rain | `skald ai why`: `there is no free roof`. The roof has no `collider`, is more than 30 m above the spot, or all places are taken |
| They stay outside in a drizzle | Bad weather begins at a strength of 0.25 |
| They watch a robbery and do nothing | Without `friends = ["player"]` the player is an enemy, and enemies cannot commit a crime. They run away instead |
| Guards ignore the thief | They need `law` themselves, and the same `team` as the witness |
| Everybody hunts the player for ever | Somebody with `law` still sees them. `ai.pardon(hero)` ends it |
| All of them set out at the same second | `spread = 0`, or a plan with one entry |
