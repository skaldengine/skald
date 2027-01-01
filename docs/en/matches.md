# Matches

Teams, rounds, objectives, score, spectators and the camera that shows who got you: `skald/match`. It works with [`skald/shooter`](weapons.md) and just as well with sword fighters of [`skald/combat`](scripting.md#skaldcombat).

```toml
# matches/depot.toml
mode = "zone"
teams = [{ name = "amber", title = "Amber", color = [1.0, 0.55, 0.12] },
         { name = "teal", title = "Teal", color = [0.10, 0.75, 0.80] }]
size = 4
score = 100
time = 300

[[spawn]]
team = "amber"
pos = [-18, 0, 4]
yaw = -90

[[zone]]
name = "A"
pos = [0, 0, 0]
size = [7, 3, 7]
```

```lua
local match = require("skald/match")
local game

function start()
    game = match.new("depot", { make = function(who) return my_fighter(who) end })
    game:join({ name = "You", player = true })
    game:fill({ level = "normal" })        -- the rest are bots
    game:begin()
end
function tick(dt)
    game:update(dt)
    shooter.update(dt)
end
function draw() game:draw() end
```

A whole game around it, with a title, guns, a yard and bots, is one command: `skald new mygame --kind arena`. Everything in it is a short file to change, see [Two of you in five minutes](networking.md#two-of-you-in-five-minutes).

## A match file

| Key | Default | Meaning |
|---|---|---|
| `like` | | Name of another match: everything not written here comes from there, `like = "depot"` |
| `mode` | `"deathmatch"` | See [modes](#modes) |
| `teams` | two | Without teams (`teams = []`) everybody fights for themselves |
| `size` | 4 | Players per team |
| `score` | by mode | Whoever has this many points wins the round |
| `time` | 300 | Seconds of a round. 0 = no limit |
| `rounds` | 1 | Rounds won that win the match |
| `swap` | 0 | The teams change sides after so many rounds |
| `warmup`, `freeze`, `pause` | 10, 3, 6 | Seconds before the match, before each round (nobody can move), after each round |
| `ending` | as `pause` | Seconds after the last round, while the [honours](#on-the-screen) are on the screen |
| `respawn` | 4 | Seconds until a fallen one is back, −1 = not in this round |
| `shield` | 2 | Seconds nobody can hurt someone who has just come |
| `loadouts` | `{}` | Sets to choose from: `loadouts.scout = { weapons = ["smg", "knife"], abilities = ["dash"] }` |
| `overtime` | true | A tie goes on until somebody is ahead |
| `death_cam` | true | Who has fallen may see how it happened, see [Spectators](#spectators) |
| `take`, `zone_mode`, `turn` | 2.5, `"all"`, 60 | Mode `zone`: seconds one alone needs to take a zone, which zones count, seconds until the next one with `"turn"` |
| `recall` | 18 | Mode `flag`: seconds until a dropped flag is back home by itself |
| `attack` | first team | Mode `bomb`: who plants |
| `see` | 0 | Metres. Further away than this nobody sees anybody, and over a line they are not sent either, even in the open. For maps with fog or many players. 0: as far as the view reaches |
| `hidden` | true | Over a line nobody is sent enemies they can neither see nor hear, see [What a player knows](#what-a-player-knows) |
| `ground` | false | true: heights of `pos` in this file count from the ground of the [landscape](land.md) |

`[player]`: `character` is the figure of everybody, `stats` what every [shooter](weapons.md) starts with, for example `{ hp = 100, armour = 25 }`. A team can have its own `character`, and `paint`: other materials for the same figure, `paint = { jacket = "jacket_teal" }`. `[bomb]`: `plant`, `defuse`, `fuse` in seconds, `radius`, `damage`, `model`.

`[[spawn]]`: `team` (empty = everybody), `pos`, `yaw`, `radius`, `zone`. With a `radius` above 8 m it is a field in which everybody gets the place farthest from the others. A place with the name of a zone belongs to whoever holds that zone, as long as nobody contests it: on a large map people return near the front instead of walking all the way again. Each team needs places without `zone` too. Nobody arrives where an enemy looks: each place is rated by the distance to enemies, whether they see it, where somebody has just died, and how far the own team is away. `match.explain()` shows the last ratings.

### Places check themselves

In a scene with [`[nav]`](ai.md#nav-in-the-scene-file) `skald check` tries every `[[spawn]]`, `[[zone]]`, `[[flag]]` and `[[site]]` of the matches its script plays, the ones that follow each other, those with `like` on one of them that bring no `[[spawn]]` of their own (they belong to another map), and the `[[nav.spot]]` of the scene:

```
matches/depot.toml:41: [[spawn]] 3: nobody can stand there: it lies in something solid, under the ground or where there is no ground. The nearest free place is pos = [6.35, 0, -2.1]
```

It also reports places that hang in the air, a zone with no room in it, places from where nobody gets to the others, and a `radius` that reaches into a closed room. What it suggests can be written into the file as it is, with `ground = true` too.

### The edge of the map

```toml
[bounds]
area = [-424, 124, -232, 366]     # [x, z, x, z] in metres, the smaller corner first
seconds = 8
damage = 30
```

Walls are not needed where a map ends. Whoever leaves `area`, on foot or in a vehicle, sees how many `seconds` are left and an arrow that leads back; near the edge a line on the ground shows where it runs. After that everybody outside takes `damage` per second, past armour. Time comes back twice as fast as it went, so a short step inside does not start it anew. Bots choose nothing outside and come back if something pushed them out. Without `area` there is no edge.

`game.cfg.bounds` holds the values, `player.out` the seconds somebody has left, nil inside. The part of the [screen](#on-the-screen) is `board.bounds`. All places in the file have to be inside, `skald check` says which are not.

### A circle that shrinks

```toml
[bounds]
area = [-424, 124, -232, 366]     # the first circle goes around it

[[ring]]
wait = 60                         # seconds until it closes
close = 40                        # seconds it takes for that
radius = 70                       # of the circle it closes to, in metres
damage = 2                        # per second for everybody outside, past armour
[[ring]]
wait = 45
close = 30
radius = 25
damage = 6
```

It brings people together on a large map and ends every round: with `radius = 0` in the last line nobody stays inside for long. Every [mode](#modes) can have it. The rows follow each other, each circle lies somewhere inside the one before it, never beyond `area` and never where nobody can walk. Without a row after it a circle stays as it is, with the `damage` of the last row. It begins anew with every round and stands still until the round is live.

The screen shows a small round map with this circle and the next one, how long it stays, the wall near by, and an arrow to the next circle when it is time to go. Bots set off early enough, look for nothing outside, and shoot on the way. Where people come back, they come back inside. The event `match:ring` has `what = "closes"` or `"closed"` and the number `i`. `require("skald/match/ring").now(game.s.ring)` returns middle and radius, `.past(game, pos)` the metres outside or nil. `board.look.ring` = `{ wall, next, near, size }`: colours, from how many metres the wall can be seen, half the width of the map (0 = none).

### Loot

Things that lie around and are picked up on the way: guns, ammunition, bandages, armour, a larger backpack. Every mode can have them. Without `[items]` nothing of this exists and nothing of it costs anything.

```toml
# matches/last.toml
loadouts.bare = { weapons = ["knife"] }       # what everybody comes with

[items.smg]                       # a gun: model, title and value come from weapons/smg.toml
kind = "weapon"
with = 1                          # packs of its ammunition beside it
odds = 3
[items.rounds]
title = "Rounds"
kind = "ammo"
fits = ["smg", "pistol"]
model = "ammo_box"
n = 32                            # so many lie there
stack = 96                        # so many go into one place of the bag
[items.bandage]
title = "Bandage"
kind = "heal"
model = "first_aid"
amount = 25
most = 75
secs = 2.5

[[loot]]
pos = [0, 0, 0]
radius = 20
n = 12                            # things in this circle
of = ["smg", "rounds"]            # only these. Without it: everything, by its odds
```

| `[items.<name>]` | Default | |
|---|---|---|
| `kind` | `"ammo"` | `"weapon"`, `"ammo"`, `"heal"`, `"armour"`, or `"room"`: a larger backpack |
| `title`, `icon` | name, none | On the screen |
| `model`, `scale`, `rot`, `up`, `glow` | | What lies there. `up` lifts it, in metres. A weapon lies on its side with the model from its `[hold]`. List the match under `preload` of the scene, `preload = ["matches/*", "weapons/*"]` |
| `odds` | 1 | How often it is drawn, compared with the others |
| `n`, `stack` | by kind | Pieces in one find, pieces in one place of the bag: ammo 30 and 60, heal 1 and 3, armour 1 and 2 |
| `fits` | | `ammo`: for which weapons |
| `amount`, `most`, `secs` | by kind, 0, 3 | `heal` and `armour`: points it gives, up to how many (0 = to the full), how long it takes. `room`: places it adds, 4 |
| `weapon`, `with` | name, 0 | `weapon`: file in `weapons/` if the item has another name, packs of ammunition beside it |
| `worth` | damage per second | Bots change a gun for one that is worth a quarter more |

`[[loot]]` has `pos`, `radius`, `n` and `of`. Everything is laid out anew with every round. With a mesh ([`[nav]`](ai.md#nav-in-the-scene-file)) things lie only where somebody can walk; a `radius` above 8 m searches the ground of each place by itself, so that it can cover a whole hillside. `game:point(p)` marks a thing on the ground for the team as `"item"`. The event `match:loot` has `p, item, n, what`: `"taken"` or `"dropped"`.

#### A backpack

```toml
[bag]
room = 6                          # places
places = 2                        # guns besides those of the loadout
armour = 100                      # the most armour somebody can have
start = { bandage = 1 }           # what everybody comes with
```

Whoever walks over something takes what they can use and carry. A gun they have no place for, or ammunition for a gun they do not have, takes the key `use`: the gun in the hand, if it was a found one, then lies there instead, with what is left in its magazine. Ammunition in the bag is the reserve of the guns it fits. A weapon that no item `fits` keeps its own reserve. Whoever falls or leaves drops everything, and comes back with what the loadout says.

Keys are actions in the [`input.toml`](settings.md#keys-inputtoml) of the game. A game that leaves them out has no keys for it:

| Action | |
|---|---|
| `item_1` to `item_9` | Use the first, second, … thing that heals or gives armour, always in the same order: `heal` before `armour`, each by name. The screen shows them above the health. Shooting stops it. While the bag is open the keys put down what stands in that row |
| `bag` | Opens and closes the backpack |

From a script `game:use("bandage")` and `game:toss("rounds", 32)` do the same, for everybody and over a line, where the server checks them. `p.bag` = `{ items, extra, found, using }` is what `p` carries, on a client only the own one: nobody is told what others have in their bags. The event `match:item` tells the program that decides when somebody `"begins"` or has `"used"` something. `require("skald/match/loot").put(game, { name = "rounds", n = 32 }, pos)` lays something down, for example from a chest. On the screen it is `board.bag`, colours and distances are in `board.look.loot`.

Bots fetch what they lack, a gun first, change it for a better one, and heal when nobody is around.

### Large maps

A match on a [landscape](land.md) is a match file with `ground = true` and a scene with `land` and [`[nav]`](ai.md#nav-in-the-scene-file). Give `area` there: bots stay inside it, and only this part gets a mesh. People are held by [`[bounds]`](#the-edge-of-the-map). `cell = 0.2` is enough outdoors. On slopes a zone needs height, 6 m instead of 3; its floor is the ground in its middle.

Several zones, `[[spawn]]` with `zone` near each of them and a [vehicle](weapons.md#vehicles) per team keep the walks short. Bots drive them where the scene has a [mesh for cars](weapons.md#vehicles). `tests/lab/scenes/pvp_village.toml` in the repository of the engine is an example with sixteen players, three zones and two cars.

`size` times the number of teams has to fit into `players` of `net.toml`, bots included, alone too: bots sit on the same places as people. If it does not, the match says so and is played with fewer.

With 32 people and more these are the costs, and what they depend on:

- Lines of sight cost at most 700 rays per step for all together. `see` keeps them for those who are near enough. If the scene has fog at 250 m, write `see = 250`.
- Each player gets at most `budget` kB per second, near people first, see [Many players](networking.md#many-players).
- Bots think eight times a second, half as often when there are more than sixteen and they have seen nobody for a while. They cost more than people, whose thinking happens elsewhere. `skald perf` shows what they take.
- `skald net sim --players 32 --scene <scene>` runs the match with 32 clients in one process and prints the slowest step of the server, and what of it was sight and sending.

## Modes

| `mode` | Who wins | Needs |
|---|---|---|
| `deathmatch` | Most kills | |
| `elimination` | The team that is left | `respawn = -1`, set by itself |
| `survivor` | Whoever is left at the very end, alone or as a squad. Everybody gets a place | `teams = []` or as many `teams` as there are squads. See [Last one standing](#last-one-standing) |
| `zone` | Points for every second a zone is held by one team alone | `[[zone]]`. `zone_mode = "all"` counts every zone, `"turn"` moves on after `turn = 60` seconds. Several people take a zone faster, and nobody takes it while both teams stand in it. With several zones some bots stay and guard, the others move on. |
| `flag` | Carries the flag of the others home | `[[flag]]` with `team`, `pos`, `model`, `paint` |
| `bomb` | Attackers plant and guard it, defenders prevent or defuse it | `[[site]]`, `attack = "amber"`, `[bomb]` with `plant = 3`, `defuse = 5`, `fuse = 40` |

The `model` of a flag or of the charge stands or lies where it is, and hangs on the back of whoever carries it. `paint` of a flag swaps its materials like that of a team. `preload = ["matches/*"]` in the scene loads all of them.

### Last one standing

```toml
# matches/last.toml
mode = "survivor"
teams = []                        # everybody alone. For squads: four or more teams, size = 3
size = 32
time = 0                          # the circle ends the round
freeze = 8
```

Nobody comes back within the round. Whoever falls learns the place they made, `7 of 32`, and then watches the others, a squad its own people first and everybody else once none of them stands. The screen counts who is left instead of points, the table lists the places. Those who join later wait for the next round. Together with [`[[ring]]`](#a-circle-that-shrinks) a round has an end without a clock, and with [loot](#loot) everybody begins with next to nothing. `tests/lab/matches/village_last.toml` in the repository of the engine has all three, for 32 people in a village.

The state is `game.s.mode` = `{ standing, of, place }`, `place[side]` is 0 as long as that side stands. The event `match:place` has `team` (without teams the `key` of the player), `place` and `of`.

### A mode of your own

A mode is a table of functions, all of them optional. Yours can stand in a script: `match.modes.race = { … }`.

| Function | When | |
|---|---|---|
| `setup(game)`, `begin(game)` | once, before every round | Keep what belongs to the round in `game.s.mode` |
| `tick(game, dt)` | every step of a round | |
| `kill(game, p, by, ev)`, `drop(game, p)` | somebody falls, the second one while nothing counts, as before the match | `ev`: weapon, distance and the rest of the event `down` |
| `left(game, p)` | somebody leaves the match, only where it is decided | Take back what still belongs to them |
| `time(game)` | time is up | The side that wins, nil for a tie, `false` if the round goes on |
| `goal(game, p)` | a bot asks where to go | `{ pos, radius, why, urgent, hold, use }` or nil |
| `show(game)` | every step where `tick` does not run: before the round, and for those who join online | What can be seen: models, `p.s.carries` |
| `marks(game, player)` | every picture | Signs in the world, as this player sees them: `{ { pos, text, side, k, busy }, … }` |

`title` and `hint` are shown before the match, `once = true` means that nobody comes back within a round, `needs = "zone"` names the list the match file must have.

## The match in scripts

| Member | |
|---|---|
| `match.new(name or table, { make })` | `make(player)` returns the shooter or fighter of a new player. By default it takes `[player] character` of the file |
| `game:join{ name, team, player, loadout }` | Returns a player. Without `team` the smaller one |
| `game:fill{ level }`, `game:leave(p)`, `game:equip(p, loadout)` | Bots for the free places. Another set counts from the next life on, or at once while nothing counts yet. |
| `game:change(name or table)` | Another match with the same people, from the next `begin()` on. It needs the same teams |
| `game:begin()`, `game:update(dt)` | Start, and one step per frame. `begin` after the end (`phase` is `"over"`, `clock` 0) starts over with the same people. |
| `game.phase` | `"warmup"`, `"freeze"`, `"live"`, `"after"`, `"over"` |
| `game.round`, `game.clock`, `game.score[team]`, `game.wins[team]` | |
| `game.players` | `{ name, team, kills, deaths, assists, damage, points, alive, s }` |
| `game:rank(p)` | Number of the player within its side, from 1. For `goal`, so that both sides share out the work alike |
| `game:award(p, points, why)`, `game:win(team, why)` | |
| `game:ping(p, pos, kind)` | A mark for the team: `"go"`, `"danger"`, `"enemy"`, `"item"` |

Everything about the state of a match is plain values in `game.s`, for the network and for saving.

| Event | Fields |
|---|---|
| `match:phase` | `phase, was, round` |
| `match:kill` | `p, by, assists, weapon, zone, dist` |
| `match:bounds` | `p, out`: somebody has left the area, or is back and has all the time again |
| `match:loot`, `match:item` | See [Loot](#loot) and [A backpack](#a-backpack) |
| `match:ring`, `match:place` | See [A circle that shrinks](#a-circle-that-shrinks) and [Last one standing](#last-one-standing) |
| `match:score` | `team, p, points, why` |
| `match:win` | `team, why, over` |
| `match:ping` | `p, pos, kind` |

## Online

`skald/match/online` runs the same match alone, as the host, on a server and as somebody who joins. A script needs one line in `net.toml` and no second version:

```toml
# net.toml
players = 8
with = ["match"]
```

```lua
local online = require("skald/match/online")
local game
function start() game = online.new("depot", { level = "normal", view = "first" }) end
function tick(dt) online.update(dt) end       -- instead of shooter.update and game:update
function draw() game:draw() end
```

| `online.new(match, …)` | |
|---|---|
| `team`, `loadout`, `name` | Of the player at this screen when they play alone or host. Others come to the team with the fewest people |
| `level` | Of the bots that fill the teams. `bots = false`: none. A person who joins takes the place of a bot |
| `view`, `fov`, `replay` | As in `shooter.play`. `replay = false` keeps no recording |
| `make` | As in `match.new`. The figure needs the tag `match_player` |
| `ranks` | `true`, or the options of [`ranks.start`](#a-ranking): matches count for a rating |
| `lobby` | `true`, or the options of the [waiting room](#a-waiting-room) before and between the matches |
| `balance` | `true`: [teams even out](#who-plays-where). `"rating"`: before each match also by rating. `false`: never |
| `watch` | `true`: the person at this screen only [looks on](#watching-a-match) |
| `fair` | `true`, or limits of your own: the server reports [who stands out](#who-stands-out) |
| `device` | What the first person plays with while the [screen is split](#a-split-screen), `"keys"` |

`online.new({ "depot", "depot_flag" })` plays several matches in turn, with the same people. `online.next()` goes on at once, alone and on the server. Another `online.new` ends the match before it, for one with other teams. Whoever joins plays what the server plays, whatever their own script says; the match file has to be in their game too.

`game.me` is `nil` until the own figure exists, then `match:me` `{ p }` comes. Events like `match:kill`, `match:zone`, `hurt`, `fire` come on every machine, so sounds and signs work without a change. `game:ping`, `game:point` and `game:equip` ask the server. A script that gives points or damage of its own does so only where `net.server` is true.

What happens where:

- The server computes every weapon itself, from the input of each player and in the same steps. No machine can claim a hit, more ammunition or a faster shot.
- The own figure, its weapon and its abilities answer at once. Walking is corrected if the server disagrees, and the magazine is brought in line.
- A shot counts against what the shooter saw. The server puts the others back to where they stood on that screen, up to `rewind` ms.
- Damage, deaths, points and zones come from the server. A hit mark appears after one trip there and back, blood and holes at once.
- States that others put on you (`stun`, `root`, …) come from the server. Your own hold immediately.

[Vehicles](weapons.md#vehicles) need the tag `match_ride` in the scene. The server drives them, so the steering answers after one trip there and back, with a [steering wheel](weapons.md#vehicles) too, and each machine makes the vehicle with `ride.new` itself.

### A waiting room

```lua
online.new({ "depot", "depot_flag" }, {
    lobby = { least = 2, maps = { { scene = "village", match = "village" } } },
})
```

Before the first match and after each one everybody stands at their place, sees who is there, votes for what comes next and says when they are ready. `menu_ok` (or an action `ready` of the game) is ready, `menu_left` and `menu_right` vote. In a [room](networking.md#rooms) its code is shown too, so that anybody can pass it on.

| `lobby` | Default | |
|---|---|---|
| `least` | 1 | So many people have to be there. Bots do not count and are always ready |
| `secs` | 20 | The match begins after so many seconds once more than half are ready |
| `all` | 3 | … and after so many once everybody is |
| `wait` | 90 | Nobody waits longer than this for the others. 0 = they do |
| `maps` | `{}` | Matches in other scenes: `{ scene, match, title }`. The matches given to `online.new` are always on the list |

Most votes win, a tie is decided by chance, without a vote the next match in the row comes. If a map in another scene wins, the server loads it and everybody follows. The script there calls `online.new` with its own row and its own `maps`, and the match that was chosen begins at once. Put the list into a module that both scripts use.

`game.s.lobby` holds `ready`, `votes`, `maps`, `least` and `runs` on every machine. `game:ready(true)` and `game:vote(2)` do the same as the keys, for a menu of your own. `skald/match/board` draws it as the part `lobby`.

### Who plays where

People come to the team with the fewest people. When some leave and one team has two more than another, the fallen one who joined last changes sides after a few seconds, or, at the latest, somebody does before the next round. Nobody changes who carries something, and no team with a `character` of its own takes anybody from another. The event is `match:team` `{ p, was, team }`, and `game:switch(p, "teal")` does it by hand where `net.server` is true.

Whoever is cut off keeps their place for [`grace`](networking.md) seconds, the table says so. Whoever leaves and joins the running match again under the same name gets team, equipment, kills and points back, then `match:back` `{ p }` comes.

### What a player knows

The server computes everything that counts: shots, ammunition, reload, spread, range, cooldowns, movement. A client sends only its input. It is also told only what its player could notice: enemies whom nobody sees and hears are not sent, so a changed program has nothing to show. Own people are always known. How far something gives away the place of whoever did it stands in the match file:

| `[hear]` | Default | |
|---|---|---|
| `shot` | 4 | Times the `noise` of the [weapon](weapons.md), in metres: 160 m for one with 40, nothing for one with 0 |
| `step` | 18 | Metres for steps, 1.4 times as far for somebody who runs. Whoever ducks or walks very slowly is silent |
| `ability` | 60 | Metres for an ability on oneself. What flies or stays somewhere is told to everybody |
| `ride` | 70 | Metres for a moving vehicle |

Whoever falls is seen by all for a moment, and sees who it was. In demolition the defenders do not learn who carries the charge, where it is planned and where it lies until one of them sees it. After the end of a match nothing is secret. `hidden = false` at the top of the match file switches all of this off. Pings are sent only to the own team. How it works: [Nothing to find behind a wall](networking.md#nothing-to-find-behind-a-wall).

Where an enemy cannot be seen on a client, `e.net.hidden` is true, and `e.pos` is where they were last seen. A display of your own that shows enemies has to look at it.

Try it without other people: `skald net sim --players 4 --loss 5 --delay 80 --scene arena`, or in a [bot](testing.md) with `-- net: players=4 loss=5 delay=80`.

### Who stands out

A changed program cannot walk further, shoot more often or see through walls, because the server [computes everything itself](networking.md#safety). It can still aim better than a person. With `online.new("depot", { fair = true })` the server counts and reports it, it never throws anybody out: a very good player looks the same for a while, and that decision needs a person.

```lua
local fair = require("skald/match/fair")
on("match:suspect", function(ev) print(ev.p.name, ev.why, ev.text) end)
for _, x in fair.report() do print(x.name, x.shots, x.hits, x.heads, x.kills, x.snaps, x.denied) end
```

| `why` | Limits and their default | Stands out |
|---|---|---|
| `hits` | `shots = 80`, `hits = 0.75` | At least 75 % of 80 or more shots hit somebody |
| `heads` | `marks = 30`, `heads = 0.6` | At least 60 % of 30 or more hits are in the head |
| `snaps` | `kills = 6`, `snaps = 0.5`, `turn = 50` | At least half of 6 or more kills come within 0.12 s of a turn by 50° |
| `clock` | `denied = 240` | So many inputs within a minute asked for more time than had passed. Not reported if it happens to half of the people at once, then the server itself is too slow |

Each reason comes once for each player, as the event and as a line in the log of the server. Shotguns, blades, abilities and everything thrown do not count, bots are left out, and after 400 shots what was before counts half. Snipers who wait for one sure shot and matches against easy bots reach the share of hits honestly: `fair = { hits = 0.9 }` raises a limit. Somebody with several reasons at once is worth [watching](#watching-a-match) for a while.

### A split screen

Up to four people play in front of one screen, together with bots, as long as nobody is connected:

```lua
local pad = input:device("pad1")                       -- needs input:apart(true) once
if pad.connected and pad:pressed("join") then online.join("pad1", { team = "teal" }) end
```

| | |
|---|---|
| `online.join(device, { team, loadout, name, view })` | Divides the screen and gives the new person a figure, in the team of the first one unless it says otherwise. They take the place of a bot. Returns the player, or `nil` and the reason |
| `online.leave(device)` | Somebody stops. A bot comes back |
| `game.locals` | Everybody at this screen, `game.me` is the first |
| `p.s.seat` | `input`, `cam`, `pane`, `yaw`, `pitch`, `view` of the person who plays `p` |

Each picture has its own weapon in front of the eye, its own display, a little smaller, and its own view when its player has fallen. Without `online`, give `shooter.play(s, { pane = 2, input = input:device("pad1") })` a picture after `cam:split(2)`.

## On the screen

`game:draw()` draws what a player needs: crosshair, health, magazine, abilities, score and clock, objectives with their distance, kills, pings, where damage came from, and the table of players while `scores` is held or `board.open` is true. Every part is a function in `skald/match/board` that can be replaced: `board.kills = function(game, player) … end`. It draws into the picture of that player: use `board.w` and `board.h` instead of the size of the screen, `board.cam`, and `board.project(pos)`. `board.say(game, text, color, player)` shows a line in the middle, without `player` for everybody at this screen. Colours and sizes are in `board.look`.

A hit shows a short cross at the crosshair, longer the more damage it did: bluish if the armour took most of it, with a ring when the armour breaks, golden and thick for the head, red and longer for the last one. `board.look.mark = { secs, down, size, head }` changes how long and how large it is, `secs = 0` switches it off. Sounds for it only play if they have names. Whatever is missing sounds like `hit`, higher or lower:

```lua
local sounds = require("skald/match/board").look.sounds
sounds.hit, sounds.down = "ui_hit", "ui_kill"        -- also head, armour, broke
```

After the last round the best three and up to five honours stand below the table: most takedowns, most damage, longest streak, longest shot and so on, at most two for one player. `game.s.honours` = `{ top = { key, … }, list = { { what, key, n }, … } }` has them on every machine. `require("skald/match/honours").list` takes your own, `{ "planted", 1, function(p) return p.planted or 0 end }` with the name, the least it takes and the value, and `board.honour(what, n)` returns the words for it. Give them time with `ending = 14` in the match file.

### For everybody

```toml
# settings.toml
use = ["access.aim_assist", "access.team_colours", "access.sounds"]
```

These three options work in every match and only wait to be listed, because a game decides what its menu offers.

| Option | |
|---|---|
| `access.aim_assist` | For a gamepad: over an opponent the stick turns up to 55 % slower, and while somebody walks or turns the view follows the opponent by up to 45 % of their movement. It never aims by itself, does nothing for a mouse, and knows nobody whom the server hides. 50 % at first, 0 turns it off. `require("skald/shooter/assist")` has the numbers |
| `access.team_colours` | Other colours for teams, signs and for good and bad: `"blue_orange"` for red-green weakness, `"red_cyan"` for blue-yellow weakness. Each team gets the one that is most like its own, so a red team becomes orange and not blue. Places where an enemy was seen get an exclamation mark in addition. The figures keep their `paint`: choose two that differ in brightness too. The names above the own team are there in any case |
| `access.sounds` | Signs around the middle show where steps, shots and blasts come from, those of the own team pale: [Sounds to see](sound.md#sounds-to-see) |

A script that draws in the colour of a team asks `game:color(side)`, which respects the choice.

## Spectators

```lua
require("skald/match/replay").start(game)
```

Who has fallen sees how it happened once more from the other side: the last seconds through the eyes of whoever shot, slower at the end. `use` changes to the view over their shoulder and back, `skip` or `jump` leaves it. It begins after a second and is only as long as the time until the return allows; with less than about 3 s until then there is none.

It gives nothing away. Only the one who shot, the own team and the one who fell are to be seen, no other enemy with what they carry, and none of their shots. It ends half a second after the hit, so where the enemy went afterwards stays unknown. A vehicle somebody hidden drove is still there, without its driver.

| To turn it off | |
|---|---|
| for a match | `death_cam = false` in the match file, for example where nobody comes back within a round |
| for a game | `require("skald/match/replay").view = "off"`, or `"eyes"` or `"shoulder"` to decide for everybody |
| for each player | The option `display.death_cam` with `"eyes"`, `"shoulder"` and `"off"`. It appears in the menu if the game lists it under `use` in its [`settings.toml`](settings.md#what-the-game-has-to-do-itself) |

If there is no way back into the round, the view then goes to the others, see [Watching a match](#watching-a-match). `game:watch(p)` begins with somebody in particular. `start(game, { film = false })` leaves out the replay.

When a match is over, everybody sees its last kill, as long as it happened within the last seconds and `pause` leaves time for it: 4 seconds or more. `require("skald/match/replay").final = false` turns that off. The recording shows the whole world of that moment in every picture, so on a split screen there is no replay of the own death.

### Watching a match

Whoever is out of the round, and whoever came only to look on, has the same camera:

| View | |
|---|---|
| `eyes` | Through the eyes of a player, with their zoom, crosshair, health and magazine |
| `shoulder` | From behind |
| `free` | A camera that flies: walking, `leap` up, `crouch` down, `sprint` faster |
| `top` | From above, it follows the player. Walking moves the picture, the wheel or `leap` and `crouch` change the height. Roofs dissolve |

`use` changes the view, `fire` goes to the next player and `aim` to the one before (`attack` and `heavy` if the game does not have these). Whoever falls stays in the picture for a moment, then comes the next one.

Somebody who is out follows their own team, without teams anybody. If nobody of their team stands and nobody comes back, they may follow everybody too. All four views are theirs only where a free camera gives nothing away: alone, without teams, and as a guest of a match with `hidden`, because a guest is sent only what the own people know. The others have the first two.

To come only to look on, a game needs places for it, `watchers = 4` in `net.toml`:

```sh
skald play --join 192.168.1.20 --watch
```

They see both teams with their names, score, clock, kills, table, waiting room and honours. The server tells them everything, `hidden` or not, so on a serious server let in only people who do not talk to the players. `online.new(match, { watch = true })` lets bots play in front of you, alone or on the computer that hosts, and `online.watch(true)` and `online.watch(false)` change it during a match. `game.me` is nil then, and `game.viewer` = `{ who, way }`. `require("skald/match/watch")` has `ways`, `fov`, `speed` and `height` of the camera, `board.seen` the parts on the screen.

## A ranking

```lua
local ranks = require("skald/match/ranks")
ranks.start(game, { board = "duel" })        -- before game:begin(), or online.new("duel", { ranks = { board = "duel" } })
for _, x in ranks.top(10, "duel") do print(x.place, x.name, x.rating) end
```

At the end of a match everybody who took part gains or loses rating, after the method of Elo: beating stronger people brings more, losing to weaker ones costs more. A team counts with the average of its members, and without teams everybody is compared with everybody. The table of players then shows the rating and what this match changed.

| | Default | |
|---|---|---|
| `board` | `"all"` | Name of the list. One per kind of match, or one for all |
| `k` | 32 | The most one match can change |
| `first`, `new` | 1000, 10 | Rating at the beginning. The first `new` matches count twice, so that people get to their place quickly |
| `bots` | true | Bots count as opponents, `ranks.levels` says what they are worth. With `false` only people do |
| `least` | 0.35 | Part of the match somebody has to be there for it to count |
| `most` | 1000 | How many people the list keeps. Who has not played for the longest time goes first |

| | |
|---|---|
| `ranks.top(n, board)` | The best: `place, name, rating, best, games, wins, kills, deaths, assists, run`. `run` is the number of wins in a row |
| `ranks.of(name, board)` | The same for one person, or nil |
| `ranks.forget(name, board)` | Takes one person out, without a name everybody |
| `ranks.who = function(p) … end` | How a person is recognised, their name by default. `nil` for people who do not count |
| Event `match:ranked` | `{ changes = { { p, name, rating, gain }, … }, board }`, where the match is decided |

Who leaves during a match has lost it, and whoever stays behind without an opponent has won against those who left. The list lives in `store.ranks` of whoever decides: alone and as the host on the own computer, on a server in the file of [`skald host --keep`](networking.md#commands). On a public server a name proves nothing. Hand out [tokens](networking.md#hosting-and-finding-games): the name then comes from the token, and nobody can play as somebody else. A server with a [world that stays](worlds.md) knows people by `p.key` instead.

## `tape`

The last seconds of everything that moves, kept as poses: figures, things, cars, the pieces of what broke, cloths and soft bodies. A wall that is rubble by now stands again until the moment it broke, its cracks open when they opened, and what was taken away since then is back in its place. It is not a second game: while an old scene is shown, the present one goes on. That makes it right for kill cams and for replays of a race.

```lua
tape:keep(12)                               -- seconds, from now on
tape:play({ ago = 4, secs = 3.4, speed = 0.5 })
```

| | |
|---|---|
| `tape:keep(secs)` | 0 stops it and frees the memory. `tape.on` tells whether it runs, `tape.bytes` how much it holds |
| `tape:play({ ago, secs, speed, hide })` | Shows it, the script moves the camera. `speed` can be a list `{ { second, speed }, … }`. `hide` is a list of figures that are left out with everything they carry |
| `tape:stop()` | Back to the present |
| `tape.time` | How many seconds ago the picture is, nil in the present |
| `tape:pose(e, ago)` | `{ pos, yaw }` of a figure or thing at that time, nil if it was not there |
| `tape:note(name, data)` | Remembers something that is not a pose, a shot for example. When the tape comes past it, the event `tape` with `name` and `data` arrives |
| `tape:into(function)` | Particles and tracers made inside belong to the old scene, not to the present |

## Balance

```sh
skald balance duel                 # plays balance/duel.toml
skald balance duel --rounds 400 --weapon smg.damage=19,20,21
skald balance --table              # from the files alone, in an instant
```

```toml
# balance/duel.toml
scene = "pvp"
character = "soldier"              # figure of the two who fight
rounds = 100                       # per pair and distance
level = "hard"                     # how good the bots are, see skald docs weapons
distance = [6, 18, 35]
weapons = ["smg", "rifle"]         # without it: all
[wish]
win = [0.30, 0.70]
kill_time = [0.3, 1.6]
```

`each = "match"` plays whole matches of the file `match = "depot"` instead and tells which side of the map wins more often. `[rules]` changes keys of that file for the test, `score = 40` for example. `stats` changes what the fighters start with, `limit = 20` ends a duel after so many seconds.

The command plays the rounds on all cores and without a picture and prints for each weapon: share of rounds won with its uncertainty, time to kill, hits, distance of kills. `--only smg,rifle` leaves out the others, `--json` gives the same as data. If a value lies outside of `[wish]` for certain and not only by chance, the command names it and exits with 1. The same `--seed` always gives the same result. `skald test` plays all plans in `balance/` too, after the bots.
