# Packages

A package is a folder with things several games can use: parts, scripts, models, materials, prefabs, whole scenes. A game names it in one line, and everything in it is there.

```toml
# game.toml of the game
[packages]
lanterns = "1.2"
```

```toml
# a scene of the game
[[prefab]]
prefab = "lanterns/post"
pos = [4, 0, -2]
```

## Where packages are

First in the folder `packages/<name>/` of the game. In a [workspace](cli.md#which-game), a folder with several games, then in `packages/<name>/` beside `games/`, which all of them share. Copying a folder is installing it. There is no server and nothing is downloaded.

## The folder

```
packages/lanterns/
  package.toml          name, version, what it needs
  README.md             what it is for
  parts/lantern.luau    parts.lantern = { … } in scenes
  scripts/night.luau    require("lanterns/night")
  prefabs/post.toml     prefab = "lanterns/post"
  materials.toml        materials
  models/, textures/, sounds/
  characters/, anims/
  scenes/, bots/        examples, playable on their own
```

```toml
# package.toml
name = "lanterns"
version = "1.2.0"
about = "Street lamps that light up in the evening"
licence = "MIT"
[needs]
skald = "0.1"
weather_tools = "2"
```

| Key | |
|---|---|
| `name` | Same as the folder: letters a–z, digits, `_` |
| `version` | Three numbers. The first one goes up when something no longer works as before |
| `about`, `licence`, `authors` | |
| `[needs]` | Other packages, and the engine |

A game or package asks for a version with one to three numbers: `"1.2"` accepts 1.2.0, 1.2.7 and 1.9, but not 1.1 or 2.0. While the first number is 0, the second one counts as the first.

## Which file counts

A file is looked for in the game, then in its packages in the order of `game.toml`, then in `cache/art`. So a game can replace every file of a package by one of the same name, and a material in its own `materials.toml` replaces that of a package.

Two packages with the same model, material or part are an error that names both.

Scripts, prefabs and scenes carry the name of the package in front. Inside a package they do too: `require("lanterns/night")`.

## Commands

| | |
|---|---|
| `skald package list` | The packages there are and who uses them |
| `skald package new <name>` | A small package that works, to begin from |
| `skald package add <name>` | Write it into `game.toml` |
| `skald package check <name>` | Check it alone, with its example scenes |

`skald check` also checks every package a game uses: version, needs, clashes, unknown keys, scripts that do not compile. `skald build` packs only what the game uses.
