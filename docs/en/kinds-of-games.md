# Which kind of game

Start here. One command makes a small game of the kind you want. It is finished enough to be fun for a minute, and short enough to be read in ten.

```sh
skald new mygame --kind platformer
cd mygame
skald play
```

| `--kind` | What you get | Built from |
|---|---|---|
| `story` | A valley, somebody who asks for help, a conversation with choices, a quest, a cutscene, saving | [dialogue](dialogue.md), [quests](quests.md), [cutscenes](cutscenes.md), [saving](saving.md) |
| `thirdperson` | A meadow between mountains, a figure seen from behind, stairs, a bridge, a floating stone | `skald/player` third, parts |
| `firstperson` | Halls with switches, doors, beams, walls to run along, a clock | `skald/player` first, parts |
| `arena` | A walled yard for two teams of three, three guns, three kinds of match. At once with bots, over the network by *Host* and *Join* in its menu, or up to four people at one screen | [`skald/match`](matches.md), [weapons](weapons.md), [`net.toml`](networking.md) |
| `platformer` | Islands in the air, coins, springs, moving platforms, checkpoints | `skald/player` side, parts |
| `platformer2d` | A glowing forest in painted flat pictures: run, jump, swim, dash, collect lights | [`canvas`](2d.md), `skald/platformer` |
| `metroidvania` | One connected cave in pixels: strike in four directions, find three relics that open new ways, rest at statues, a map that draws itself, a guardian before the way out | [`canvas`](2d.md), `skald/platformer`, [saving](saving.md) |
| `topdown` | A yard at night, enemies in five waves, a gun, barrels that explode | `skald/player` top, `skald/health`, `spawn.wave` |
| `topdown2d` | A meadow at dusk in pixels, seen from above: slimes to fight, crystals to bring home | [`canvas`](2d.md), `skald/topdown` |
| `rpg2d` | A small role-playing game in pixels, seen from above: a village that has lost its light, a vault below the hill, talks with portraits, three quests, a bag, a shop, chests, levels, a tax collector to argue with and a goose | [`canvas`](2d.md), `skald/topdown`, [dialogue](dialogue.md), [quests](quests.md), [bag](quests.md#belongings), [saving](saving.md) |
| `racing` | Karts on a small course, three laps against four drivers, best times | [first car and track](cars.md#your-first-car-on-your-own-track), [cars](cars.md), [racing](racing.md) |
| `strategy` | Workers to select and send, ore to gather, towers to build, a core to defend against raids | `skald/view` over, `skald/pointer` |
| `town` | A hamlet of forty people who live by themselves: build homes, farms, mills, bakeries and streets until it is a town | [simulation](simulation.md), `skald/overview`, `skald/builder`, `skald/charts` |
| `factory` | Ore out of the ground, belts, arms, furnaces and power: one line stands there, build the rest until a hundred boards are sold | [factories](factories.md), `skald/overview`, `skald/builder`, `skald/charts` |
| `wildlife` | A meadow where hundreds of hares and their foxes live by themselves, and grass, hares and foxes rise and fall in waves: let it rain, bring in animals, keep both kinds alive | [simulation](simulation.md) with rules only, `skald/overview`, `skald/charts` |
| `survival` | A fire in the woods: fell trees, break rocks, pick mushrooms, build palisades, gates and stakes on squares, and hold out for three nights | `skald/player` top, `skald/grid`, `spawn.wave`, [`[sky]`](weather.md), [`[nav]`](ai.md) |
| `tactics` | Three figures against many on squares, turn by turn, without luck: ways, reach, sight, healing, a step back | `skald/grid`, `skald/phase`, `skald/pointer` |
| `football` | Three against three and two keepers in a cage under floodlights, a match of three minutes: alone, up to four people at one screen in one picture, or six over the network, together or against each other | [`net.toml`](networking.md) and [`net.person`](networking.md#two-people-at-one-computer), a ball in plain numbers |
| `cards` | A deck of cards against four foes, one after the other: energy, guard, poison, a new card after every fight | `skald/deck`, `skald/hand`, `skald/phase` |
| `rhythm` | Four keys, four lanes, two songs written in a text file: every key hit in time is a note of the melody | `skald/beat`, `skald/phase` |
| `puzzle` | Stones, mirrors and beams of light on squares, with undo and six levels | `skald/grid` |
| `empty` | Ground, sky, one cube. The beginning of [a 2D game of your own](2d.md#your-first-2d-game) too | |

Without `--kind` it is `thirdperson`. For anything that people play with each other over a network start with `arena`, or with `football`, where all rules stand in the scripts of the game: [two of you in five minutes](networking.md#two-of-you-in-five-minutes).

All of them run at once, without downloads: models, textures and sounds are generated into the game folder as ordinary files. All of them can be played with the keyboard and with a gamepad, show their keys on the screen for the first seconds, and have a pause menu with a new start and the settings. `README.md` in the new game lists the keys and says what to change first. All of them pass `skald check`, and a bot plays each of them to its end in `skald test`.

Whoever would rather build a small game file by file than read a finished one follows [Your first action game](first-3d-game.md), [Your first 2D game](2d.md#your-first-2d-game) or [Your first multiplayer game](first-online-game.md).

## In a landscape of your own

`skald land sketch "river from the north, village on the plateau" --land valley --scene` writes a landscape of 2 × 2 km into a game you have, and a scene in which its character walks there: [A first landscape](land.md#a-first-landscape). It fits `thirdperson` and `story`, which have a character, trees and grass. Others get plain colours for what they lack.

## None of them fits

Kinds are starting points, not modes. The engine does not know which one you took: there is no "racing mode" in a file. What a kind consists of is on the page [Building blocks](building-blocks.md), and every block works in every game. A platformer with conversations takes `skald/dialogue`, a story with a race takes the car.

Begin with the kind whose camera and control fit, and take blocks from the others.

Several people at one screen are [`skald/players`](building-blocks.md#skaldplayers), several computers are [`net.toml`](networking.md). `arena` has both. `football` too, but everybody at one screen looks at the same picture.

## Is it any good?

A bot proves that one way through the game works. [`skald playtest`](playtest.md) sends made-up players who do what people do, and reports holes, dead ends and places where nothing happens. They steer a figure on foot, so they learn little about a game with a pointer like `strategy`. What they are after, how much life the hero has and when the game is won stands in `playtest.toml`; without it they only wander about, and nobody dies or wins in the report.

## Adding a kind to Skald

A kind is a folder in `crates/skald-start/games/`. Every folder there with a `kind.toml` is found when the program is built, there is no list to extend. The other files are copied into the new game, with `TITLE` and `NAME` replaced by its name where they stand alone as a word. They have to be text. A picture `kind.jpg` of 480 × 270 pixels appears in the editor under *New project*: `python scripts/kind_pictures.py mykind` takes it.

```toml
# crates/skald-start/games/mykind/kind.toml
title = "My kind"                    # name in the editor
about = "one sentence for skald new"
scene = "start"                      # first scene, this is the default
models = ["plain", "crystal"]        # generators in src/models
textures = ["grass", "steel"]        # generators in src/textures
sounds = ["coin"]                    # generators in src/sounds.rs
art = ["meadow"]                     # anything else that is computed: src/art/<name>.rs writes files into the game
```

`cargo test -p skald-start` finds names that do not exist. A kind needs a bot in `bots/`, a `README.md` with its keys and what to change first, a row in the table above, and has to pass `skald check` and `skald test`.

## Coming from another engine

[Coming from Unity](from-unity.md), [Coming from Unreal](from-unreal.md) and [Coming from Godot](from-godot.md) say what is called what, and what is missing.
