<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/logo-dark.svg">
  <img src="docs/media/logo-light.svg" alt="Skald" width="420">
</picture>

### An all-in-one game engine for 3D and 2D, made of text files

Ray traced light without baking · every change visible the moment you save · built for people *and* coding agents

![Status: early alpha](https://img.shields.io/badge/status-early%20alpha-e5534b) ![Rust](https://img.shields.io/badge/Rust-1.88%2B-F2A541) ![Vulkan 1.3](https://img.shields.io/badge/Vulkan-1.3-F2A541) ![Windows](https://img.shields.io/badge/Windows-11-F2A541) [![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-F2A541)](LICENSE)

**[Website](https://vibec-studios.github.io/skald/)** · **[Documentation](https://vibec-studios.github.io/skald/docs/getting-started.html)** · **[Quick start](#quick-start)** · **[Known limitations](docs/en/limitations.md)**

</div>

> [!CAUTION]
> ## ⚠️ Early version. Do not build a serious game on it yet.
>
> Skald is a **very early alpha**. It is there to look at, try out and play with.
>
> - **Things will break.** File formats, script functions and commands change without notice, and nothing converts an old game for you.
> - **Expect bugs:** crashes, stutters, flickering in the distance and visible jumps in detail. Some automatic tests fail at times.
> - **Tested on a single computer:** Intel Arc A750, Windows 11. NVIDIA and AMD cards are untested. Linux compiles, but nobody has run it there with a graphics card.
> - **3D needs a modern graphics card** with mesh shaders and ray tracing (RTX 20, RX 6000, Arc A or newer). There is no fallback.
> - **Most of it is new.** The releases [0.2.0](https://github.com/vibec-studios/skald/releases/tag/v0.2.0) and [0.2.1](https://github.com/vibec-studios/skald/releases/tag/v0.2.1) brought nearly everything this page describes, and much of it has barely been tried. `main` moves on every day.
>
> Keep backups, and read the [known limitations](docs/en/limitations.md) before you plan anything.

[![The Skald editor: outline, viewport, material library and the settings of the sky](docs/media/editor.jpg)](docs/en/editor.md)

## What is Skald?

Skald is written from scratch in Rust on top of Vulkan, with shaders in Slang and game code in Luau. A game is a folder of text files. You change one, in a text editor, in the graphical editor or through a coding agent, and the running game shows the result, says what it cost and reports what broke.

- **No baking.** Sun, lamps, reflections and bounced light are ray traced on every frame.
- **No detail levels by hand.** The graphics card picks the detail for every piece of every model.
- **No waiting.** Scenes, scripts, materials and shaders reload while the game runs, at the moment you were in.
- **No black box.** Everything the editor does is a text file you can read, search and compare, and nearly everything has a command.

## One engine, many kinds of games

<table>
  <tr>
    <td align="center" width="33%"><img src="docs/media/kind-story.jpg" alt="A turquoise river between cliffs"><br><b>Story and action</b></td>
    <td align="center" width="33%"><img src="docs/media/kind-race.jpg" alt="A blue sports car on a race track"><br><b>Racing</b></td>
    <td align="center" width="33%"><img src="docs/media/kind-shoot.jpg" alt="Two teams in an old factory hall"><br><b>Shooters</b></td>
  </tr>
  <tr>
    <td align="center" width="33%"><img src="docs/media/kind-town.jpg" alt="A town of red roofs in the evening"><br><b>Towns and simulation</b></td>
    <td align="center" width="33%"><img src="docs/media/kind-flat.jpg" alt="A small spirit in a glowing 2D forest"><br><b>2D</b></td>
    <td align="center" width="33%"><img src="docs/media/kind-fly.jpg" alt="A road and a river through a wooded valley"><br><b>Open landscapes</b></td>
  </tr>
</table>

<div align="center"><sub>All of these were drawn by Skald, in its demo and test scenes.</sub></div>

There are no modes to choose between. Every part works in every game, so a platformer can have dialogue and a story can have a car race. `skald new` starts you off with one of 22 small games that are playable at once:

`thirdperson` · `firstperson` · `arena` · `platformer` · `topdown` · `racing` · `strategy` · `town` · `factory` · `wildlife` · `survival` · `tactics` · `football` · `story` · `cards` · `puzzle` · `rhythm` · `platformer2d` · `metroidvania` · `topdown2d` · `rpg2d` · `empty`

## What is in it

| Area | What the engine brings |
|---|---|
| **Light and picture** | Ray traced sun, lamps, reflections and indirect light, [lit fog](docs/en/weather.md), [glass and decals](docs/en/transparency.md), [upscaling](docs/en/upscaling.md) with the engine's own method or FSR 3.1 |
| **Geometry** | Models cut into clusters of up to 124 triangles, culled and refined on the graphics card, drawn with mesh shaders, streamed from disk |
| **Worlds** | [Landscapes](docs/en/land.md) of up to 16 × 16 km from a text file, [weather and clouds](docs/en/weather.md), rivers, waterfalls and coasts, plants that give way |
| **Characters** | [Animation](docs/en/animation.md) from a few key poses or from [motion capture](docs/en/motion.md), [movement graphs](docs/en/moves.md), [faces](docs/en/faces.md) that speak, [hair and fur](docs/en/hair.md) that grow from a material, [climbing and swimming](docs/en/traversal.md), [animals](docs/en/beasts.md) to [ride](docs/en/riding.md) |
| **Physics** | [Ragdolls, joints, ropes, cloth, breaking walls](docs/en/physics.md) and [cars](docs/en/cars.md) built from the numbers of a data sheet, [planes](docs/en/planes.md) and boats |
| **AI** | [Path finding, eyes, ears, memory and decisions](docs/en/ai.md) |
| **Gameplay** | [Small games to start from](docs/en/kinds-of-games.md), from platformer and cards to survival and a living town. [Building blocks](docs/en/building-blocks.md) for movement, cameras, health, waves, score, squares, decks of cards and music in time, [weapons](docs/en/weapons.md), [abilities](docs/en/abilities.md), [matches](docs/en/matches.md), [races](docs/en/racing.md), [traffic](docs/en/traffic.md) |
| **Stories** | [Dialogue](docs/en/dialogue.md), [quests](docs/en/quests.md), [cutscenes](docs/en/cutscenes.md), [saved games](docs/en/saving.md), [translation](docs/en/texts.md) |
| **Many at once** | [Simulations](docs/en/simulation.md) with tens of thousands of people, animals or goods |
| **Playing together** | [Networking](docs/en/networking.md) with prediction and rollback, split screen for up to four. So far only tried on one computer |
| **2D** | A [renderer of its own](docs/en/2d.md) with light and shadow, on cards without ray tracing too |
| **Sound** | [Echo, obstacles and headphones in 3D](docs/en/sound.md), computed from the scene |
| **Effects and surfaces** | A library of [particle effects](docs/en/effects.md) and [materials](docs/en/materials.md) that need no download |
| **Tools** | [Editor](docs/en/editor.md), rewind, [bots that test your game](docs/en/testing.md), [made-up players](docs/en/playtest.md) that find what goes wrong, film rendering, [finished builds](docs/en/shipping.md) |

## What a game looks like

Things stand in a scene, for example `scenes/start.toml`:

```toml
[[entity]]
name = "crystal"
model = "crystal"
pos = [0, 1.85, 0]
glow = 0.6
light = { color = [0.25, 0.85, 1.0], power = 5, radius = 0.15, range = 12 }
```

What they do stands in a script, `scripts/start.luau`:

```lua
local crystal = world:find("crystal")
local home = crystal.pos

function tick(dt)
    crystal.pos = home + UP * 0.07 * math.sin(time.now * 1.4) -- it floats
    crystal.yaw = time.now * 25 -- and turns
end
```

Save either file and the running game shows it. Misspell a key and Skald names the file and the line.

## Quick start

**1. Get the engine.** Unpack [skald-0.2.1-windows-x86_64.zip](https://github.com/vibec-studios/skald/releases/download/v0.2.1/skald-0.2.1-windows-x86_64.zip) anywhere and leave its files together. It needs no installation, no Rust and no Vulkan SDK. The program is not signed, so Windows may warn at the first start: choose "More info", then "Run anyway".

Prefer a mouse? Double-click `skald.exe`: the editor opens, and **New project** sets up a game. Everything below also works from a terminal.

**2. Make a game**, in any folder. Add the folder of the engine to your `PATH`, or call `skald.exe` with its full path.

```powershell
skald doctor                          # can this computer run it?
skald new mygame --kind platformer    # models and textures are generated, nothing is downloaded
cd mygame
skald play
```

**3. Change it**

```powershell
skald dev                 # every saved file appears in the running game
skald edit                # or work in the editor
skald import chair.glb    # bring in your own models: glTF, FBX, USD, OBJ
skald build               # make the finished game
```

[Getting started](docs/en/getting-started.md) goes on from here, and says how to [build the engine from source](docs/en/getting-started.md#build-from-source). Coming from [Unity](docs/en/from-unity.md), [Unreal](docs/en/from-unreal.md) or [Godot](docs/en/from-godot.md)? These pages say what is called what, and what is missing.

The [cookbook](docs/en/cookbook.md) answers "How do I …" with a few lines to copy, and [troubleshooting](docs/en/troubleshooting.md) helps when something does not work.

## Made for coding agents too

Start the engine without a window and leave it running. An agent can then look at the game, play it, compare before and after, and go back when an idea was bad.

```console
$ skald dev --headless &
$ skald look --at boss --side front          # photograph the boss
$ skald variants env.fog 0.004,0.01,0.02     # three values on one sheet
$ skald change                               # after an edit: before, after, difference, errors, GPU cost
$ skald press --move "0;1" --frames 60       # walk for one second
$ skald rewind 3                             # and go back
$ skald check && skald test                  # validate all files, let bots play the game
```

Answers are JSON plus picture files. `skald mcp` offers the same commands as tools over the Model Context Protocol, and every new game comes with an `AGENTS.md`. [Working with an agent](docs/en/agents.md) explains the loop.

## Performance

<!-- PERF -->
Measured with example games on an Intel Arc A750 (8 GB) with an i5-12600K under Windows 11, in a window without vertical sync, with version 0.2.0 on 24 December 2026.

| Scene | Output | Frames per second | Slowest 1 % | GPU per frame | Drawn at |
|---|---|---|---|---|---|
| Klamm, a walk through the gorge | 1080p | 80 | 33 | 12.3 ms | 37 % |
| Weltenflug, the whole flight | 1080p | 77 | 37 | 12.8 ms | 52 % |
| Weltenflug, the first minute | 1440p | 68 | 24 | 14.5 ms | 34 % |
| Winterwacht, opening at the fire | 1080p | 68 | 33 | 14.4 ms | 47 % |
| A new third person game from `skald new` | 1080p | 82 | 37 | 12.0 ms | 67 % |

"Drawn at" is the share of the output resolution, per axis, that the engine really draws. It adjusts this share to hold 60 frames per second and reconstructs the rest over several frames. The slowest frames are a known weakness of this version: now and then one takes twice as long as the others, although neither the processor nor the graphics card has more to do. Klamm needs 5.8 GB of graphics memory and is loaded after 3 seconds. All light is ray traced in every row.

`skald --game weltenflug play --no-vsync --bench 88` repeats the second row on your machine.
<!-- /PERF -->

`skald perf` shows the time of every render pass on your own machine, and the [performance guide](docs/en/performance.md) explains the numbers.

## Documentation

All pages are on the [website](https://vibec-studios.github.io/skald/docs/getting-started.html), in [`docs/en`](docs/en) and in the program: `skald docs topics` lists them, `skald docs fog density` searches them, `skald recipe water` prints a working example.

| Start | Build | Look up |
|---|---|---|
| [Getting started](docs/en/getting-started.md) | [Building blocks](docs/en/building-blocks.md) | [Scene and data formats](docs/en/scene-format.md) |
| [Kinds of games](docs/en/kinds-of-games.md) | [The editor](docs/en/editor.md) | [Scripting](docs/en/scripting.md) |
| [Working with an agent](docs/en/agents.md) | [Settings, menus and input](docs/en/settings.md) | [Command line](docs/en/cli.md) |
| [Known limitations](docs/en/limitations.md) | [Shipping a game](docs/en/shipping.md) | [Architecture](docs/en/architecture.md) |

## In this repository

| Folder | What is in it |
|---|---|
| `crates/` | The engine, one crate per topic |
| `shaders/` | Slang shaders |
| `docs/en/` | Documentation |
| `site/`, `scripts/` | Website, setup and small tools |
| `games/`, `art/` | Example games and the scripts that generate their models, textures and sounds. The engine does not need them |

The examples *Winterwacht*, *Weltenflug* and *Klamm* are there to look at and to learn from. [The demo games](docs/en/demos.md) says how to play them and where their files are.

## Try it and tell us

Reports from other computers help most right now, above all from NVIDIA and AMD cards. Run [`skald doctor --report`](docs/en/graphics-cards.md#a-report-from-somebody-elses-computer) in the folder of a game: it writes one file with your hardware, times and pictures. Open an [issue](https://github.com/vibec-studios/skald/issues) and tell us what went wrong, or what worked. Source comments and a few names in the file formats are German, the [glossary](docs/en/getting-started.md#german-words-you-will-meet) translates them.

## License

<!-- LICENSE -->
Skald is licensed under the [Apache License 2.0](LICENSE). This covers the engine, the demo games and the scripts in `art/` with the models, textures and sounds they generate. The scanned rocks, plants, ground textures and the sky of Klamm come from [Poly Haven](https://polyhaven.com), the sculptures in its temple from 3D scans of the [Smithsonian](https://www.si.edu/openaccess). Both are in the public domain (CC0). Some sounds and pieces of music in Klamm are under CC BY, among them music by Kevin MacLeod, and its titles use the font Cinzel under the SIL Open Font License. Authors and links are listed in [`games/klamm/lizenzen`](games/klamm/lizenzen). The shaders of FSR 3.1 are a port of AMD's FidelityFX SDK under the [MIT licence](docs/licences/fidelityfx.txt). None of these files except the font and the shaders are part of the repository. The filters for headphones in `crates/skald-sound/data` are computed from the [SADIE II database](https://www.york.ac.uk/sadie-project/database.html) of the University of York (Apache License 2.0). The website uses the fonts Archivo, Grenze and Source Sans 3 under the SIL Open Font License.

If you make a game with Skald, we would be glad to find “Made with Skald” in its credits. This is a request, not a condition.
<!-- /LICENSE -->
