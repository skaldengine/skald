# Playtest

`skald playtest` lets made-up players loose on the game and reports what goes wrong. A [bot](testing.md#bots) proves that one known way works. These players do what people do: they take their time, run past things, press the wrong key, get lost, and jump into holes to see what is down there.

```sh
skald playtest --runs 20
```

It needs no script and no setup. The result is a page, `cache/playtest/<game>/report.html`, with the findings, the most serious ones first, a map of where everybody went and died, and the numbers of all runs. The same is in `report.json` for programs. A graphics card is only used for the pictures of the findings: with `--pictures 0` it works without one, but then the page has no pictures.

| Option | Default | |
|---|---|---|
| `--runs` | 10 | Number of runs. The styles take turns. |
| `--styles` | all | `careful,rushing,exploring,clumsy,lost` |
| `--time` | 600 | Longest run in seconds of game time |
| `--scene` | start scene | Where to begin |
| `--seed` | 1 | The same seed gives the same runs and the same findings |
| `--vary` | – | Play with different values, see [Balance](#balance) |
| `--threads` | 8 | Runs at the same time. Does not change the result. |
| `--pictures` | 12 | Findings that get a picture |

The command exits with code 1 if there is a finding of the highest weight that is not [accepted](#accepted-findings).

## The players

| Style | |
|---|---|
| `careful` | Walks, looks around, heals early, watches cutscenes |
| `rushing` | Runs straight to the goal, skips everything, heals late |
| `exploring` | Goes where nobody has been yet and talks to everybody |
| `clumsy` | Reacts late, steers inaccurately, presses wrong keys |
| `lost` | Forgets where it wanted to go, stands still, wanders off |

A player reacts to an attack only after 0.2 to 0.5 seconds, turns the camera no faster than a hand, and uses either the keyboard or a controller. Every death teaches it to make fewer mistakes in a fight, `careful` more than `rushing`. It starts without saved games. It knows where its goal is and which ground can be walked on. It does not know what your scripts are up to.

It finds its way with the same step the characters use, so stairs, ledges, narrow gaps and moved obstacles count as they do in the game. It does not climb, swim or ride on purpose.

The players walk on 3D ground. For a [2D scene](2d.md) write a [bot](testing.md#bots).

## What it reports

| Finding | Weight | |
|---|---|---|
| `crash` | 3 | The engine stopped |
| `script-error` | 3 | A script stopped with an error or ran for too long |
| `fell-out` | 3 | A deep fall that nothing caught: no death, no way back |
| `softlock` | 3 | There was a way to the goal, and from here there is none |
| `no-control` | 3 | No key does anything for a long time |
| `unreachable` | 3 | No way on foot leads to a goal, and nobody got there |
| `no-answer` | 2 | Somebody stood at the goal and it never counted |
| `stuck` | 2 | Wants to walk and does not get anywhere |
| `unfair-hit` | 2 | Hit by somebody who was not in the picture before |
| `camera-in-wall` | 2 | Something solid is between the camera and the hero |
| `too-hard` | 2 | Dies again and again at the same place |
| `too-long` | 1 | A goal took longer than its `within` |
| `quiet` | 1 | Nothing happens for a long time |

The same mistake in several runs is one finding. Its number of runs tells how likely a player is to meet it. Each has a recording that ends one and a half seconds after it happened. The page prints the command that plays it in dev mode:

```sh
skald replay load cache/playtest/mygame/1.replay
```

Before a picture is taken, the recording is played again. If it does not lead to the same place, the page says so.

The next report compares itself with this one: findings are marked as new, and those that are gone are listed.

## `playtest.toml`

The file is optional. Without it, the players follow open [quests](quests.md), talk to people and explore. It lies in the folder of the game. All expressions are Luau and see the same names as `skald eval`.

```toml
hero = "hero"                      # default: hero, held, player, or whoever the camera looks at
enemies = ["wolf", "boss"]         # names or tags. Whoever hits the hero is added
reach = 2.4                        # distance for a blow in metres
aim = "pointer"                    # they aim on the picture with mouse or right stick, hold `attack` and keep away.
                                   # Default "camera": they turn the camera and strike
won = "store.finished"             # ends the run as won

[probe]                            # what a person reads off the screen
hp = "store.hp"
max = "100"
foe = "store.boss_hp"
fight = "store.fight"              # default: an enemy within 16 m
stamina = "store.breath / 100"     # 0 to 1. Without it they never save any for dodging
danger = "danger_at(hero.pos)"     # fire and the like that only your script knows: the way out as a vector,
                                   # true to dodge, nil when it is safe

[[goal]]                           # in this order, each scene has its own
name = "gate"
at = [0, 0, 12]
[[goal]]
name = "light the beacon"
entity = "beacon"
do = "use"
done = "store.beacon"
within = 120
```

| Key of `[[goal]]` | Default | |
|---|---|---|
| `name` | required | Appears in the report |
| `at`, `entity` or `code` | required | A place, a name, or an expression for a vector or an entity. `nil` means: not yet, wait. |
| `scene` | every | Counts only in this scene |
| `radius` | 1.4 | Near enough, metres |
| `do` | – | Action to press there |
| `done` | – | Expression: reached. Without it, being there is enough. |
| `within` | – | Seconds after which it is reported as `too-long` |
| `optional` | false | Only curious players go there |
| `feet` | true | `false`: the way is climbed, swum or ridden, do not report it as unreachable |

A goal may move ahead of the player. That is how a long way is described with one entry: `code` returns the point a few metres further along the path.

| `[limits]` | Default | |
|---|---|---|
| `fall` | 6 | Metres that count as falling out |
| `stuck` | 5 | Seconds of walking without getting on |
| `numb` | 45 | Seconds without any control |
| `quiet` | 90 | Seconds without an event |
| `camera` | 0.6 | Seconds with something in front of the camera |
| `unseen` | 0.7 | Seconds an attacker was out of the picture before the hit |
| `deaths` | 5 | Deaths within 15 m in one run |

### Accepted findings

Some findings are meant to be. Say so, and they no longer count as a failure:

```toml
[[known]]
kind = "quiet"
scene = "gorge"
at = [12, 4, -60]
radius = 6                         # default
why = "the long walk is meant to be quiet"
```

With `must = true` the playtest fails when the finding is *not* there. The lab game uses this to test the playtest itself: `skald --game labor playtest --scene spieltest` walks over a bridge with three built-in mistakes.

## Balance

The page lists for every style how many runs finished, how much life the foe had left in the best attempt (needs `foe` under `[probe]`), deaths, damage taken, healing and time. To see what a value does, give it a name in `[vary]` and try several:

```toml
[vary]
"boss.hp" = "local b = store.boss; if not b then return end; b.max *= x; store.boss = b; return true"
```

```sh
skald playtest --runs 30 --vary boss.hp=0.8,1,1.2
```

`x` is the value. The code runs when a scene begins, and again every half second until it returns `true`. Every value gets the same players with the same luck, so a difference comes from the value and not from chance. With few runs it can still be small: take ten runs or more per value.

## An agent as a player

The engine contains no language model. An agent can play by itself through [`skald mcp`](agents.md) or the command line: `look` shows what a player sees, `press` acts, `state` reads. When it finds something, `skald replay save cache/found.replay` keeps the way there. `playtest` is also an MCP tool. A good order: let the made-up players run first, then have the agent look at the places they never reached.

## What it cannot tell

The players judge neither fun nor beauty. They fight decently, not well: read their win rate as a comparison between two versions, not as a forecast for real people. They see the world through its colliders, so a wall that is only painted there or a hole without a picture does not surprise them. A goal in a landscape without an end is never called unreachable: after 12,000 places half a metre apart a player stops searching. Nobody finds a mistake at a place nobody went to, and the page lists those: actions never used, conversations and quest steps never seen.
