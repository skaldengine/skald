# Command line

One program does everything:

```sh
skald [--game GAME] [--validate] COMMAND
```

| Option | Default | Meaning |
|---|---|---|
| `--game GAME` | see below | The game: its folder, or its name. May stand before or after the command. |
| `--validate` | off | Vulkan validation layer. Slow, finds mistakes in the renderer, missing barriers included. With `SKALD_STEPS=1` in the environment every step runs strictly after the one before, and if the card stops working, the message names the step. Must stand before the command. |

## Which game

A game is a folder with a `game.toml`, anywhere on the disk. Inside this folder, and in every folder below it, no command needs `--game`. Everything Skald makes for the game stays in its folder, in `cache/` and `dist/`. Both can be deleted at any time, except that `cache/saves` holds the saved games of the dev mode.

From outside, `--game` takes the path: `skald --game path/to/mygame check`. If the current folder holds exactly one game, it is used without being named. With several games Skald asks which one and lists them.

**Several games that share something.** Put an empty file `skald.toml` into a folder and the games into `games/` or `examples/` below it. This folder is then a workspace: its games have one `cache/` together, and models, textures, sounds and motions in `cache/art/` belong to all of them. `skald new` creates new games in its `games/`, and `--game` takes a name from every folder below it.

**The engine.** Skald finds its own files (`shaders/`, `assets/`, `tools/` and so on) beside the program or in a folder above it, and never writes there. The environment variable `SKALD_HOME` names another folder.

## Commands that work on their own

### `skald new NAME`

