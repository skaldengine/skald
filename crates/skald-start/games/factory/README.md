# TITLE

A factory that builds things while you watch, made with the engine Skald. Start it with `skald play` in this folder.

One line stands there already: it digs iron, melts it and sells the sheets. Sell a hundred boards. A board needs an iron sheet and three coils, and coils are made of copper. The line at the top left says what holds everything up. Click a machine to read what it does and to choose its recipe.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Build, choose | Left mouse button, draw belts, pipes and poles | A, the right stick points |
| Put the tool away | Right mouse button | B |
| Move the view | W A S D or arrows | Left stick |
| Turn the view | Q E, or drag with the middle button | LB RB |
| Zoom | Wheel, or Page up and Page down | RT LT |
| Turn the part | R | X |
| Stop the clock | Space | View |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| what can be built, when the game is won | `factory.toml` |
| ore, goods, recipes, machines, prices | `sims/works.toml`: `skald docs factories` |
| the land | `scenes/start.toml` |
| what stands on the screen | `scripts/desk.luau` |
| other keys | `input.toml`. Players change them in the settings too |

`skald sim run --ticks 2400 --books` lets the factory work for five minutes without a window, `skald sim why` says what is stuck.
