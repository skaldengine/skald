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

<sub><a href="https://github.com/skaldengine/klamm">Klamm</a>, an example game made with Skald. Drawn frame by frame with <code>skald film</code>.</sub>

</div>

## What is Skald?

A game made with Skald is a folder of text files. You change it in the graphical editor, in any text editor or through a coding agent. When you save, the running game changes: scenes, scripts, materials and shaders reload without a restart. Light in 3D is ray traced on every frame, so there is nothing to bake.

The engine is written in Rust on top of Vulkan. Games are scripted in Luau, shaders are written in Slang.

**Skald is an early alpha.** File formats, script functions and commands still change without notice. A game from 0.2 comes along with [one command](docs/en/upgrade-to-0-3.md). Expect crashes, stutters and flickering, and keep backups. So far it has been tested on one computer, with an Intel Arc A750 and Windows 11. NVIDIA and AMD cards are untested, and on Linux nobody has run it with a graphics card. If you have one, [ten minutes of testing](https://github.com/skaldengine/skald/issues/35) would help a lot. 3D is made for cards with mesh shaders and ray tracing (RTX 20, RX 6000, Arc A or newer). Older ones draw it in a simpler way that nobody has reported from a real one yet. 2D games need neither: on a laptop with Intel UHD Graphics they ran at 60 frames per second in battery saver mode. The [known limitations](docs/en/limitations.md) say more.

**How it is made.** Most of Skald's code is written by coding agents, mainly Claude. I decide what gets built, look at the results and play the games. More than 4,000 automatic tests run before a release. I have not read every line myself. If you find code that is wrong, please tell me.

[![The Skald editor: the objects of the scene on the left, a stone gate in a mountain valley in the middle, the components of the selected crystal on the right, the files of the game below](docs/media/site/editor.webp)](docs/en/editor.md)

## Many kinds of games

<p align="center">
  <img src="docs/media/site/race.jpg" alt="Racing: a blue sports car before a bend" width="49%">
  <img src="docs/media/site/shoot.jpg" alt="Shooter: two players of a team in an old factory hall" width="49%">
  <img src="docs/media/site/flat.jpg" alt="2D: a small spirit on a floating stone in a teal forest" width="49%">
  <img src="docs/media/site/town.jpg" alt="Simulation: a town of red roofs in the evening, seen from above" width="49%">
  <br><sub>Racing, shooters, 2D, towns and simulation. All pictures on this page were drawn by Skald.</sub>
</p>

There are no modes to choose between: a platformer can have dialogue, a story can have a car race. `skald new` starts you off with one of [23 small games](docs/en/kinds-of-games.md) that run at once and are yours to change. Some are inside the program, the others are [loaded](docs/en/examples.md) when you ask for them. Two of them, Meadow and Jumper, can be [played in a browser](https://skaldengine.github.io/play/) with WebGPU.

## What is in it

- **Worlds:** [light](docs/en/lights.md), [weather](docs/en/weather.md), [landscapes](docs/en/land.md), [materials](docs/en/materials.md), [effects](docs/en/effects.md), [shaders of your own](docs/en/shaders.md)
- **Characters:** [animation](docs/en/animation.md), [faces](docs/en/faces.md), [hair and fur](docs/en/hair.md), [AI](docs/en/ai.md), [animals](docs/en/beasts.md), [climbing and swimming](docs/en/traversal.md)
- **Play:** [physics](docs/en/physics.md), [cars](docs/en/cars.md), [planes](docs/en/planes.md), [weapons](docs/en/weapons.md), [simulations](docs/en/simulation.md), [2D](docs/en/2d.md), [multiplayer](docs/en/networking.md) (so far tried on one computer only)
- **Stories:** [dialogue](docs/en/dialogue.md), [quests](docs/en/quests.md), [cutscenes](docs/en/cutscenes.md), [saved games](docs/en/saving.md), [translation](docs/en/texts.md), [sound](docs/en/sound.md)
- **Tools:** [editor](docs/en/editor.md), [model import](docs/en/importing.md), [bots that test your game](docs/en/testing.md), [`skald perf`](docs/en/performance.md), [finished builds](docs/en/shipping.md)

## What a game looks like

Start with one that `skald new` makes:

```sh
skald new mygame --kind thirdperson
cd mygame
```

Everything in it is an object, and a component says what an object is or does. This puts a crystal beside the path. `model` and `light` come with the engine, `hover` is your own:

```toml
# scenes/start.toml, add at the end
[[object]]
name = "guide"
model = "crystal"
pos = [-0.6, 1.4, 17]
ground = true
glow = 1.2
light = { color = [0.25, 0.85, 1.0], power = 5, range = 12 }
hover = { height = 0.1 }
```

A component of your own is a small file in Luau. Its values also stand in the inspector of the editor, as sliders:

```lua
-- scripts/components/hover.luau
local Hover = component({
    height = slider(0.07, 0, 1, "m"),
    turn = slider(25, -360, 360, "°/s"),
})

function Hover:start()
    self.home = self.object.local_pos
end

function Hover:tick(dt)
    self.object.local_pos = self.home + UP * self.height * math.sin(time.now * 1.4)
    self.object.local_yaw = time.now * self.turn
end

return Hover
```

Save either file and the running game shows it. Misspell a key and Skald names the file and the line.

## Quick start

Download [Skald 0.3.23 for Windows](https://github.com/skaldengine/skald/releases/download/v0.3.23/skald-0.3.23-windows-x86_64.zip) (ZIP, about 200 MB) and unpack it anywhere. The program is not signed, so Windows may warn at the first start: choose "More info", then "Run anyway".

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

- **Begin:** [Getting started](docs/en/getting-started.md) · [Your first game in the editor](docs/en/first-game-editor.md) · [The editor](docs/en/editor.md) · [Cookbook](docs/en/cookbook.md) · [Troubleshooting](docs/en/troubleshooting.md)
- **Coming from another engine:** [Unity](docs/en/from-unity.md) · [Unreal](docs/en/from-unreal.md) · [Godot](docs/en/from-godot.md)
- **Look up:** [Scene format](docs/en/scene-format.md) · [Scripting](docs/en/scripting.md) · [Command line](docs/en/cli.md) · [Architecture](docs/en/architecture.md)
- **Examples:** [The demo games](docs/en/demos.md)

## Taking part

Reports from other computers help most right now, above all from NVIDIA and AMD cards. Run [`skald doctor --report`](docs/en/graphics-cards.md#a-report-from-somebody-elses-computer) in the folder of a game. It writes one file with your hardware, times and pictures, and sends nothing. Attach it to an [issue](https://github.com/skaldengine/skald/issues) and tell us what went wrong, or what worked.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to report a bug, correct a page or change the engine.

## License

Skald is open source under the [Apache License 2.0](LICENSE). You can use it for free, also for games you sell.

<details>
<summary>Sources and credits</summary>

<!-- LICENSE -->
Skald is licensed under the [Apache License 2.0](LICENSE). This covers the engine, the laboratory and the scripts in `art/` with the models, textures and sounds they generate. The repositories of the demo games name their own sources. The shaders of FSR 3.1 are a port of AMD's FidelityFX SDK under the [MIT licence](docs/licences/fidelityfx.txt). The filters for headphones in `crates/skald-sound/data` are computed from the [SADIE II database](https://www.york.ac.uk/sadie-project/database.html) of the University of York (Apache License 2.0). The website uses the fonts Archivo, Grenze and Source Sans 3 under the SIL Open Font License.

If you make a game with Skald, we would be glad to find “Made with Skald” in its credits. This is a request, not a condition.
<!-- /LICENSE -->

</details>