Creates the folder `NAME` where you are, or `games/NAME` in a [workspace](#which-game): a small game that can be played at once, with scenes, scripts, a bot and reference views. `--kind` says which one: `story`, `thirdperson` (default), `firstperson`, `arena`, `platformer`, `platformer2d`, `metroidvania`, `topdown`, `topdown2d`, `rpg2d`, `racing`, `strategy`, `town`, `factory`, `wildlife`, `survival`, `tactics`, `football`, `cards`, `rhythm`, `puzzle` or `empty`, see [Which kind of game](kinds-of-games.md). All models, textures and sounds are generated into the folder, so nothing has to be downloaded. The name may contain a–z, digits, `_` and `-`. A folder that exists is not touched. At the end it prints the next commands, with the full path of the program if its folder is not on your `PATH`. `README.md` in the new game lists the keys, `AGENTS.md` has the most important commands for a coding agent, `.gitignore` leaves out what Skald makes.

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
| `--masks` | off | The vertex colours are [Skald masks](architecture.md#skraw-source-mesh), not a colour |
| `--calm` | off | Cut-out parts do not sway in the wind |
| `--no-motions` | off | Only the model, not its animations |
| `--watch` | off | Stay, and import again [whenever the file is saved](importing.md#on-every-save). Without `FILE` for everything that was ever imported |
| `--replace` | off | Take the place of [something from another file](importing.md#importing-again) that has the same name |
| `--motions` | off | Only the animations, not the model |

It writes `models/<name>.skraw`, the texture sets, sections in `materials.toml`, and for things that do not move [`prefabs/<name>.toml`](importing.md#ready-to-be-placed) with a collider. With `--scene` it writes `scenes/NAME.toml` and `scenes/NAME/<name>.toml` instead, and `clips/<name>.toml` if something moves. A second import replaces the model, the textures and the motions. In `materials.toml` it changes only what has changed in the file and keeps [what you have set yourself](importing.md#importing-again). To get a fresh section, delete it and import again.

**Skeletons.** A human skeleton is recognised by its bone names: Mixamo, Unreal, Rigify, Auto-Rig Pro, Biped, Daz, Character Creator, Synty and similar, also skeletons named after joints (`Knee` instead of `Shin`). A `.vrm` file says itself which bone is which, and also brings [its face](own-characters.md#vrm-figures) as `faces/<name>.toml`. If bones are not recognised, the import lists them: assign them in a TOML file, `fore_l = "MyElbowL"`, and pass it with `--bones FILE`. Feet that hang on the root for the controls of another program are put back on the shins. The skeleton is renamed to the [names Skald uses](scene-format.md#humanoid-skeleton), the feet are put on the ground, and `characters/<name>.toml` and `anims/<name>.toml` are created if they do not exist. The engine then animates it with its own clips. A skeleton with four or more feet on the ground, or two and a tail, is taken for an [animal](beasts.md). It is turned to the front, keeps its bone names and gets the same two files, with a clip for [each of its animations](beasts.md#an-animal-from-an-asset-pack). Check the printed roles. [Characters of your own](own-characters.md) goes through it step by step. Any other skeleton only works as a [bone chain](scene-format.md#free-body-creatures). At most 256 bones.

**Motions.** A file with a skeleton and animations brings both. `--motions`, a `.bvh` or `.vrma` file or a `.toml` recipe bring in only recorded animation, a folder with `--motions` those of all its files. The options `--library`, `--range`, `--loop`, `--bones` and `--credit` and the recipes are described under [Recorded motion](motion.md#import).

### `skald blender`

Writes the [add-on for Blender](importing.md#from-blender), `skald-blender.zip` or the file named with `-o`. Every save in Blender then brings the model into the game.

### `skald motions [NAME…]`

Lists the recorded motions that the game can use, with length, speed, foot contacts, size and origin. `run*` takes all that begin like this. `-o sheet.png` draws them as a sheet without a graphics card, `--range A,B` only a part. See [Recorded motion](motion.md#looking-at-motions).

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
| `--bench SECONDS` | | Measure that long, print the result as JSON, then quit: frame rate, 1 % and 0.1 % low, processor time per part, memory, time until the first picture, CPU and GPU time, render scale, time from input to picture, and the slowest frames with what they spent their time on. Use it with `--no-vsync`. |

### `skald dev`

The same options, plus `--headless`. Every saved file appears in the running game at once. While it runs, it accepts the [live commands](#live-commands) below.

With `--headless` there is no window. The engine starts paused, draws only when a command or a changed file asks for it, and keeps the resolution fixed. Only one dev mode can run per project.

| Key | |
|---|---|
| F1 | Overlay: off, frame rate, times per pass |
| F2 | Pause |
| F11 | Full screen |
| Esc | Release the mouse |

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
| `--cols`, `--shrink` | 4, 2 | Columns and reduction factor of the sheet |
| `--debug N` | 0 | [Debug view](#views) |
| `--quality` | `high` | [Quality](settings.md#quality), from `low` to `cinematic` |
| `--set KEY=VALUE` | – | An option of the player, for example `picture.motion_blur=50`. May be repeated. |
| `--scale` | from the quality | Internal resolution |
| `--memory` | off | List graphics memory |
| `--reference` | 0 | Average the light of this many frames instead of denoising it, see [Lights](lights.md#cost) |
| `-o`, `--out` | `cache/shot.png` | |

### `skald host`

A server without a window, graphics and sound. It prints one line of JSON per event and reads commands from its input. [Playing together](networking.md#commands) lists the options. With `--world FOLDER` its [world stays](worlds.md).

### `skald net sim|find|token|relay`, `skald directory`

Try the game with several players over a bad line in one process, look for open games, make tickets for players, run a [relay](networking.md#rooms) for rooms, and keep a list of open games, with `--web PORT` also as a page for browsers. On a rented computer the [server program](your-own-server.md#a-list-of-open-games) does both without Skald. See [Playing together](networking.md#commands).

### `skald edit`

Opens the [editor](editor.md) on the game chosen with `--game`: the running game in the middle, the panels around it. It writes the same files, and all commands of `skald dev` work against it. Outside of a game it begins with the [window for projects](editor.md#projects).

| Option | Default | |
|---|---|---|
| `--scene S` | the one opened last | |
| `--projects` | off | Begin with the window for projects, also inside of a game |
| `--mute` | off | No sound while playing |
| `--script FILE` | | No window: run the [steps](editor.md#without-hands) in this JSON file and exit with 1 if one fails |
| `--shot FILE` | | No window: picture of the whole editor at the end |
| `--size WxH`, `--scale N` | 1920x1080, 1 | Without a window: size of the picture and scale of the interface |

### `skald upscale`

Compares the [upscalers](upscaling.md#compare-for-yourself) on the same moving scene, with pictures and numbers. `--between` checks frame generation.

### `skald calm [PATH…]`

Measures how much the picture [flickers](calm.md) along the camera paths of `calm.toml`, and with `--without all` where it comes from.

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
| `--set KEY=VALUE` | – | An option of the player. May be repeated. |
| `--passes` | 3 | Draw each picture this many times. Smooths light and edges. |
| `--lod` | 1.4 | Permitted geometry error in pixels |
| `--debug N` | 0 | [Debug view](#views) |
| `--crf` | 14 | Quality of the video, smaller is better |
| `--bot NAME` | – | This bot from `bots/` plays while the film is rendered |
| `--eval LUAU` | – | Run code before the first frame. May be repeated. |
| `--output` | `stereo` | Sound for `stereo`, `headphones`, `5.1` or `7.1` |
| `--mute` | – | Film without sound |
| `-o`, `--out` | `cache/film.mp4` | `.mp4` and `.mkv` need `ffmpeg` on the `PATH`. Any other name is a folder for numbered PNG pictures. |

```sh
skald film --from 10 --to 20 -o cache/flight.mp4
```

### `skald material list|new|sheet`

Surfaces made from rules: brick, asphalt, rust, leather and more. `skald material new wall --like brick` writes textures and a material into the game, `list` names what there is, `sheet` draws them side by side. `new` leaves pictures of this name alone that it did not make, or that you have changed, unless you say `--replace`. See [Surfaces in stock](materials.md#surfaces-in-stock).

### `skald effect list|new`

Effects in stock: slashes, blows, spells, shields, explosions, fire, water and more. `skald effect list slash` finds them and says how many particles live at once and for how long, `skald effect new cold_cut --like slash_sword --color 0.1,0.3,1` writes one into the game in another color. `--size`, `--power`, `--seed`, `--sound` and `--replace` are explained in [Make your own from one](effects.md#make-your-own-from-one).

### `skald model list|new`

Models made from rules: barrel, fence, bridge, hut, tree and 65 more, with colliders and materials. `skald model new box --like crate --wear 0.7 --size 1.2,0.8,0.8` writes the model, a prefab and what it is made of into the game, `list` names what there is. See [Models in stock](models.md).

### `skald sound list|new`

Sounds and music made from rules: steps, blows, shots, doors, weather, animals, pieces with layers for calm and fight. `skald sound new door --like door_close` writes the files and their rules into the game, `list` names what there is. See [Sounds and music in stock](making-sounds.md). `skald sound` without these words asks the running dev mode [what can be heard](sound.md#hearing-by-looking).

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

### `skald check`

Checks all files and starts every scene. No graphics card needed. Gives hints about what is no error but often becomes one. `--all` names every missing model and texture set, not only the first five. See [Testing](testing.md#skald-check).

### `skald test [bot] [--jobs N]`

Runs the bots in `bots/`, `--jobs` limits how many at the same time. Compares what a step costs with [`budget.toml`](performance.md#limits-for-a-scene). No graphics card needed. See [Bots](testing.md#bots).

### `skald balance [plan]`

Bots fight each other with the weapons of the game and count who wins with what. The plans are in `balance/`. `--weapon smg.damage=19,20,21` tries values without touching a file, `--table` only calculates from the files. No graphics card needed. See [Balance](matches.md#balance).

### `skald playtest [--runs N]`

Players of five styles play the game. Reports crashes, holes, dead ends, unreachable goals, hits from outside the picture and more, each with a replay and a picture. Fails if one of them is serious. See [Playtest](playtest.md).

### `skald doctor [--report]`

Says what this computer can do and what it lacks. With `--report` it renders the fixed views of the game and writes everything into one HTML file for somebody who looks for a mistake on a card they do not own. Nothing is sent. See [Graphics cards and reports](graphics-cards.md).

### `skald compare [name] [--accept]`

Compares fixed views with stored pictures. See [Comparing pictures](testing.md#comparing-pictures).

### `skald car`

`skald car list` names the cars of the game and the presets. `skald car test NAME [--chart out.png]` drives one over a test field in about a second: acceleration, top speed, braking distance, cornering, roll and balance. `notes` in the answer says what limits it and what is missing. `skald car compare A B …` puts several side by side. See [Cars](cars.md#measuring-a-car).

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
```
### `skald sim`

Runs the [simulation](simulation.md#commands) of a game without graphics: `run` prints numbers over time, `balance` tries values and says when an economy tips over, `bench` and `rules` measure. `ask`, `why` and `plan` ask the running dev mode, `bake` turns a character into still poses for crowds.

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

### `skald build`

Runs `check`, builds the engine without its dev tools and puts the finished game into `dist/<title>/`: the program and a few pack files. See [Shipping a game](shipping.md).

| Option | Default | |
|---|---|---|
| `--out DIR` | `dist/<title>` | Output folder |
| `--split WAY` | `[build]` in `game.toml`, else `scenes` | `none`, `scenes`, `kinds`, `single` or `loose`, see [Ways to split](shipping.md#ways-to-split) |
| `--max-size SIZE` | `[build]` in `game.toml`, else `none` | No pack file gets larger, for example `1900MB` |
| `--textures PIXELS` | `[build]` in `game.toml`, else 0 | Longest edge of the textures in the finished game, 0 leaves them alone, see [A smaller game](shipping.md#a-smaller-game) |
| `--patch DIR` | – | Write only what changed since the finished game in this folder, see [Updates](shipping.md#updates) |
| `--server [SYSTEM]` | off | Only a [server](shipping.md#a-server-by-itself) without picture and sound, into `dist/<title> Server`: `here`, `linux`, `linux-arm`, `windows`. Without SYSTEM for this one |
| `--program FILE` | – | With `--server`: this server program instead of the one in `player/` |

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

### `skald package list|new|add|check`

[Packages](packages.md): folders that several games use. `skald package new NAME` creates `packages/NAME` with a part, a prefab, an example scene and a bot, in the game, or in a [workspace](#which-game) for all its games. `skald package add NAME` writes the present version into `game.toml`. `skald package check NAME` puts the package into a game of its own under `cache/package/`, checks its example scenes and lets its bots play them.

### `skald text export|import|check|ids`

Texts for translators, see [Texts](texts.md#translating).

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

### `skald lips NAME`

Shows which sounds were recognised in `speech/<name>`, and when.

### `skald docs [topic or words]`

Prints this documentation, which is part of the program. `skald docs topics` lists the topics: the pages by name, such as `scene-format`, and `commands` for all live commands. Anything else is a search: `skald docs fog density` shows the lines that contain both words. Without a topic it prints [Getting started](getting-started.md).

### `skald recipe [name]`

Examples of the engine's features: what is special in their files, and where the whole files are. Without a name it lists them. This works everywhere, no game is needed. In the repository of Skald the examples also run, and `--measure` takes their pictures and times on this computer. The list ends with [shaders to take along](first-shader.md#ready-to-take-along): `skald recipe hologram --save` writes one into the game. See [`skald recipe`](seeing.md#skald-recipe).

### `skald example`

Lists the [demo games](demos.md), how large they are and where to get them. They are not part of the engine.

### `skald mcp`

Offers all commands to an agent over the Model Context Protocol. See [MCP server](agents.md#mcp-server).

## Live commands

These talk to a running `skald dev`. If none is running, they fail and say so. The answer is JSON, with one line per entry. The exit code is 1 if the command failed or the answer contains errors.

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
| `--at NAME` | Frame this entity: a name, a model, or `model#number` as `describe` and `inspect` print it. `NAME:bone` frames the area around a bone, such as `held:head`. |
| `--side` | `drei` (oblique, default), `front`, `back`, `left`, `right`, `top` or an angle in degrees |
| `--dist` | Distance as a multiple of the size, default 1 |
| `--cam x,y,z`, `--target x,y,z` | A free camera |
| `--fov` | Field of view, 32 with `--at` |
| `--debug` | 1 colour, 2 normals, 3 roughness/metal/snow as red/green/blue, 4 light that arrives, without the colour of the surface, 5 occlusion, 6 distance, 7 clusters, 8 skeletons with standing feet (green rings) and, for characters with [moves](moves.md), the wanted path (yellow) and the path of the recording (magenta), 9 movement since the last frame (colour = direction, full strength at 16 pixels), 10 what is left when the last frame is moved along: black where the movement is right, 11 cells of the light cache with the light they remember (dark red: none yet), 12 how often each cell was measured (blue: new, yellow: settled), 13 the light field, which lights fog, water and particles |

### Seeing

| Command | Options | |
|---|---|---|
| `look` | view, `--out`, `--ui`, `--reset`, `--frames` (32) | Picture of this moment, in `cache/dev/look.png`. The view stays active for `change`. `--reset` returns to the game camera. |
| `change` | | Waits until saved files have loaded and reports the last change: before, after and a map of the visible difference, its strength, places and probable cause, errors with line numbers, GPU time and memory before and after |
| `describe` | view, `--budget` (500), `--around`, `--only`, `--full`, `--picture`, `--frames` (12) | The picture in words: what is visible, how large, where, how bright and what hides it. Then the surroundings. See [Seeing](seeing.md#skald-describe). |
| `inspect` | view, `--only`, `--radius` (60), `--hero`, `--reach`, `--seconds`, `--move`, `--picture`, `--accepted`, `--most` (20) | Finds mistakes, each with a number, its limit and a fix. See [Seeing](seeing.md#skald-inspect). |
| `variants KEY VALUES` | view, `--cols`, `--out` | Tries several values for one key and shows them on one labelled sheet, then restores the old value |
| `match PICTURE` | view, `--rounds` (3), `--fog` (true), `--keep`, `--out` | Proposes `[env]` values that give this view the mood of a reference picture, see [Exposure, colour, lens](picture.md#skald-match-like-this-picture) |
| `strip [TIMES]` | view, `--auto`, `--seconds` (1.5), `--count` (8), `--code`, `--versus`, `--move`, `--who`, `--cols` (4), `--keep`, `--out` | Photographs the next moments, such as `0.1,0.2,0.3`, on one sheet, then rewinds. `--code` runs first. `--keep` does not rewind. `--auto` or no times: picks the moments itself and adds a time line. See [Judging a movement](seeing.md#judging-a-movement). |

### Reading and changing

| Command | |
|---|---|
| `anim [WHAT] [NAME]` | How characters move and [why](moves.md#why-does-it-do-that): `list`, `explain NAME`, `graph NAME`, `slide NAME --seconds 3` |
| `net` | The [connection](networking.md#commands) of the running game: players, ping, loss, bytes, corrections |
| `sound` | What can be [heard](sound.md#hearing-by-looking): buses, loudness, voices, space, music. `--seconds 4` runs on and records a WAV file with a picture (without a window), `--output`, `--voices` (12), `--reset`, `--out` |
| `state` | Scene, time, pause, errors, frame rate, warnings, last `print` output |
| `query [FILTER]` | Named entities with place, animation and speed, plus camera, counts and store. Filters by name, model or tag. |
| `eval CODE` | Runs Luau in the game and returns the result |
| `set KEY [VALUE]` | Changes a value. Without a value, shows it. |
| `ai [WHAT] [NAME]` | What characters are doing and [why](ai.md#asking-why): `list`, `who NAME`, `show paths,senses`, `mesh` |
| `place WHAT` | Finds places for a model or an entity from relations: `--on`, `--against`, `--beside`, `--facing`, `--reachable`, `--near`. `--apply 1` writes the first into the scene file. See [Seeing](seeing.md#skald-place). |
| `settings [KEY] [VALUE]` | The [options of the player](settings.md): all, one page (`graphics`) or one (`graphics.water high`). `keys.dodge KeyC,Space` changes keys, `--reset` brings back defaults. |
| `story [FILTER]` | Facts, quests, bag, skills, codex, the running conversation and its answers. `--changed`: only facts that differ from their first value. See [Story](quests.md). |
| `save list`, `save show SLOT` | [Saved games](saving.md#commands), also `write`, `load`, `delete` |
| `sim WHAT [OF]` | The [simulation](simulation.md#commands): `state`, `ask "mean(people, mood)"`, `ask people "food < 0.2"`, `why ID`, `plan FILE`, `speed 10` |
| `perf` | Measures GPU time per pass. View options, `--frames` (90), `--memory`. See [Performance](performance.md#reading-skald-perf). `perf cpu`, `perf scripts` and `perf memory` show [processor](performance.md#processor) and memory, `perf cores` shows [which thread worked on what](performance.md#which-core-does-what), `perf budget [--write 1]` compares with the [limits of the scene](performance.md#limits-for-a-scene), `perf history` shows [earlier measurements](performance.md#history) and works without dev mode. `perf hitches [NR]` lists [frames that took too long](performance.md#stutters) and works without dev mode. |

Keys for `set` and `variants`:

| Key | |
|---|---|
| `env.<value>` | [Environment](scene-format.md#env-light-weather-look), also deeper: `env.grade.temperature` |
| `sky.<key>`, `weather.state` | [Time of day and weather](weather.md), also `weather.wet`, `weather.puddles`, `weather.snow_depth` |
| `effect.<name>.<key>`, `effect.<name>.<emitter>.<key>` | [Effects](effects.md): `effect.torch.embers.rate`, `effect.torch.light.power` |
| `material.<name>.<path>` | For example `material.gold.a.rough`, with a [shader of the game](shaders.md) also `material.ice.values.melt` |
| `<entity>.shade.<value>` | The same for one thing: `block.shade.melt` |
| `canvas.<key>`, `layer.<name>.<key>` | In [2D scenes](2d.md#canvas): `canvas.look.bloom`, `canvas.ambient`, `layer.far.haze` |
| `<entity>.<value>` | `pos`, `yaw`, `scale`, `tint`, `glow`, `snow`, `visible`, `dissolve` |
| `quality.<value>` | `scale`, `gi`, `lod`, `fade`, `sharpen`, `weather`, `masses_ms`, only for trying out ([all of them](performance.md)). The player's [quality](settings.md#quality) is `skald settings graphics.preset low`. |
| `time.scale` | |
| `feature.<name>` | An [optional feature](graphics-cards.md#optional-features) of the graphics card, `true` or `false` |

Vectors and colours use semicolons: `1;0.8;0.5`. The fourth value of an entity's `tint` is its strength, which is 0 unless the scene sets it. With three values it stays as it is. In `variants`, commas separate the values: `1;0.8;0.5,1;1;1`. A value set this way lasts until the file it came from loads again. Write it into the file to keep it.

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

Actions: `attack`, `heavy`, `dodge`, `jump`, `lock`, `use`, `heal`, `sprint`, `pause`, `skip`, `block`, `left`, `right`, `up`, `down`, `walk`, those for [menus](scripting.md#cam-input-time) and those from the game's [`input.toml`](settings.md#keys-inputtoml).

## Talking to the dev mode directly

`cache/dev.json` contains `port` and `token` while the dev mode runs. It listens on `127.0.0.1` only. A request is one line of JSON, and so is the answer:

```json
{"token": "…", "cmd": "look", "args": {"at": "boss", "side": "front"}}
```

The answer is `{"ok": …}` or `{"error": "…"}`.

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
| `%APPDATA%/<id>/spielstand.json` | Save file in `play` and in finished games. `<id>` is the [`id` in `game.toml`](scene-format.md#gametoml), without one the name of the game folder. On Linux `$XDG_DATA_HOME/<id>/`, usually `~/.local/share/<id>/`. |
| `cache/settings-<game>.toml` | [Settings of the player](settings.md#where-the-players-settings-are) in dev mode. In `play` and in finished games they are in `%APPDATA%/<id>/settings.toml` |
| `%APPDATA%/<id>/pipelines.bin` | The driver's compiled pipelines in finished games |
