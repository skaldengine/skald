# Which kind of game

Start here. One command makes a small game of the kind you want. It is finished enough to be fun for a minute, and short enough to be read in ten.

```sh
skald new mygame --kind platformer
skald --game mygame play
```

| `--kind` | What you get | Built from |
|---|---|---|
| `story` | A valley, somebody who asks for help, a conversation with choices, a quest, a cutscene, saving | [dialogue](dialogue.md), [quests](quests.md), [cutscenes](cutscenes.md), [saving](saving.md) |
| `thirdperson` | A figure in a landscape that runs, jumps and climbs | `skald/player` third, `skald/traverse` |
| `firstperson` | Halls with switches, doors, walls to run along, a clock | `skald/player` first, parts |
| `platformer` | Islands in the air, coins, springs, moving platforms, checkpoints | `skald/player` side, parts |
| `topdown` | A night with one lamp, enemies in waves, a gun | `skald/player` top, `skald/health`, `spawn.wave` |
| `racing` | A track, a car, opponents, lap times | |
| `arena` | Rounds between two teams with bots | |
| `strategy` | Units to select and send, a base to build and to defend | `skald/view` over, `skald/pointer` |
| `simulation` | A town that lives | |
| `puzzle` | Stones, plates and beams of light on squares, with undo and several levels | `skald/grid` |
| `empty` | Ground, sky, one cube | |

Without `--kind` it is `thirdperson`.

All of them run at once, without downloads: models, textures and sounds are generated into the game folder as ordinary files. All of them pass `skald check`, and a bot plays each of them to its end in `skald test`.

## None of them fits

Kinds are starting points, not modes. The engine does not know which one you took: there is no "racing mode" in a file. What a kind consists of is on the page [Building blocks](building-blocks.md), and every block works in every game. A platformer with conversations takes `skald/dialogue`, a story with a race takes the car.

Begin with the kind whose camera and control fit, and take blocks from the others.

## Coming from another engine

[Coming from Unity](from-unity.md) and [Coming from Unreal](from-unreal.md) say what is called what, and what is missing.
