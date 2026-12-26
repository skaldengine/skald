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
| the ground, the pond, the walls | the maps in `scenes/start.toml`, one character per tile |
| trees, bushes, flowers | `scenes/start/` |
| how strong and fast the slimes and their king are | `slime` in `prefabs/slime.toml` and `prefabs/king.toml` |
| what a slime does | `scripts/components/slime.luau` |
| pots, lanterns, crystals | `prefabs/` |
| the pictures | `sprites/` and `tiles/`: paint over them, the size stays. `_n` is the relief of a picture, `_g` what shines |
| other keys | `input.toml`. Players change them in the settings too |

Figures from Aseprite and maps from Tiled or LDtk can take their place. `skald docs 2d` says how under *Your pictures and maps in a ready game*, and everything else about 2D.
