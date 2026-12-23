# TITLE

A battle on squares, turn by turn, made with the engine Skald. Start it with `skald play` in this folder.

Beat everybody in three battles. Each figure walks once and strikes once per turn. Nothing depends on luck.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Choose, walk, strike | Left mouse button | RT, the right stick points |
| The same with the ring | W A S D and Space | Left stick or D-pad, A |
| Next figure | Tab | RB |
| Take the way back | Z or Backspace | X |
| End the turn | E | Y |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| the battles | `battles.toml`: one character per square, explained at the top of the file |
| the figures | `units.toml` |
| what the others do | `scripts/foes.luau` |
| the rules | `scripts/field.luau` |
| other keys | `input.toml`. Players change them in the settings too |

Squares, ways and sight: `skald docs skald/grid`.
