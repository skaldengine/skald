# TITLE

A puzzle with stones, mirrors and light, made with the engine Skald. Start it with `skald play` in this folder.

Push every stone into a socket and lead light to every crystal. After the last level the first one begins again.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk, push | W A S D or arrows | Left stick or D-pad |
| Take a step back | Z or Backspace | X |
| Start the level again | R | Y |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| the levels | `levels.toml`: one character per square, explained at the top of the file |
| the hint of a level | `hint` in the same file |
| the rules | `shine` and `try` in `scripts/start.luau` |
| how stones, sockets and crystals glow | `scripts/components/`: each file is a component that any object can have |
| the garden around it | `scenes/start.toml` |
| other keys | `input.toml`. Players change them in the settings too |

`skald test` plays every level with the solution under `way`, so you notice when a level cannot be solved. Squares: `skald docs skald/grid`.
