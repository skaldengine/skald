<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/logo-dark.svg">
  <img src="docs/media/logo-light.svg" alt="Skald" width="360">
</picture>

A free game engine for 3D and 2D. Work in the editor, in text files or with a coding agent.

[Website](https://skaldengine.github.io/skald/) · [Documentation](https://skaldengine.github.io/skald/docs/getting-started.html) · [Quick start](#quick-start) · [Known limitations](docs/en/limitations.md)

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/media/site/hero.jpg">
  <img src="docs/media/river.webp" alt="A flight up a turquoise river between mossy cliffs, towards two waterfalls" width="840">
</picture>

<sub>Klamm, an example game made with Skald. Drawn frame by frame with <code>skald film</code>.</sub>

</div>

## What is Skald?

A game made with Skald is a folder of text files. You change it in the graphical editor, in any text editor or through a coding agent. When you save, the running game changes: scenes, scripts, materials and shaders reload without a restart. Light in 3D is ray traced on every frame, so there is nothing to bake.

The engine is written in Rust on top of Vulkan. Games are scripted in Luau, shaders are written in Slang.

**Skald is an early alpha.** File formats, script functions and commands still change without notice, and nothing converts an old game for you. Expect crashes, stutters and flickering, and keep backups. So far it has been tested on one computer, with an Intel Arc A750 and Windows 11. NVIDIA and AMD cards are untested, and on Linux nobody has run it with a graphics card. 3D needs a card with mesh shaders and ray tracing (RTX 20, RX 6000, Arc A or newer), without a fallback for older ones. The [known limitations](docs/en/limitations.md) say more.

[![The Skald editor: the outline of the scene on the left, a gorge with a selected statue in the middle, the inspector on the right, the library of models below](docs/media/site/editor.jpg)](docs/en/editor.md)

## Many kinds of games

<p align="center">
  <img src="docs/media/site/race.jpg" alt="Racing: a blue sports car before a bend" width="49%">
  <img src="docs/media/site/shoot.jpg" alt="Shooter: two players of a team in an old factory hall" width="49%">
  <img src="docs/media/site/flat.jpg" alt="2D: a small spirit on a floating stone in a teal forest" width="49%">
  <img src="docs/media/site/town.jpg" alt="Simulation: a town of red roofs in the evening, seen from above" width="49%">
  <br><sub>Racing, shooters, 2D, towns and simulation. All pictures on this page were drawn by Skald.</sub>
</p>

There are no modes to choose between: a platformer can have dialogue, a story can have a car race. `skald new` starts you off with one of [22 small games](docs/en/kinds-of-games.md) that run at once and are yours to change.

## What is in it

- **Worlds:** [light](docs/en/lights.md), [weather](docs/en/weather.md), [landscapes](docs/en/land.md), [materials](docs/en/materials.md), [effects](docs/en/effects.md), [shaders of your own](docs/en/shaders.md)
- **Characters:** [animation](docs/en/animation.md), [faces](docs/en/faces.md), [hair and fur](docs/en/hair.md), [AI](docs/en/ai.md), [animals](docs/en/beasts.md), [climbing and swimming](docs/en/traversal.md)
- **Play:** [physics](docs/en/physics.md), [cars](docs/en/cars.md), [planes](docs/en/planes.md), [weapons](docs/en/weapons.md), [simulations](docs/en/simulation.md), [2D](docs/en/2d.md), [multiplayer](docs/en/networking.md) (so far tried on one computer only)
- **Stories:** [dialogue](docs/en/dialogue.md), [quests](docs/en/quests.md), [cutscenes](docs/en/cutscenes.md), [saved games](docs/en/saving.md), [translation](docs/en/texts.md), [sound](docs/en/sound.md)
- **Tools:** [editor](docs/en/editor.md), [model import](docs/en/importing.md), [bots that test your game](docs/en/testing.md), [`skald perf`](docs/en/performance.md), [finished builds](docs/en/shipping.md)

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

Download [Skald 0.2.1 for Windows](https://github.com/skaldengine/skald/releases/download/v0.2.1/skald-0.2.1-windows-x86_64.zip) (ZIP, 131 MB) and unpack it anywhere. The program is not signed, so Windows may warn at the first start: choose "More info", then "Run anyway".

**With the mouse:** double-click `skald.exe`. The editor opens, and *New project* sets up a game.

**In a terminal:** add the folder of the engine to your `PATH`, then type in any folder:

```sh
skald doctor                         # can this computer run it?
skald new mygame --kind thirdperson  # everything is generated, nothing is downloaded
cd mygame
skald dev                            # play it, every saved file appears at once
```

`skald edit` opens the game in the editor, `skald build` makes the finished program. [Getting started](docs/en/getting-started.md) goes on from here and also says how to [build the engine from source](docs/en/getting-started.md#build-from-source).

## Working with a coding agent

An agent can look at the game, play it, compare before and after, and go back when an idea was bad. It uses the same commands and files as you, in the terminal or over MCP with `skald mcp`.

```sh
skald dev --headless                    # leave it running, the rest in a second terminal
skald look --at crystal --side front    # take a picture
skald change                            # after an edit: before, after, difference, errors
skald press --move "0;1" --frames 60    # walk for one second
skald rewind 3                          # go back three seconds
skald test                              # bots play the game
```

Every new game comes with an `AGENTS.md` that explains this to the agent. [Working with an agent](docs/en/agents.md) has the details.

## Documentation

Everything is on the [website](https://skaldengine.github.io/skald/docs/getting-started.html), in [`docs/en`](docs/en) and in the program: try `skald docs topics` or `skald recipe water`.

- **Begin:** [Getting started](docs/en/getting-started.md) · [The editor](docs/en/editor.md) · [Cookbook](docs/en/cookbook.md) · [Troubleshooting](docs/en/troubleshooting.md)
- **Coming from another engine:** [Unity](docs/en/from-unity.md) · [Unreal](docs/en/from-unreal.md) · [Godot](docs/en/from-godot.md)
- **Look up:** [Scene format](docs/en/scene-format.md) · [Scripting](docs/en/scripting.md) · [Command line](docs/en/cli.md) · [Architecture](docs/en/architecture.md)
- **Examples:** [The demo games](docs/en/demos.md)

## Taking part

Reports from other computers help most right now, above all from NVIDIA and AMD cards. Run [`skald doctor --report`](docs/en/graphics-cards.md#a-report-from-somebody-elses-computer) in the folder of a game. It writes one file with your hardware, times and pictures, and sends nothing. Attach it to an [issue](https://github.com/skaldengine/skald/issues) and tell us what went wrong, or what worked.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to report a bug, correct a page or change the engine. Source comments and a few names in the file formats are German, the [glossary](docs/en/getting-started.md#german-words-you-will-meet) translates them.

## License

Skald is open source under the [Apache License 2.0](LICENSE). You can use it for free, also for games you sell.

<details>
<summary>Sources and credits</summary>

<!-- LICENSE -->
Skald is licensed under the [Apache License 2.0](LICENSE). This covers the engine, the demo games and the scripts in `art/` with the models, textures and sounds they generate. The scanned rocks, plants, ground textures and the sky of Klamm come from [Poly Haven](https://polyhaven.com), the sculptures in its temple from 3D scans of the [Smithsonian](https://www.si.edu/openaccess). Both are in the public domain (CC0). Some sounds and pieces of music in Klamm are under CC BY, among them music by Kevin MacLeod, and its titles use the font Cinzel under the SIL Open Font License. Authors and links are listed in [`games/klamm/lizenzen`](games/klamm/lizenzen). The shaders of FSR 3.1 are a port of AMD's FidelityFX SDK under the [MIT licence](docs/licences/fidelityfx.txt). None of these files except the font and the shaders are part of the repository. The filters for headphones in `crates/skald-sound/data` are computed from the [SADIE II database](https://www.york.ac.uk/sadie-project/database.html) of the University of York (Apache License 2.0). The website uses the fonts Archivo, Grenze and Source Sans 3 under the SIL Open Font License.

If you make a game with Skald, we would be glad to find “Made with Skald” in its credits. This is a request, not a condition.
<!-- /LICENSE -->

</details>
