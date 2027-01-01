# Shipping a game

How a folder of text files becomes a program that somebody else can start, without Skald, without your sources and without anything to install. While you develop you need none of this: `skald play` starts the same game from its files. Build early once anyway, because a finished game shows what a player sees and what is still missing, long before the day it matters.

```sh
skald build
skald pack check "dist/My Game"
```

In the [editor](editor.md#building-the-finished-game), *File* › *Build the game* does the same.

`skald build` runs `check`, takes the player, which is the engine without its dev tools, and puts everything the game uses into `dist/<title>/`. The folder `art/` of a game, for scripts and files its models are made from, stays out. The assets are cooked in the process. That needs no graphics card, and the finished game has the shaders for every card, whichever is in your computer. The player comes with the engine. Only who has [built Skald from its sources](getting-started.md#build-from-source) needs Cargo here: then the player is compiled too, so that it contains the changes to the engine. `skald pack check` then reads the finished folder completely, as a last test before it goes out.

All `.toml` and `.luau` files of the game folder come along, subfolders included, except `bots/` and `pictures/`. `pictures.toml` is there so that players can write a [report](graphics-cards.md#a-report-from-somebody-elses-computer) with `--report`. Of the models, textures and skies only those that a scene, a character or `preload` names. If the game [loads scene by scene](scene-format.md#gametoml), the textures of a material that no model wears and no other file of the game names stay out too. Recordings in `speech/` come along with their finished lip movements.

## The first build, step by step

1. Give the game its title in `game.toml`. It becomes the name of the folder and of the program: `title = "My Game"`. Characters that Windows does not allow in a file name become spaces.
2. Run `skald check` until it has nothing to say. `skald build` starts with the same check and stops at the first list of errors.
3. Close a copy of the finished game if one is running, then build.
4. Read the last lines of the output. They name the folder, the largest files and what the space went to.
5. Run `skald pack check` on the folder.
6. Start the program in the folder. Then copy the folder to another place or another computer and start it there.

```console
$ skald build
Checked (4 s).
612 files ready (38 s). Writing …
Done in 52 s: dist/My Game (0.41 GB, 3 files)
     322 MB  base.skp
      86 MB  My Game.exe
       0 MB  skald.pack
Inside: textures 251.3 MB, models 44.8 MB, sounds 21.0 MB, …
```

The numbers only show the form. The first build of a game takes longest, because every texture and model that was not on screen yet is prepared then. The result stays in `cache/cooked`, later builds reuse it.

### A `game.toml` that is ready to go out

```toml
title = "The Quiet Mill"
start = "yard"
version = "1.0.0"
load = "scene"                 # only what a scene needs, see "A smaller game"
languages = ["en", "de"]

[save]
version = 1                    # raise it when old saves need a conversion

[build]
icon = "icon.png"              # square, at least 256 × 256
split = "scenes"
max_size = "1900MB"
textures = 2048
leave_out = ["probe"]          # the scene for trying things out
```

`[save]` is explained in [saving](saving.md#a-new-version-of-the-game), `languages` in [texts](texts.md), all other keys of `game.toml` in the [scene format](scene-format.md#gametoml).

### Before it goes out

- `skald test` and `skald compare` pass, see [testing](testing.md). `skald playtest` finds places where people get stuck, see [playtest](playtest.md).
- The finished game was started once without `pipelines.bin`, as [a player sees it](#the-first-start-on-another-computer).
- It was tried with less graphics memory: `SKALD_VRAM=6000`, see [graphics cards](graphics-cards.md#try-your-game-on-a-smaller-card).
- All texts exist in every language: `skald text check`.
- `version` is raised and the [licences](#licence-and-credits) lie in the folder.
- You kept a copy of the finished folder. [Patches](#updates) are made against it.

## What comes along and what does not

| In the game folder | In the finished game |
|---|---|
| `.toml`, `.luau`, `.talk`, `.cube`, `.slang` | Yes, in every subfolder |
| `ui/`, `sprites/`, `tiles/`, `maps/` | Their pictures and tables too |
| `voice/` | The recordings (`.ogg`, `.wav`) |
| `lands/` | Heights and pictures too. Of each landscape the computed raster comes along, so no player waits for its erosion |
| `models/`, `textures/`, skies | Prepared for the graphics card, and only what is used |
| `packages/` | The packages the game uses, without their example scenes |
| `bots/`, `pictures/`, `imports.toml`, `assets.toml`, `art/` | No |
| Scenes named in `leave_out` | No. Their scripts yes |
| Notes, `.blend` files, `README.md` | No |

The texts are packed, not encrypted: `skald pack list` shows the names of your files to anybody who has Skald. Keep passwords and keys out of the game folder.

## What the folder contains

| File | |
|---|---|
| `My Game.exe` | The program |
| `base.skp`, `scene-….skp`, … | [Pack files](#pack-files) with everything else |
| `skald.pack` | A small text file: which game to start and which pack files belong to it |

The folder can be copied anywhere. The program reads only its own folder and writes nothing into it, except a report that somebody asks for. The saved games (`saves/`), the driver's pipeline cache, notes about [crashes](graphics-cards.md#after-a-crash) and pieces of [navigation meshes](ai.md) that this processor rounds differently (`cache/`) are in `%APPDATA%/<id>/`, on Linux in `~/.local/share/<id>/`. `<id>` is the [`id` in `game.toml`](scene-format.md#gametoml), or the name of the game folder if there is none. If you begin a new game with a copy of an old one, give it another `id`, otherwise both write into the same folder.

A game that people [play together](networking.md) can be its own server: `"My Game.exe" --server --scene arena` needs no window and no graphics card. `--join`, `--host` and the other arguments are listed with `--help`. An argument it does not know ends the program with a sentence that names those it does.

For a rented computer there is a [smaller package](#a-server-by-itself).

[XeSS and DLSS](upscaling.md#xess-and-dlss) do not come along by themselves.

If a pack file is missing, damaged or comes from another build, the game says so and names the file.

## The first start on another computer

A shader reaches the player half finished: `skald build` translates it into SPIR-V, which every card understands, and the driver of the card makes its own program from that. No other computer can do this step in advance, because the result fits only one card and one version of its driver. It costs up to several seconds for the largest shaders, so it must not happen while somebody plays.

Therefore a finished game does what it needs behind the progress bar of its first start: for 3D and for 2D, if it has scenes of both kinds, for landscapes, distant trees, water, glass, hair, decals and layered materials, if any scene or material has them, and for [its own shaders](shaders.md). What a game does not have costs nothing. The light for lower quality levels follows while the game already runs, still in the menu if that is flat, on two threads that leave the way to everything else; until it is there, a level chosen in the menu uses the full light. After that come the smaller programs that hold only the shaders of one scene, for all other scenes, one after the other and with the lowest priority, as long as the menu or the first scene is shown. Until a scene has its own, the large one draws it. Nothing has to be set for that.

**A game that begins with a flat menu shows it after a few seconds**, also at its first start. What its 3D scenes need is prepared behind the menu, on at most four threads, never more than half of the cores, and with the lowest priority, so the menu stays smooth. On a card that traces rays, one more thread waits for the driver, which has to prepare itself for them once (35 seconds on an Intel Arc A750). The models of the game are loaded after that, still behind the menu. Who chooses a 3D scene before that is done sees the loading screen again, with a bar, the minutes that are left, and now all cores at work. So give a 3D game a start scene with a [`[canvas]`](2d.md) and let the 3D begin with the first choice of the player. A game that begins in 3D has to wait for everything first, but asks for its programs while the driver prepares itself.

The bar of a scene stays until every program is there that the scene needs for its first picture. What only makes it faster comes while the scene is already shown.

The [loading screen](ui.md#the-loading-screen) tells the player that only the first start takes this long. The result is kept in `pipelines.bin` in the folder of the player, and the next start reads it. Every program is written into it as soon as the driver is done with it, short ones together about once a second, in a game as well as with `skald play`, `skald film` and `skald shot`. Who closes the game too early goes on from there at the next start: the game ends at once, and only the programs that were just being made begin anew. After an update of the driver, or of the game if its shaders changed, the driver does its part once more.

To see what a player sees at the first start, set the environment variable `SKALD_COLD` to `1` and start the finished game. It then reads and writes no `pipelines.bin`, and every shader carries a number that exists only in this run. So the store that every driver keeps for itself does not know it either, and nothing on your computer has to be emptied. The log names every pipeline that takes the driver longer than a second:

```powershell
$env:SKALD_COLD = "1"
& "./dist/My Game/My Game.exe"
```

If a program is missing in spite of that, the picture stops until the driver is done, and the log says so: `The picture waited 11.9 s for resolve_marked, which came with decals`. Then something appeared that no scene and no material had announced, or the log names a scene further up that could not be read.

`SKALD_COLD=own_resolve,water` does it only for shader files whose name begins like this. It works in `skald shot` and `skald dev` as well.

If the first start takes too long, it is nearly always one of your own shaders for materials, see [How it works, and its limits](shaders.md#how-it-works-and-its-limits). A game with a dozen of them went from 170 to 21 seconds on an Intel Arc A750 without looking different: its eleven variants of one shader became one shader with a number, and its noise in three dimensions a picture that a `[[screen]]` draws once.

## A server by itself

```sh
skald build --server              # for the system you are on
skald build --server linux        # for a rented computer, also from Windows
```

This makes `dist/My Game Server/`: a small program that can only be a server, and the game beside it. It opens no window and looks for no graphics card or sound device. For Linux it also contains a service, a container and a script for backups: [A server of your own](your-own-server.md) goes through all of it step by step. The game needs a [`net.toml`](networking.md).

A server computes the whole world, so everything one bumps into, walks on or waits for is there: scripts, scenes, movements, landscapes, navigation meshes, the fonts and pictures of the user interface that scripts measure. Shaders, textures, skies, smoke and sounds stay out. Of every model only the triangles that become an obstacle come along, and of a recording only how long it lasts. The build needs no graphics card either.

```sh
"./My Game Server" --scene arena --players 16 --keep standings.json      # on Linux it is ./server
"./My Game Server" --world worlds/home
"./My Game Server" --room --relay relay.example.org
"./My Game Server" --settings server.toml                                # the same words, in a file
```

`--help` lists the arguments. It prints one line of JSON per event and reads commands from its input, as [`skald host`](networking.md#commands) does. If it cannot start, it says why and ends with exit code 1. With `--world` it keeps [its world and everybody in it](worlds.md).

- Build it from the same files as the game. Players with other files cannot come in, so a new version of the game needs a new server.
- Everything is in one `base.skp`. `--split` chooses another [way](#ways-to-split), the one in `game.toml` counts only for the game.
- `--patch` does not work for it: copy the new folder over the old one while the server is not running.
- `SYSTEM` is `linux`, `linux-arm`, `windows`, or `here`, which is the default. The programs for other systems are in `player/` of Skald or on its download page. If one is missing, the message says which file and where it goes. `--program FILE` takes one from anywhere.
- With `--split single` everything is in one file, without the service and the scripts.
- The same program is also a [relay and a list of open games](your-own-server.md#a-list-of-open-games).

## Linux

`skald build` makes the game for the system it runs on, only a [server](#a-server-by-itself) also for others. For a Linux version, run `skald build` on Linux with the same game. Nobody has done that with a graphics card yet, tell us how it went.

| | |
|---|---|
| Start | The program is called like the game, without an ending: `"./My Game"`. It has to stay executable: `tar` and `zip` on Linux keep that, a zip file packed on Windows does not. Then `chmod +x "My Game"` helps. |
| Needs | `libvulkan.so.1` and a Vulkan driver, `libasound.so.2`, `libudev.so.1`, for the window `libwayland-client.so.0`, or on X11 `libX11.so.6`, `libX11-xcb.so.1`, `libXcursor.so.1`, `libXi.so.6` and `libxkbcommon-x11.so.0`. Every usual desktop has them. A [server by itself](#a-server-by-itself) needs none of them. |
| Age of the system | The program runs on systems whose glibc is as new as that of the computer that built the engine, or newer. For players with older systems, pack the engine on an old one, such as Ubuntu 22.04. |
| Icon | A program for Linux contains none. Launchers take it from a `.desktop` file that you put beside it or that the store writes. For the icon of the open window, call the file like the program, `My Game.desktop`, and write `StartupWMClass=My Game` into it. |
| Full screen | On Wayland no program may change the mode of the screen: *Exclusive* does the same as *Borderless* there. |
| Names of keys | A program learns what is written on a key only when somebody presses it. Until then menus and hints show the American label. |
| Messages | If the game cannot start and there is no terminal, it shows the reason with `zenity`, `kdialog` or `xmessage`, whichever is there. |
| Names | Linux tells `Chair.glb` from `chair.glb`, Windows does not. `skald check` on Linux finds names that are written differently. |

There is no version for [macOS](limitations.md#hardware).

## Licence and credits

Skald is under the [Apache License 2.0](../../LICENSE). Your game belongs to you: you can sell it and keep its source closed. The finished game contains a part of the engine, and with it work of others, such as the shaders of FSR 3.1 by AMD (MIT). Their licences ask that their text comes along: copy `LICENSE` and the folder `licences/` of the engine into the folder of the finished game. If you have built Skald from its sources, `python scripts/pack_engine.py` makes both. A page of `skald build --web` brings its texts along by itself, see [the finished page](browser.md#the-finished-page).

We would be glad to find "Made with Skald" in the credits of your game. This is a request, not a condition. A game from `skald new` shows the line in its pause menu, from `scripts/start.luau`.

## Name, version and icon

```toml
title = "The Quiet Mill"
version = "1.4.2"

[build]
icon = "icon.png"
```

Explorer and Task Manager show the title of the game as the name of the program, and the version in its properties. Windows compares versions by up to four numbers, which are read from the front: `"1.4.2-beta"` counts as 1.4.2.0. The icon is Skald's, unless the game names a square picture of its own folder, at least 256×256 pixels. All of it is written into the finished file, nothing is compiled for it. Raise `version` with every release: it also stands [in saves](saving.md#slots), and players can read it to you from the [settings](settings.md#skaldmenu).

The messages of the icon say what does not fit: `[build] icon: icon.png has 200×128 pixels, it has to be square and at least 256×256`. Skald makes the eight sizes Windows asks for, from 16 to 256 pixels, out of the one picture.

## Ways to split

In `game.toml`:

```toml
[build]
split = "scenes"
max_size = "1900MB"
```

| Key of `[build]` | Default | Meaning |
|---|---|---|
| `split` | `"scenes"` | `"scenes"`, `"kinds"`, `"none"`, `"single"` or `"loose"`, see below |
| `max_size` | `"none"` | No pack file gets larger, for example 1900MB |
| `icon` | – | Square picture in the game folder |
| `textures` | 0 | Longest edge of the textures in the finished game in pixels, for example 2048. 0 leaves them as they are. See [A smaller game](#a-smaller-game) |
| `leave_out` | `[]` | Scenes that do not come along, for example `["probe", "gallery"]` |
| `web` | – | Table for the page of a game [in the browser](browser.md) |

These can also be chosen for a single build: `skald build --split scenes --max-size 1900MB --textures 2048`. Arguments win over the file.

| `split` | Files |
|---|---|
| `"scenes"` | The default. `base.skp` holds what the start scene needs and what several scenes share. Every other scene gets a `scene-<name>.skp` with what only it needs, `scene-regions+north.skp` for one in a folder. A new scene is then mostly a new file. |
| `"kinds"` | `textures.skp`, `models.skp`, `sounds.skp` and `base.skp` for the rest |
| `"none"` | One `base.skp` |
| `"single"` | No pack files: everything is inside the program. Only up to 4 GB, because Windows starts nothing larger. Virus scanners may read the whole file before every start, so it suits small games. Signing the program afterwards does not work, because a signature takes the place where the program looks for its pack. |
| `"loose"` | No pack files: about as many separate files as the game has assets |

All pack files have to be there, whatever scene is played.

`max_size` limits every pack file, for places that do not take large files: a GitHub release allows 2 GB, a FAT32 stick 4 GB. What does not fit continues in `base.2.skp`, `base.3.skp` and so on. Units are `MB`, `GB`, `MiB` and `GiB`. `none` lifts the limit.

## A smaller game

At the end, `skald build` prints what the space went to, for example `Inside: textures 2525.1 MB, models 1023.7 MB, sounds 42.0 MB`. `skald pack list` shows the same as `kinds`, and every single file. Textures are nearly always the largest part, and no packer makes them smaller: they are already in the format of the graphics card, which looks like noise to it. What helps:

| | |
|---|---|
| `textures = 2048` | Cuts every texture of a material that is larger. A texture with 4096 pixels takes about 60 MB, one with 2048 about 15. Where a picture covers 2 m of wall, 2048 pixels are one per millimetre: the engine fetches more only when the camera is less than about a metre away. Your own files stay as they are, and nothing changes while you develop. Look at the closest views of the finished game before you decide. Skies, pictures of the interface and lamps are not cut. |
| `leave_out = ["probe"]` | Scenes for trying things out, with every model and texture that only they need. The script of such a scene still comes along, because another scene may use it. `world:load("probe")` is an error in the finished game. |
| `load = "scene"` | Then unused materials stay at home, see above. With `"all"` they come along, because a script may put the name of a material together. |
| Fewer materials | Two walls can share a texture and differ in their `tint` and roughness. |

The same content under two names is stored once.

## Updates

The same game files always give the same pack files, byte for byte. Players only need the files that changed, and `skald.pack`.

If even that is too much, let Skald write only the difference to what the players have:

```sh
skald build --patch "old/My Game"
```

This creates `dist/My Game patch1/` with `patch1.skp`, and with the program if that changed too. Copy the contents into the folder of the game. The next patch against that folder is `patch2.skp`.

At the start, a game reads the packs that `skald.pack` lists, then every `patch*.skp` in its folder, lower numbers first. Later files win.

### Example: from 1.0 to 1.1

You have published version 1.0 and kept its folder as `releases/1.0/My Game`. Now a script and one texture changed.

```sh
skald build --patch "releases/1.0/My Game"
```

```console
Checked (4 s).
612 files ready (6 s). Writing …
2 files changed, 0 removed, program unchanged
Done in 11 s: dist/My Game patch1 (0.02 GB, 1 files)
```

1. Copy `patch1.skp` into a copy of the 1.0 folder and play it.
2. Give the players the same file. It goes beside the other `.skp` files, nothing has to be deleted.
3. For 1.2, run `--patch` against the folder that already contains `patch1.skp`. The result is `patch2.skp`.
4. A player who starts new gets the whole folder. After many patches, publish a complete build again: patches only add files, and what they replace still takes space in the old ones.

Old saves stay valid as long as `version` under `[save]` does. How to convert them is in [a new version of the game](saving.md#a-new-version-of-the-game).

A patch needs a build with pack files. With `--split loose` the message is `… consists of loose files. A patch needs a game with pack files.`, there you copy the changed files themselves.

## Pack files

| Command | |
|---|---|
| `skald pack list FILE` | What a pack file holds, with the size of each file and the space it takes, as JSON |
| `skald pack check FOLDER` | Reads the finished game completely and lists damaged and missing files. Also reports every file that contains the path of your user folder, even inside compressed assets. Exit code 1 if there is something to report. |

A pack holds each file in blocks of 256 KB. Every block has a checksum and is compressed on its own with zstd, so that the engine can read any part of a file without the rest. Two files with the same content in one pack share their blocks: their entries have the same offset. Files that would shrink by less than 5 % are stored as they are. Cooked models and textures usually are, because they are compressed already.

| Part | |
|---|---|
| Header, 32 bytes | `SKALDPK1`, then offset, length and checksum of the index as `u64`, little endian |
| Blocks | Of all files, one after another |
| Index | JSON compressed with zstd: block size, then for each file its path, size, hash, offset, and the stored length and checksum of every block |

A block that is stored as long as its content is not compressed. Checksums are XXH3 with 64 bits, the hash of a file XXH3 with 128 bits. A file that continues in the next pack has an entry in both, `at` says where its part begins. `gone` marks a file that a patch removes.

The answer of `skald pack list "dist/My Game/base.skp"`:

```json
{
  "file": "dist/My Game/base.skp",
  "id": "4f1c09d2a7b3e655",
  "count": 612,
  "size": 498213004,
  "stored": 337004122,
  "kinds": [{ "name": "textures", "files": 210, "stored": 251300000 }],
  "files": [{ "path": "games/mygame/game.toml", "size": 512, "stored": 290 }]
}
```

`size` is the content, `stored` the space it takes, both in bytes. In a patch, `"removed": true` marks a file that goes away. `"partial": true` marks one that continues in another pack, with its beginning in `from`.

And of `skald pack check "dist/My Game"`:

```json
{
  "game": "mygame",
  "packs": ["base.skp"],
  "files": 614,
  "size": 584213004,
  "stored": 423004122,
  "errors": []
}
```

| In `errors` | What to do |
|---|---|
| `… is missing`, `… has the wrong content`, `… is damaged: …` | The folder was changed or copied incompletely. Build again |
| `… contains the path of your user folder (…)` | A file names a folder of your computer. Mostly it is a comment in a script or a note inside an imported model. Remove it there and build again |

## Building again

`skald build` deletes the files of its last build in the output folder and nothing else. It refuses a folder that holds something other than a build.

The prepared files in `cache/` stay, so a build after a small change is much shorter than the first one. If a build is interrupted, do not pass the folder on: `skald pack check` reports it as incomplete, and the next `skald build` removes what is left of it.

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `Fix these errors first:` | The check found something | The list below it is that of `skald check`, with file and line |
| `A finished game brings its own files along, but these are links that lead out of the folder of the game: …` | Models, textures or sounds [lie elsewhere](scripting.md#large-files-elsewhere), which is fine only while you make the game | Copy the files themselves into the game |
| `The folder … cannot be created. Choose one you may write into with --out` | No right to write there | `skald build --out D:/release` |
| `… contains other files, nothing was deleted. Choose another folder with --out` | The folder is no build, or somebody put it together by hand | Another folder, or empty this one yourself |
| `could not delete …. Is the game running?` | Windows does not delete a running program | Close the game, also in the task manager |
| `game.toml, [build] leave_out: there is no scene '…'. Scenes: …` | A name that changed | Take one from the list |
| `game.toml, [build] leave_out: the game starts with '…', so it has to come along` | The start scene is always needed | Change `start` first |
| `The game has … bytes, one program file may have …. Use --split scenes instead.` | `single` is limited to 4 GB | Another [way to split](#ways-to-split) |
| `The patch needs a folder of its own, choose another one with --out` | `--patch` and `--out` name the same folder | Two folders |
| `… holds no game with pack files, so it cannot be patched` | `--patch` wants the old finished folder, not the sources | Name the folder with `skald.pack` |
| A model or sound is missing in the finished game only | A script puts its name together, so the build could not see it | Name it under `preload` in `game.toml`, see [scene format](scene-format.md#gametoml) |
| `world:load` fails in the finished game only | The scene is in `leave_out` | Take it out of the list |
| It starts here and not on another computer | Mostly the graphics card or its driver | Let them run `"My Game.exe" --report`, see [graphics cards](graphics-cards.md#a-report-from-somebody-elses-computer) |
| `… belongs to another version of the game. Copy all files of the game again.` | Pack files of two builds are mixed | Replace the whole folder |

What a player's computer does when a finished game cannot start, and the other messages they may read to you, are in [troubleshooting](troubleshooting.md#the-build-fails). All arguments of the finished program are in the [command reference](cli.md#skald-build).
