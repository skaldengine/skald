# Command line

One program does everything:

```sh
skald [--game GAME] [--as NAME] [--validate] COMMAND
```

| Option | Default | Meaning |
|---|---|---|
| `--game GAME` | see below | The game: its folder, or its name. May stand before or after the command. |
| `--as NAME` | see [Agents](agents.md#who-did-it) | Who changes something, for the history of the editor. May stand before or after the command. |
| `--validate` | off | Vulkan validation layer. Slow, finds mistakes in the renderer, missing barriers included. Must stand before the command. |

`skald --version` prints the version. `skald --help` lists the commands that work on their own, `skald docs commands` the live ones, and `skald COMMAND --help` the arguments of one of either kind.

This page is a reference: every command with its arguments, an example and the shape of its answer. Whoever starts reads [Getting started](getting-started.md), and [For coding agents](agents.md) says which command answers which question.

## What a command answers

| | |
|---|---|
| Result | Goes to the standard output. Commands that measure or edit answer with JSON, those that check or build with lines of text |
| Error | One line on the error output that begins with `Error:`, and says what to do |
| Exit code | 0 if everything worked, 1 after an error. Also 1 if `check` finds an error, a bot fails, a picture differs, `playtest` finds something serious or a live command answers with errors. 3 if nothing has happened yet, because the open editor [asks the human first](agents.md#who-did-it) about what an agent wants |
| `-o`, `--out`, a file as an argument | Counts from the folder you stand in. The defaults, such as `cache/shot.png`, are in the folder of the game |
| `tokens`, `picture_tokens` | In the answers of live commands: how much reading them costs a language model |

This is the shape of a mistake in an argument of a live command, and the way out stands in it:

```console
$ skald look --wide true
Error: look: unknown option --wide. Allowed: …
$ skald lok
Error: Unknown command 'lok'. 'skald docs commands' lists all of them
```

## Environment variables

None of them is needed. They count for one start of the program.

| Variable | Meaning |
|---|---|
| `SKALD_AGENT` | Name of the agent that calls Skald, like `--as` for every command |
| `SKALD_HOME` | Folder of the engine, the one with `shaders/`. Otherwise it is looked for beside the program and in the folders above |
| `SKALD_SLANGC` | Path of the shader compiler `slangc`. Otherwise `tools/slang/bin` of the engine, then the `PATH` |
| `SKALD_CARD` | [Which graphics card](graphics-cards.md), if there are several |
| `SKALD_VRAM` | Pretend the graphics card has only so many MB, for example `SKALD_VRAM=6000`, at least 1024: to try a large scene as a small card sees it |
| `SKALD_AS` | `hd620`, `gtx1060` or `uhd`: hide everything this [old card](graphics-cards.md#play-an-old-card) does not have, to see what a game does there |
| `SKALD_PLAIN` | `0` to `3`: which of the [simple ways](graphics-cards.md#menus-in-a-simple-way) draws the menus and displays of a game. Without it the card decides |
| `SKALD_LEAVE_OUT` | `clouds,water`: draw without these [parts](graphics-cards.md#what-lost-the-card-is-left-out), to find out which one loses the graphics card |
| `SKALD_WITHOUT`, `SKALD_WITH` | Switch [optional features](graphics-cards.md#optional-features) of the card off or on, several with commas |
| `SKALD_LOG` | `debug` writes more: the last line before a crash of the driver names the pipeline it was working on |
| `SKALD_COLD` | `1`: start as if this graphics card had never seen the game, to measure [the first start](shipping.md#the-first-start-on-another-computer) |
| `SKALD_STEPS` | `1`: every step of the frame waits for the one before, and the message after a crash of the card names the step. Also for a finished game. After such a crash the next three starts do it by themselves |
| `SKALD_LATENCY` | `old`: the earlier rule for [low latency](upscaling.md#latency), only to compare the two |
| `SKALD_NET` | `local`: nothing leaves this computer, for [tests of online games](networking.md#commands) |
| `SKALD_LUA` | Folder with the Luau modules of the engine, for work on the engine: they are read from there and reloaded while running |

## Which game

A game is a folder with a `game.toml`, anywhere on the disk. Inside this folder, and in every folder below it, no command needs `--game`. Everything Skald makes for the game stays in its folder, in `cache/` and `dist/`. Both can be deleted at any time, except that `cache/saves` holds the saved games of the dev mode.

From outside, `--game` takes the path: `skald --game path/to/mygame check`. If the current folder holds exactly one game, it is used without being named. With several games Skald asks which one and lists them.

**Several games that share something.** Put an empty file `skald.toml` into a folder and the games into `games/`, `examples/` or `tests/` below it. This folder is then a workspace: its games have one `cache/` together, and models, textures, sounds and motions in `cache/art/` belong to all of them. `skald new` creates new games in its `games/`, and `--game` takes a name from every folder below it.

**The engine.** Skald finds its own files (`shaders/`, `assets/`, `tools/` and so on) beside the program or in a folder above it, and never writes there. The environment variable `SKALD_HOME` names another folder.

## Commands that work on their own

### `skald new NAME`

Creates the folder `NAME` where you are, or `games/NAME` in a [workspace](#which-game): a small game that can be played at once, with scenes, scripts, a bot and reference views. `--kind` says which one: `story`, `thirdperson` (default), `firstperson`, `arena`, `platformer`, `platformer2d`, `metroidvania`, `topdown`, `topdown2d`, `rpg2d`, `racing`, `strategy`, `town`, `factory`, `wildlife`, `survival`, `tactics`, `football`, `cards`, `rhythm`, `empty` or `empty2d`, see [Which kind of game](kinds-of-games.md). All models, textures and sounds are generated into the folder, so nothing has to be downloaded. If a kind needs [packages](packages.md), they are loaded right away. Without a connection the game is written all the same, and the message names `skald package fetch` for later and the kinds that need none. If something of it is not made by Skald, the command first shows what comes and asks. Without a terminal it loads nothing, exits with 1 and names `skald package fetch --yes`. The name may contain a–z, digits, `_` and `-`. A folder that exists is not touched. At the end it prints the next commands, with the full path of the program if its folder is not on your `PATH`. `README.md` in the new game lists the keys, `AGENTS.md` has the most important commands for a coding agent, `.gitignore` leaves out what Skald makes.

```sh
skald new duel --kind arena
```

`skald new NAME --example EXAMPLE` begins with a whole game from the internet instead of a kind: [Examples](examples.md). `EXAMPLE` is a name from the list or the folder of an example, `../examples/puzzle`. Without `NAME` the folder is called like the example. `--untested` also takes one that was made for another Skald than yours.

`skald new --list` answers with all kinds and examples as JSON: `default`, `kinds` with `name`, `title` and `about` of each, and `examples` with the same and `version`, and with `why_not` for those that do not suit this Skald. `warnings` says so if the list of examples could not be loaded.

What it prints and which files it writes: [What `skald new` writes](kinds-of-games.md#what-skald-new-writes).

### `skald import FILE`

Brings a model, a figure or a motion of another program into the game chosen with `--game`: glTF 2.0 (`.glb`, `.gltf`), VRM (`.vrm`, `.vrma`), FBX (`.fbx`), USD (`.usdz`, `.usd`, `.usdc`, `.usda`), OBJ (`.obj`), `.bvh` and scenes of [Godot](importing.md#from-a-godot-project) (`.tscn`) and [Unity](importing.md#from-a-unity-project) (`.unity`, `.prefab`). `FILE` may also be a [folder](importing.md#a-whole-folder) with many of them, or the name of an [earlier import](importing.md#importing-again) to repeat it. [Models from other programs](importing.md) says what becomes of meshes, skeletons, materials and lamps.

| Option | Default | |
|---|---|---|
| `--name` | file name | Name of the model in the game. With a folder it goes in front of each file name |
| `--scale` | 1 | For example 0.01 if the file was made in centimetres. Without it, a size that cannot be true is [put right](importing.md#ready-to-be-placed) for humans and OBJ files |
| `--up AXIS` | y | `z` for a model that arrives on its side |
| `--turn DEG` | 180 | Turns the model around the vertical axis. glTF and FBX look along +z, Skald along −z. For a human skeleton the engine sees from left and right which way it faces. |
| `--scene NAME` | off | The whole file as [a scene](importing.md#a-whole-scene) of the game: every thing at its place, with lamps, sun, cameras and [everything that moves](importing.md#things-that-move) |
| `--file-scene NAME` | the first | Which scene of the file, if it has several |
| `--split` | off | One model per object in the file, named after the objects, each standing at its own origin. For sets of rocks or plants. |
| `--static` | off | Leave out the skeleton. The model keeps the pose of the file. |
| `--beast` | off | The skeleton is [an animal](beasts.md#the-skeleton), even if its bones are called like those of a human |
| `--human` | off | The skeleton is a human, even if it stands on four feet |
| `--masks` | off | The vertex colours are [Skald masks](architecture.md#skraw-source-mesh), not a colour |
| `--calm` | off | Cut-out parts do not sway in the wind |
| `--no-motions` | off | Only the model, not its animations |
| `--watch` | off | Stay, and import again [whenever the file is saved](importing.md#on-every-save). Without `FILE` for everything that was ever imported |
| `--replace` | off | Take the place of [something from another file](importing.md#importing-again) that has the same name |
| `--motions` | off | Only the animations, not the model |
| `--library`, `--bones FILE`, `--range A,B`, `--loop`, `--credit TEXT` | | For motions, see below |

It writes `models/<name>.skraw`, the texture sets, sections in `materials.toml`, and for things that do not move [`prefabs/<name>.toml`](importing.md#ready-to-be-placed) with a collider. With `--scene` it writes `scenes/NAME.toml` and `scenes/NAME/<name>.toml` instead, and `clips/<name>.toml` if something moves. A second import replaces the model, the textures and the motions. In `materials.toml` it changes only what has changed in the file and keeps [what you have set yourself](importing.md#importing-again). To get a fresh section, delete it and import again.

```sh
skald import chair.glb                       # one model
skald import downloads/furniture --name inn  # a folder, every file gets inn in front of its name
skald import village.glb --scene winter      # a whole scene
skald import chair.glb --watch               # and again on every save
```

It prints lines, no JSON: one for the model, one for the materials, `Note:` lines for whatever was not taken over or was corrected, and at the end the few lines of TOML that put the thing into a scene.

**Skeletons.** A human skeleton is recognised by its bone names: Mixamo, Unreal, Rigify, Auto-Rig Pro, Biped, Daz, Character Creator, Synty and similar, also skeletons named after joints (`Knee` instead of `Shin`). A `.vrm` file says itself which bone is which, and also brings [its face](own-characters.md#vrm-figures) as `faces/<name>.toml`. If bones are not recognised, the import lists them: assign them in a TOML file, `fore_l = "MyElbowL"`, and pass it with `--bones FILE`. Feet that hang on the root for the controls of another program are put back on the shins. The skeleton is renamed to the [names Skald uses](scene-format.md#humanoid-skeleton), the feet are put on the ground, and `characters/<name>.toml` and `anims/<name>.toml` are created if they do not exist. The engine then animates it with its own clips. A skeleton with four or more feet on the ground, or two and a tail, is taken for an [animal](beasts.md). It is turned to the front, keeps its bone names and gets the same two files, with a clip for [each of its animations](beasts.md#an-animal-from-an-asset-pack). Check the printed roles: the import says which bones it took for arms and legs, and `--beast` or `--human` corrects it. [Characters of your own](own-characters.md) goes through it step by step. Any other skeleton only works as a [bone chain](scene-format.md#free-body-creatures). At most 256 bones.

**Motions.** A file with a skeleton and animations brings both. `--motions`, a `.bvh` or `.vrma` file or a `.toml` recipe bring in only recorded animation, a folder with `--motions` those of all its files. The options `--library`, `--range`, `--loop`, `--bones` and `--credit` and the recipes are described under [Recorded motion](motion.md#import).

### `skald vscode`

Installs the extension for VS Code, which [stops scripts](debugging.md#in-vs-code) and [completes them](completion.md), into every editor of this family it finds: VS Code, VSCodium, Cursor, Windsurf. `skald vscode --out skald.vsix` only writes the file. It works without a game.

### `skald video FILE`

Turns a film into one that the game plays with [`ui:video`](ui.md#films): `videos/<name>.avi` and `videos/<name>.ogg`. It needs ffmpeg and ffprobe, the game does not.

| Option | Default | |
|---|---|---|
| `--name` | name of the file | Name in the game |
| `--quality` | 3 | 2 is the best picture and the largest file, 15 the smallest |
| `--height` | as in the file | Height in points, the width follows |
| `--fps` | as in the file | Pictures per second |
| `--mute` | off | Leaves the sound out |
| `--replace` | off | Writes over a film of this name |

```sh
skald video intro.mp4 --height 1080 --quality 4
```

**Answer.** `film`, `sound`, `size`, `rate`, `pictures`, `seconds`, `megabytes` and `script`, the line that plays it.

### `skald blender`

Writes the [add-on for Blender](importing.md#from-blender), `skald-blender.zip` or the file named with `-o`. Every save in Blender then brings the model into the game.

It works without a game and needs Blender 4.2 or later. `skald blender -o addon/skald.zip` puts the file somewhere else.

### `skald motions [NAME…]`

Lists the recorded motions that the game can use, with length, speed, foot contacts, size and origin. `run*` takes all that begin like this. `-o sheet.png` draws them as a sheet without a graphics card, `--range A,B` only a part. See [Recorded motion](motion.md#looking-at-motions).

| Option | Default | |
|---|---|---|
| `-o`, `--out FILE` | – | A picture with one row per motion, at most 24 rows |
| `--count N` | 14 | Poses per motion in the picture, 1 to 60 |
| `--range A,B` | the whole motion | Seconds from and to |

```sh
skald motions "run*" -o cache/runs.png
```

**Answer.** `motions`, a list with `name`, `seconds`, `loop`, `rate` (pictures per second), `way` (metres), `turn` (degrees), `bytes`, `marks` and `source`, and `image` if a sheet was drawn. If nothing fits: `no motion fits. 'skald motions' lists all; 'skald import' creates them`.

### `skald play`

Play as players see it. No reloading, no developer keys except the overlay.

| Option | Default | |
|---|---|---|
| `--scene NAME` | start scene | |
| `--size WxH` | `1920x1080` | Window size |
| `--fullscreen` | off | |
| `--no-vsync` | off | |
| `--mute` | off | No sound |
| `--set KEY=VALUE` | | Start with this [setting](settings.md), for example `graphics.upscaler=fsr`. May be repeated. The saved settings are then neither read nor written |
| `--bot NAME` | | Let a bot from `bots/` play. Its scene is used unless `--scene` names another. |
| `--join ADDRESS` | | Join the game of somebody else: an address, `address:port`, an invitation or the code of a [room](networking.md#rooms). See [Playing together](networking.md) |
| `--host` | off | Let others join this game. `--port` chooses the UDP port, `--local` lets in only programs on this computer |
| `--room`, `--relay ADDRESS`, `--relay-only` | | With `--host`: open a [room](networking.md#rooms) that others join with a code. `--relay` names the relay, also for a code after `--join`. With `--relay-only` nobody in the room learns the address of this computer |
| `--name TEXT`, `--password TEXT` | | Name of the player, password of the game to join or to host |
| `--world NAME` | | With `--host`: keep the world and everybody in it under this name, and go on in it next time. See [A world that stays](worlds.md) |
| `--watch`, `--token TEXT`, `--no-take-over` | | With `--join`: only watch, a ticket from `skald net token`, and do not become the server when the [host leaves](networking.md#when-the-host-leaves) |
| `--web`, `--program FOLDER` | off | Play [in the browser](browser.md) instead of a window, only 2D games. The other options do not count then. `--program` names the folder of a player for browsers |
| `--bench SECONDS` | | Measure that long, print the result as JSON, then quit: frame rate, 1 % and 0.1 % low, processor time per part, memory, time until the first picture, CPU and GPU time, render scale, time from input to picture, and the slowest frames with what they spent their time on. Use it with `--no-vsync`. `display.fps_limit` and `display.background_fps` do not count while it measures, so the window may lie behind others |
| `--after SECONDS` | 0 | With `--bench`: leave out this many seconds at the start, while textures still arrive and light settles. The measuring takes as long as `--bench` says after that |
| `--frames FILE` | | With `--bench`: write a table (CSV) with one row for every frame: `seconds`, `frame_ms`, `step_ms`, `draw_ms`, `wait_ms`, `gpu_ms`, `scale`, `scene` |
| `--token TEXT`, `--port NUMBER`, `--local` | | A ticket for a server with `--tokens`, the UDP port, and only this computer |

`--join` and `--host` do not go together. `--watch`, `--token` and `--no-take-over` only count with `--join`, `--room` and `--world` only with `--host`, and `--join` and `--host` need a `net.toml` in the game: `--host and --join need a net.toml in the game: skald docs networking`.

```sh
skald play --scene arena --size 1280x720 --mute
skald play --set graphics.preset=low --set picture.motion_blur=0
skald play --bench 20 --no-vsync --bot walk
skald play --bench 60 --after 10 --frames frames.csv --no-vsync
skald play --web                              # in the browser, only 2D games
skald play --host --room --name Ada
```

### `skald dev`

The same options, plus `--headless`. Every saved file appears in the running game at once. A model or texture is only read again when the size or the time of its file has changed, not when somebody has merely touched it. While it runs, it accepts the [live commands](#live-commands) below.

With `--headless` there is no window. The engine starts paused, draws only when a command or a changed file asks for it, and keeps the resolution fixed. Only one dev mode can run per project.

#### Without a graphics card

On a computer without a graphics card `skald dev --headless` goes on without one, by itself. `--no-gpu` asks for that where there is a card. The same game runs, reloads changed files and answers every command whose answer is words: `state`, `describe`, `inspect`, `query`, `eval`, `ai`, `anim explain`, `story`, `object`, `set`, `press`, `step` and so on. What is in view is found out with rays through the triangles of the models, on the processor.

- `look`, `variants`, `match` and `strip` answer with an error that names what to use instead. So does every command with `--picture`.
- `change` waits for the file and reports errors as always, without the comparison.
- `describe` leaves out brightness, contrast and sun, and `inspect` does not look for noise, flicker and figures that are hard to see. Both say so.
- `perf` measures only the processor.

| Key | |
|---|---|
| F1 | Overlay: off, frame rate, times per pass |
| F2 | Pause |
| F11 | Full screen |
| Esc | Release the mouse |

A second dev mode for the same project is refused with `A dev mode is already running for this project (process …). End it with 'skald quit'.` The dev mode writes its port and a token to `cache/dev.json`, that is how the live commands find it.

```sh
skald dev                        # with a window
skald dev --headless &           # without one, for commands
skald dev --headless --no-gpu    # without a graphics card, answers in words only
skald dev --scene lab --mute     # begin somewhere else
```

### `skald shot`

Renders one picture, or a sheet of several, without a window and without a running dev mode.

| Option | Default | |
|---|---|---|
| `--scene` | start scene | |
| `--cam x,y,z`, `--target x,y,z`, `--fov` | game camera | |
| `--size` | `1920x1080` | |
| `--at SECS` | 0 | Run the game this long before the picture |
| `--frames N` | 48 | Frames for light and anti-aliasing to settle |
| `--eval LUAU` | – | Run code before the first frame. May be repeated. |
| `--strip 0.1,0.2,0.3` | – | Several moments on one sheet |
| `--loading 0.4` | – | The [loading screen](ui.md#the-loading-screen) instead of the game, with its bar at this share. It has every line a player can see there. Needs no graphics card |
| `--cols`, `--shrink` | 4, 2 | Columns and reduction factor of the sheet |
| `--debug N` | 0 | [Debug view](#views) |
| `--quality` | `high` | [Quality](settings.md#quality), from `low` to `cinematic` |
| `--set KEY=VALUE` | – | An option of the player, for example `picture.motion_blur=50`. May be repeated. |
| `--scale` | from the quality | Internal resolution |
| `--memory` | off | List graphics memory |
| `--reference` | 0 | Average the light of this many frames instead of denoising it, see [Lights](lights.md#cost) |
| `-o`, `--out` | `cache/shot.png` | |

```sh
skald shot --cam 0,2,6 --target 0,1,0 -o out.png
skald shot --scene gorge --at 4 --eval "world:find('boss'):play('roar')" --quality ultra
skald shot --strip 0.1,0.2,0.3 --cols 3
```

`--frames 48` lets 0.8 seconds of the game pass, so sparks and blows are over by then. For anything that short use `--strip 0.1`.

**Answer.** One line with the file and what was drawn, then the time per pass in milliseconds, and any message of the validation layer with `VULKAN:` in front:

```console
cache/shot.png | … entities, … clusters, … triangles
shadow … | opaque … | light …
```

### `skald host`

A server without a window, graphics and sound. It prints one line of JSON per event and reads commands from its input. [Playing together](networking.md#commands) lists the options. With `--world FOLDER` its [world stays](worlds.md).

| Option | Default | |
|---|---|---|
| `--scene NAME` | start scene | With `--world` it goes on in the scene where the world was |
| `--port NUMBER` | `net.toml` | UDP port |
| `--players NUMBER` | `net.toml` | Most players |
| `--name TEXT` | – | Name in the lists of open games |
| `--tags TEXT` | – | Text for those who look for a game, up to 128 bytes |
| `--password TEXT` | – | Who does not know it stays outside |
| `--tokens FILE` | – | A key: only players with a ticket from `skald net token` may join |
| `--directory ADDRESS` | `net.toml` | List the game in this directory |
| `--room` | off | Open a [room](networking.md#rooms) at the relay, others join with its code |
| `--relay ADDRESS` | `net.toml` | The relay for the room. Needs `--room` |
| `--relay-only` | off | Nobody in the room learns the address of this computer. Needs `--room` |
| `--local` | off | Only for programs on this computer |
| `--keep FILE` | – | Keep the [`store`](scripting.md#store) of the scripts in this file |
| `--world FOLDER` | – | Keep the whole [world](worlds.md). Not together with `--keep` |
| `--seconds N` | – | Stop after this time |

```sh
skald host --world worlds/home --name "Home" --players 16
```

**Answer.** One line per event, while it runs:

| Line | When |
|---|---|
| `{"event":"open","game":…,"scene":…,"join":…}` | The server is ready. `join` is the invitation for others. With `--world` also `world` with `name`, `new` and `people` |
| `{"event":"claim","code":…,"text":…}` | A world that nobody runs yet: who sends `claim CODE` in the game becomes its [host](worlds.md#who-may-do-what) |
| `{"event":"room","join":"K7M2-…"}` | The relay has given out a code |
| `{"event":"join","player":…,"name":…}`, `leave`, `watch`, `unwatch` | Somebody came or went |
| `{"error":…}` | A script failed. The server goes on, the same error is shown once |
| `{"result":…}`, `{"answer":…}` | What came back for a line of Luau, or for a command that begins with `/` |

### `skald net sim|find|token|relay`, `skald directory`

Try the game with several players over a bad line in one process, look for open games, make tickets for players, run a [relay](networking.md#rooms) for rooms, and keep a list of open games, with `--web PORT` also as a page for browsers. On a rented computer the [server program](your-own-server.md#a-list-of-open-games) does both without Skald. See [Playing together](networking.md#commands).

| `skald net sim` | Default | |
|---|---|---|
| `--players N`, `--watchers N` | 4, 0 | How many play, how many only watch |
| `--loss`, `--reorder`, `--duplicate` | 0 | Packets that get lost, overtake others or arrive twice, in percent |
| `--delay`, `--jitter` | 60, 5 | Milliseconds there and back, and how much that changes from packet to packet |
| `--limit KB` | 0 | Most kB per second in each direction, 0 is no limit |
| `--seed N` | 1 | Other packets get lost |
| `--scene`, `--bot` | from the bot | Default is a bot with a `-- net:` line in its head |
| `--seconds N` | 20 | Game time, up to 3600 |
| `--host-leaves SECONDS` | – | The server leaves after that time, see [When the host leaves](networking.md#when-the-host-leaves) |
| `--relay` | off | Everything goes through a relay, which makes the way twice as long |

```sh
skald net sim --players 3 --loss 5 --delay 120 --seconds 30
```

**Answer.** `players`, one entry each: `player`, `frames_per_second`, `ping_ms`, `shown_delay_ms`, `received_kb_per_s`, `sent_kb_per_s`, `corrections`, `corrected_m`, `rays_per_step`, `refused_inputs`, `refused_messages`, `bot` and `others_off_m` with `mean` and `worst`: how far the others stood from where they really were. With [rollback](networking.md#rollback) `steps`, `steps_computed_again`, `desyncs` and `last_desync` instead. Then `scene`, `bot` and `computed_in_s`. The command fails with `not all players came in` if one of them stayed outside.

| Command | Options | Answer |
|---|---|---|
| `skald net find` | `--seconds` (3) | `games`: `name`, `tags`, `scene`, `players`, `most`, `locked`, `ping_ms`, `from_directory`, `address` |
| `skald net stats` | | The connections of the running dev mode |
| `skald net token --new-key FILE` | | Writes a new key. Keep it secret: who has it can let anybody in |
| `skald net token --keys FILE` | `--name` (Player), `--note`, `--minutes` (5) | One ticket as text, for `--token` of the player |
| `skald net relay` | `--port`, `--rooms` (1000), `--room-rate` (1500 kB/s through one room), `--rate` (12000 kB/s in total), `--local`, `--seconds` | `{"event":"open","port":…}`, then `rooms`, `connections` and `kb_per_second` whenever they change |
| `skald directory` | `--port`, `--web PORT`, `--title` (Open games), `--only NAME=TITLE` (may be repeated), `--local`, `--seconds` | `{"event":"open","port":…,"web":…}`, then `games` with how many there are |

### `skald edit`

Opens the [editor](editor.md) on the game chosen with `--game`: the running game in the middle, the panels around it. It writes the same files, and all commands of `skald dev` work against it. Outside of a game it begins with the [window for projects](editor.md#projects).

| Option | Default | |
|---|---|---|
| `--scene S` | the one opened last | |
| `--projects` | off | Begin with the window for projects, also inside of a game |
| `--mute` | off | No sound while playing |
| `--script FILE` | | No window: run the [steps](editor.md#without-hands) in this JSON file and exit with 1 if one fails |
| `--shot FILE` | | No window: picture of the whole editor at the end |
| `--no-gpu` | off | With `--script`: [without a graphics card](editor.md#without-a-graphics-card) too |
| `--paper` | off | With `--script`: without a graphics card, but every model, material and pass is made as if there were one. Slower than `--no-gpu`, and it finds more |
| `--accept` | off | With `--script`: write the files that `tree` and `file` compare with instead of comparing |
| `--size WxH`, `--scale N` | 1920x1080, 1 | Without a window: size of the picture and scale of the interface |

```sh
skald edit --scene arena
skald edit --script steps.json --shot cache/editor.png
```

A second editor or a dev mode on the same project is refused: `… is already open in the editor, in another window (process …). Go on there, or close that window first. Nothing was changed or lost.` If Skald is started with a double click, it opens the editor too.

### `skald upscale`

Compares the [upscalers](upscaling.md#compare-for-yourself) on the same moving scene, with pictures and numbers. `--between` checks frame generation.

| Option | Default | |
|---|---|---|
| `--list` | off | Only list the methods, their modes and whether they work here |
| `--scene`, `--bot`, `--eval LUAU` | start scene | What is played |
| `--at SECS`, `--fps`, `--frames N` | 1, –, 24 | When it begins, and how many frames are compared |
| `--size WxH` | `2560x1440` | Size of the output |
| `--methods` | all | `skald`, `fsr`, `xess`, `dlss`, with commas |
| `--modes` | `quality,performance` | `native`, `quality`, `balanced`, `performance`, `ultra` |
| `--crop x,y,w,h` | – | The part shown in the picture |
| `--shown N`, `--passes N` | 4, 48 | Moments in the picture, passes for the reference |
| `-o`, `--out` | `cache/upscale` | Folder |

**Answer.** A line `{"run":…,"result":…}` per method and mode, at the end `{"images":[…],"results":…}`. [Compare for yourself](upscaling.md#compare-for-yourself) explains the numbers.

### `skald calm [PATH…]`

Measures how much the picture [flickers](calm.md) along the camera paths of `calm.toml`, and with `--without all` where it comes from.

| Option | Default | |
|---|---|---|
| `PATH…` | all | Names from `calm.toml` |
| `--without` | – | Causes to switch off one after the other, or `all`: [the list](calm.md#causes) |
| `--frames N`, `--fps N` | 20, 60 | Length of the measurement |
| `--size WxH` | `1920x1080` | |
| `--set KEY=VALUE` | – | An option of the player. May be repeated |
| `--passes N` | 32 | Passes for the reference |
| `--crop x,y,w,h` | – | Six frames of this part in a row as a picture |
| `-o`, `--out` | `cache/calm` | Folder |

**Answer.** One line of JSON per path and per cause, and at the end `{"mean":{"paths":…,"flicker_percent":…,"dry_flicker_percent":…,"blink_percent":…,"detail_percent":…}}`. [Flicker](calm.md#how-it-measures) explains them.

### `skald film --to SECS`

Renders a film without a window. The engine calculates every step of 1/60 s from the start of the scene and draws each picture completely, so the speed of the computer does not matter. Music, sounds and voices are recorded in step with the pictures. Nobody presses a button unless `--bot` names a player from `bots/`. Otherwise steer the game with `--eval`.

| Option | Default | |
|---|---|---|
| `--scene` | start scene | With `--bot`, the scene that the bot names in its first lines |
| `--from`, `--to` | 0, required | First and last second of game time |
| `--size` | `1920x1080` | |
| `--fps` | 60 | Must divide 60: 60, 30, 20, 15, 12 … |
| `--scale` | 1.0 | Internal resolution |
| `--quality` | `high` | [Quality](settings.md#quality). `--scale` and `--lod` count on top of it. |
| `--set KEY=VALUE` | – | An option of the player. May be repeated. The sound track is at full volume, unless this names a `sound.` option: then all volumes are those a player hears |
| `--passes` | 3 | Draw each picture this many times. Smooths light and edges. |
| `--lod` | 1.4 | Permitted geometry error in pixels |
| `--debug N` | 0 | [Debug view](#views) |
| `--crf` | 14 | Quality of the video, smaller is better |
| `--bot NAME` | – | This bot from `bots/` plays while the film is rendered |
| `--without LIST` | – | Without these [shortcuts](performance.md#shortcuts) of the renderer, or without `all`. Some mistakes only show in motion, where `look --without` cannot find them |
| `--eval LUAU` | – | Run code before the first frame. May be repeated. |
| `--output` | `stereo` | Sound for `stereo`, `headphones`, `5.1` or `7.1` |
| `--mute` | – | Film without sound |
| `-o`, `--out` | `cache/film.mp4` | `.mp4` and `.mkv` need `ffmpeg` on the `PATH`. Any other name is a folder for numbered PNG pictures. |

```sh
skald film --from 10 --to 20 -o cache/flight.mp4
```

### `skald material list|new|sheet`

Surfaces made from rules: brick, asphalt, rust, leather and more. `skald material new wall --like brick` writes textures and a material into the game, `list` names what there is, `sheet` draws them side by side. See [Surfaces in stock](materials.md#surfaces-in-stock).

| Command | Option | Default | |
|---|---|---|---|
| `list [WORD]` | | | All, or those whose name or description contains the word |
| `new NAME`, `sheet [NAME…]` | `--like NAME` | required for `new` | The surface to start from |
| | `--color R,G,B` | its own | Three numbers from 0 to 1 |
| | `--wear` | 0.4 | 0 is new, 1 is worn out |
| | `--seed` | 1 | Another number, another piece of the same surface |
| `new` | `--px` | 1024 | 256, 512, 1024, 2048 or 4096 |
| | `--replace` | off | Write over pictures of this name that this command did not make, or that you have changed |
| `sheet` | `-o`, `--out` | `cache/materials.png` | |

```sh
skald material list stone
skald material new wall --like brick --color 0.3,0.1,0.06 --wear 0.7
```

**Answer.** `list`: name and description. `new`: `material`, `like`, `about`, `tile_metres`, `relief_metres`, `table` (the file with the material), `table_written` (false if you already had one, which is kept), `textures` and `next`. `sheet`: `picture` and `rows` with the names as they stand in it.

### `skald effect list|new`

Effects in stock and those of the packages of the game: explosions, fire, water, dust, muzzle flashes and more. `skald effect list fire` finds them and says how many particles live at once and for how long, `skald effect new cold_blast --like explosion --color 0.1,0.3,1` writes one into the game in another color. `--size`, `--power`, `--seed`, `--sound` and `--replace` are explained in [Make your own from one](effects.md#make-your-own-from-one).

| `effect new NAME` | Default | |
|---|---|---|
| `--like NAME` | required | An effect in stock, or one of the game |
| `--color R,G,B` | its own | Above 1 it glows |
| `--size`, `--power` | 1, 1 | Factors |
| `--seed` | 0 | Another random arrangement |
| `--sound NAME` | – | Gives it a sound of the game. Refused if it has one |
| `--replace` | off | Write over a file that exists |

**Answer.** `list`: per name `about`, `particles`, `seconds` (or `"until stopped"`), `lamps`, and `from` for those of the game. `new`: `effect`, `like` and the file, together with the command that shows it.

### `skald model list|new`

Models made from rules: barrel, fence, bridge, hut, tree and 65 more, with colliders and materials, and a [figure to play](models.md#a-figure-to-play) with `--like figure`. `skald model new box --like crate --wear 0.7 --size 1.2,0.8,0.8` writes the model, a prefab and what it is made of into the game, `list` names what there is. See [Models in stock](models.md).

| `model new NAME` | Default | |
|---|---|---|
| `--like NAME` | required | The model to start from |
| `--seed` | 1 | Another number, another barrel |
| `--wear` | 0.4 | 0 is new, 1 is worn out |
| `--size X,Y,Z` | its own | Width, height and depth in metres |
| `--loose` | off | Falls and can be pushed. Refused for what stands fast, such as a hut |
| `--group NAME` | – | Materials of its own with this name in front, so that several models can look different |
| `--px` | 1024 | 256, 512, 1024 or 2048 |

**Answer.** `model`, `like`, `about`, `metres`, `triangles`, `parts`, `kg`, `prefab`, `replaced`, `materials_written`, `materials_kept` and `next`. The prefab begins with the command that made it. Delete these lines, and a second call no longer writes over your file.

### `skald sound list|new`

Sounds and music made from rules: steps, blows, shots, doors, weather, animals, pieces with layers for calm and fight. `skald sound new door --like door_close` writes the files and their rules into the game, `list` names what there is. See [Sounds and music in stock](making-sounds.md). `skald sound` without these words asks the running dev mode [what can be heard](sound.md#hearing-by-looking).

| `sound new NAME` | Default | |
|---|---|---|
| `--like NAME` | required | A sound, a set or a piece in stock |
| `--seed` | 1 | Another recording of the same thing |
| `--secs` | the usual length | Music takes whole groups of four bars |
| `--hard` | 0.5 | 0 is soft and muffled, 1 hard and bright |
| `--size` | 1 | 2 is twice as large: deeper and longer. 0.25 to 4 |
| `--room` | 0 | Reverberation in the file: 0.3 chamber, 0.6 hall, 1 cave. Leave it out where the scene has `space = true` |
| `--versions` | the usual number | How many take turns, 1 to 20 |
| `--wav` | off | Always WAV. Otherwise everything longer than 6 seconds becomes Opus, a tenth of the size |

**Answer.** `sound`, `like`, `about`, `files`, `rules`, `seconds`, `loop`, `loudness`, `peak` and `next`. For music `music`, `bpm`, `beats` and `parts` with `bars`, `seconds` and `tracks`. A name that ends in `_2` is refused, because that would be version 2 of a sound.

### `skald listen [file]`

Computes the sound of a scene without loudspeakers and without a graphics card, or looks at one sound file. Writes a WAV file, a picture of its waves and frequencies, and prints [numbers](sound.md#hearing-by-looking). The same input always gives the same samples.

| Option | Default | |
|---|---|---|
| `--scene`, `--bot` | start scene, – | |
| `--seconds`, `--from` | 10, 0 | Length, and the first second to keep |
| `--eval LUAU` | – | Run code before the first frame. May be repeated. |
| `--output` | `stereo` | `stereo`, `headphones`, `5.1`, `7.1` |
| `--width` | 1400 | Width of the picture |
| `-o`, `--out` | `cache/listen.wav` | The picture gets the same name with `.png` |

```sh
skald listen --bot walk --seconds 20 --output headphones
skald listen step_1                      # a file of the game, by name
```

**Answer.** Loudness and further [numbers](sound.md#hearing-by-looking), `picture`, `wav`, `cost` with `mixer_percent` (of one core) and `frame_ms`, and `state`: which voices played at the end.

### `skald check`

Checks all files and starts every scene. No graphics card needed. Gives hints about what is no error but often becomes one. `--all` names every missing model and texture set, not only the first five. See [Testing](testing.md#skald-check).

```console
$ skald check
Hint: scenes/start.toml has 612 lines. 'skald --game mygame scene split --scene start' divides it
Everything is fine
```

With errors there is one line per error, then `2 error(s) found`, and exit code 1.

### `skald test [bot] [--jobs N] [--record]`

Runs the bots in `bots/`, `--jobs` limits how many at the same time. Compares what a step costs with [`budget.toml`](performance.md#limits-for-a-scene). No graphics card needed. `--record` keeps the last 600 steps of every bot in `cache/perf/<game>/test-<bot>.json`, for [`skald perf stutters --file`](performance.md#without-a-graphics-card). See [Bots](testing.md#bots).

```sh
skald test                 # all of them
skald test walk --jobs 1   # one bot
```

**Answer.** One line per bot with `OK` or `FAILED`, its name, the game time, the time it took, the milliseconds a step cost and what `pass` or `fail` said: [Reading the result](testing.md#reading-the-result).

### `skald balance [plan]`

Bots fight each other with the weapons of the game and count who wins with what. The plans are in `balance/`. `--weapon smg.damage=19,20,21` tries values without touching a file, `--table` only calculates from the files. No graphics card needed. See [Balance](matches.md#balance).

| Option | Default | |
|---|---|---|
| `PLAN` | all | Name of a file in `balance/` |
| `--rounds N` | from the plan | Other number of fights |
| `--only a,b` | all | Only these weapons |
| `--weapon KEY=VALUES` | – | Try values, one run each |
| `--table` | off | Seconds and hits until somebody falls if every shot hits, from the files alone |
| `--seed N` | 1 | The same seed gives the same fights |
| `--json` | off | Everything as JSON |

**Answer.** Per weapon the share of wins, between which bounds it lies with 95 % certainty, the share per distance, time, hits and hits to the head, then every pair against each other. `WRONG` lines name what is outside the limits of the plan, and the command then ends with `Weapons are out of balance:` and exit code 1.

### `skald playtest [--runs N]`

Players of five styles play the game. Reports crashes, holes, dead ends, unreachable goals, hits from outside the picture and more, each with a replay and a picture. Fails if one of them is serious. See [Playtest](playtest.md).

| Option | Default | |
|---|---|---|
| `--runs N` | 10 | How many games |
| `--styles a,b` | all five | `careful`, `rushing`, `exploring`, `clumsy`, `lost`, in turns |
| `--time SECS` | 600 | Longest run, game time |
| `--seed N` | 1 | The same seed gives the same runs |
| `--scene NAME` | start scene | |
| `--vary NAME=VALUES` | – | Every style with different values, for example `boss.hp=0.8,1,1.2`. The names are in `[vary]` of `playtest.toml` |
| `--threads N` | 8 | Runs at the same time |
| `--pictures N` | 12 | Pictures of the most important findings. 0 needs no graphics card |

**Answer.** Lines while it runs, then the findings and the path of `report.html`. `report.json` beside it has `findings`, `gone` (no longer there since last time), `runs`, `balance`, `deaths`, `coverage` and `maps`.

### `skald doctor [--report] [--card [FILE]] [--try]`

Says what this computer can do and what it lacks. With `--report` it renders the fixed views of the game and writes everything into one HTML file for somebody who looks for a mistake on a card they do not own. Nothing is sent. See [Graphics cards and reports](graphics-cards.md).

`-o FILE` puts the report somewhere else (`skald-report.html` in the folder you stand in), `--pictures N` changes the number of views (10). Both need `--report`.

`--card` writes everything the graphics card can do into one file, `skald-card.toml` unless you name another. It needs no game and draws nothing. See [Describe your own card](graphics-cards.md#describe-your-own-card).

`--try` is for a computer on which Skald ends as soon as it starts. It lets the graphics driver do every step in a program of its own and writes `skald-try.txt`. See [When Skald ends as soon as it starts](graphics-cards.md#when-skald-ends-as-soon-as-it-starts).

**Answer.** `skald` (version), `system`, `threads`, `card`, `cards` with driver, Vulkan version, `memory_mb`, `missing` and `missing_for_2d`, `features` with `state`, `for` and `without_it`, `validation_layer`, `shader_compiler` and `warnings`. If `warnings` is empty, everything Skald needs is there.

### `skald compare [name] [--accept] [--reference FRAMES]`

Compares fixed views with stored pictures. See [Comparing pictures](testing.md#comparing-pictures).

```sh
skald compare                 # all views of pictures.toml
skald compare gate --accept   # the new picture of one view becomes the stored one
skald compare gate --reference 1000   # against the average of 1000 frames: what does the denoiser get wrong?
```

**Answer.** One line per view: `OK`, `NEW` or `FAILED`, its name, how large the difference is, on how much of the picture one can see it, and the time of the frame. With `--reference` a table instead, see [Checking the denoiser](testing.md#checking-the-denoiser).

### `skald car`

Needs the package [`cars`](cars.md#the-package-cars), and so does `skald track`. `skald car list` names the cars of the game and the presets. `skald car test NAME [--chart out.png]` drives one over a test field in about a second: acceleration, top speed, braking distance, cornering, roll and balance. `notes` in the answer says what limits it and what is missing. `skald car compare A B …` puts several side by side. See [Cars](cars.md#measuring-a-car).

**Answer.** `list`: rows with `name`, `title`, `preset`, `kw`, `at_rpm`, `nm`, `kg`, `drive`, `gears` and `tyres`. `test`: the measured numbers, among them `top_kmh` and `to_100` in seconds, then `car`, `units`, `notes` and `chart`. `compare` needs at least two: `name at least two cars. 'skald car list' shows them`.

### `skald break`

`skald break` lists everything in `breakables.toml`. `skald break house` says how the model `house` would [break](physics.md#things-that-break), without a graphics card. If it has no entry yet, one is guessed from its size, its separate parts and the names of its materials (`old_brick` is stone, `oak_beam` is wood), and shown as `entry`. `--write` puts it at the end of `breakables.toml`, `--pieces 300` tries another number.

| In the answer | |
|---|---|
| `parts`, `pieces`, `bonds`, `materials`, `kg` | What it consists of, and its weight by kind |
| `hang_in_the_air` | Pieces that touch nothing that stands. They drop at the first blow |
| `most_loaded` | The places that carry the most while all is whole. `load` 1 is all that the material holds |
| `supports` | Everything that stands on the ground, in nine fields of the ground plan. `falls` is the share of the rest that comes down when that support is gone. The game adds the momentum of what falls, so there it is rather more |
| `notes` | What is wrong or odd, and what to do about it |

For [buildings](physics.md#buildings) this shows before the first blow whether they are too weak, too strong or full of holes.

### `skald track`

`skald track show NAME [--car gt] [--out map.png]` lists length, corners and the lap time a car can reach, and draws a map coloured by speed. Without `--car` it takes the only car of the game, or the `gt`. `skald track check NAME [--car gt]` finds kinks, corners tighter than the road is wide, steep places, parts of the road that meet, a grid without room, walls in the way, a pit lane on grass and ground that looks through, each with its place and what to do about it. `skald track heights NAME [--from old.hgt] --to new.hgt` writes the height map again with the terrain laid against the road. `skald track beside NAME --from 300 --to 420 --every 6 --side right --gap 9` answers with `rows` for a [`[[place]]`](scene-format.md#place-many-things-one-line-each) beside the road: boards, banners, lamps. `--face` turns them to the `road`, to the `drivers` or `along`, `--raise` lifts them. See [Racing](racing.md).
| Command | Options | Answer |
|---|---|---|
| `track show NAME` | `--car`, `-o` (`cache/track_<name>.png`) | `length`, `closed`, `corners` with `from`, `to`, `side`, `radius`, `kmh`, then `steepest_percent`, `climb`, `car`, `lap_time`, `average_kmh`, `map` |
| `track check NAME` | `--car` | What is wrong, with place and advice |
| `track heights NAME` | `--from FILE`, `--to FILE` (required), `--size` (1024 points), `--step` (1 m) | `file`, `points`, `step`, `corner`: what `height` in `game.toml` needs |
| `track beside NAME` | `--from` (required), `--to`, `--every` (10, at least 0.2), `--side` (`left`, `right`), `--gap` (4), `--raise` (0), `--face` (`road`, `drivers`, `along`) | `count`, `columns` (`x y z yaw`), `rows` |

### `skald land`

For [landscapes](land.md), without a window and without the graphics card. `--land NAME` chooses the file in `lands/`, otherwise the only one or that of the start scene is used.

```sh
skald land describe                       # heights, rivers, roads, ground, plants, views, what looks wrong
skald land map --show plants              # with contour lines, to cache/land/<name>.png
skald land map --at 200,-400 --size 500   # a part of it
skald land at 120 -40                     # everything about one place, and why
skald land section -400,0 600,120         # a cut through it
skald land flat 60 40                     # where a place of this size fits
skald land sketch "river from the north, village on the plateau"   # writes a land file, lands/sketch.toml
skald land sketch "hills, a lake in the south" --land lakeside --scene   # and a scene to walk in
skald land add river -200,40 0,10 200,-30 width=8   # one more river, in a land that is there
```
| Command | Options | |
|---|---|---|
| `describe` | | Heights, rivers with falls, roads with climbs, ground and plants by share, and what looks wrong |
| `map` | `--at X,Z`, `--size M`, `--show` (`map`, `slope`, `moist`, `light`, `ground`, `plants`), `--pixels` (1200) | Answers with `land`, `at`, `size`, `images` |
| `at X Z` | | One place |
| `section FROM TO` | | `rows` with metres, height and water, and a picture |
| `flat W D` | `--limit` (6) | `places`, best first |
| `add KIND X,Z …` | `KEY=VALUE`, `--name`, `--land`, `--scene`, `--dry` | One `river`, `lake`, `peak`, `plateau`, `valley`, `cliff`, `road` or `path` more: `changed` with the line it wrote, `land` and `name`. A lake, peak or plateau has one place, the others two or more along their way. A road takes its width and its ground from the one before. `skald edit undo` takes it back while the editor or the dev mode runs |
| `sketch SENTENCE` | `--size` (2048 m), `--seed` (1), `--replace`, `--scene` | What it wrote, and which words it did not understand |

Without a land it says `this game has no land yet. Try: skald land sketch …`, with several `which land? Name one with --land: …`.

### `skald moves`, `cutscene`

`skald moves rename STATE NAME` renames a state of a [movement graph](moves.md#states) in its file in `moves/`, with `start` and every way that leads to it. If several files have this state, `--file` says which one. Scripts that contain the name stay as they are, the answer lists their lines.

`skald cutscene key NAME` writes the view of the last `skald look` into [`cutscenes/<NAME>.toml`](cutscenes.md#shots-chosen-by-looking). Both know `--dry`, which only says what would change, and can be taken back with `skald edit undo` while the editor or the dev mode runs.

### `skald sim`

Runs the [simulation](simulation.md#commands) of a game without graphics: `run` prints numbers over time, `balance` tries values and says when an economy tips over, `bench` and `rules` measure. `ask`, `why` and `plan` ask the running dev mode, `bake` turns a character into still poses for crowds.

| Command | Options |
|---|---|
| `run [NAME]` | `--set KEY=VALUE`, `--seed`, `--years`, `--days` (5) or `--ticks`, `--show a,b`, `--rows` (20), `--csv FILE`, `--json`, `--books`, `--from FILE`, `--save FILE`, `--plan FILE` |
| `balance [NAME]` | `--try KEY=A,B,C` (may be repeated), `--seeds` (1), `--goal`, `--show`, `--json`, and the length as above (10 days) |
| `bench [NAME]`, `rules [NAME]` | `--people N`, and the length as above |
| `ask WHAT [WHEN]`, `why [ID]`, `plan FILE` | The running dev mode |
| `bake FIGURE` | `--name`, `--clip`, `--walk` (1.5 m/s), `--poses` (8, 1 to 64), `--triangles` (6000), `--scene` |

```sh
skald sim run --days 20 --show people,price.bread --csv cache/town.csv
skald sim balance --try param.rain=0.1,0.2,0.4 --seeds 3 --goal "people > 100"
```

**Answer.** `run`: a table with one row per moment, then `Events:`, for a town `Buildings:`, for a factory `Parts:`, and one sentence about [what is stuck](simulation.md#what-is-stuck). `balance`: one row per combination, with the moment when it tipped over and what went first.

### `skald scene`

Edits the text files of a scene thing by thing. Comments, order and formatting stay as they are: changing a position changes one line. A running dev mode reloads the result. Works without a graphics card and answers with JSON.

```sh
skald scene list                                  # the files of the start scene
skald scene list tag:rock --scene gorge           # things with file and line
skald scene get lamp light.power                  # the value that counts, written or default
skald scene set lamp light.power 12
skald scene set kind:light,tag:lantern glow 2     # several at once
skald scene set gorge/rocks.toml:120 pos "1;0;4"  # by line, also a row of a [[place]]
skald scene add entity '{"model": "rock", "pos": [1, 0, 4]}' --file rocks
skald scene add place '{"model": "rock"}' --rows "1 0 4 90, 2 0 6"
skald scene move tag:tent --file camp --group camp/east
skald scene prefab tent,lamp camp                 # make prefabs/camp.toml from them
skald scene split                                 # divide long files
```

| Command | |
|---|---|
| `list [THING]` | Things, or the files with their length. `--limit N`, default 100 |
| `get THING [KEY]` | Everything as written, or one value |
| `set THING KEY VALUE` | A value equal to the default disappears from the text, `null` removes the key |
| `add KIND [JSON]` | `--file`, `--after THING`, `--rows` |
| `move THING` | `--file` (created if it is missing), `--after THING`, `--group` |
| `copy THING`, `delete THING` | Whole things or rows |
| `prefab THING NAME`, `unpack THING` | Things to a [prefab](scene-format.md#prefab-a-group-of-things-as-one) and back |
| `split` | Divides files above `--max` lines (500) by their `# ----- headings`, or else by group, first tag and kind. Three or more things that differ only in place and model become rows of a [`[[place]]`](scene-format.md#place-many-things-one-line-each). The world stays the same. |
| `format` | Removes defaults and puts keys into the usual order |

`THING` is a name, `file.toml:line`, one of `tag:`, `model:`, `kind:`, `group:`, `file:`, `prefab:` with a value, `*`, or several with commas. `env`, `camera` and `fire` are the tables of the main file, `top` the keys above them.

`--scene NAME` selects the scene, `--dry` only says what would change. Nothing is saved if the engine could not read the scene afterwards.

**Answer.** JSON for every command:

| Command | Fields |
|---|---|
| `list` | `scene` and `files` with `file`, `lines`, `rows`, `things`. With a filter `count` and `things`, each with `at` (`file:line`) and `pos` |
| `get` | The things with their values, or `key`, `value`, `written` (false: it is the default) |
| `set`, `add`, `copy`, `move`, `delete` and the rest that writes | `changed` with key, old and new value, file and line, as for objects, `undo` with the name of the step |
| `set` | also `things`, how many it found |
| `move`, `delete` | also `moved`, `deleted` |
| `prefab` | `file`, `things`, `instance` |

Every command that writes is one step: `skald edit undo` takes it back while the editor or the dev mode runs, and the history of the editor says who did it. With `--dry` the answer looks the same and nothing is written.

`add` knows the kinds `entity`, `place`, `prefab`, `scatter`, `light`, `water`, `mist` and `zone`.

### `skald upgrade [--objects] [--packages] [--dry] [--undo]`

Brings a game of an older Skald up to this one, step by step in [From 0.2 to 0.3](upgrade-to-0-3.md), with the [names that changed in 0.3.0](changed-names.md), and writes the version, or `nightly`, into `engine` of [`game.toml`](scene-format.md#gametoml). `--dry` only says what would change. Running it twice changes nothing.

Scenes, prefabs and scripts keep their form, unless you ask for the new one: `--objects` turns them into objects, see [From the old form](objects.md#from-the-old-form). Both forms run. Games that players saved before that still load, but what was a part starts anew in them: doors stand as in the scene, health is full. If the game has parts, the command says so before it writes, and `saved_games` of the answer too, also with `--dry`.

Some parts of the engine became [packages](packages.md), the hero of 2D platform games for example. If the game uses one of them and does not have the package, the answer names it in `missing`, with the command in `to_add`. In a terminal you are asked whether to add it, `--packages` adds it without a question, and then it is in `added`. The scripts of the game stay as they are.

The answer has `changed` (the files), `look_at` (`file`, `line` and `why`: places that need a person, the ones that may stop the game first, and `also` with the other places of the same reason) and `old_files`, the folder in `cache/upgrade/` with every file as it was. All new files are written beside the old ones first and take their place only when everything is converted. Then every scene, every prefab, also one that no scene uses, and every rewritten script is read once. If something goes wrong there, the old files come back. A mistake that was in a file before the upgrade stops nothing and is in `look_at`.

After a power cut `skald upgrade --undo` puts the old files back, and so does the next `skald upgrade`. What it needs for that lies in the folder of the game, which may have moved in the meantime. Until then `skald dev`, `play`, `test`, `build` and the editor say that only some of the files are new.

`--undo` also takes a finished upgrade back, the last one first, together with the packages that `--packages` added. The editor may stay open. `taken_back` of the answer names the files, `new_files` the folder that keeps them as the upgrade had made them. If one of them was changed since the upgrade, nothing happens and the message names it. The files from before are in `cache/upgrade/`: without this folder there is no way back.

### `skald types`

Writes what an editor needs to complete scripts and explain the engine: `types/skald.d.luau` with every name a script can use and every component of the game, `.luaurc` for `require`, and the modules of the engine to read in `cache/types/`. Once the files are there, `skald dev` keeps them up to date. The answer has the settings for the language server. In VS Code the extension of `skald vscode` does all of this, see [Completion in your editor](completion.md).

### `skald build`

Runs `check`, builds the engine without its dev tools and puts the finished game into `dist/<title>/`: the program and a few pack files. See [Shipping a game](shipping.md). If an agent calls it while the editor is open, the human there is [asked first](editor.md#working-beside-others).

| Option | Default | |
|---|---|---|
| `--out DIR` | `dist/<title>` | Output folder |
| `--split WAY` | `[build]` in `game.toml`, else `scenes` | `none`, `scenes`, `kinds`, `single` or `loose`, see [Ways to split](shipping.md#ways-to-split) |
| `--max-size SIZE` | `[build]` in `game.toml`, else `none` | No pack file gets larger, for example `1900MB` |
| `--textures PIXELS` | `[build]` in `game.toml`, else 0 | Longest edge of the textures in the finished game, 0 leaves them alone, see [A smaller game](shipping.md#a-smaller-game) |
| `--patch DIR` | – | Write only what changed since the finished game in this folder, see [Updates](shipping.md#updates) |
| `--server [SYSTEM]` | off | Only a [server](shipping.md#a-server-by-itself) without picture and sound, into `dist/<title> Server`: `here`, `linux`, `linux-arm`, `windows`. Without SYSTEM for this one |
| `--web` | off | A page that plays the game [in a browser](browser.md), into `dist/<title> web` and `dist/<title> web.zip`. Only for 2D games |
| `--program FILE` | – | With `--server`: this server program instead of the one in `player/`. With `--web`: the folder of a player for browsers |

```sh
skald build                              # dist/<title>/
skald build --out D:/release --split single
skald build --patch dist/last            # only what changed since then
skald build --server linux
skald build --web
```

```console
Checked (… s).
… files ready (… s). Writing …
```

`--split` and `--patch` do not go together, `--server` and `--patch` neither. `--web` goes only with `--out` and `--program`.

The finished executable starts in full screen, or as the player has set it. It knows only these arguments and refuses all others with a message and exit code 1:

| Argument | |
|---|---|
| `--window` | Play in a window instead of full screen |
| `--mute` | No sound |
| `--hitches` | Record frames that take [too long](performance.md#stutters) |
| `--report` | Test this computer and write `skald-report.html`, see [Graphics cards and reports](graphics-cards.md) |
| `--out FILE`, `--pictures N` | With `--report`: another file, and how many pictures (10) |
| `--join ADDRESS`, `--host` | [Play together](networking.md) |
| `--watch` | With `--join`: only watch |
| `--server`, `--scene NAME`, `--players NUMBER`, `--keep FILE` | Only a server, without a picture: its scene, how many may play, and the file for what it remembers |
| `--world NAME` | A [world that stays](worlds.md): with `--server` a folder, with `--host` a name among the saved games |
| `--name TEXT`, `--password TEXT`, `--port NUMBER`, `--local` | For `--join`, `--host` and `--server` |
| `--room`, `--relay ADDRESS`, `--relay-only` | A [room](networking.md#rooms) for `--host` and `--server`, or the relay of the code after `--join` |
| `--help` | Show this list |

### `skald pack`

`skald pack list FILE` shows what a pack file holds. `skald pack check DIR` reads a finished game completely and reports everything damaged or missing. See [Pack files](shipping.md#pack-files).

**Answer.** `list`: `file`, `id`, `count`, `size`, `stored` (bytes after compression), `kinds`, and `files` with `path`, `size` and `stored`. `check`: `game`, `packs`, `files`, `size`, `stored` and `errors`, with exit code 1 if there are any.

### `skald package search|show|list|add|remove|update|why|own|fetch|clean|new|check`

[Packages](packages.md): folders that several games use. `skald package new NAME` creates `packages/NAME` with a part, a prefab, an example scene and a bot, in the game, or in a [workspace](#which-game) for all its games. `skald package add WHAT` takes one into the game, from the list of Skald, from Git or from a folder, and `remove`, `update` and `own` change what is there. `skald package check NAME` puts the package into a game of its own under `cache/package/`, checks its example scenes and lets its bots play them. All of them are described under [Commands](packages.md#commands).

**Answer.** `changed`: a list of `file`, `key`, `old` and `new`. `undo`: the name of the step. `installed`: each new package with `name`, `version`, `from`, `by`, `official`, `brings`, `bytes`, `uses`, `licence`, and `because` if another one needs it. `read`: the text of the package. `removed`, `newer`, `warnings`. If the user has to agree first, there is only `ask` with the same facts, nothing is changed, and `--yes` does it. With `--dry`, `dry` is true and `would_ask` names what would have to be asked. Errors have exit code 1.

### `skald assets search|add|list`

[Free models, surfaces and skies](free-assets.md) of Poly Haven. `skald assets search old chair --kind model` finds them, `skald assets add ArmChair_01 --size 2k --name chair` takes one into the game, `skald assets list` says what the game has from there. `--picture` lays what was found side by side into `cache/assets.png`.

**Answer.** `search`: `found` with `name`, `title`, `kind`, `by`, `metres`, `triangles`, `about` and `in_game`, `more` for what is not shown, `images` and `rows` with `--picture`. `add`: `name`, `kind`, `files`, `next` (how to use it), `from` with authors, licence, page, size and bytes, `there` if it was in the game already. `list`: `assets`. Warnings are in `warnings`, errors have exit code 1.

### `skald text export|import|check|ids`

Texts for translators, see [Texts](texts.md#translating).

| Command | |
|---|---|
| `export [LANG…]` | Writes the tables for all languages of `game.toml`, or these. `--csv` as spreadsheets in `cache/texts/`. Says per file `… of … texts are translated` |
| `import FILE` | Takes a `.csv` or `.toml` table back that somebody has filled in: `… texts changed`. `--language LANG` if the name of the file does not say it |
| `check [LANG…]` | Missing, outdated, broken and too long translations, and letters the fonts do not have. With `--strict` missing and outdated ones count as errors too |
| `ids` | Gives every line in `dialogue/` a fixed `#id`, so that its translation survives when the text is corrected |

If the game has only one language: `game.toml names no other language. Example: languages = ["en", "de"]`.

### `skald voice TEXT`

Speaks a text with a synthetic voice and writes `speech/<name>.wav` and `.txt` into the game: a placeholder until there is a recording. See [Speech](faces.md#speech).

| Option | Default | |
|---|---|---|
| `--name` | `placeholder` | Name of the recording |
| `--lang de` or `en` | recognised | |
| `--pitch HZ` | 105 | 90 is a deep voice, 200 a high one |
| `--speed`, `--tune` | 1 | Pace, liveliness of the melody |
| `--size` | 1 | Below 1 a large person, above 1 a small one |
| `--breath`, `--rough` | 0.25, 0.2 | 0 to 1 |
| `-o`, `--out` | – | Write to this file instead |
| `--replace` | off | Write over a recording or text of this name. Without it the command stops if there is one, except for `placeholder` |

```sh
skald voice "The bridge is out. Take the ford." --name ford --pitch 130
```

### `skald lips NAME`

Shows which sounds were recognised in `speech/<name>`, and when.

**Answer.** A line with the name and the length, then three columns: from, to and sound. If the recording is missing: `There is no recording speech/x.wav or .ogg. Known: …`.

### `skald docs [topic or words]`

Prints this documentation, which is part of the program. `skald docs topics` lists the topics: the pages by name, such as `scene-format`, and `commands` for all live commands. Anything else is a search: `skald docs fog density` shows the lines that contain both words. Without a topic it prints [Getting started](getting-started.md). In a game, its own pages in `docs/` and those of its [packages](packages.md#pages-of-its-own) are among the topics and in the search.

```sh
skald docs weather          # a page
skald docs skald/grid       # a module
skald docs commands         # every live command with its arguments
skald docs fog density      # a search
```

### `skald recipe [name]`

Examples of the engine's features: what is special in their files, and where the whole files are. Without a name it lists them. This works everywhere, no game is needed. In the repository of Skald the examples also run, and `--measure` takes their pictures and times on this computer. The list ends with [shaders to take along](first-shader.md#ready-to-take-along): `skald recipe hologram --save` writes one into the game. See [`skald recipe`](seeing.md#skald-recipe).

```sh
skald recipe                # all of them, one line each
skald recipe water          # by name, or by a key that only one of them uses
```

If several fit, it names them: `Several recipes use 'rate': …`. If none does: `No recipe for 'x'. Available: …`.

### `skald example`

Lists the [demo games](demos.md), how large they are and where to get them. They are not part of the engine.

### `skald file`

Finds, moves, copies and deletes files of the game and keeps every place right that names them: scenes, prefabs, materials, scripts, `game.toml`, all of it or nothing. What cannot be done, such as a texture in a subfolder, is refused before anything changes. Works without a graphics card, also while the editor is open.

```sh
skald file uses model:rock                    # every line that names it
skald file move model:rock boulder            # rename it, everywhere
skald file move material:moss materials/plants.toml
skald file copy scene:mill barn               # with its parts and its script
skald file delete model:rock --instead fir    # into the trash, fir stands there from now on
skald file folder prefabs/houses
skald file list scenes --find mill
```

A file is named by its path from the folder of the game or by what it is: `scene:mill`, `model:rock`, `prefab:yard/cart`, `sound:wind`, `material:moss`. With `--dry` the answer says what would change and nothing does. `warnings` names the lines that are left alone because the word may mean something else there. What is deleted lies in the trash, `trash` in the answer says where. `skald edit undo` takes each of these steps back if the editor or `skald dev` ran before it.

A new scene with its script comes from `skald scene new harbour`.

### `skald object`, `component`, `prefab`, `data`, `edit`, `git`, `editor`

Change a scene made of objects one by one, without touching comments, order or formatting. The table of these commands is in the program: `skald object` lists the commands of a group, `skald object move --help` the arguments of one, `skald docs commands` everything.

| Group | Commands |
|---|---|
| `skald object` | `list`, `get`, `add`, `shape`, `set`, `unset`, `rename`, `move`, `copy`, `align`, `spread`, `ground`, `vary`, `group`, `delete`, `keep` |
| `skald component` | `list`, `add`, `remove`, `new` |
| `skald prefab` | `make`, `variant`, `changes`, `apply`, `revert`, `unpack` |
| `skald data` | `get`, `set`, `unset`, `add`, `write`, `new`: every other [text file of the game](#skald-data) |
| `skald editor` | `state`, `select`, `show`, `open`, `run`, `commands`, and [playing in the editor](#skald-editor): `play`, `pause`, `step`, `stop`, `changes`, `keep`, `discard` |
| `skald edit` | `undo`, `redo`. Without one of these words it opens the [editor](#skald-edit) |
| `skald scene` | `new`, `list`, `format`, `split` with the name of a scene. The other words belong to [the older form](#skald-scene) |
| `skald screen` | `list`, `new`, `script`: [menus and displays](screens.md#commands). Their blocks are changed with `skald object … --in NAME` |
| `skald git` | `state`, `changes`, `history`, `keep`, `back`, `start`, `name`: [versions](editor.md#versions) of the whole game |

```sh
skald object list "car/*"
skald object set car/lamp light.power=90 pos=1;0;2
skald object move flag --to taxi --dry
skald object align wall crate barrel z --to low    # flush at the back, the first one stays
skald object spread crate barrel vase x --gap 0.2  # equal gaps, by the real sizes of the models
skald object ground crate barrel vase              # set down onto what is below, a pile stays a pile
skald object vary tag:tree --turn 180 --scale 0.2  # no two look the same
skald component list light
skald edit undo
skald edit begin "Make the market warmer"
skald git keep "The lamps are warmer"
skald git back last --file scenes/start.toml
```

What is needed stands by its place, everything else is `--name value` or `--name=value`, in any order. A yes/no option alone means yes. `KEY=VALUE` may be repeated. A value is written as in a scene file, a list of numbers also as `1;2;3`, and `+0.5` or `*2` counts from the value of now. After `--` nothing is an option any more. In most shells `*`, `;` and spaces need quotes. Every command that changes something knows `--dry`, and `--scene` names a scene other than the start scene.

If the editor or `skald dev` runs for this game, the command goes there: it counts for the scene that is shown and `skald edit undo` takes it back. Everybody takes back only their own steps: an agent does not undo what the human or another agent did, and Ctrl+Z in the editor leaves the agent alone. If somebody changed the same value since, `edit undo` changes nothing and says who and what, `--over` does it anyway. Changes that somebody made to the files by hand are not taken back that way. Without either the command writes into the files directly and nobody remembers the step. `object keep` needs the running game, since it writes down where something is now. `object align`, `spread` and `ground` measure the models and the scene as they are in the files, so they need nothing that runs.

`skald edit begin "Make the market warmer"` and `skald edit end` bundle what an agent does in between, so that the human can accept or reject it as one task in [*Review*](editor.md#working-beside-others). Both need the editor or `skald dev`.

`object list` without an address also has `places`, one line for every `[[place]]` with file, line and number of `rows`, `scatters` with the most each `[[scatter]]` puts down, and `total`: `objects`, `placed` and their sum `things`.

The answer has `changed` with object, key, old and new value, file and line, at most 20 of them and then `changed_in_all`, and `warnings` if there are any. An agent also reads in `review` what becomes of its change: `open` counts and will be looked at, `none` counts and nobody looks through it, `waiting` has not happened yet, and the command ends with exit code 3. `skald edit proposal p7` says what became of a change that waited. Without an editor an agent needs `--yes` to delete a file or more than 20 objects. While the editor is open, an agent finds in `news` what others did since its last command, at most five lines, and `rev` numbers them: `skald edit list --since 398` lists the rest. If somebody changed the same value since then, the command changes nothing and says `changed_meanwhile`. Read it again, or repeat it with `--over`.

`skald editor state` says what the human sees: the scene, what is selected, whether the game plays, how changes of agents are treated. `selected` is an address, too:

```sh
skald object get selected
skald editor show market/campfire      # selects it and moves the view there
skald editor open scripts/start.luau:12
```

These need the open editor. Whoever types or drags there is not disturbed and only gets a note.

`skald component list` is short: with a name it shows one component with all its keys, with `--full` all of them.

### `skald data`

Reads and changes the text files of a game that have no command of their own, and leaves comments and order as they are:

```sh
skald data get game.toml
skald data set game.toml title "Three lanterns"
skald data set scenes/start.toml "camera.pos=0;8;9" env.fog=0.01
skald data set input.toml action.jump.keys "['Space']"
skald data add scenes/start.toml mist "pos=0;1;0"
skald data new quest mill
skald data write scripts/start.luau "function tick(dt) end"
```

One of several tables of the same name is meant by its `name` or its number: `action.jump`, `step.0`. `data new` begins with something that works, the same as *New …* in the editor. The kinds: `script`, `part`, `bot`, `talk`, `quest`, `fact`, `moves`, `anims`, `sprite`, `tiles`, `shader`, `action`, `option`, `bus`, `file`.

### `skald editor`

Drives the open editor. `skald editor commands` lists every button, key and window with the command that does the same, also without an open editor.

```sh
skald editor play                  # --from camera puts the hero where the view is
skald editor pause
skald editor step --seconds 1
skald editor stop
skald editor changes               # what was changed while the game ran
skald editor keep 1,3              # or all of it without numbers, or: skald editor discard
skald editor run view.top          # a button that only shows something
skald editor windows               # every row, button and field that is shown, in words
skald editor windows --inside Inspector
skald editor look                  # the whole window as a picture, cache/dev/editor.png
```

An agent does not take the game away from a human who plays.

`windows` costs less than a picture and names everything the way a click would find it. `look` and `windows` wait until the last change is on the screen. If the window is minimised, they say so. An editor without a graphics card (`--no-gpu`) has the words but no picture.

### `skald merge-file`

Lets git merge scenes and prefabs object by object instead of line by line. Two people may then add an object at the same place, or one renames a car while the other gives it a lamp.

```sh
skald merge-file --install      # once in every clone, in the folder of the game
```

This writes the program into the configuration of this clone and two lines into `.gitattributes` of the game, which you commit. From then on `git merge`, `rebase` and `cherry-pick` use it. If both sides changed the same key of the same object, or one deleted what the other changed, the objects stand whole between `<<<<<<< ours` and `>>>>>>> theirs`, and git asks as usual. A file that cannot be read is merged line by line. Git itself calls `skald merge-file BASE OURS THEIRS PATH`; it writes the result into OURS and exits with 1 if something is left to decide.

### `skald mcp`

Offers all commands to an agent over the Model Context Protocol. See [MCP server](agents.md#mcp-server).

## Live commands

These talk to a running `skald dev`. If none is running, they fail and say so. The answer is JSON, with one line per entry. The exit code is 1 if the command failed or the answer contains errors, 3 if [the human is asked first](#what-a-command-answers).

```sh
skald look --at boss --side front
skald set env.fog 0.02
skald set key=env.fog value=0.02
```

Arguments go by name (`--name value`, `--name=value`, `name=value`) or in order, starting with the required ones. A yes/no option alone means yes. `skald <command> --help` lists the arguments.

### Views

`look`, `describe`, `inspect`, `place`, `variants`, `perf` and `strip` accept the same view options:

| Option | Meaning |
|---|---|
| `--at NAME` | Frame this entity: a name, a model, or `model#number` as `describe` and `inspect` print it. `NAME:bone` frames the area around a bone, such as `hero:head`. |
| `--side` | `oblique` (default), `front`, `back`, `left`, `right`, `top` or an angle in degrees |
| `--dist` | Distance as a multiple of the size, default 1 |
| `--cam x,y,z`, `--target x,y,z` | A free camera. The picture shows what one would see there: `far`, zones, and mood and weather of a [region](land.md#regions) count from it, not from the player. Wet ground and snow that fell stay as they are where the player is, and scripts go on asking the camera of the game. It also shows what [`cam:hide`](building-blocks.md#skaldplayers) and `unseen` leave out of the picture of the game, and `note` in the answer of `look` and `perf` says so. To see and measure a picture without these things, go back with `skald look --reset` |
| `--fov` | Field of view, 32 with `--at` |
| `--debug` | 1 colour, 2 normals, 3 roughness/metal/snow as red/green/blue, 4 light that arrives, without the colour of the surface, 5 occlusion, 6 distance, 7 clusters, 8 skeletons with standing feet (green rings) and, for characters with [moves](moves.md), the wanted path (yellow) and the path of the recording (magenta), 9 movement since the last frame (colour = direction, full strength at 16 pixels), 10 what is left when the last frame is moved along: black where the movement is right, 11 cells of the light cache with the light they remember (dark red: none yet), 12 how often each cell was measured (blue: new, yellow: settled), 13 the light field, which lights fog, water and particles |


### Seeing

| Command | Options | |
|---|---|---|
| `look` | view, `--out`, `--ui`, `--reset`, `--frames` (32) | Picture of this moment, in `cache/dev/look.png`. The view stays active for `change`. `--reset` returns to the game camera. |
| `change` | | Waits until saved files have loaded and reports the last change: before, after and a map of the visible difference, its strength, places and probable cause, errors with line numbers, GPU time and memory before and after. The pictures are made when this command asks for them, and they show the moment of the change, also if the game has gone on |
| `describe` | view, `--budget` (500), `--around`, `--only`, `--full`, `--picture`, `--frames` (12) | The picture in words: what is visible, how large, where, how bright and what hides it. Then the surroundings. See [Seeing](seeing.md#skald-describe). |
| `inspect` | view, `--only`, `--radius` (60), `--hero`, `--reach`, `--seconds`, `--move`, `--picture`, `--accepted`, `--most` (20) | Finds mistakes, each with a number, its limit and a fix. See [Seeing](seeing.md#skald-inspect). |
| `variants KEY VALUES` | view, `--cols`, `--out` | Tries several values for one key and shows them on one labelled sheet, then restores the old value |
| `match PICTURE` | view, `--rounds` (3), `--fog` (true), `--keep`, `--out` | Proposes `[env]` values that give this view the mood of a reference picture, see [Exposure, colour, lens](picture.md#skald-match-like-this-picture) |
| `strip [TIMES]` | view, `--auto`, `--seconds` (1.5), `--count` (8), `--code`, `--versus`, `--move`, `--who`, `--cols` (4), `--keep`, `--out` | Photographs the next moments, such as `0.1,0.2,0.3`, on one sheet, then rewinds. `--code` runs first. `--keep` does not rewind. `--auto` or no times: picks the moments itself and adds a time line. See [Judging a movement](seeing.md#judging-a-movement). |

What comes back, beside `scene` and `time`:

| Command | Fields |
|---|---|
| `look` | `images`, `camera` with `pos`, `target`, `fov`, `gpu_ms`, `error`, `note` |
| `change` | `id`, `files`, `errors`, `ms`, `changed_percent`, `difference`, `gpu_ms` and `vram_mb` with `before` and `after`, `warnings`, `images`. `note` while the scripts stand still at a line: then there are no pictures yet. If nothing was saved: `{"id":0,"note":"No file has changed since the start"}` |
| `describe` | `sky_percent`, `camera`, `looking_at`, `visible`, `around`, `hidden`, `fade`, `left_out`: how many things did not fit into the budget. In 2D `background_percent` |
| `inspect` | `findings`, `count`, `accepted`, `checked` with how much was looked at, `not_listed`. `--only list` names the kinds of findings |
| `variants` | `images`, `key`, `restored`. Two columns up to four pictures, then three |
| `strip` | `images`, `times`, `moments`, and for a character `summary`: `way_m`, `speed_mean`, `speed_top`, share of time on each foot, `strikes_at` |

Further options, which the table above leaves out:

| | |
|---|---|
| `look --without LIST` | Draws without these [shortcuts](performance.md#shortcuts) of the renderer, or without `all`, to see whether one of them is to blame for a mistake in the picture |
| `look --only LIST` | Draws only these entities with everything below them, such as `--only well,bucket`. The ground stays, and lamps go on shining: of them only shadow and reflection are left. Without `--at` or `--cam` it frames the first of them. Afterwards everything is back |
| `describe --picture` | Also draws the picture it talks about, `cache/dev/describe.png` |
| `inspect --hero NAME` | The character the scene is about. Default: `hero`, `player` or whom the camera follows |
| `inspect --reach a,b` | Also report these things if the hero cannot walk there |
| `inspect --seconds N`, `--move x;y` | Let the game run that long and look for sliding feet, with this stick, then rewind |
| `inspect --accepted` | Also list what [`[[accept]]`](scene-format.md#accept-a-finding-that-is-meant-to-be) in the scene file allows |
| `inspect --picture` | A sheet with one small picture per finding, `cache/dev/inspect.png` |

```sh
skald look --at boss --side front --dist 1.5
skald describe --only visible --budget 300
skald inspect --only floats,z_fighting --radius 40
skald variants env.fog 0.004,0.01,0.02
skald strip --auto --code "world:find('hero'):play('slash')" --at hero
```

### Reading and changing

| Command | |
|---|---|
| `anim [WHAT] [NAME]` | How characters move and [why](moves.md#why-does-it-do-that): `list`, `explain NAME`, `graph NAME`, `slide NAME --seconds 3` |
| `net` | The [connection](networking.md#commands) of the running game: players, ping, loss, bytes, corrections |
| `sound` | What can be [heard](sound.md#hearing-by-looking): buses, loudness, voices, space, music. `--seconds 4` runs on and records a WAV file with a picture (without a window), `--output`, `--voices` (12), `--reset`, `--out` |
| `state` | Scene, time, pause, errors, frame rate, warnings, last `print` output |
| `query [FILTER]` | Named entities with place, animation and speed, plus camera, counts and store. An object below another one also has its `path`, `car/lamp`, and every command finds it by that. Filters by name, path, model or tag. |
| `eval CODE` | Runs Luau in the game and returns the result |
| `debug DO [WHAT]` | [Stops scripts](debugging.md) at a line or a mistake: `on`, `break FILE:LINE`, `where`, `vars`, `eval CODE`, `set NAME VALUE`, `over`, `into`, `out`, `go`, `off` |
| `set KEY [VALUE]` | Changes a value. Without a value, shows it. |
| `ai [WHAT] [NAME]` | What characters are doing and [why](ai.md#asking-why): `list`, `who NAME`, `show paths,senses`, `mesh` |
| `place WHAT` | Finds places for a model or an entity from relations: `--on`, `--against`, `--beside`, `--facing`, `--reachable`, `--near`. `--apply 1` writes the first into the scene file. See [Seeing](seeing.md#skald-place). |
| `settings [KEY] [VALUE]` | The [options of the player](settings.md): all, one page (`graphics`) or one (`graphics.water high`). `keys.dodge KeyC,Space` changes keys, `--reset` brings back defaults. |
| `story [FILTER]` | Facts, quests, bag, skills, codex, the running conversation and its answers. `--changed`: only facts that differ from their first value. See [Story](quests.md). |
| `save list`, `save show SLOT` | [Saved games](saving.md#commands), also `write`, `load`, `delete` |
| `sim WHAT [OF]` | The [simulation](simulation.md#commands): `state`, `ask "mean(people, mood)"`, `ask people "food < 0.2"`, `why ID`, `plan FILE`, `speed 10` |
| `perf` | Measures GPU time per pass. View options, `--frames` (90), `--memory`, `--parts` for [what a pass consists of and what each model adds](performance.md#what-a-pass-consists-of). See [Performance](performance.md#reading-skald-perf). `perf cpu`, `perf scripts` and `perf memory` show [processor](performance.md#processor) and memory, `perf cores` shows [which thread worked on what](performance.md#which-core-does-what), `perf budget [--write 1]` compares with the [limits of the scene](performance.md#limits-for-a-scene), `perf history` shows [earlier measurements](performance.md#history) and works without dev mode. `perf hitches [NR]` lists [frames that took too long](performance.md#stutters) and works without dev mode. |

More about some of them:

| Command | Arguments | Answer |
|---|---|---|
| `ai` | `list`, `why NAME`, `who NAME`, `squads`, `opinions NAME`, `load`, `show LIST` (`mesh`, `paths`, `senses`, `places`, `cover`, `off`), `mesh` | `ai why: 'x' has no mind. 'skald ai list' names everybody who has one` if nobody decides for it |
| `anim slide NAME` | `--seconds` (3) | `seconds`, `slid_cm`, `cm_per_second`, `worst_cm_per_second`, `worst_at`: how much standing feet slip |
| `eval CODE` | | `result`. An error in the code is an error of the command |
| `debug where` | | `on`, `stopped` with `file`, `line`, `why` and `text`, `stack`, `courses`, `notes`. Other commands that need the game to run are refused while a script is stopped |
| `match PICTURE` | | Values for exposure, contrast, saturation, `grade`, vignette and fog, with pictures before and after |
| `net` | | `server`, `online`, `me`, `players` with `name`, `ping`, `bot`, `watcher`, `figure`, and `numbers` |
| `perf` | `WHAT`: `cpu`, `cores`, `scripts`, `memory`, `savings`, `budget`, `history`, `stutters`, `frame`, `record`, `compare`, `hitches` | Milliseconds per pass or part. `--frames` is 90 for the card, 240 for the processor, 120 for `cores`, 900 for `scripts` |
| `perf savings` | `--without LIST`, `--of LIST` | What each [shortcut](performance.md#shortcuts) of the renderer saves in this view |
| `perf stutters`, `perf frame [NR]` | `--file RECORDING` | [Why the game stutters](performance.md#why-does-my-game-stutter), and everything that happened in one frame. With `--file` no game has to run |
| `perf record` | `--out FILE`, `--frames N` (120 to 600) | Keeps the last 600 frames in a file, or plays new ones first |
| `perf compare` | `--before RECORDING`, `--file RECORDING` | What became [faster or slower](performance.md#before-and-after) |
| `perf history`, `perf budget` | `--scene NAME`, `--write 1` | Earlier measurements, and the limits of `budget.toml`, written from what was measured if you like |
| `place WHAT` | `--on`, `--against`, `--beside NAME:SIDE`, `--facing`, `--reachable`, `--near`, `--far` (8 m), `--gap` (0.3 m), `--scale`, `--name`, `--count` (3, at most 12), `--apply N`, `--picture` | `proposals` with `pos`, `yaw`, `on`, `size`, `score`, `why`, and `written` after `--apply` |
| `save` | `list`, `show SLOT`, `write SLOT --name TEXT`, `load SLOT`, `delete SLOT` | `saves` and `folder`, or `head` and `store` of one, `saved`, `deleted` |
| `set` | | `key` and `value`, after a change `old`, `new` and `note` |
| `settings` | | All: `values`, [`from`](settings.md#checking), `changed_keys`, `card`, `language`, `scene`. One: `key`, `label`, `help`, `kind`, `value`, `from`, `default`, `default_from`, `range`, `step`, `allowed`, `blocked` |
| `sim` | `--of`, `--when`, `--count` (10) | |
| `state` | | `game`, `scene`, `time`, `paused`, `bot`, `error`, `file_error`, `components_off` (components that stopped with an error), `fps`, `gpu_ms`, `cpu_ms`, `resolution`, `output`, `warnings`, `log` (the last 12 lines of `print`), `last_change` |
| `story` | | `facts`, `quests`, `following`, `bag`, `skills`, `codex`, `conversation`, `visited` |

`error` is a script that failed, `file_error` a file that could not be loaded. While one of them is set, the game goes on in the last state that worked.

Keys for `set` and `variants`:

| Key | |
|---|---|
| `env.<value>` | [Environment](scene-format.md#env-light-weather-look), also deeper: `env.grade.temperature` |
| `sky.<key>`, `weather.state` | [Time of day and weather](weather.md), also `weather.wet`, `weather.puddles`, `weather.snow_depth` |
| `effect.<name>.<key>`, `effect.<name>.<emitter>.<key>` | [Effects](effects.md): `effect.torch.embers.rate`, `effect.torch.light.power` |
| `material.<name>.<path>` | For example `material.gold.a.rough`, with a [shader of the game](shaders.md) also `material.ice.values.melt` |
| `<entity>.shade.<value>` | The same for one thing: `block.shade.melt` |
| `canvas.<key>`, `layer.<name>.<key>` | In [2D scenes](2d.md#canvas): `canvas.look.bloom`, `canvas.ambient`, `layer.far.haze` |
| `<entity>.<value>` | `pos`, `yaw`, `scale`, `tint`, `glow`, `dirt`, `snow`, `visible`, `dissolve` |
| `quality.<value>` | `scale`, `gi`, `lod`, `fade`, `sharpen`, `weather`, `masses_ms`, only for trying out ([all of them](performance.md)). The player's [quality](settings.md#quality) is `skald settings graphics.preset low`. |
| `time.scale` | |
| `feature.<name>` | An [optional feature](graphics-cards.md#optional-features) of the graphics card, `true` or `false` |

Vectors and colours use semicolons: `1;0.8;0.5`. The fourth value of an entity's `tint` is its strength, which is 0 unless the scene sets it. With three values it stays as it is. In `variants`, commas separate the values: `1;0.8;0.5,1;1;1`. A value set this way lasts until the file it came from loads again, and a value of the scene until the scene does: then the files count, also if another file was saved. Write it into the file to keep it. `skald rewind` keeps it, and so does a recording. `time.scale`, `quality` and `feature` stand in no file of the scene and stay until you set them back. What `skald eval` did is played again after loading, like the input.

### Playing and time

| Command | |
|---|---|
| `press [KEYS]` | Holds actions and runs the game on. `--move x;y` (forward is `0;1`), `--turn x;y` in degrees per frame, `--pointer x;y` and `--wheel` for menus, `--frames` (6), `--after` frames without input (0) |
| `step` | Pauses and runs `--frames` (1) or `--seconds` further |
| `rewind [SECONDS]` | Back in time, 3 seconds by default |
| `restart [SCENE]` | Starts the scene again with an empty store. `--keep` keeps it. |
| `pause`, `resume` | |
| `bot NAME` | Lets a bot play, `off` stops it |
| `replay save FILE`, `replay load FILE` | [Recordings](testing.md#rewind-and-replay) |
| `quit` | Ends the dev mode |

`press` and `step` calculate at once instead of waiting for the clock: ten seconds of game time take only as long as the computer needs.

```sh
skald press attack --frames 6 --after 40      # one blow, and what comes of it
skald press --move "0;1" --frames 60          # one second forward
skald press sprint,jump --move "0;1" --frames 20
skald press menu_down --frames 2 --after 10   # in a menu
skald press --steering -90 --frames 60        # a steering wheel, a quarter turn to the left
```

`press`, `step`, `pause`, `resume`, `bot`, `rewind`, `restart` and `replay` answer with `scene`, `time`, `frames` and `paused`. `--pointer` counts in a picture that is 1080 lines high, whatever the size of the window.

`press` also has `keys`: what became of every key, and the reason if nobody took it, with the nearest thing that could have. `"use": "'lamp' took it"`, or `"use": "nobody took it: the nearest thing to use is 'bell', 3.4 m from 'hero', and it is used from at most 1.8 m"`. The reasons come from the [building blocks](building-blocks.md). A script that asks for a key itself shows up as `heard by scripts/start.luau:9`, and says more with [`input:answer`](scripting.md#cam-input-time).

Actions: `attack`, `heavy`, `dodge`, `jump`, `lock`, `use`, `heal`, `sprint`, `pause`, `skip`, `block`, `left`, `right`, `up`, `down`, `walk`, those for [menus](scripting.md#cam-input-time) and those from the game's [`input.toml`](settings.md#keys-inputtoml).

## Talking to the dev mode directly

`cache/dev.json` contains `port` and `token` while the dev mode runs. It listens on `127.0.0.1` only. A request is one line of JSON, and so is the answer:

```json
{"token": "…", "cmd": "look", "args": {"at": "boss", "side": "front"}}
```

The answer is `{"ok": …}` or `{"error": "…"}`.

## When something is wrong

| Message | What to do |
|---|---|
| `There is no game here. Create one with 'skald new mygame', …` | Go into the folder with `game.toml`, or name it with `--game` |
| `Which game? Here are: a, b. …` | Several games lie here. Go into the folder of one, or name it |
| `The dev mode is not running. Start it with 'skald dev' (window) or 'skald dev --headless'.` | A live command needs it. If it did run, it has ended: its last lines are in the terminal, or in `cache/dev/log.txt` if an agent started it |
| `A dev mode is already running for this project (process …). End it with 'skald quit'.` | Use the one that runs |
| `… is already open in the editor, in another window (process …). …` | The commands work against the editor too, no dev mode is needed |
| `x: --k needs a value` | In a shell a value with spaces, `;` or `*` needs quotes |
| `The files of the engine are missing: there is no shaders/ beside …` | The program was moved out of its folder. Move it back, or set `SKALD_HOME` |

Everything else, sorted by what one sees: [Troubleshooting](troubleshooting.md).

## Where things go

| Path | |
|---|---|
| `cache/dev/` | Pictures and reports of the dev mode |
| `cache/tests/`, `cache/compare/` | Failed bots and pictures |
| `cache/playtest/<game>/` | Report, recordings and pictures of the last `skald playtest` |
| `cache/hitches/`, `cache/crash/` | Frames that took [too long](performance.md#stutters), and [crashes](graphics-cards.md#after-a-crash) |
| `cache/saves/<game>/` | Saved games of the dev mode |
| `cache/editor/<game>/saves/` | Saved games from playing in the editor |
| `cache/calm/`, `cache/upscale/`, `cache/land/` | Pictures of `skald calm`, `skald upscale` and `skald land` |
| `cache/texts/` | Tables from `skald text export --csv` |
| `cache/recipes/` | Pictures and cost of the examples |
| `cache/cooked/`, `cache/shaders/` | Converted assets and shaders. Rebuilt when needed. |
| `cache/save-<game>.json` | Save file in dev mode |
| `%APPDATA%/<id>/save.json` | Save file in `play` and in finished games. `<id>` is the [`id` in `game.toml`](scene-format.md#gametoml), without one the name of the game folder. On Linux `$XDG_DATA_HOME/<id>/`, usually `~/.local/share/<id>/`. |
| `cache/settings-<game>.toml` | [Settings of the player](settings.md#where-the-players-settings-are) in dev mode. In `play` and in finished games they are in `%APPDATA%/<id>/settings.toml` |
| `%APPDATA%/<id>/pipelines.bin` | The driver's compiled pipelines in finished games |
