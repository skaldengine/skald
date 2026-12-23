# TITLE

An adventure in pixels, seen from above, made with the engine Skald. Start it with `skald play` in this folder.

Bring three crystals to the stone circle. One of them belongs to somebody large.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | W A S D or arrows | Left stick or D-pad |
| Strike | Space, J or left mouse button | A or X |
| Roll, nothing hurts you meanwhile | Shift or K | B or RT |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| how the hero moves | `topdown.new` in `scripts/start.luau` |
| the meadow and the wood | the maps in `scenes/start/`, one character per tile |
| the slimes | `KINDS` in `scripts/slimes.luau` |
| pots, lanterns, crystals | `prefabs/` |
| the pictures | `sprites/` and `tiles/`: paint over them, the size stays |
| other keys | `input.toml`. Players change them in the settings too |

Everything about 2D: `skald docs 2d`.
