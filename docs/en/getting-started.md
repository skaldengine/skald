# Getting started

Skald is a game engine. A game, from a race to a long story, is a folder of text files, written by hand, by a coding agent or in the [editor](editor.md), and one program, `skald`, runs it, checks it, photographs it and packages it.

This page takes you from a fresh clone to a changed game.

## Requirements

| | |
|---|---|
| Graphics | Vulkan 1.3 with `VK_EXT_mesh_shader`, `VK_KHR_ray_query` and `VK_KHR_acceleration_structure`. The engine names what is missing if no device qualifies. |
| Tested on | Intel Arc A750, Windows 11. Nothing else has been tested yet, including NVIDIA, AMD and Linux. |
| Rust | 1.88 or newer (edition 2024 with let chains); built with 1.95 |
| C++ compiler | Some Rust dependencies need one. On Windows: the C++ build tools of Visual Studio. |
| Slang | The shader compiler `slangc`. `scripts/setup` downloads it. |
| Optional | `ffmpeg` on the `PATH`, used by `skald film` to write video files |
| Optional | The Vulkan SDK, installed or in `tools/vksdk`. Only `--validate` needs it. |
| Optional | Python 3 with `numpy`, `scipy` and `Pillow` to regenerate the demo assets in `art/` |

The code uses no vendor-specific Vulkan extension. Because the required extensions exist on other cards, the engine may run there, but nobody has confirmed it.

