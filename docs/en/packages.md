# Packages

A package is a folder with things several games can use: parts, scripts, models, materials, prefabs, whole scenes. A game names it in one line, and everything in it is there.

Make one when a second game needs what the first one has, or when you want to give something away. For things that stand several times in one game, a [prefab](scene-format.md#prefab-a-group-of-things-as-one) is enough, and for rules that one game shares between its scenes a script in `scripts/` that the others load with `require`.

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

## Your first package

```sh
skald new village
cd village
skald package new lanterns
```

This writes a small package that works: lanterns that light up when somebody comes near.

| File in `packages/lanterns/` | |
|---|---|
| `package.toml` | Name, version, licence |
| `README.md` | What it brings, for whoever uses it |
| `parts/lanterns_glow.luau` | The behaviour: `parts.lanterns_glow = {}` |
| `prefabs/post.toml` | A lantern with collider, light and that part |
| `materials.toml`, `models/`, `textures/` | What it looks like, computed on the spot |
| `scenes/demo.toml`, `scripts/demo.luau` | The example: somebody walks past three lanterns |
| `bots/` | Walks through the example and fails if a lantern stays dark |

Look whether it is well, then take it into the game:

```console
$ skald package check lanterns
lanterns 1.0.0: files and example scenes are fine
OK      demo             …
$ skald package add lanterns
village now uses lanterns 1.0.0. What it brings: …/packages/lanterns/README.md
```

`add` wrote two lines into `game.toml`, `[packages]` and `lanterns = "1.0"`. Now put one into a scene:

```toml
# scenes/start.toml, at the end
[[prefab]]
prefab = "lanterns/post"
name = "gatepost"
pos = [3, 0, 4]
ground = true
```

With `skald dev` running, the lantern stands there as soon as the file is saved, and it lights up when you walk up to it. The one lamp in it is called `gatepost/lantern` for scripts. Another strength for this one only, as a last line of its `[[prefab]]`:

```toml
set.lantern.parts.lanterns_glow = { reach = 9, power = 80 }
```

## Where packages are

First in the folder `packages/<name>/` of the game. In a [workspace](cli.md#which-game), a folder with several games, then in `packages/<name>/` beside `games/`, which all of them share. Copying a folder is installing it, deleting it and its line in `game.toml` is removing it. There is no server and nothing is downloaded. If you keep your game in git, the package belongs to it like every other file.

## The folder

```text
packages/lanterns/
  package.toml          name, version, what it needs
  README.md             what it is for
  parts/lantern.luau    parts.lantern = { … } in scenes
  scripts/init.luau     require("@lanterns")
  scripts/night.luau    require("@lanterns/night")
  scripts/words.luau    words for conditions in texts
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
| `format` | `2` for a new package. Without it the file has the first format, which goes on working. The differences: what `skald` under `[needs]` means, and that a package has to say that it [uses the network](#a-package-that-uses-the-network) |
| `about`, `licence`, `authors` | What it is for in one sentence, under which terms others may use it, who made it |
| `title`, `tags`, `home` | The name for people, words to search for, the address of its page. Nothing shows them yet, they are for the list under [What is planned](#what-is-planned) |
| `native` | Reserved for parts of the engine that a package switches on. Skald 0.2.1 has none of them, so every entry is an error |
| `uses` | `["network"]` if the package [uses the network](#a-package-that-uses-the-network). There is no other word yet |
| `[needs]` | Other packages, and the engine as `skald` |

`name` and `version` are required. Other keys are errors.

With `format = 2`, `skald = "0.2"` means the version of Skald itself, the number that `skald --version` prints. In a file without `format` it means the interface for packages, which is `0.1` in Skald 0.2.1.

A game or package asks for a version with one to three numbers: `"1.2"` accepts 1.2.0, 1.2.7 and 1.9, but not 1.1 or 2.0. While the first number is 0, the second one counts as the first.

| Asked for | Accepts | Does not accept |
|---|---|---|
| `"1"` | 1.0.0, 1.9.3 | 0.9, 2.0 |
| `"1.2"` | 1.2.0, 1.2.7, 1.9.0 | 1.1.9, 2.0.0 |
| `"1.2.3"` | 1.2.3, 1.3.0 | 1.2.2 |
| `"0.1"` | 0.1.0, 0.1.4 | 0.2.0 |
| `"0"` | 0.1.0, 0.7.1 | 1.0.0 |

So raise the third number for a repair, the second for something new, and the first when a game that uses the package has to change something. Of each package only one version can be there. If two others need it, that one has to suit both.

## Which file counts

A file is looked for in the game, then in its packages in the order of `game.toml`, then in `cache/art`. So a game can replace every file of a package by one of the same name, and a material in its own `materials.toml` replaces that of a package.

Two packages with the same model, material or part are an error that names both.

This holds for everything that is addressed without the name of the package: models, textures, sounds, parts, characters, clips, materials, moods and lights. It is why the generated package puts its own name in front of its models and its part, `lanterns_lantern` and `lanterns_glow`. Do the same with the textures it brings (`cobble`, `steel`, `stone`, `paint`) and its materials, before a second generated package comes into the same game: both would bring them under the same names. If you cannot change either package, put the one that should count into the game itself: then the clash is settled.

Scripts, prefabs and scenes carry the name of the package in front. Inside a package they do too: `require("@lanterns/night")`.

A script of a package is required with `@` and the name of the package. `require("@lanterns")` alone loads `scripts/init.luau`, the entry of the package. `@` always means a package, so a scene of the game may have the same name: `require("lanterns")` is `scripts/lanterns.luau` of the game. Without `@`, `require("lanterns/night")` goes on working and gives the same table. The modules of the engine have the name `skald`: `require("@skald/menu")` is `require("skald/menu")`.

| In the package | In the game |
|---|---|
| `parts/lanterns_glow.luau` | `parts.lanterns_glow = {}` |
| `components/lanterns_glow.luau` | The [component](objects.md#your-own-components) `lanterns_glow` |
| `scripts/init.luau` | `require("@lanterns")` |
| `scripts/night.luau` | `require("@lanterns/night")` |
| `prefabs/post.toml` | `prefab = "lanterns/post"` |
| `scenes/demo.toml` | `skald dev --scene lanterns/demo`, `world:load("lanterns/demo")` |
| `models/lanterns_lantern.skraw` | `model = "lanterns_lantern"` |
| `sounds/hum.wav` | `audio:play("hum")` |

The names of files stay inside the game and its packages, see [Names of files](scripting.md#names-of-files).

Scenes and bots of a package are examples. They can be loaded by name, but `skald test` of the game does not play them, and they are not among the scenes of the game.

## Words for texts

Conditions in dialogues, quests and other text files know words such as `has("coin")`. A package brings its own with `scripts/words.luau`:

```lua
return {
    words = { lit = "@lanterns/night", glow = "@lanterns/night" },
    soft = { "glow" },
}
```

`words` says which script brings the word. It is loaded only when a text of the game uses the word, and adds it with `require("skald/logic").add("lit", f)`. `skald check` knows the words without loading the script. If the game has a [fact](quests.md#facts) called `lit` as well, the word of the package counts. With words listed under `soft` the fact counts.

Two packages with the same word are an error that names both.

## A package that uses the network

Whoever installs a package wants to know whether it talks to other computers. So a package with `format = 2` says it, above `[needs]`:

```toml
uses = ["network"]
```

Without this line its scripts do not get at the network. `require("skald/net")` fails, and so does every module that brings it: `skald/match` and most of what is below it, `skald/race/online`, `skald/goods`. It does not matter how the name was put together or whether the game has loaded the module before. The message names the package, the file and the line that is missing:

```text
require("skald/match"): the package 'lamps' uses the network without saying so. Write uses = ["network"] above [needs] in …/package.toml
```

The scripts of the game are not limited, also not one that replaces a script of the package. A package without `format = 2` runs as before. Modules that only ask whether a game is played together, such as `skald/players` and `skald/mount`, need no line.

This is there so that nobody forgets the line. It is no wall against a package that wants to hide something: all scripts share one memory. What the game hands over, for example the table `net` in a global or as an argument, the package can use. The same goes for the values under `e.net`, and for text that a script compiles under the name of another file. Only install packages from people you trust.

## Commands

| | |
|---|---|
| `skald package list` | The packages there are and who uses them |
| `skald package new <name>` | A small package that works, to begin from |
| `skald package add <name>` | Write it into `game.toml` |
| `skald package check <name>` | Check it alone, with its example scenes |

`skald check` also checks every package a game uses: version, needs, clashes, unknown keys, scripts that do not compile. `skald build` packs only what the game uses.

`package list` prints name, version, what it is for, and who uses it:

```console
$ skald package list
lanterns         1.0.0    Lanterns that light up when somebody comes near
                          used by village
```

`package check` makes a small game in `cache/package/<name>/` out of the package and its first scene, runs `skald check --all` there and then its bots, two at a time. So it also finds what only works because your game happens to have a texture of that name. A package without an example is refused: `packages/lanterns/scenes has no example. Without one nobody sees what it does`.

## Taking something out of a game

The usual way to a package leads through a game that already has it.

1. `skald package new doors`, and delete what you do not need of the example.
2. Move the files over: the script into `scripts/`, the part into `parts/`, model and textures too. Give models, parts and materials the name of the package in front.
3. Change the names where they are used: `require("@doors/slide")`, `prefab = "doors/gate"`.
4. Take out what belongs to the one game: names of its scenes, keys of its `store`, texts. What a game should decide becomes an option of the [part](building-blocks.md#a-part-of-your-own) with a default.
5. Put one of each thing into `scenes/demo.toml` and let a [bot](testing.md#bots) use them.
6. `skald package check doors`, then `skald package add doors` in the game, `skald check` and `skald test`.

Then write into `README.md` what there is and which options it takes, and into `licence` under which terms others may use it. For models and sounds that somebody else made, name them there.

## When something is wrong

| Message | What to do |
|---|---|
| `game.toml needs '…': the package '…' is missing. Put it into … or …` | The folder is not there. The message names both places |
| `the package '…' needs '…' …, but … is …` | The version there does not suit. Take a newer one of the folder it names |
| `the package '…' needs skald …, this is 0.1.0` | `[needs]` names a version of the engine. Write `skald = "0.1"`, or `format = 2` above if the version of Skald is meant |
| `the package '…' needs skald …, this is …` with the version of Skald at the end | The package has `format = 2` and was made for another Skald. Take a version of it that suits yours |
| `the package '…' switches on '…' with native, which Skald … does not have` | Leave `native` out |
| `this file has the format …, this Skald reads up to 2. Take a newer Skald` | The package was made with a newer Skald |
| `this Skald does not know packages of the kind '…', take a newer Skald` | Leave `kind` out, it is only for what comes later |
| `…: the name is '…', but the folder is '…'` | Both have to be the same |
| `'…' is not a version, write three numbers: "1.2.0"` | `version` always has three, a wish in `[packages]` one to three |
| `the packages '…' and '…' both bring the model '…'. Rename one, or put the one that counts into models/ of the game` | See [Which file counts](#which-file-counts) |
| `'…' cannot be a package. A name has only a-z, 0-9 and _, and is not 'skald', 'engine' or 'game'` | No capital letters, no hyphen. In `[packages]` and `[needs]` write the name of the folder |
| `….luau and ….luau both bring the word '…'. Use only one of these packages` | See [Words for texts](#words-for-texts) |
| `….luau has to return a table with words = { … }, see packages.md` | See [Words for texts](#words-for-texts) |
| `… already names '…'` | It is in `game.toml` already |
| `There is no package '…'. Put it into packages/…/, or create one: skald package new …` | |
| `require("@…"): this game does not use a package '…'. …` | It is not under `[packages]`. Add it, or leave out the `@` if a script of the game is meant |
| `require("@…"): the package '…' has no scripts/….luau in …` | The name after `/` is wrong. Without one it is `scripts/init.luau`, which not every package has |
| `…: the package '…' uses the network without saying so. …` | Write the line into `package.toml`, see [A package that uses the network](#a-package-that-uses-the-network) |
| `this Skald does not know uses = ["…"], only network` | A mistake in the word, or the package was made for a newer Skald |
| `… mistakes in the package …` | The lines above it name them |

## What is planned

**Nothing in this section works yet.** It says where packages are going, so that a package made today fits.

- Packages of Skald come from a list and are installed with `skald package add`, a window in the editor does the same. A folder `packages/<name>/` in the game always counts before one from the list.
- `packages.lock` beside `game.toml` holds the exact version of each package and a checksum of what is in it. Only Skald writes it, and it belongs into git, so that everybody gets the same packages.
- Besides `"1.2"`, `[packages]` takes a package from Git or from another folder:

```toml
[packages]
cars = "1.2"
lanterns = { git = "https://github.com/mira/lanterns", tag = "v0.4.0" }
tools = { path = "../shared/tools" }
```

Today only the version is allowed there, the rest is an error. Copy the folder into `packages/` instead.

### Which version a game will get

- What is in `packages.lock` stays as long as it suits. A new package changes others only if there is no other way, `skald package update` takes the newest that suit.
- The newest version for this Skald is taken, not the newest of all, and the answer names the newer one: `racing 2.0.0 exists, but needs Skald 0.4`. If two do not go together, an older one of them is tried. If that does not help either, the message names both.
- What a package needs comes from the same list as the package. If it is to come from another one, `[packages]` of the game says so. Nothing is ever taken from the list of Skald because a private list does not have it.
- A version that was made for an older Skald and that nobody has tried with this one is taken only with `--untested`. In the lock it stays, with a warning.
- A withdrawn version is never chosen anew. A game that has it in the lock keeps it, with a warning. A blocked one is refused there as well, unless `game.toml` has `allow_blocked = ["racing 1.1.0"]` at the top.

A private list has a name and an address. The name has `a-z 0-9 _` and is not `skald`, `folder` or `git`. A login does not belong into the address but into an environment variable, here `SKALD_TOKEN_STUDIO`:

```toml
[registries]
studio = "https://packages.example.com/index.json"
```

### What the checksum covers

The checksum covers the names and the bytes of all files, exactly as they lie there. A script with CRLF at the ends of its lines has another checksum than the same one with LF, so Git should not change them: `* -text` in `.gitattributes` of the package. Links are refused.

Files and folders whose names begin with a dot are not part of a package. An archive may not have any. In a folder, Skald names those that it could read, for example `parts/.old.luau`. What an archive may not have is listed under [How packages will be loaded](#how-packages-will-be-loaded).

### How packages will be loaded

The part that loads is there (`crates/skald-fetch`), but no command uses it yet.

- **Where they stay:** once for all games in `%LOCALAPPDATA%\Skald\packages`, on Linux in `$XDG_CACHE_HOME/skald/packages` or `~/.cache/skald/packages`. Change nothing in there, it would not be noticed. Deleting it is allowed, Skald loads again what is missing.
- **Whole or not at all:** size and checksum of the archive are checked before it is unpacked, the checksum of the content before the folder gets its name. What was loaded once works without a connection, and so does the last good list.
- **A private list** gets its login from the environment variable `SKALD_TOKEN_` and its name in capitals, `SKALD_TOKEN_STUDIO` for `studio`. It is sent as `Authorization: Bearer …`, only to the host of that list and never on to another one. It is sent only if the address of the list stands in your own settings. If a project names another address for `studio`, it is loaded without the login, and a sentence says so.
- **Git** uses the installed program with the login it already has. It asks for nothing: if a login is missing, the message says so. Hooks, submodules and Git LFS are left out. The files come as they are in the repository: neither `.gitattributes` nor your own settings change the ends of lines or leave something out. A public address of GitHub also works without Git, unless a `.gitattributes` there changes files.
- `tag` is the name of a tag, `rev` a commit with 7 to 64 digits. The lock holds the whole commit, so a tag that moves later changes nothing. It holds the tag as well.

An archive is refused as a whole if it has one of these:

| In the archive | |
|---|---|
| Names with `..`, a drive, `\`, a leading `/` or signs like `:` and `*` | They could lead out of the folder |
| Names with other signs than `a-z A-Z 0-9 _ - .`, and those that Windows keeps, such as `con` or `nul.txt` | |
| Links, and anything else that is neither file nor folder | |
| Two names that differ only in capital letters | On Windows they are the same file |
| Names that begin with a dot | The checksum does not cover them. In a repository they are allowed and left out |
| Endings of files that Skald does not use | `.exe`, `.dll`, `.py`, `.bat` and the like. Without an ending only `LICENSE` is allowed |
| No `package.toml` at the top | |
| More than 20,000 files, more than 512 MB unpacked, or far more than its size suggests | |

The same holds for a repository. If yours has tools that a game does not need, put them into a folder whose name begins with a dot, such as `.tools`.

## What it costs

Nothing while the game runs. A package is looked up when files are read, and only what a scene uses is loaded, as with files of the game. In a [finished game](shipping.md) its files lie in the packs like all others.

Next: [Parts of your own](building-blocks.md#a-part-of-your-own), [Prefabs](scene-format.md#prefab-a-group-of-things-as-one), [Shaders in a package](shaders.md).
