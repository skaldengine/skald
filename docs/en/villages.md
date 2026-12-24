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

## Talking

Two of a team who come within three metres of each other on their way stop, turn to each other and take turns for 8 to 18 seconds. Afterwards they have had enough for a minute. Whoever talks plays `talk` of `[clips]`, and the event `ai:talk` brings one of the `talk` lines for a bubble or a voice:

```lua
on("ai:talk", function(ev)
    say(ev.who, if ev.topic == "fire" then "Did you hear? The mill burned!" else ev.line)
end)
ai.of(world:find("ada")).data.news = "fire"      -- goes from one to the next
```

`say` stands for whatever your game shows. News is any word in `me.data.news`. Whoever has some passes it on in the next chat, and `topic` says what they talk about.

## Weather

As soon as rain, snow, hail or sand of the [weather](weather.md#states) is strong enough, everybody looks for a free spot with something solid above it: first one that suits the hour, then one of the kind `shelter`, then any other except those of the kinds `trade` and `alarm`. Whether a spot has a roof is measured, nobody has to write it down. Who finds none goes on as before and tries again later. Roofs need a `collider`.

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
