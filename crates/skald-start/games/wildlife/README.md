# TITLE

A meadow with hares and foxes that live by themselves, made with the engine Skald. Start it with `skald play` in this folder.

Hares eat grass, foxes eat hares. Keep both alive for five days. Rain, hares and foxes cost a favour each, and favours come back slowly.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Help here, choose an animal | Left mouse button | A, the right stick points |
| Put the tool away | Right mouse button | B |
| Move the view | W A S D or arrows | Left stick |
| Turn the view | Q E, or drag with the middle button | LB RB |
| Zoom | Wheel, or Page up and Page down | RT LT |
| Stop the clock | Space | View |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| the goal, the favours, what each of them does | `wildlife.toml` |
| how the animals live | `sims/wildlife.toml`: `skald docs simulation` |
| the meadow | `scenes/start.toml` |
| what stands on the screen | `scripts/desk.luau` |
| other keys | `input.toml`. Players change them in the settings too |

`skald sim run --days 10` lets the meadow live without a window, `skald sim balance` tries values.
