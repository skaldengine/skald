# Getting started

Skald is a game engine for 3D and 2D games of every kind. A game is a folder of text files, written by hand, by a coding agent or in the [editor](editor.md), and one program, `skald`, runs it, checks it, photographs it and packages it.

This page takes you from nothing to a changed game of your own. You need neither Rust nor one of the [demo games](demos.md) for it.

## Requirements

| | |
|---|---|
| Graphics | Vulkan 1.3 with `VK_EXT_mesh_shader`, `VK_KHR_ray_query` and `VK_KHR_acceleration_structure`. The engine names what is missing if no device qualifies. |
| Tested on | Intel Arc A750, Windows 11. Nothing else has been tested yet, including NVIDIA, AMD and Linux. |
| Optional | `ffmpeg` on the `PATH`, used by `skald film` to write video files |

The code uses no vendor-specific Vulkan extension. Because the required extensions exist on other cards, the engine may run there, but nobody has confirmed it.

Some names in the file formats and the scripting API are German. This documentation lists every one you need. See [the glossary](#german-words-you-will-meet).

## Get Skald

The engine is one folder. Unpack [skald-0.2.0-windows-x86_64.zip](https://github.com/vibec-studios/skald/releases/download/v0.2.0/skald-0.2.0-windows-x86_64.zip) anywhere and leave its files together. It contains everything, also the shader compiler and the program for finished games. Add the folder to your `PATH`, or call `skald.exe` with its full path. A double-click on `skald.exe` opens the [editor](editor.md), where **New project** does what the commands on this page do.

The program is not signed. Windows may therefore warn at the first start: choose "More info", then "Run anyway".

On Linux, and for work on the engine itself, [build Skald from its sources](#build-from-source).

`skald doctor` says whether your computer can do what the engine needs.

## Your first game

In any folder where you keep your games:

```sh
skald new mygame
cd mygame
skald play
```

`skald new` creates the folder `mygame`. [Which kind of game](kinds-of-games.md) shows the kinds to choose from: `--kind platformer`, `firstperson`, `topdown`, `strategy`, `puzzle`, `story` and others. Without `--kind` it is `thirdperson`: a meadow between mountains with trees, a gate and a stone circle, a character that walks, runs and jumps, a crystal that reacts when touched, and a place to climb: stairs, a bridge, rocks and a slab that floats up and down. The models, textures and the height map are generated into the folder as ordinary files, about 30 MB. Replace them one by one. The name may contain the letters a–z, digits, `_` and `-`. An existing folder is never overwritten.

Every command works on the game you are in. From outside, name its folder: `skald --game path/to/mygame play`. [Which game](cli.md#which-game) explains this, and how several games share a folder.

The same works without a command line: a double click on `skald.exe`, or `skald edit` outside of a game, opens the [window with your projects](editor.md#projects). *New project* there creates the same games.

The new game passes `skald check` and `skald test`. `README.md` in the new folder lists the keys and says what to change first. Good places to start are `scenes/start.toml` (what stands where, light, weather) and `scripts/start.luau` (what happens). `AGENTS.md` tells a coding agent how to work on it.

The first start cooks every asset the game uses. The result is kept in `cache/`, so later starts only load. `cache/` can be deleted at any time and does not belong into version control. The `.gitignore` of the new game leaves it out.

## Change something

Start dev mode in the folder of the game and leave it running:

```sh
skald dev              # with a window
skald dev --headless   # without one, driven by commands
```

In a second terminal, in the same folder, take a picture:

```sh
skald look --at crystal --side front
```

`crystal` is the name of a thing in `scenes/start.toml`. The image is written to `cache/dev/look.png`, and the view is remembered for later comparisons.

Now open `scenes/start.toml`, change `fog = 0.0022` to `fog = 0.02` and save. The game reloads and returns to the moment it was in. Then ask what happened:

```sh
skald change
```

The answer contains a before/after/difference image, the share of pixels that changed, errors with file and line, and the GPU time before and after. If the file has a mistake, the last working version keeps running until you fix it.

[Working with an agent](agents.md) describes this loop in full. Whoever prefers a mouse opens the [editor](editor.md) with `skald edit`: it writes the same files.

For every feature of the engine there is an example: `skald recipe` lists them, `skald recipe water` prints one. If a surface should look like nothing the engine has, write [your first shader](first-shader.md): it takes five minutes.

## Bring your own models

```sh
skald import chair.glb
```

This reads a glTF 2.0, FBX or OBJ file (`.glb`, `.gltf`, `.fbx`, `.obj`) and writes everything the game needs:

| Written | |
|---|---|
| `models/<name>.skraw` | The mesh, with its skeleton if it has one |
| `textures/<set>_*.png` | One texture set per material, scaled to sizes that are powers of two |
| `materials.toml` | New sections at the end. Sections that exist already stay as they are. Delete one and import again to get it fresh. |
| `characters/<name>.toml`, `anims/<name>.toml` | Only for a human or animal skeleton, and only if they do not exist yet |
| `motions/<name>.skmo` | Only if a figure brings animations |
| `prefabs/<name>.toml` | For a thing that does not move: the model with a collider, its glow and its lamps. Only if it does not exist yet |

Then place it in a scene:

```toml
[[prefab]]
name = "chair"
prefab = "chair"
pos = [2, 0, 1]
ground = true
```

Importing the same file again replaces the model and its textures. [Models from other programs](importing.md) says what becomes of materials, skeletons, lamps and animations.

## Where assets come from

The engine looks for `models/<name>.skraw`, `textures/<set>_*.png`, `sounds/<name>.wav` (or `.opus`, `.ogg`, `.flac`, `.mp3`) and the height map in this order:

1. in the folder of the game
2. in `cache/art/` of the [workspace](cli.md#which-game), shared by all its games
3. in `assets/` of the engine, which contains the font
4. `snow_fresh` and `snow_packed`, the two snow textures every game uses, are generated if nobody provides them

A game folder with its own files is complete. If something is missing, `skald check` and the start of the game name the files.

## Anatomy of a game

```
mygame/
  README.md            the keys, and what to change first
  AGENTS.md            the same for a coding agent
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
  imports.toml         optional: what `skald import` took from where
  sound.toml, music/*.toml    mixer and rules for sounds, music
  models/, textures/, sounds/, terrain.hgt    the game's own assets
  cache/, dist/        made by Skald: prepared assets, pictures, the finished game
```

`skald new` creates what the kind of game needs of this. By hand, the smallest game is a folder with a `game.toml`, one scene and its script:

```toml
# mygame/game.toml
title = "My Game"
start = "first"
height = ""                # no height map: flat ground at height 0
```

```toml
# mygame/scenes/first.toml
[env]
sun_height = 20
fog = 0.004

[camera]
pos = [0, 2, 6]
target = [0, 1, 0]

[[entity]]
name = "stone"
model = "menhir0"          # mygame/models/menhir0.skraw
```

Every scene needs its script `scripts/<scene>.luau`, here `scripts/first.luau`. The file may be empty. Every material that `menhir0` names has to exist in `materials.toml`. `skald check` tells you what is missing.

## Check, test, ship

```sh
skald check       # every file, no GPU needed
skald test        # bots play the game
skald compare     # fixed views against reference images
skald build       # standalone game in dist/
```

The finished game is a program with a few large files next to it. [Shipping a game](shipping.md) explains how to split it, send updates and check it.

## Build from source

Skald is written in Rust. You need this only to change the engine itself, or to run it on Linux.

| | |
|---|---|
| Rust | 1.88 or newer (edition 2024 with let chains); built with 1.95 |
| C++ compiler | Some Rust dependencies need one. On Windows: the C++ build tools of Visual Studio. |
| Slang | The shader compiler `slangc`. `scripts/setup` downloads it. |
| Optional | The Vulkan SDK, installed or in `tools/vksdk`. Only `--validate` needs it. |

On Windows, in PowerShell:

```powershell
git clone https://github.com/vibec-studios/skald
cd skald
powershell -ExecutionPolicy Bypass -File scripts/setup.ps1
cargo build --release
```

On Linux, or in Git Bash, run `scripts/setup.sh` instead of `setup.ps1`.

The setup script downloads one fixed version of `slangc` to `tools/slang` (about 65 MB on Windows, 30 MB on Linux) and compares its checksum. It also names missing tools. Running it again does nothing if the version is right. If you already have `slangc`, you can skip the script: Skald looks at the environment variable `SKALD_SLANGC`, then in `tools/slang/bin`, then on the `PATH`.

Linux needs the packages `build-essential pkg-config libasound2-dev libudev-dev` (Debian and Ubuntu names). Running it needs only what they bring along, `libasound2` and `libudev1`, and `libvulkan1`. The automatic build compiles Skald on Linux, but nobody has run it there with a graphics card yet.

The program is `target/release/skald` (`skald.exe` on Windows). It finds the files of the engine in the folders above it, so it works from everywhere as long as it stays there. Your games do not have to be in this repository. If they are, `skald new` puts them into `games/`, and because the repository holds several games, every command needs `--game mygame` outside the folder of the game.

`python scripts/pack_engine.py` makes the finished folder in `dist/engine`. [Architecture](architecture.md) explains how the engine works inside.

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
| `held`, `boss` | entity names in the demo game Winterwacht | hero, boss |

Older games may have bots that begin with `-- szene:` and `-- zeit:`. They still work and mean `-- scene:` and `-- time:`.

## Next

- [Working with an agent](agents.md): the loop in full
- [Scene and data formats](scene-format.md): every key with type and default
- [Scripting](scripting.md): every function
- [Shipping a game](shipping.md): the finished game
- [Known limitations](limitations.md): read this before you plan a game
- [The demo games](demos.md): larger games to look at and learn from
