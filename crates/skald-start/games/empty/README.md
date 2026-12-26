# TITLE

An empty scene with one cube, made with the engine Skald. Start it with `skald play` in this folder.

There is nothing to win yet. That part is yours.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Turn the view | Mouse | Right stick |
| Closer | Wheel |  |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| what stands there | `scenes/start.toml`: copy the `[[object]]` of the cube and give it another `name` and `pos` |
| the light | `sun_angle`, `sun_height` and `fog` under `[env]` in the same file |
| a surface | `materials.toml`. `skald material list` shows those that need no download |
| what happens | `scripts/start.luau` |
| other keys | `input.toml`. Players change them in the settings too |

Doors, coins, figures and cameras are ready to use: `skald docs building-blocks`. More kinds of games: `skald docs kinds-of-games`. How this becomes a 2D game with your own pictures: the beginning of `skald docs 2d`.
