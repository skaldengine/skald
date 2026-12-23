# Winterwacht

ABOUT. A wanderer rests at a camp, climbs a path and wakes a guard of ice in his arena.

COMMON

## Controls

| Action | Keyboard and mouse | Gamepad |
|---|---|---|
| Move, look | WASD or arrows, mouse | Sticks |
| Attack, heavy attack | Left, right mouse button (or J, K) | West or RB, North or RT |
| Dodge | Space | East |
| Lock on | Q, Tab or middle mouse button | Right stick click |
| Use | E or Enter | South |
| Heal, block | R or H, F | – , LB |
| Sprint, walk | Shift, left Alt | Left stick click or LT, – |
| Skip a cutscene | Hold Space or Enter | Hold South |
| Pause | Esc or P | Start |

## Where the models come from

The scripts in `art/` make them all. They need Python 3.11 or newer with `numpy`, `scipy` and `pillow`. Texts of the scripts are German.

| Script | Makes |
|---|---|
| `art/terrain.py` | Terrain, mountains and the height map |
| `art/arena.py`, `art/ruine.py`, `art/arena_layout.py` | The arena and what stands in it |
| `art/wanderer.py`, `art/waechter.py` | The hero and the guard |
| `art/textures.py [name …]` | Texture sets |
| `art/klang.py [name …]` | Sound effects and music |
| `art/sword.py`, `art/engraving.py`, `art/nature_assets.py`, `art/export.py` | Sword, logs, rocks and plants, in Blender |
| `art/fire.py`, `art/fire_export.py` | The volume of the campfire, `fire.vol`, simulated in Blender |

## Licence

[Apache 2.0](LICENSE). The scripts in `art/` compute every model, texture and sound.
