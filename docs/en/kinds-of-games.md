# Which kind of game

Start here. One command makes a small game of the kind you want. It is finished enough to be fun for a minute, and short enough to be read in ten.

```sh
skald new mygame --kind platformer
skald --game mygame play
```

| `--kind` | What you get | Built from |
|---|---|---|
| `story` | A valley, somebody who asks for help, a conversation with choices, a quest, a cutscene, saving | [dialogue](dialogue.md), [quests](quests.md), [cutscenes](cutscenes.md), [saving](saving.md) |
| `thirdperson` | A meadow between mountains, a figure seen from behind, stairs, a bridge, a floating stone | `skald/player` third, parts |
| `firstperson` | Halls with switches, doors, walls to run along, a clock | `skald/player` first, parts |
| `platformer` | Islands in the air, coins, springs, moving platforms, checkpoints | `skald/player` side, parts |
| `topdown` | A night with one lamp, enemies in waves, a gun | `skald/player` top, `skald/health`, `spawn.wave` |
| `strategy` | Units to select and send, a base to build and to defend | `skald/view` over, `skald/pointer` |
| `puzzle` | Stones, plates and beams of light on squares, with undo and several levels | `skald/grid` |
| `empty` | Ground, sky, one cube | |

Without `--kind` it is `thirdperson`. Kinds for races, for rounds between teams and for a town that lives are planned and not there yet.

All of them run at once, without downloads: models, textures and sounds are generated into the game folder as ordinary files. All of them pass `skald check`, and a bot plays each of them to its end in `skald test`.

## None of them fits

Kinds are starting points, not modes. The engine does not know which one you took: there is no "racing mode" in a file. What a kind consists of is on the page [Building blocks](building-blocks.md), and every block works in every game. A platformer with conversations takes `skald/dialogue`, a story with a race takes the car.

Begin with the kind whose camera and control fit, and take blocks from the others.

Several people at one screen are [`skald/players`](building-blocks.md#skaldplayers), several computers are [`net.toml`](networking.md).

## Is it any good?

A bot proves that one way through the game works. [`skald playtest`](playtest.md) sends made-up players who do what people do, and reports holes, dead ends and places where nothing happens. They steer a figure on foot, so they learn little about a game with a pointer like `strategy`. What they are after, how much life the hero has and when the game is won stands in `playtest.toml`; without it they only wander about, and nobody dies or wins in the report.

## Adding a kind to Skald

A kind is a folder in `crates/skald-start/games/`. Every folder there with a `kind.toml` is found when the program is built, there is no list to extend. The other files are copied into the new game, with `TITLE` and `NAME` replaced by its name. They have to be text.

```toml
# crates/skald-start/games/mykind/kind.toml
about = "one sentence for skald new"
scene = "start"                      # first scene, this is the default
models = ["plain", "crystal"]        # generators in src/models
textures = ["grass", "steel"]        # generators in src/textures
sounds = ["coin"]                    # generators in src/sounds.rs
art = ["meadow"]                     # anything else that is computed: src/art/<name>.rs writes files into the game
```

`cargo test -p skald-start` finds names that do not exist. A kind needs a bot in `bots/`, a row in the table above, and has to pass `skald check` and `skald test`.

## Coming from another engine

[Coming from Unity](from-unity.md) and [Coming from Unreal](from-unreal.md) say what is called what, and what is missing.
