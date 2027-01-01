# Getting started

Skald is a game engine for 3D and 2D games of every kind. A game is a folder of text files, written by hand, by a coding agent or in the [editor](editor.md), and one program, `skald`, runs it, checks it, photographs it and packages it.

This page takes you from the download to a changed and finished game of your own, in about twenty minutes. You need neither Rust nor one of the [demo games](demos.md) for it, and it does not matter if you have never used a game engine.

If you come from another engine, read the page that compares it first: [Unity](from-unity.md), [Unreal](from-unreal.md) or [Godot](from-godot.md). If a program should do the typing for you, begin with [working with an agent](agents.md).

## Requirements

| | |
|---|---|
| System | Windows, or [Linux](#on-linux) |
| For 2D games | A graphics card with Vulkan 1.3, no ray tracing |
| For 3D games | A graphics card with mesh shaders and ray tracing: RTX 20, RX 6000, Arc A or newer. Older ones draw 3D in a [simpler way](graphics-cards.md#optional-features) that nobody has reported from a real one yet |
| Tested on | Intel Arc A750, Windows 11. The editor and 2D games have also run on a laptop with Intel UHD Graphics. NVIDIA and AMD are untested, and nobody has run Skald on Linux with a real graphics card |
| Optional | `ffmpeg` on the `PATH`, used by `skald film` to write video files |

`skald doctor` says what your card lacks, and [What a card must have](graphics-cards.md#what-a-card-must-have) lists everything. Skald needs nothing that only one maker of cards offers, so it may run on others too, but nobody has confirmed it.

Unknown words are explained in [the glossary](glossary.md).

## Get Skald

If you have the [Skald Hub](https://github.com/skaldengine/hub/releases/latest), you need no ZIP: choose *Versions*, then *Install*. You also make and open your projects in the Hub, so you can go on with [your first game in the editor](first-game-editor.md). For the commands on this page you need the folder of the engine. The button with the folder beside the installed version opens it. Use its path wherever this page says `C:\Skald`.

Without the Hub you take the engine alone. It is one folder: unpack [skald-0.3.23-windows-x86_64.zip](https://github.com/skaldengine/skald/releases/download/v0.3.23/skald-0.3.23-windows-x86_64.zip) anywhere and leave its files together. It contains everything, also the shader compiler and the program for finished games.

In Windows: right click on the ZIP, *Extract All …*. In the new folder is a folder `skald-0.3.23-windows-x86_64`. Move it to a place where it can stay and give it a short name. This page takes `C:\Skald`, so that the program is `C:\Skald\skald.exe`. Do not start it from inside the ZIP.

The program is not signed. Windows may therefore warn at the first start: choose "More info", then "Run anyway".

On Linux [other steps](#on-linux) take the place of these. Only for work on the engine itself do you [build Skald from its sources](#build-from-source).

What the folder contains:

| | |
|---|---|
| `skald.exe` | The program with everything in it: engine, editor, dev mode, tests, tools |
| `player/` | The programs that become finished games and servers |
| `shaders/`, `assets/`, `tools/slang/` | The shaders, fonts and tables of the engine, and the compiler for shaders |
| `recipes/` | The examples that `skald recipe` prints |
| `docs/` | This documentation, also in the program: `skald docs` |
| `LICENSE`, `licences/` | The licence of Skald and those of what it contains |
| `README.txt` | The shortest start |

On Linux the programs have no `.exe` at the end.

### On Linux

> Nobody has run Skald on Linux with a real graphics card yet. Every version is only tried there without one, and with a card that the processor imitates. [Tell us](graphics-cards.md#a-report-from-somebody-elses-computer) how it went on yours.

Load [skald-0.3.23-linux-x86_64.tar.gz](https://github.com/skaldengine/skald/releases/download/v0.3.23/skald-0.3.23-linux-x86_64.tar.gz). It needs a system from 2022 or later on a processor from Intel or AMD. Open a terminal, unpack it into your home folder and give it a short name:

```sh
cd ~
tar -xzf ~/Downloads/skald-0.3.23-linux-x86_64.tar.gz
mv skald-*-linux-x86_64 Skald
```

If there is a folder `Skald` from an older version, rename it before. Otherwise the new one lands inside of it.

To write only `skald` instead of the whole path, add the folder to your `PATH`, once:

```sh
echo 'export PATH="$HOME/Skald:$PATH"' >> ~/.bashrc
```

Open a new terminal, those that are open already do not know it yet. Then ask whether your computer can do what the engine needs:

```sh
skald doctor
```

An Ubuntu with a desktop has everything Skald needs. If the answer is `error while loading shared libraries` or `Vulkan is not installed`, or the editor says `A library for windows is missing`, one command brings what is missing:

| System | |
|---|---|
| Ubuntu 24.04 or newer, Debian 13 | `sudo apt install libvulkan1 mesa-vulkan-drivers libasound2t64 libudev1 libwayland-client0 libx11-6 libx11-xcb1 libxcursor1 libxi6 libxkbcommon-x11-0` |
| Ubuntu 22.04, Debian 12 | `sudo apt install libvulkan1 mesa-vulkan-drivers libasound2 libudev1 libwayland-client0 libx11-6 libx11-xcb1 libxcursor1 libxi6 libxkbcommon-x11-0` |
| Fedora | `sudo dnf install vulkan-loader mesa-vulkan-drivers alsa-lib systemd-libs libwayland-client libX11 libX11-xcb libXcursor libXi libxkbcommon-x11` |
| Arch | `sudo pacman -S vulkan-icd-loader vulkan-swrast alsa-lib wayland libx11 libxcursor libxi libxkbcommon-x11` |

`mesa-vulkan-drivers` is the driver for cards from Intel and AMD. An NVIDIA card needs the driver of NVIDIA. On Arch take `vulkan-intel`, `vulkan-radeon` or `nvidia-utils` for your card.

If the dev mode says that the files cannot be watched because a limit is reached, allow more of them: `sudo sysctl fs.inotify.max_user_watches=524288`.

The rest of this page is the same as in Windows. `skald edit` opens the editor.

### With the mouse or with commands

There are two ways to work, and you can change between them at any time, because both write the same files:

- **The editor.** A double click on `skald.exe` opens it. [Your first game in the editor](first-game-editor.md) goes from there to a finished game without a single command, with a picture of every step.
- **Commands and a text editor.** The rest of this page shows this way. Any text editor will do, also Notepad.

### Commands in the terminal

A terminal is a window in which you type commands. In the Explorer, open the folder you want to work in, click into the address bar, type `powershell` and press Enter. `cmd` works too. The commands of this documentation are the same in both.

To write only `skald` instead of the whole path, add the folder of the engine to your `PATH`, once:

1. In the Start menu type `environment` and open *Edit environment variables for your account*.
2. In the upper list choose *Path*, then *Edit*, *New*, and type `C:\Skald`. Close both windows with *OK*.
3. Open a new terminal. Those that are open already do not know it yet.

Then ask whether your computer can do what the engine needs:

```sh
skald doctor
```

Without the `PATH`, write the full path wherever this documentation says `skald`: `C:\Skald\skald.exe doctor`. If there is a space in it, it needs quotes, and in PowerShell an `&` in front of them:

| | |
|---|---|
| PowerShell | `& "C:\My Programs\Skald\skald.exe" doctor` |
| cmd | `"C:\My Programs\Skald\skald.exe" doctor` |

### A newer version of Skald

In the Hub, install it under *Versions*. Without the Hub, close the editor and every dev mode. Unpack the new version, then replace the old folder by the new one under the same name, so that your `PATH` stays right. Your games are not in there, unless you made one inside: `skald new` warns about that with `The game is inside the folder of the engine. Move it to a folder of your own before you replace Skald.`

Then, in each game, run `skald check` before you go on. Keys and functions can change between versions, and the check names every one it no longer knows, with file and line. Whoever wants to be able to go back keeps the old folder under another name and the game under version control.

## Your first game

### 1. Create it

Make a folder for your games outside of the folder of the engine, for example `Games` in your documents, open a terminal there and type:

```sh
skald new mygame
cd mygame
```

`skald new` creates the folder `mygame`, `cd` goes into it. The name may contain the letters a–z, digits, `_` and `-`. An existing folder is never overwritten.

The same with the mouse: double click `skald.exe`, choose *Third person* under *New project*, press *Create project*. If you did it that way, close the editor and open a terminal in the folder of the game. It is `Skald\mygame` in your documents, unless you chose another one.

You get a meadow between mountains with trees, a gate and a stone circle, a character that walks, runs and jumps, a crystal that reacts when touched, and a place to climb. The models, textures and the height map are generated into the folder as ordinary files, about 30 MB. Replace them one by one. This is the kind `thirdperson`. [Which kind of game](kinds-of-games.md) shows the others: `--kind platformer`, `firstperson`, `topdown`, `strategy`, `story` and more, and the games that are loaded from the internet: `skald new mygame --example puzzle`.

### 2. Play it

```sh
skald play
```

Walk with W A S D, look around with the mouse, touch the crystal with E. Esc opens the menu, *Quit* is in there.

The first start takes longer, because it cooks every asset the game uses. The result is kept in `cache/`, so later starts only load. `cache/` can be deleted at any time and does not belong into version control. The `.gitignore` of the new game leaves it out.

### 3. Change something

Start dev mode in the folder of the game and leave it running:

```sh
skald dev
```

It is the same game, but it reads every file again as soon as you save it. Open `scenes/start.toml` in your text editor. This file says what stands where, and how light and weather are. Find the line `fog = 0.0022` and give it another number. The first line of every example says where it belongs, you need not copy it:

```toml
# scenes/start.toml, change this line
fog = 0.02
```

Save. The mist rises in the running game, which stays at the moment it was in. Make it `0.0022` again when you have seen it.

If the file has a mistake, the last working version keeps running and the message names the file and the line. Fix it and save again, there is no need to restart.

### 4. Look at it with commands

This step is for [coding agents](agents.md) and for whoever likes to compare. Skip it if you are in a hurry. Open a second terminal in the same folder, while dev mode runs in the first:

```sh
skald look --at crystal --side front
```

`crystal` is the name of a thing in `scenes/start.toml`. The picture is written to `cache/dev/look.png`, and the view is remembered. Now change the fog once more, save, and ask what happened:

```sh
skald change
```

The answer contains a picture of before, after and the difference, the share of pixels that changed, errors with file and line, and the GPU time before and after. [Working with an agent](agents.md) describes this loop in full.

Without a window, dev mode is `skald dev --headless`. Only one dev mode runs per game, and the editor counts as one.

### 5. Your first script

A scene says what is there, a script says what happens. First the thing: add this at the end of `scenes/start.toml` and save.

```toml
# scenes/start.toml, add at the end
[[object]]
name = "stone"              # scripts find it by this name
model = "menhir0"           # models/menhir0.skraw
pos = [-2, 0, 18]           # metres: right, up, back
ground = true               # up counts from the ground
collider = { shape = "box", size = [0.5, 1.25, 0.3], offset = [0, 1.25, 0] }
```

A standing stone appears to the left of the path. Now write a **component**, a script that belongs to a thing. Make a new file in the folder `scripts/components`, the crystal has its own there too:

```lua
-- scripts/components/turning.luau

-- Turns slowly, and fast when the hero is near
local Turning = component({
    slow = 20, -- degrees per second
    fast = 200, -- the same when the hero is near
})

function Turning:tick(dt)
    local hero, stone = world:find("hero"), self.object
    local close = dist(hero.pos, stone.pos) < 3
    stone.yaw += (if close then self.fast else self.slow) * dt
end

return Turning
```

The name of the file is the name of the component. Give it to the stone, which is still the last thing in the scene:

```toml
# scenes/start.toml, add at the end
turning = { slow = 40 }     # what you leave out has the number from the script
```

Save and walk to the stone. The engine calls `tick` in every frame, and `dt` is the time since the last one in seconds, so these are 200 and 40 degrees per second on every computer. Any other thing turns as well when it gets this line, and the [editor](editor.md) shows a field for both numbers. [Objects](objects.md#your-own-components) says what else a component can do, [scripting](scripting.md) lists everything a script can do, [building blocks](building-blocks.md) what is ready to use: doors, coins, health, waves of enemies.

What concerns the whole scene, such as winning and losing, belongs into `scripts/start.luau`.

### 6. Finish it

Close the dev mode and let Skald look for mistakes:

```sh
skald check
skald test
```

`check` reads every file and runs every scene for three seconds. `test` lets the test players in `bots/` play: in this game one touches the crystal and one climbs. Then make the finished game:

```sh
skald build
```

It is now in `dist/Mygame`. Start `Mygame.exe` in there with a double click. This folder is what you give to others: they need neither Skald nor anything else. The name comes from `title` in `game.toml`. [Shipping a game](shipping.md) explains how to give it an icon, split it, send updates and check it.

### Where to go from here

Each of these builds a whole small game from the first file to the finished program:

| | |
|---|---|
| [Your first action game](first-3d-game.md) | 3D: a place of your own, a blow, a dodge, enemies in waves, winning and losing |
| [Your first story](first-story-game.md) | A conversation with answers, a quest, two endings, saved games |
| [Your first racing game](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md) | A track, a car, opponents |
| [Your first 2D game](2d.md#your-first-2d-game) | A platformer with your own pictures: a map, a figure, an enemy, coins |
| [Your first multiplayer game](first-online-game.md) | Up to eight people over the network |

`README.md` in every new game lists its keys and says what to change first. `AGENTS.md` tells a coding agent how to work on it. For every feature of the engine there is an example: `skald recipe` lists them, `skald recipe water` prints one. If a surface should look like nothing the engine has, write [your first shader](first-shader.md): it takes five minutes.

Every command works on the game you are in. From outside, name its folder: `skald --game path/to/mygame play`. [Which game](cli.md#which-game) explains this, and how several games share a folder. `skald docs` prints this documentation in the terminal, `skald docs fog` searches it.

These two are about one part of a game:

| | |
|---|---|
| [Your first place](first-place.md) | A clearing with a hut, a fire and a well: models, surfaces, sounds and light, all made on your computer |
| [Your first character](first-character.md) | A figure with colours, a weight, a stance and a blow of its own, and an opponent with a head of its own |

### What to try in the next hour

Keep `skald dev` running and change one thing at a time. Each of these shows at once:

| Try | Where | What you see |
|---|---|---|
| `sun_height = 6` | `[env]` in `scenes/start.toml` | Evening: long shadows, warm light |
| `scale = 2` | the `[[object]]` of the stone | The stone is twice as large. Its collider is not, change `size` too |
| `skald variants env.fog 0.002,0.01,0.03` | second terminal | One picture with three kinds of fog beside each other |
| `skald set env.exposure 1.4` | second terminal | Brighter, until the file is saved the next time |
| `skald describe` | second terminal | What stands around the camera, in words |
| `skald rewind 3` | second terminal | The game goes back three seconds |
| `skald settings graphics.preset low` | second terminal | What a weaker computer shows |

If something breaks beyond repair, `git` or a copy of the folder brings back an earlier state. So make one before you try larger things.

## Bring your own models

```sh
skald import chair.glb
```

This reads a glTF 2.0, FBX, USD or OBJ file (`.glb`, `.gltf`, `.fbx`, `.usdz`, `.obj`) and writes everything the game needs:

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
[[object]]
name = "chair"
prefab = "chair"
pos = [2, 0, 1]
ground = true
```

Importing the same file again replaces the model and its textures. [Models from other programs](importing.md) says what becomes of materials, skeletons, lamps and animations.

If you have no model yet, let Skald make one. These commands need no download and write ordinary files into the game:

```sh
skald model list                               # all kinds: barrel, crate, hut, lantern …
skald model new box --like crate --wear 0.7
skald material new wall --like brick
skald sound new step --like steps
skald effect new cold_blast --like explosion
```

The first writes `models/box.skraw`, a prefab with its collider and the lines for its materials, so that `prefab = "box"` works in a scene at once. See [models](models.md), [materials](materials.md), [making sounds](making-sounds.md) and [effects](effects.md).

## Where assets come from

The engine looks for `models/<name>.skraw`, `textures/<set>_*.png`, `sounds/<name>.wav` (or `.opus`, `.ogg`, `.flac`, `.mp3`) and the height map in this order:

1. in the folder of the game
2. in `cache/art/` of the [workspace](cli.md#which-game), shared by all its games
3. in `assets/` of the engine, which contains the font
4. `snow_fresh` and `snow_packed`, the two snow textures every game uses, are generated if nobody provides them

A game folder with its own files is complete. If something is missing, `skald check` and the start of the game name the files.

## Anatomy of a game

```text
mygame/
  README.md            the keys, and what to change first
  AGENTS.md            the same for a coding agent
  game.toml            title, start scene, frame rate target
  materials.toml       surfaces
  scenes/*.toml        what stands where, light, weather, camera
  scripts/*.luau       rules; scripts/<scene>.luau belongs to the scene of the same name
  scripts/components/*.luau    what single things do; the scene says which thing has which
  characters/*.toml    model, size, weapon, hittable areas
  anims/*.toml         movements as timed poses
  cutscenes/*.toml     camera, dialogue, sound
  screens/*.toml       menus and displays
  bots/*.luau          test players
  settings.toml        optional: options of the game, languages, other defaults
  input.toml           optional: own actions and other keys
  pictures.toml        fixed views for image comparison
  imports.toml         optional: what `skald import` took from where
  assets.toml          optional: what `skald assets` took, who made it and its licence
  sound.toml, music/*.toml    mixer and rules for sounds, music
  models/, textures/, sounds/, terrain.hgt    the game's own assets
  cache/, dist/        made by Skald: prepared assets, pictures, the finished game
```

`skald new` creates what the kind of game needs of this. By hand, the smallest game is a folder with a `game.toml`, one scene and its script:

```toml
# mygame/game.toml
title = "My Game"
start = "first"
format = 2                 # the scenes are made of objects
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

[[object]]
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

Skald is written in Rust. You need this only to change the engine itself.

| | |
|---|---|
| Rust | 1.88 or newer (edition 2024 with let chains); built with 1.95 |
| C++ compiler | Some Rust dependencies need one. On Windows: the C++ build tools of Visual Studio. |
| Slang | The shader compiler `slangc`. `scripts/setup` downloads it. |
| Optional | The Vulkan SDK, installed or in `tools/vksdk`. Only `--validate` needs it. |

On Windows, in PowerShell:

```powershell
git clone https://github.com/skaldengine/skald
cd skald
powershell -ExecutionPolicy Bypass -File scripts/setup.ps1
cargo build --release
```

On Linux, or in Git Bash, run `scripts/setup.sh` instead of `setup.ps1`.

The setup script downloads one fixed version of `slangc` to `tools/slang` (about 65 MB on Windows, 30 MB on Linux) and compares its checksum. It also names missing tools. Running it again does nothing if the version is right. If you already have `slangc`, you can skip the script: Skald looks at the environment variable `SKALD_SLANGC`, then in `tools/slang/bin`, then on the `PATH`.

Linux needs the packages `build-essential pkg-config libasound2-dev libudev-dev` (Debian and Ubuntu names) to build Skald. What it needs to run is in the table [On Linux](#on-linux).

The program is `target/release/skald` (`skald.exe` on Windows). It finds the files of the engine in the folders above it, so it works from everywhere as long as it stays there. Your games do not have to be in this repository. If they are, `skald new` puts them into `games/`, and because the repository holds several games, every command needs `--game mygame` outside the folder of the game.

`python scripts/pack_engine.py` makes the finished folder in `dist/engine`. [Architecture](architecture.md) explains how the engine works inside.

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `skald` is not recognized, or not found | The folder is not on the `PATH`, or the terminal is older than the change | Open a new terminal, or write the [full path](#commands-in-the-terminal) |
| `skald new`: `'My Game' cannot be used as a name. Allowed: letters a–z, digits, _ and -…` | The name becomes a folder and a key | Take `my_game`. What players read is `title` in `game.toml` |
| `… already exists, nothing was overwritten. Take another name` | There is a folder with that name | Another name, or delete the old folder yourself |
| `… is a game already. Go to another folder and create the new one there.` | You are inside a game | `cd ..` first |
| `No suitable graphics card found. …` | The card or its driver lacks something | [Troubleshooting](troubleshooting.md#no-graphics-card-or-the-wrong-one), and `skald doctor` |
| The first start stands still for a while | Shaders and assets are prepared once | Wait. The next start is short |
| A saved change does not show | Another folder, an error, or the value was overwritten by a script | Look at the terminal in which `skald dev` runs: it names every mistake with its file. `skald state` repeats the last lines |
| A red box with `ERROR IN A FILE, THE LAST WORKING STATE KEEPS RUNNING` | A mistake in a file | Correct the file and save. Nothing has to be restarted |
| `SCRIPT ERROR, THE GAME IS STOPPED` | A script failed while running | The box names file and line. Save the corrected script |
| The stone is there, but one walks through it | It has no `collider` | Add the line from [step 5](#5-your-first-script) |

Everything else is sorted by what one sees in [troubleshooting](troubleshooting.md).

## Next

- [Working with an agent](agents.md): the loop in full
- [Scene and data formats](scene-format.md): every key with type and default
- [Scripting](scripting.md): every function
- [Shipping a game](shipping.md): the finished game
- [Known limitations](limitations.md): read this before you plan a game
- [The demo games](demos.md): larger games to look at and learn from
- [Glossary](glossary.md): every special word in one or two sentences
- [Troubleshooting](troubleshooting.md): what to do when something is wrong
- [Contributing](../../CONTRIBUTING.md): how to report a mistake or change the engine