Some names in the file formats and the scripting API are German. This documentation lists every one you need. See [the glossary](#german-words-you-will-meet).

## Build

On Windows, in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/setup.ps1
cargo build --release
```

On Linux, or in Git Bash:

```sh
scripts/setup.sh
cargo build --release
```

The setup script downloads one fixed version of `slangc` to `tools/slang` (about 65 MB on Windows, 30 MB on Linux) and compares its checksum. It also names missing tools. Running it again does nothing if the version is right. If you already have `slangc`, you can skip the script: Skald looks at the environment variable `SKALD_SLANGC`, then in `tools/slang/bin`, then on the `PATH`.

Linux needs the packages `build-essential pkg-config libasound2-dev libudev-dev libdbus-1-dev` (Debian and Ubuntu names). The automatic build compiles Skald on Linux, but nobody has run it there with a graphics card yet.

The binary is `target/release/skald` (`skald.exe` on Windows). The examples below assume it is on your `PATH`.

`skald` finds the project by walking up from the current directory until it sees `shaders/common.slang`, so you can call it from any folder inside the repository.

## Your first game

A fresh clone can do this without any further download:

```sh
skald new mygame
skald --game mygame play
```

`skald new` creates `games/mygame`. [Which kind of game](kinds-of-games.md) shows the kinds to choose from: `--kind platformer`, `firstperson`, `topdown`, `strategy`, `puzzle`, `story` and others. Without `--kind` it is `thirdperson`: a meadow between mountains with trees, a gate and a stone circle, a character that walks and runs, a crystal that reacts when touched, and a place to climb: stairs, a bridge, rocks and a slab that floats up and down. The models, textures and the height map are generated into the game folder as ordinary files, about 30 MB. Replace them one by one. The name may contain the letters a–z, digits, `_` and `-`. An existing folder is never overwritten.

The new game passes `skald --game mygame check` and `skald --game mygame test`. Good places to start are `scenes/start.toml` (what stands where, light, weather) and `scripts/start.luau` (what happens).

The first start compiles all shaders and cooks every asset the game uses. Both results are cached in `cache/shaders` and `cache/cooked`, so later starts only load.

## Bring your own models

```sh
skald --game mygame import chair.glb
```

This reads a glTF 2.0 file (`.glb` or `.gltf`) and writes everything the game needs:

| Written | |
|---|---|
| `models/<name>.skraw` | The mesh, with its skeleton if it has one |
| `textures/<set>_*.png` | One texture set per material, scaled to sizes that are powers of two |
| `materials.toml` | New sections at the end. Sections that exist already stay as they are. Delete one and import again to get it fresh. |
| `characters/<name>.toml`, `anims/<name>.toml` | Only for a human or animal skeleton, and only if they do not exist yet |

Then name the model in a scene:

```toml
[[entity]]
name = "chair"
model = "chair"
pos = [2, 0, 1]
ground = true
```

Importing the same file again replaces the model and its textures. [`skald import`](cli.md#skald-import-file) lists the options, how skeletons are recognised and what is not supported.

## Where assets come from

The engine looks for `models/<name>.skraw`, `textures/<set>_*.png`, `sounds/<name>.wav` (or `.opus`, `.ogg`, `.flac`, `.mp3`) and the height map in this order:

1. in the game folder, `games/<name>/`
2. in `cache/art/`, shared by all games of the project
3. in `assets/`, which contains the font and is part of the repository
4. `snow_fresh` and `snow_packed`, the two snow textures every game uses, are generated if nobody provides them

A game folder with its own files is complete. `cache/` is never part of the repository. If something is missing, `skald check` and the start of the game name the files.

## Assets of the demo games

The demo `klamm` is a small game with two scenes, a gorge and a cave. The gorge uses photoscanned rocks and plants, ground textures and a sky from [Poly Haven](https://polyhaven.com). They are in the public domain (CC0). Three scripts download them (1.9 GB into `cache/scans`) turn them into the game's files and build the terrain, path and sounds. They need Python 3.10 or newer with `numpy`, `scipy` and `pillow`:

```sh
cargo build --release
python scripts/fetch_scans.py
python scripts/klamm.py
python art/klamm.py
```

The cave, the hero, the boss and the dragons come from the scripts `art/hoehle*.py`, `art/held*.py`, `art/lindwurm*.py`, `art/drache_schwer.py` and `art/voegel.py`. The statues in the temple are Smithsonian scans in the public domain, which `art/quellen_holen.py` downloads. Sounds and music are recordings from several collections. `games/klamm/lizenzen` names the source and licence of each. They cannot be rebuilt by a script, so `skald --game klamm play` needs the finished files. `python scripts/pack_assets.py` packs them into three archives named `skald-assets-klamm-…` for a release.

Controls: left mouse button strikes, right mouse button strikes hard, space dodges, F blocks and parries, Ctrl jumps, R drinks, E is the spirit strike, Q locks the view on an enemy, Shift runs, Esc pauses. Gamepads work too.

Some more models, such as the ravens, come from `cache/art` like those of the other two demos, so run `scripts/assets.ps1` as well.

The demos `winterwacht` and `weltenflug` share their models, textures and sounds in `cache/art`. These files are too large for the repository. Without them the demos cannot start.

| Script | Produces |
|---|---|
| `art/tables.py` | `font.png`, `font.json`, `blue.png`. Finished copies are in `assets/`. |
| `art/textures.py [name …]` | Texture sets |
| `art/klang.py [name …]` | Sound effects and music as WAV |
| `art/terrain.py`, `art/tal.py` | Terrain, mountains and height maps of the two demos |
| `art/arena.py`, `art/ruine.py` | Winterwacht arena |
| `art/dorf.py`, `art/markt.py`, `art/deko.py`, `art/burg.py` | Weltenflug village, market, props, castle |
| `art/wanderer.py`, `art/waechter.py` | The two humanoid characters |

Four sources need more than Python. The sword, logs, rocks and plants are Blender scenes exported with `art/export.py`. The blade engraving starts from an EXR mask. The campfire volume comes from a Blender fluid simulation. The dragon is modelled in a separate project and only imported by `art/drache.py`.

<!-- ASSETS -->
You do not have to run any of these scripts. The [release](https://github.com/vibec-studios/skald/releases/tag/v0.0.1) contains the finished files, and a script downloads and unpacks them into `cache/art` (3.2 GB to download, 5 GB unpacked):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/assets.ps1     # Linux: scripts/assets.sh
```

The first start of a demo prepares the models for the engine and takes a few minutes. The result is kept in `cache/cooked`, about 2.6 GB. If you only want to see the demos, download `skald-winterwacht.zip`, or both parts of `skald-weltenflug`, from the release instead. Unpack both parts into the same folder. The games run without Rust and without this repository.
<!-- /ASSETS -->

## Run a demo

Two games are included. They need the [demo assets](#assets-of-the-demo-games).

```sh
skald play                       # Winterwacht: a short story with one boss fight
skald --game weltenflug play     # Weltenflug: a camera flight through a valley, a village and a castle
```

`--game` names a folder in `games/` and defaults to `winterwacht`. It may stand before or after the subcommand.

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

## Change something

Start dev mode and leave it running:

```sh
skald dev              # with a window
skald dev --headless   # without one, driven by commands
```

In a second terminal, take a picture. The examples use the demo `winterwacht`. For your own game add `--game mygame` to `dev` and use the names in your scene:

```sh
skald look --at boss --side front
```

`boss` is the name of an entity in `games/winterwacht/scenes/winterwacht/arena.toml`. The image is written to `cache/dev/look.png`, and the view is remembered for later comparisons.

Now open `games/winterwacht/scenes/winterwacht.toml`, change `fog = 0.006` to `fog = 0.03` and save. The game reloads and returns to the moment it was in. Then ask what happened:

```sh
skald change
```

The answer contains a before/after/difference image, the share of pixels that changed, errors with file and line, and the GPU time before and after. If the file has a mistake, the last working version keeps running until you fix it.

[Working with an agent](agents.md) describes this loop in full.

## Anatomy of a game

```
games/mygame/
  game.toml            title, start scene, frame rate target
  materials.toml       surfaces
  scenes/*.toml        what stands where, light, weather, camera
  scripts/*.luau       rules; scripts/<scene>.luau belongs to the scene of the same name
  characters/*.toml    model, size, weapon, hittable areas
  anims/*.toml         movements as timed poses
  cutscenes/*.toml     camera, dialogue, sound
  bots/*.luau          test players
  settings.toml        optional: options of the game, languages, other defaults
  input.toml           optional: own actions and other keys
  pictures.toml        fixed views for image comparison
  sound.toml, music/*.toml    mixer and rules for sounds, music
  models/, textures/, sounds/, terrain.hgt    the game's own assets
```

`skald new` creates all of this. By hand, the smallest game is a folder with a `game.toml`, one scene and its script:

```toml
# games/mygame/game.toml
title = "My Game"
start = "first"
height = ""                # no height map: flat ground at height 0
```

```toml
# games/mygame/scenes/first.toml
[env]
sun_height = 20
fog = 0.004

[camera]
pos = [0, 2, 6]
target = [0, 1, 0]

[[entity]]
name = "stone"
model = "menhir0"          # games/mygame/models/menhir0.skraw
```

Every scene needs its script `scripts/<scene>.luau`, here `scripts/first.luau`. The file may be empty. Every material that `menhir0` names has to exist in `materials.toml`. `skald --game mygame check` tells you what is missing.

## Check, test, ship

```sh
skald check       # every file, no GPU needed
skald test        # bots play the game
skald compare     # fixed views against reference images
skald build       # standalone game in dist/
```

The finished game is a program with a few large files next to it. [Shipping a game](shipping.md) explains how to split it, send updates and check it.

## German words you will meet

The engine began in German and some names in the file formats and scripting API are not translated.

| Word | Where | Meaning |
|---|---|---|
| `weich`, `rein`, `raus`, `linear`, `halt` | `ease` in animation keys | smooth, ease in, ease out, linear, hold |
| `an`, `aus`, `frei`, `drehen_aus` | animation events | damage on, damage off, next action allowed, stop turning to the target |
| `staub`, `glut`, `brocken`, `funke` | particle kinds | dust, embers, chunks, sparks |
| `hand_links` | `entity:attach` | left hand |
| `drei` | `--side` | three-quarter view, the default |
| `punkte`, `halt`, `blick`, `ende`, `linse` | `skald/crowd` | points, stops, look target, end callback, camera clearance |
| `frei`, `angriff`, `tot`, `taumeln`, `szene` | `state` of a fighter in `skald/combat` | free, attacking, dead, staggering, cutscene |
| `<name>_waffe` | entity name of a character's weapon | weapon |
| `held`, `boss` | entity names in the demo Winterwacht | hero, boss |

Older games may have bots that begin with `-- szene:` and `-- zeit:`. They still work and mean `-- scene:` and `-- time:`.

## Next

- [Architecture](architecture.md): how a frame is made
- [Scene and data formats](scene-format.md): every key with type and default
- [Scripting](scripting.md): every function
- [Known limitations](limitations.md): read this before you plan a game
