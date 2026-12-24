# TITLE

A connected cave to explore, in pixels, made with the engine Skald. Start it with `skald play` in this folder.

You wake in a cave whose way out is guarded. Three shrines teach you to climb, to jump once more in the air and to dash through veils, and each of them opens ways you have already seen. Statues heal you, save the game and are where you wake after a defeat. Three crystal hearts are hidden beside the main way.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Run, swim, up and down for a stroke | W A S D or arrows | Left stick or D-pad |
| Jump, off a wall, once more in the air | Space | A |
| Strike | J or left mouse button | X or RB |
| Dash | Shift or K | B or RT |
| Rest at a statue | E or Enter | Y |
| Map, while you hold it | Tab or M | Select |
| Pause, back to the last statue, settings | Esc | Start |

Hold up to strike upwards, down in the air to strike below you: a hit there carries you, even off spikes. Five foes give one heart back.

## What to change first

Keep `skald dev` running: every file you save appears at once.

| To | Change |
|---|---|
| the cave | the map in `scenes/start/ground.toml`, one sign per tile. `c` is a crawler, `b` a bat, `S` a statue, `h` a heart |
| which part of it is a room, its name and its light | `rooms.toml` |
| hearts, foes, the warden | `balance.toml` |
| how the hero moves | `platformer.new` in `scripts/wanderer.luau` |
| what a relic does | `W.relics` in `scripts/wanderer.luau` |
| what the warden does | `moves` and `PLAN` in `scripts/warden.luau` |
| crystals, plants, lanterns | `scenes/start/growth.toml` |
| the pictures | `sprites/` and `tiles/`: paint over them, the size stays. `_n` is the relief of a picture, `_g` what shines |
| other keys | `input.toml`. Players change them in the settings too |

A new room is a hole in the map and an entry in `rooms.toml`. It appears on the map of the game by itself, once somebody has been there. A door is an opening that two rooms share.

What was found is in `store.run`, under the tile it lies on. A heart that you move is a new one for a game saved before.
