# TITLE

A figure in a meadow between mountains, made with the engine Skald. Start it with `skald play` in this folder.

A crystal floats between the standing stones. Go and touch it. Behind you are stairs, a bridge and a slab that floats up and down.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | W A S D or arrows | Left stick or D-pad |
| Look around | Mouse | Right stick |
| Run | Shift | Left stick pressed, or LT |
| Jump | Space | A |
| Touch | E | X |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| how the figure moves, how far away the camera is | `move` and `view` in `scripts/start.luau` |
| what stands where, light, weather | `scenes/start.toml` |
| another figure | `model` in `characters/wanderer.toml`, bring one in with `skald import figure.glb` |
| what happens when the crystal is touched | `Crystal:answer` in `scripts/components/crystal.luau` |
| other keys | `input.toml`. Players change them in the settings too |

People to talk to are in `skald new mystory --kind story`, enemies in `skald docs ai`, doors, coins and switches in `skald docs building-blocks`.
