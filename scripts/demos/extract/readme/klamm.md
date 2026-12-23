# Die Klamm

ABOUT. You walk through a gorge, meet a hermit and a pack of wolves, pass behind a waterfall and fight Orun in his temple. German and English.

COMMON

## Controls

| Action | Keyboard and mouse |
|---|---|
| Move, look | WASD, mouse |
| Attack, heavy attack | Left, right mouse button |
| Dodge, jump | Space, Ctrl |
| Block and parry | F |
| Spirit strike, drink | E, R |
| Lock on | Q |
| Run, pause | Shift, Esc |

Gamepads work too.

## Where the models come from

The scripts in `art/` make them. They need Python 3.11 or newer with `numpy`, `scipy` and `pillow`. Texts of the scripts are German.

| Script | Makes |
|---|---|
| `art/scans_holen.py`, `art/scans_einbauen.py` | Rocks, plants, ground and sky of the gorge, from Poly Haven |
| `art/klamm.py`, `art/klamm_weg.py` | Terrain, path and scene of the gorge |
| `art/gang.py` | The passage between gorge and temple |
| `art/quellen_holen.py`, `art/hoehle*.py` | The temple, with statues from Smithsonian scans |
| `art/held*.py` | The hero |
| `art/orun*.py`, `art/glefe.py`, `art/kampfdinge.py` | The boss, his weapon, what appears in the fight |
| `art/lindwurm*.py`, `art/drache_schwer.py`, `art/voegel.py` | Dragons and birds |
| `art/geschichte.py` | Small things of the story |
| `art/bewegung.py`, `art/posen/` | Animations of the fight |
| `art/aufnahmen/` | Recipes for the recorded motions in `motions/`, for `skald import` |

The capes of the hero and of Orun are simulated in Blender first (`art/held_tuch.py`, `art/orun_tuch.py`), into `cache/`. `art/drache_schwer.py` starts from a raw model of the dragon, `cache/roh/drache_roh.skraw`, which is not part of the archives.

Some files are finished products from elsewhere, no script here makes them:

- The hermit's head and robe and the wolves come from the laboratory in the repository of the engine (`art/labor/gesichter`, `art/labor/vierbeiner`).
- The two companions, the bowls, the sword and the raven come from the game Weltenflug, the white dragon that `art/drache_schwer.py` starts from as well.
- Sounds and music are recordings.

## Licence

Code, texts and everything the scripts compute: [Apache 2.0](LICENSE). Everything else keeps its own licence. `lizenzen/` names the source and licence of each file, with the texts that have to be shown. The recordings by Kevin MacLeod and others are under Creative Commons Attribution: whoever passes on the game passes on `lizenzen/` too.
