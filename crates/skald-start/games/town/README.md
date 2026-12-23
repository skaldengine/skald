# TITLE

A town whose people live by themselves, made with the engine Skald. Start it with `skald play` in this folder.

Make the hamlet a town: a hundred people who like to live here. The hints on the left say what is missing. Click somebody to read what they do and why.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Build, choose | Left mouse button | A, the right stick points |
| Put the tool away | Right mouse button | B |
| Move the view | W A S D or arrows | Left stick |
| Turn the view | Q E, or drag with the middle button | LB RB |
| Zoom | Wheel, or Page up and Page down | RT LT |
| Turn the house | R | X |
| Stop the clock | Space | View |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| what can be built, when the game is won | `town.toml` |
| houses, work, goods, needs, prices | `sims/town.toml`: `skald docs simulation` |
| the land | `scenes/start.toml` |
| what stands on the screen | `scripts/desk.luau` |
| other keys | `input.toml`. Players change them in the settings too |

`skald sim run --days 10` lets the town live without a window, `skald sim balance` tries values.
