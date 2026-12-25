# Shipping a game

```sh
skald build
skald pack check "dist/My Game"
```

In the [editor](editor.md#projects), *File* › *Build the game* does the same.

`skald build` runs `check`, takes the player, which is the engine without its dev tools, and puts everything the game uses into `dist/<title>/`. The folder `art/` of a game, for scripts and files its models are made from, stays out. That needs a graphics card, because the assets are cooked in the process. The player comes with the engine. Only who has [built Skald from its sources](getting-started.md#build-from-source) needs Cargo here: then the player is compiled too, so that it contains the changes to the engine. `skald pack check` then reads the finished folder completely, as a last test before it goes out.

All `.toml` and `.luau` files of the game folder come along, subfolders included, except `bots/` and `pictures/`. `pictures.toml` is there so that players can write a [report](graphics-cards.md#a-report-from-somebody-elses-computer) with `--report`. Of the models, textures and skies only those that a scene, a character or `preload` names. If the game [loads scene by scene](scene-format.md#gametoml), the textures of a material that no model wears and no other file of the game names stay out too. Recordings in `speech/` come along with their finished lip movements.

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

Therefore a finished game does all of it behind the progress bar of its first start: for 3D and for 2D, if it has scenes of both kinds, for landscapes, if any scene has one, and for [its own shaders](shaders.md). Nothing has to be set for that. The result is kept in `pipelines.bin` in the folder of the player, and the next start reads it. It is written once everything is built. Who closes the game before that still loses little, because most drivers keep a store of their own. After an update of the driver, or of the game if its shaders changed, the driver does its part once more.

To see what a player sees at the first start, delete `pipelines.bin` in `%APPDATA%/<game>/` and start the finished game. Drivers keep a store of their own as well. To empty that too, use the settings of the driver or the *DirectX Shader Cache* entry of the Windows disk cleanup, depending on the card.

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
| Needs | `libvulkan.so.1` and a Vulkan driver, `libasound.so.2`, `libudev.so.1`, on X11 also `libxkbcommon-x11.so.0`. Every usual desktop has them. A [server by itself](#a-server-by-itself) needs none of them. |
| Age of the system | The program runs on systems whose glibc is as new as that of the computer that built the engine, or newer. For players with older systems, pack the engine on an old one, such as Ubuntu 22.04. |
| Icon | A program for Linux contains none. Launchers take it from a `.desktop` file that you put beside it or that the store writes. For the icon of the open window, call the file like the program, `My Game.desktop`, and write `StartupWMClass=My Game` into it. |
| Full screen | On Wayland no program may change the mode of the screen: *Exclusive* does the same as *Borderless* there. |
| Names of keys | A program learns what is written on a key only when somebody presses it. Until then menus and hints show the American label. |
| Messages | If the game cannot start and there is no terminal, it shows the reason with `zenity`, `kdialog` or `xmessage`, whichever is there. |
| Names | Linux tells `Chair.glb` from `chair.glb`, Windows does not. `skald check` on Linux finds names that are written differently. |

There is no version for [macOS](limitations.md#hardware).

## Licence and credits

Skald is under the [Apache License 2.0](../../LICENSE). Your game belongs to you: you can sell it and keep its source closed. The finished game contains a part of the engine, and with it work of others, such as the shaders of FSR 3.1 by AMD (MIT). Their licences ask that their text comes along: copy `LICENSE` and the folder `licences/` of the engine into the folder of the finished game. If you have built Skald from its sources, `python scripts/pack_engine.py` makes both.

We would be glad to find "Made with Skald" in the credits of your game. This is a request, not a condition. A game from `skald new` shows the line in its pause menu, from `scripts/start.luau`.

## Name, version and icon

```toml
title = "The Quiet Mill"
version = "1.4.2"

[build]
icon = "icon.png"
```

Explorer and Task Manager show the title of the game as the name of the program, and the version in its properties. Windows compares versions by up to four numbers, which are read from the front: `"1.4.2-beta"` counts as 1.4.2.0. The icon is Skald's, unless the game names a square picture of its own folder, at least 256×256 pixels. All of it is written into the finished file, nothing is compiled for it. Raise `version` with every release: it also stands [in saves](saving.md#slots), and players can read it to you from the [settings](settings.md#skaldmenu).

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

These can also be chosen for a single build: `skald build --split scenes --max-size 1900MB --textures 2048`. Arguments win over the file.

| `split` | Files |
|---|---|
| `"scenes"` | The default. `base.skp` holds what the start scene needs and what several scenes share. Every other scene gets a `scene-<name>.skp` with what only it needs. A new scene is then mostly a new file. |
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

## Building again

`skald build` deletes the files of its last build in the output folder and nothing else. It refuses a folder that holds something other than a build.
