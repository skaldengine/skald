# The demo games

Three games and a laboratory come with the repository of Skald. They are examples: no game needs them, and an installed engine does not contain them. `skald example` lists them.

| | |
|---|---|
| `winterwacht` | A short story with one boss fight in the snow |
| `weltenflug` | A camera flight through a valley, a village and a castle, with 31 people and a dragon |
| `klamm` | A small game: a gorge, a passage behind a waterfall, a temple with a boss in two forms and a dragon |
| `labor` | The laboratory: one scene for every feature. Its texts are the examples that `skald recipe` prints. |

## Only play

Download `skald-winterwacht.zip`, or both parts of `skald-weltenflug`, from the [release](https://github.com/vibec-studios/skald/releases/tag/v0.0.1). Unpack both parts into the same folder. The games run without Rust and without the repository. Klamm is newer than the release.

## Run from the repository

[Build Skald from its sources](getting-started.md#build-from-source) and fetch the [assets](#assets). Then, in the repository:

```sh
skald --game winterwacht play
skald --game weltenflug play
skald --game klamm play
```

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

F1 cycles the performance overlay, F11 toggles fullscreen.

## Assets

`winterwacht` and `weltenflug` share their models, textures and sounds in `cache/art`. These files are too large for the repository. Without them the demos cannot start.

<!-- ASSETS -->
The [release](https://github.com/vibec-studios/skald/releases/tag/v0.0.1) contains them, and a script downloads and unpacks them into `cache/art` (3.2 GB to download, 5 GB unpacked):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/demos/assets.ps1     # Linux: scripts/demos/assets.sh
```

The first start of a demo prepares the models for the engine and takes a few minutes. The result is kept in `cache/cooked`, about 2.6 GB.
<!-- /ASSETS -->

### Klamm

`klamm` has two scenes, a gorge and a cave. The gorge uses photoscanned rocks and plants, ground textures and a sky from [Poly Haven](https://polyhaven.com). They are in the public domain (CC0). Three scripts download them (1.9 GB into `cache/scans`), turn them into the game's files and build the terrain, path and sounds. They need Python 3.10 or newer with `numpy`, `scipy` and `pillow`:

```sh
cargo build --release
python scripts/demos/fetch_scans.py
python scripts/demos/klamm.py
python art/klamm.py
```

The cave, the hero, the boss and the dragons come from the scripts `art/hoehle*.py`, `art/held*.py`, `art/lindwurm*.py`, `art/drache_schwer.py` and `art/voegel.py`. The statues in the temple are Smithsonian scans in the public domain, which `art/quellen_holen.py` downloads. Sounds and music are recordings from several collections. `games/klamm/lizenzen` names the source and licence of each. They cannot be rebuilt by a script, so `skald --game klamm play` needs the finished files. `python scripts/demos/pack_assets.py` packs them into three archives named `skald-assets-klamm-…` for a release.

Controls: left mouse button strikes, right mouse button strikes hard, space dodges, F blocks and parries, Ctrl jumps, R drinks, E is the spirit strike, Q locks the view on an enemy, Shift runs, Esc pauses. Gamepads work too.

Some more models, such as the ravens, come from `cache/art` like those of the other two demos, so run `scripts/demos/assets.ps1` as well.

### The scripts behind the models

You do not have to run any of these. They need Python 3 with `numpy`, `scipy` and `Pillow`.

| Script | Produces |
|---|---|
| `art/tables.py` | `font.png`, `font.json`, `blue.png`. Finished copies are in `assets/`. |
| `art/textures.py [name …]` | Texture sets |
| `art/klang.py [name …]` | Sound effects and music as WAV |
| `art/terrain.py`, `art/tal.py` | Terrain, mountains and height maps of the two demos |
| `art/arena.py`, `art/ruine.py` | Winterwacht arena |
| `art/dorf.py`, `art/markt.py`, `art/deko.py`, `art/burg.py` | Weltenflug village, market, props, castle |
| `art/wanderer.py`, `art/waechter.py` | The two humanoid characters |

Four sources need more than Python. The sword, logs, rocks and plants are Blender scenes exported with `art/export.py`. The blade engraving starts from an EXR mask. The campfire comes from a Blender fluid simulation and is part of the engine, `assets/fire.vol`. The dragon is modelled in a separate project and only imported by `art/drache.py`.

### The laboratory

`labor` has 8 GB of models, textures and sounds that only its scripts in `art/labor/` make, some of them from the files of Klamm. The `README.md` in its folder says how. Its scenes can be read without them: `skald recipe`.
