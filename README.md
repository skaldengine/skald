# Skald

Skald is an all-in-one game engine for 3D and 2D. It started with story-driven action games and is growing into racing, PvP and simulations. Everything, from the scene to the camera work to the test run, is a text file and a command.

> This repository holds version 0.0.1, made for story games. The editor, weather, water and more are finished and come with the next version. Racing, networking, PvP, simulation and 2D are being built. [What works today](https://vibec-studios.github.io/skald/#t-state)

[![Winter landscape from the demo game Weltenflug, rendered by Skald](docs/media/hero.jpg)](https://vibec-studios.github.io/skald/#trailer)

*Weltenflug, one of the three demo games in this repository. The picture leads to the trailer. Trailer and pictures were rendered with `skald film`: the same engine and scene as in the game, at full resolution and finer detail. What the game looks like at 60 frames per second is shown under [Performance](#performance).*

[Trailer](https://vibec-studios.github.io/skald/#trailer) · [Website](https://vibec-studios.github.io/skald/) · [Documentation](https://vibec-studios.github.io/skald/docs/getting-started.html) · [Release 0.0.1](https://github.com/vibec-studios/skald/releases/tag/v0.0.1)

Skald is written from scratch in Rust on top of Vulkan, with shaders in Slang and game code in Luau. A game is a folder of text files. A coding agent, or a person with a text editor or in the graphical editor `skald edit`, changes a file, and the running game shows the result, says what it cost and reports what broke.

## What it does

![The white dragon of Weltenflug in flight](docs/media/dragon.jpg)

**Geometry.** Models are cut into clusters of up to 124 triangles with a continuous chain of detail levels. The graphics card decides for every cluster whether it is visible and how fine it has to be, then draws it with mesh shaders. There are no hand-made levels of detail.

**Light.** Sun, moon, lamps, indirect light and reflections are traced with hardware ray tracing and denoised. There are no shadow maps, light maps or probes, so nothing has to be baked. The picture is rendered at a lower resolution and reconstructed over several frames.

![A market stall in the snow](docs/media/market.jpg)

**Winter.** Snow settles on whatever faces upwards, stays off sheltered places and keeps footprints. Fog is a lit volume. Fire is a volume that emits light.

**Water and growth.** Rivers, lakes and waterfalls are described by a few points. The water reflects and refracts with traced rays, flows around every stone and leg in its way, breaks into spray where it hits, falls as a volume, carries loose bodies along and answers to every footstep. Plants spread over the ground and over rocks, logs and statues, and give way when somebody walks through them.

![A wanderer in the gorge of Klamm](docs/media/gorge.jpg)

**Characters.** An animation says where hands, feet and blade are at a few moments. The engine solves the limbs and adds walking, foot placement, breathing, balance, cloth and hit reactions. Motion capture and animations from other programs can be imported, fitted to any body and mixed in; starts, turns and stops are then found in the recordings while playing.

**Any kind of game.** `skald new mygame --kind platformer` makes a small game that is playable at once: first person, from behind, from above, from the side, a strategy map, a puzzle, a story. Their parts are [building blocks](docs/en/building-blocks.md) that work in every game: ways to move, cameras, split screen for up to four, doors, switches, checkpoints, health, waves, score.

**Stories.** Cutscenes, dialogue, quests, a follow camera, sword combat, crowds and flying creatures come as modules for scripts. Three demos show how they are used: *Winterwacht*, a short story with a boss fight, *Weltenflug*, a camera flight through a valley, a village and a castle, and *Klamm*, a complete small game: a walk through a gorge, a passage behind a waterfall and a temple in the mountain, where a boss with two forms and a dragon waits.

![The castle of Weltenflug on its rock](docs/media/castle.jpg)

**Repeatable runs.** The same inputs give the same result. That makes it possible to rewind a running game, replay a failed test and reload a scene without losing the moment.

## Performance

<!-- PERF -->
Measured on an Intel Arc A750 (8 GB) with an i5-12600K under Windows 11, in a window without vertical sync.

| Scene | Output | Frames per second | Slowest 1 % | GPU per frame | Drawn at |
|---|---|---|---|---|---|
| Weltenflug, the whole flight | 1080p | 76 | 57 | 13.1 ms | 69 % |
| Weltenflug, the whole flight | 1440p | 73 | 54 | 13.7 ms | 51 % |
| Weltenflug, the whole flight | 2160p | 44 | 34 | 22.4 ms | 45 % |
| Klamm, the whole flight | 1080p | 73 | 48 | 13.7 ms | 57 % |
| Winterwacht, opening at the fire | 1080p | 64 | 56 | 15.5 ms | 62 % |
| A game made with `skald new` | 1080p | 137 | 118 | 7.2 ms | 74 % |

"Drawn at" is the share of the output resolution, per axis, that the engine really draws. It adjusts this share to hold 60 frames per second and reconstructs the rest over several frames. Weltenflug has 11,900 objects and 31 people, needs 5.7 GB of graphics memory and is loaded after 6 seconds. All light is ray traced in every row.

`skald --game weltenflug play --no-vsync --bench 88` repeats the first row on your machine.
<!-- /PERF -->

![A frame of Weltenflug at the settings of the first row](docs/media/realtime.jpg)

*A frame at the settings of the first row.*

`skald perf` shows the time of every render pass on your own machine. What the numbers mean is explained in the [performance guide](docs/en/performance.md).

## Quick start

You need Windows and a graphics card with Vulkan mesh shaders and ray queries. A game lives in a folder of its own, anywhere:

```powershell
skald new mygame        # a small playable game: models and textures are generated, nothing is downloaded
cd mygame
skald play
```

`skald import model.glb` brings in your own glTF, FBX and OBJ models, `skald edit` opens the editor, `skald build` makes the finished game. [Getting started](docs/en/getting-started.md) goes on from here.

**Where `skald` comes from.** From the next version on it is a folder to download and unpack, with everything in it. Until then build it from its sources, with Rust 1.88 or newer and the C++ build tools of Visual Studio:

```powershell
git clone https://github.com/vibec-studios/skald
cd skald
powershell -ExecutionPolicy Bypass -File scripts/setup.ps1     # downloads the shader compiler
cargo build --release                                          # target/release/skald.exe, works from every folder
python scripts/pack_engine.py                                  # optional: the folder to unpack elsewhere
```

**The demo games** are examples, no game needs them. Winterwacht and Weltenflug are ready to run in the [release](https://github.com/vibec-studios/skald/releases/tag/v0.0.1). Weltenflug comes in two parts, unpack both into the same folder. [How to change them, and where Klamm is](docs/en/demos.md).

## Working with an agent

In the folder of the game, start the engine without a window and leave it running. Every other command talks to it.

```console
$ skald dev --headless &
$ skald look --at boss --side front          # photograph the boss
$ skald variants env.fog 0.004,0.01,0.02     # three values on one sheet
$ sed -i 's/^fog = .*/fog = 0.01/' scenes/start.toml
$ skald change                               # before, after, difference, errors, GPU cost
$ skald press --move "0;1" --frames 60       # walk for one second
$ skald rewind 3                             # and go back
$ skald check && skald test                  # validate all files, let bots play the game
```

Answers are JSON plus picture files. `skald mcp` offers the same commands as tools over the Model Context Protocol and returns the pictures directly.

`skald new` writes an `AGENTS.md` for the agent into every new game. [Working with an agent](docs/en/agents.md) explains the loop for the person beside it.

![The village of Weltenflug in its snowy valley](docs/media/village.jpg)

## Documentation

| | |
|---|---|
| [Getting started](docs/en/getting-started.md) | Create a game, change something, import a model |
| [Architecture](docs/en/architecture.md) | How a frame and the simulation work |
| [Scene and data formats](docs/en/scene-format.md) | Every key with type and default |
| [Scripting](docs/en/scripting.md) | Every function and module |
| [Climbing, ropes and swimming](docs/en/traversal.md) | Ledges, rock, ladders, ropes, water |
| [Physics](docs/en/physics.md) | Ragdolls, joints, ropes, breaking things, cloth |
| [Seeing, measured](docs/en/seeing.md) | The picture in words, finding mistakes, placing things |
| [Animation](docs/en/animation.md), [Recorded motion](docs/en/motion.md), [Cutscenes](docs/en/cutscenes.md) | Movement and camera work |
| [Settings, menus and input](docs/en/settings.md) | Quality levels, ready-made menus, keys, accessibility |
| [Testing](docs/en/testing.md) | Bots, replays, picture comparison |
| [Playtest](docs/en/playtest.md) | Made-up players who find what goes wrong |
| [Command line](docs/en/cli.md) | Every command |
| [Shipping a game](docs/en/shipping.md) | Finished games, pack files, updates |
| [Performance](docs/en/performance.md) | What the engine regulates and what you decide |
| [Graphics cards and reports](docs/en/graphics-cards.md) | What a computer can do, and a report when something is wrong on it |
| [The demo games](docs/en/demos.md) | Play them, get their files, build them again |
| [Known limitations](docs/en/limitations.md) | Read before planning a game |

## Repository

| | |
|---|---|
| `crates/` | The engine: `skald-files`, `skald-gpu`, `skald-asset`, `skald-render`, `skald-core`, `skald-cli` |
| `shaders/` | Slang shaders |
| `games/`, `examples/` | The three demos and the laboratory as text files. The engine does not need them. |
| `art/` | Python scripts that generate the models, textures and sounds of the demos |
| `docs/en/` | Documentation. `skald docs` prints and searches it. |
| `site/`, `scripts/` | Website, setup and small tools |

## Status

Version 0.0.1 is the first public version. It has been tested on one computer, with an Intel Arc A750 under Windows 11. NVIDIA and AMD cards may work, because the engine uses no vendor-specific extensions, but nobody has tried. On Linux Skald builds and passes its automatic tests, but nobody has run it there with a graphics card. There is no fallback for cards without mesh shaders or ray tracing.

Source comments and a few names in the file formats are German. File formats and script functions can change in any version. There is no streaming while a scene runs and no key rebinding. The full list is under [Known limitations](docs/en/limitations.md).

## License

<!-- LICENSE -->
Skald is licensed under the [Apache License 2.0](LICENSE). This covers the engine, the demo games and the scripts in `art/` with the models, textures and sounds they generate. The scanned rocks, plants, ground textures and the sky of Klamm come from [Poly Haven](https://polyhaven.com), the sculptures in its temple from 3D scans of the [Smithsonian](https://www.si.edu/openaccess). Both are in the public domain (CC0). Some sounds and pieces of music in Klamm are under CC BY, among them music by Kevin MacLeod, and its titles use the font Cinzel under the SIL Open Font License. Authors and links are listed in [`games/klamm/lizenzen`](games/klamm/lizenzen). The shaders of FSR 3.1 are a port of AMD's FidelityFX SDK under the [MIT licence](docs/licences/fidelityfx.txt). None of these files except the font and the shaders are part of the repository. The filters for headphones in `crates/skald-sound/data` are computed from the [SADIE II database](https://www.york.ac.uk/sadie-project/database.html) of the University of York (Apache License 2.0). The website uses the font Archivo under the SIL Open Font License.

If you make a game with Skald, we would be glad to find “Made with Skald” in its credits. This is a request, not a condition.
<!-- /LICENSE -->
