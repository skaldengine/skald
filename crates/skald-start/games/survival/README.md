# TITLE

A game about a fire in the woods made with the engine Skald. Start it with `skald play` in this folder.

Keep the fire burning for three nights. By day you fell trees, break rocks, pick mushrooms and build. At night somebody comes for the fire.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | W A S D or arrows | Left stick or D-pad |
| Aim | Mouse | Right stick |
| Swing the axe, place what you hold | Left mouse button | RT |
| Dash | Space | B or LT |
| Put wood on the fire | E | A |
| Palisade, gate, stakes, stone wall | 1 2 3 4 | D-pad |
| Take down | 5 | Y |
| Pause, start again, settings | Esc | Start |

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| costs, hunger, day and night, the raiders | `balance.toml` |
| the woods | `scenes/start.toml` |
| what can be built | `[[piece]]` in `balance.toml` |
| what raiders do | `scripts/raiders.luau` |
| other keys | `input.toml`. Players change them in the settings too |

Day and night come from the sky: `skald docs weather`.
