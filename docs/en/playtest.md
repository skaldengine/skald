# Playtest

`skald playtest` lets made-up players loose on the game and reports what goes wrong. A [bot](testing.md#bots) proves that one known way works. These players do what people do: they take their time, run past things, press the wrong key, get lost, and jump into holes to see what is down there.

```sh
skald playtest --runs 20
```

It needs no script and no setup. The result is a page, `cache/playtest/<game>/report.html`, with the findings, the most serious ones first, a map of where everybody went and died, and the numbers of all runs. The same is in `report.json` for programs. A graphics card is only used for the pictures of the findings: with `--pictures 0` it works without one, but then the page has no pictures.

Use it when a game can be played from beginning to end, before other people see it, and again after every larger change. To find out whether one certain thing still works, a [bot](testing.md#bots) is faster and exact: it says yes or no after seconds. To check one place by eye, take [`skald press`](cli.md) in the dev mode.

## The first playtest

Take a game with a goal and an enemy, for example one from [Your first 3D game](first-3d-game.md), or a new one of a kind that brings its own `playtest.toml`:

```sh
skald new trial --kind survival
cd trial
skald playtest --runs 5
```

While it runs, there is one line for each player that has finished:

```console
  1  careful    keys  Time after 600 s, 2 deaths, 1 findings, 48 s to compute  
  2  rushing    pad   Won after 212 s, 0 deaths, 0 findings, 17 s to compute  
```

This shows the format, not a measurement. From left to right: number of the run, style, keyboard or controller, how it ended, seconds of game time, deaths, findings, and real time.

| End | |
|---|---|
| `Won` | The expression `won` became true |
| `Goals` | Every `[[goal]]` that is not `optional` was reached, and there is no `won` |
| `Time` | `--time` is over |
| `Broken` | A finding after which it makes no sense to go on: an error, a deep fall, no way left, no control |
| `Quit` | The player chose *Quit* somewhere. In the first minute the run begins again with other luck, so this is rare |

Then open `cache/playtest/trial/report.html`. Without a `playtest.toml` the players tell little about winning, because they do not know what winning is. Few lines change that:

```toml
# playtest.toml
won = "store.won"

[probe]
hp = "store.hp"
```

Write there what your script keeps in [`store`](scripting.md#store). Games made of [building blocks](building-blocks.md) keep it in the modules, and an expression may ask them:

```toml
won = "require('skald/phase').is('over') and require('skald/health').of(world:find('hero')).hp > 0"

[probe]
hp = "require('skald/health').of(world:find('hero')).hp"
max = "require('skald/health').of(world:find('hero')).max"
```

To see whether an expression works, ask the running game: `skald eval "return store.hp"`. The files of the kinds `firstperson`, `platformer`, `story`, `survival`, `thirdperson` and `topdown` are good to copy from.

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

The numbers behind the words:

| | `careful` | `rushing` | `exploring` | `clumsy` | `lost` |
|---|---|---|---|---|---|
| Reacts after, seconds, and how much that varies | 0.30 ± 0.07 | 0.24 ± 0.05 | 0.29 ± 0.07 | 0.42 ± 0.14 | 0.36 ± 0.10 |
| Steers beside the way by, degrees | 5 | 7 | 6 | 20 | 12 |
| Decides right in a fight | 72 % | 62 % | 68 % | 38 % | 50 % |
| Share of the missing skill gained with each death | 14 % | 8 % | 12 % | 7 % | 9 % |
| Runs instead of walking | 10 % | 100 % | 40 % | 50 % | 30 % |
| Stops and looks around, per minute | 4 | 0.2 | 5 | 2 | 8 |
| Forgets the goal, per minute | 0.1 | 0 | 0.2 | 0.8 | 3 |
| Presses a wrong button, per minute | 0.3 | 1 | 0.6 | 7 | 1.5 |
| Watches conversations and cutscenes to the end | 90 % | 0 % | 70 % | 40 % | 60 % |
| Heals below this share of life | 60 % | 30 % | 50 % | 35 % | 50 % |

`rushing` is the only one that leaves out goals with `optional = true`.

They press the [actions](settings.md#keys-inputtoml) that the engine brings along: `attack`, `heavy`, `dodge`, `jump`, `use`, `block`, `heal`, `lock` and `sprint`. An action with a name of your own is only pressed where a goal says so with `do`. In a fight they walk up to `reach`, strike in the gaps between the blows of the enemy, and answer a blow with a dodge or a block. They read that blow from the markers `on` and `off` of its [clip](animation.md#events), so an attack that a script calculates without a clip surprises them every time. Name such dangers in `danger`.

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

### Reading a finding

Every finding has a sentence that says what was measured. These are the usual ones and where to look first:

| Text | Look at |
|---|---|
| `Tried to walk for 5 s and did not get further than 0.8 m.` | A gap that is a little too narrow, a step a little too high, an invisible collider. `skald look --at` the place, `skald inspect --only stuck` |
| `Fell … m and nothing caught it: no death, no way back.` | A hole in the ground, or a missing [`spawn.floor`](building-blocks.md#checkpoint-and-spawn). The place in the report is where the hero last stood. A game has 10 seconds to bring somebody back or to let them die |
| `There was a way to '…' until second …, from here there is none. It is … m away.` | A door that closes behind the player, a ledge that is too high from below, a bridge that breaks |
| `No way on foot leads to '…' at …. Everything reachable was searched.` | The goal stands on something without a collider, or the way is climbed: `feet = false` |
| `Stood at '…' for … s, it never counted.` | `done` asks for something else than the script sets, `radius` is larger than the place that reacts, or the wrong action in `do` |
| `For 45 s neither the stick nor any button had an effect.` | A cutscene without an end, a menu that cannot be closed, `hero` is somebody else |
| `Hit by '…' from … m away, which had not been in the picture for … s.` | An enemy behind the camera without a sound or a [warning](bosses.md#tell) |
| `The camera has something solid between itself and the hero for more than 0.6 s.`, `The camera is below the ground …` | The camera does not keep out of walls. [`skald/view`](building-blocks.md#skaldview) and [`skald/camera`](scripting.md#skaldcamera) do |
| `5 deaths within 15 m in one run.` | Too hard, or a checkpoint too close to the danger |
| `Did not reach '…' within … s.` | Too long, or nobody says where to go |
| `No fight, no word, nothing new for 90 s.` | A long walk. No hit, no sentence, no new value in `store` and no new [zone](scene-format.md#zone-parts-of-a-large-world) |

A `Balance` that says `finished` 0 for every style and no finding at all usually means that `won` is wrong, not that the game is too hard.

### `report.json`

| Key | |
|---|---|
| `findings` | `id`, `kind`, `weight`, `scene`, `at`, `text`, `runs` (how many players met it), `new`, `known`, `replay`, `reproduced` |
| `gone` | Findings of the last report that did not come again |
| `runs` | For each player `run`, `seed`, `style`, `device`, `variant`, `outcome`, `seconds`, `deaths`, `damage`, `healed`, `foe_left` in percent, `goals` with the second in which each was reached, `measured` with the processor time per frame (median, 99 percent, longest) and where the longest was |
| `balance` | The same as means for each style and variant. `finished` is in percent |
| `coverage` | `places`, `actions` and `story` that were met, and in `missing` what never was: actions, conversations, steps of quests |
| `not_found` | Accepted findings with `must = true` that nobody met |
| `maps` | One picture for each scene |

The command prints a shorter form of it: `report` with the path of the page, `runs`, `seconds`, `findings`, `gone`, `not_found`, `balance` and `missing`. If something must be repaired, the last line is `… finding(s) must be fixed`, and the exit code is 1. That is what a server for automatic tests looks at.

## `playtest.toml`

The file is optional. Without it, the players follow open [quests](quests.md), talk to people and explore. It lies in the folder of the game. All expressions are Luau and see the same names as `skald eval`.

```toml
hero = "hero"                      # default: hero, held, player, wanderer, or whoever the camera looks at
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

`kind`, `scene`, `at` and `why` are required, and `kind` is a name from [What it reports](#what-it-reports). An accepted finding stays in the report, at its end.

## Worked example: is the arena fair?

A wave of enemies, a boss at the end. The question is whether somebody clumsy can win and whether somebody careful is bored.

```toml
# playtest.toml
enemies = ["shade", "boss"]
won = "store.won"

[probe]
hp = "store.hp"
max = "100"
foe = "store.boss_hp"

[limits]
deaths = 8                       # dying is part of this one
quiet = 40

[[goal]]
name = "ring the bell"
entity = "bell"
do = "use"
done = "store.wave ~= nil"
within = 60

[[goal]]
name = "the boss"
code = "world:find('boss')"      # nil until it appears, so the players wait
done = "store.won"
feet = false                     # it moves, no way to it is reported as missing

[vary]
"boss.damage" = "if not store.boss_damage then return end; store.boss_damage = 20 * x; return true"
```

```sh
skald playtest --runs 30 --styles careful,clumsy --vary boss.damage=0.7,1,1.3
```

Thirty runs with three values are ten players for each value: five careful and five clumsy ones, the same five every time. In the page compare the rows of `clumsy`: if `finished` falls from 80 to 0 between 0.7 and 1, the game has a cliff there and wants a step in between. Then compare `foe_left`: it still tells a difference when nobody wins.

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

## What it costs

The runs compute as fast as the processor allows and draw nothing, up to `--threads` at the same time. Each one holds its scene in memory. Groups of eight begin together, whatever `--threads` says: the players of a group know nothing of each other, those of the next one know where the earlier ones have been, so that `exploring` finds something new. That is why the number of threads changes only the time.

Taking pictures plays the recording of each finding again with the graphics card. `--pictures 0` leaves that out. The folder is emptied of old recordings and pictures at every start, so copy a recording that you want to keep.

## When something is wrong

| Message or problem | What to do |
|---|---|
| `The players of the playtest walk on 3D ground, and '…' is a 2D scene. Test it with a bot instead, see skald docs testing` | Write a [bot](testing.md#bots) |
| `Unknown style '…'. Available: careful, rushing, exploring, clumsy, lost` | |
| `--vary: expected NAME=VALUES, for example boss.hp=0.8,1,1.2` | No spaces around `=` and `,` |
| `--vary: '…' is not in [vary] of playtest.toml. Available: …` | Write the name in `[vary]` first |
| `playtest.toml: goal '…' needs exactly one of at, entity and code` | |
| `playtest.toml: goal '…': no scene '…'` | A typing mistake in `scene` |
| Everybody stands still at the title | The players choose something in a menu, but not always the right thing. `--scene` begins behind it |
| Nobody fights | The enemy is not in `enemies`, or its name in the game is another one. Whoever hits the hero is added by itself, but only then |
| They fight against thin air | `reach` is larger than that of the weapon |
| Nobody uses a thing | The action has a name of its own. Make it a goal with `do` |
| The wrong figure is followed | Without `hero` the players take `hero`, `held`, `player` or `wanderer`, else whoever the camera looks at. Name it |
| The page says a recording leads somewhere else | A file was changed while the playtest ran. Run it again. See [Rewind and replay](testing.md#rewind-and-replay) |

## What it cannot tell

The players judge neither fun nor beauty. They fight decently, not well: read their win rate as a comparison between two versions, not as a forecast for real people. They see the world through its colliders, so a wall that is only painted there or a hole without a picture does not surprise them. A goal in a landscape without an end is never called unreachable: after 12,000 places half a metre apart a player stops searching. Nobody finds a mistake at a place nobody went to, and the page lists those: actions never used, conversations and quest steps never seen.

Next: [Testing](testing.md), [Your game on other computers](shipping.md), [Balance of weapons](matches.md#balance).
