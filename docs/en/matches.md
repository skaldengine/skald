# Matches

Teams, rounds, objectives, score, spectators and the camera that shows who got you: `skald/match`. It works with [`skald/shooter`](weapons.md) and just as well with sword fighters of [`skald/combat`](scripting.md#skaldcombat-fighting).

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

## A match file

| Key | Default | Meaning |
|---|---|---|
| `mode` | `"deathmatch"` | See [modes](#modes) |
| `teams` | two | Without teams (`teams = []`) everybody fights for themselves |
| `size` | 4 | Players per team |
| `score` | by mode | Whoever has this many points wins the round |
| `time` | 300 | Seconds of a round. 0 = no limit |
| `rounds` | 1 | Rounds won that win the match |
| `swap` | 0 | The teams change sides after so many rounds |
| `warmup`, `freeze`, `pause` | 10, 3, 6 | Seconds before the match, before each round (nobody can move), after each round |
| `respawn` | 4 | Seconds until a fallen one is back, −1 = not in this round |
| `shield` | 2 | Seconds nobody can hurt someone who has just come |
| `loadouts` | `{}` | Sets to choose from: `loadouts.scout = { weapons = ["smg", "knife"], abilities = ["dash"] }` |
| `overtime` | true | A tie goes on until somebody is ahead |

`[[spawn]]`: `team` (empty = everybody), `pos`, `yaw`, `radius`. Nobody arrives where an enemy looks: each place is rated by the distance to enemies, whether they see it, where somebody has just died, and how far the own team is away. `match.explain()` shows the last ratings.

## Modes

| `mode` | Who wins | Needs |
|---|---|---|
| `deathmatch` | Most kills | |
| `elimination` | The team that is left | `respawn = -1`, set by itself |
| `zone` | Points for every second a zone is held by one team alone | `[[zone]]`. `zone_mode = "all"` counts every zone, `"turn"` moves on after `turn = 60` seconds |
| `flag` | Carries the flag of the others home | `[[flag]]` with `team`, `pos` |
| `bomb` | Attackers plant and guard it, defenders prevent or defuse it | `[[site]]`, `attack = "amber"`, `[bomb]` with `plant = 3`, `defuse = 5`, `fuse = 40` |

A mode is a table of functions. Yours can stand in a script: `match.modes.race = { start = …, tick = …, kill = …, goal = … }`. `goal(game, player)` tells bots where to go and why.

## The match in scripts

| Member | |
|---|---|
| `match.new(name or table, { make })` | `make(player)` returns the shooter or fighter of a new player. By default it takes `[player] character` of the file |
| `game:join{ name, team, player, loadout }` | Returns a player. Without `team` the smaller one |
| `game:fill{ level }`, `game:leave(p)` | |
| `game:begin()`, `game:update(dt)` | |
| `game.phase` | `"warmup"`, `"freeze"`, `"live"`, `"after"`, `"over"` |
| `game.round`, `game.clock`, `game.score[team]`, `game.wins[team]` | |
| `game.players` | `{ name, team, kills, deaths, assists, damage, points, alive, s }` |
| `game:award(p, points, why)`, `game:win(team, why)` | |
| `game:ping(p, pos, kind)` | A mark for the team: `"go"`, `"danger"`, `"enemy"`, `"item"` |

Everything about the state of a match is plain values in `game.s`, for the network and for saving.

| Event | Fields |
|---|---|
| `match:phase` | `phase, was, round` |
| `match:kill` | `p, by, assists, weapon, zone, dist` |
| `match:score` | `team, p, points, why` |
| `match:win` | `team, why, over` |
| `match:ping` | `p, pos, kind` |

## On the screen

`game:draw()` draws what a player needs: crosshair, health, magazine, abilities, score and clock, objectives with their distance, kills, pings, where damage came from, and the table of players while `scores` is held. Every part is a function in `skald/match/board` that can be replaced: `board.kills = function(game) … end`. Colours and sizes are in `board.look`.

## Spectators

Who has fallen sees the kill again, then watches the others: `attack` next, `heavy` previous, `use` changes between first person, third person and free. `game:watch(p)` does the same from a script.

## `tape`

The last seconds of everything that moves, kept as pictures of poses. It is not a second game: while an old scene is shown, the present one goes on. That makes it right for kill cams, replays of a race, and for shots that count where the shooter saw the target.

```lua
tape:keep(12)                               -- seconds, from now on
tape:play{ ago = 4, secs = 3.4, speed = 1, view = by.e }
```

| | |
|---|---|
| `tape:keep(secs)` | 0 stops it and frees the memory |
| `tape:play{ ago, secs, speed, view, fov }` | Show it. `view` is an entity whose eyes are used. Without it the camera is free. `speed` can be a list `[[second, speed], …]` |
| `tape:stop()` | Back to the present |
| `tape.time` | How many seconds ago the picture is, nil in the present |
| `tape:pose(e, ago)` | `{ pos, yaw, pitch }` at that time |

One minute of ten characters takes about COSTS MB.

## Balance

```sh
skald balance duel                 # plays balance/duel.toml
skald balance duel --rounds 400 --weapon smg.damage=19,20,21
skald balance --table              # from the files alone, in an instant
```

```toml
# balance/duel.toml
scene = "pvp"
rounds = 100
each = "weapon"                    # every weapon against every other
level = "hard"
distance = [6, 18, 35]
wish = { win = [0.42, 0.58], kill_time = [0.3, 1.6] }
```

The command plays the rounds on all cores and without a picture and prints for each weapon: share of rounds won with its uncertainty, time to kill, hits, distance of kills. `--json` gives the same as data. If a value lies outside of `wish` for certain and not only by chance, the command names it and exits with 1. `skald test` runs all files in `balance/` too.
