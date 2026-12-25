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
  effects/              fx:play("lanterns_glow")
  scenes/, bots/        examples, playable on their own
  example/              files of the game around the example
  check.luau            finds mistakes in the files of a game that uses it
  folders.toml          "lanterns/*.toml are mine, this is their form"
  docs/lanterns.md      skald docs lanterns
  net/lanterns.toml     with = ["lanterns"] in net.toml
  texts/, input.toml, settings.toml      defaults the game can change
```

Only `package.toml` has to be there. What the last five do is under [What a package adds to the engine](#what-a-package-adds-to-the-engine).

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

The game replaces what the engine brings in the same way: its own `effects/bullet.toml` counts instead of the built-in one. A package cannot do that by itself, see [Names of the engine](#names-of-the-engine).

Two packages with the same model, material or part are an error that names both.

This holds for everything that is addressed without the name of the package: models, textures, sounds, parts, characters, clips, materials, moods, lights, effects, rules for the network, folders in `folders.toml`, texts, actions and options. It is why the generated package puts its own name in front of its models and its part, `lanterns_lantern` and `lanterns_glow`. Do the same with the textures it brings (`cobble`, `steel`, `stone`, `paint`) and its materials, before a second generated package comes into the same game: both would bring them under the same names. If you cannot change either package, put the one that should count into the game itself: then the clash is settled.

Scripts, prefabs and scenes carry the name of the package in front. Inside a package they do too: `require("@lanterns/night")`.

A script of a package is required with `@` and the name of the package. `require("@lanterns")` alone loads `scripts/init.luau`, the entry of the package. `@` always means a package, so a scene of the game may have the same name: `require("lanterns")` is `scripts/lanterns.luau` of the game. Without `@`, `require("lanterns/night")` goes on working and gives the same table. The modules of the engine have the name `skald`: `require("@skald/menu")` is `require("skald/menu")`.

| In the package | In the game |
|---|---|
| `parts/lanterns_glow.luau` | `parts.lanterns_glow = {}` |
| `scripts/init.luau` | `require("@lanterns")` |
| `scripts/night.luau` | `require("@lanterns/night")` |
| `prefabs/post.toml` | `prefab = "lanterns/post"` |
| `scenes/demo.toml` | `skald dev --scene lanterns/demo`, `world:load("lanterns/demo")` |
| `models/lanterns_lantern.skraw` | `model = "lanterns_lantern"` |
| `sounds/hum.wav` | `audio:play("hum")` |

The names of files stay inside the game and its packages, see [Names of files](scripting.md#names-of-files).

Scenes and bots of a package are examples. They can be loaded by name, but `skald test` of the game does not play them, and they are not among the scenes of the game.

An example may need files that belong to a game, such as `facts.toml`, `items.toml` or `quests/`. Put them into `example/`: `skald package check` lays what is in it beside the `game.toml` of the small game it makes. A game that uses the package never sees this folder. `example/items.toml` for example becomes `items.toml`.

### Names of the engine

A package that brings something under a name of the engine is an error that names both. Mostly it is an accident, and then the package needs another name. If the package is meant to replace it, the game says so:

```toml
# game.toml of the game
[replaces]
"effects/bullet" = "lanterns"
"actions/attack" = "lanterns"
```

Before the `=` stands what is replaced, after it the package that may do so.

| Name | What it allows |
|---|---|
| `net/<name>` | A file for `with` such as `match` or `goods`, see [Rules for the network](#rules-for-the-network) |
| `effects/<name>` | An [effect](effects.md) |
| `parts/<name>` | A [part](building-blocks.md#parts) such as `door` |
| `actions/<name>` | Other keys or another label for an [action](settings.md#keys-inputtoml) |
| `groups/<name>` | A group of actions or options in the menu |
| `options/<key>` | An [option](settings.md#a-games-own-options-settingstoml), also its default, its value for a quality, or hiding it |
| `words/<word>` | A [word for texts](#words-for-texts) |

The line only allows it, it brings nothing by itself. `skald check` names a line whose package does not have such a thing. A component with the name of one of the engine is always an error, also in the game.

What the game itself puts in its own files needs no line.

Some things of the engine are on their way into packages of Skald: the slashes and spells into `effects`, the story into `story`, bag, quests and shops into `rpg`, the 2D platformer into `platformer`. These packages bring them under the old names, which is no error. In a game with one of these packages both names of a module lead to the package: `require("skald/bag")` returns the same as `require("@rpg/bag")`.

## What a package adds to the engine

The engine asks every package for these files. None of them needs a line of Rust, and the game has the last word on each.

| In the package | What it does | How the game changes it |
|---|---|---|
| `net/<name>.toml` | [Rules for the network](#rules-for-the-network), named in `with` | A `net/<name>.toml` of its own, or single entries in `net.toml` |
| `check.luau` | [Checks its files](#a-check-of-its-own) in `skald check` | – |
| `folders.toml` | [The form of its files](#folders-of-its-own), for the check and the editor | The same folder in a `folders.toml` of its own |
| `docs/<page>.md` | [Pages](#pages-of-its-own) for `skald docs` and the manual of the editor | A page of the same name in its own `docs/` |
| `texts/`, `input.toml`, `settings.toml`, `effects/` | [Defaults](#texts-keys-options-and-effects) | The same key, action, option or effect in its own files |

### Rules for the network

`net/lanterns.toml` holds what the scripts of the package share. It has the same `[thing.…]`, `[state]` and `[message.…]` as [`net.toml`](networking.md), and nothing else: how many can play and how often the server sends is up to the game.

```toml
# packages/lanterns/net/lanterns.toml
[state]
night = "yes/no"
[message.lantern_switch]
from = "client"
args = ["entity"]
```

```toml
# net.toml of the game
with = ["lanterns"]
```

What stands in `net.toml` replaces an entry of the same name. A package replaces a file of the engine, `match` or `goods`, only if the game [says so](#names-of-the-engine). Two parts in `with` that bring the same entry are an error, unless the game has the entry itself. A package with `format = 2` also needs `uses = ["network"]`.

### A check of its own

`skald check` runs `check.luau` of every package the game uses. The script reads the files of the package's kind, from the game and from the package, and returns what is wrong and what they need:

```lua
-- packages/lanterns/check.luau
local out = { wrong = {}, models = {}, sounds = {}, effects = {} }
for _, name in folder("lanterns") do
    local at = `lanterns/{name}.toml`
    local lantern = data(`lanterns/{name}`)
    if lantern.power == 0 then
        table.insert(out.wrong, `{at}: power = 0 gives no light, write at least 1`)
    end
    if lantern.model then table.insert(out.models, { lantern.model, at }) end
end
return out
```

| Key | |
|---|---|
| `wrong` | Sentences for the list of mistakes. Say which file, what is wrong and how to fix it |
| `models`, `sounds`, `effects` | What has to be there, each as `{ name, file that names it }`. `skald check` looks for them and reports what is missing |

All four can be left out. The script runs in an empty world, for 3 seconds at most. It cannot write or load a save, and it has no network, so it can only `require` modules that do without `skald/net`. Keep the numbers that both need in a script of their own.

### Folders of its own

`folders.toml` says which folder belongs to the package and what may stand in its files. `skald check` then finds unknown keys, missing ones and values that do not fit, and the editor shows the files with fields, choices and explanations.

```toml
# packages/lanterns/folders.toml
[lanterns]                    # lanterns/*.toml
title = "Lanterns"
page = "lanterns"             # docs/lanterns.md, for the question mark in the editor
[lanterns.keys]               # at the top of the file
place = { type = "text", need = true, help = "Where it hangs" }
power = { default = 40, range = [0, 100], help = "Watts" }
mood = { default = "warm", choice = ["warm", "cold"] }
[lanterns.table.flicker]      # [flicker]
speed = { default = 1.5, help = "Times per second" }
[lanterns.list.step]          # [[step]]
at = { type = "number", need = true }
[lanterns.named.part]         # [part.left], [part.right]
on = { default = true }
```

| Of a folder | |
|---|---|
| `title` | Heading in the editor. Without it the name of the folder |
| `page` | Page of the package that explains the files |
| `open` | `true`: other keys and tables are no mistake |
| `keys`, `table.<name>`, `list.<name>`, `named.<name>` | The keys at the top, in `[name]`, in every `[[name]]` and in every `[name.…]` |

| Of a key | |
|---|---|
| `default` | What counts without the key. It also says the type. The scripts of the package have to use the same number, nothing puts it in for them |
| `type` | Without a default: `"number"`, `"text"`, `"yes/no"`, `"list"`, `"table"` or `"any"` |
| `need` | `true`: the file does not work without it |
| `help` | A sentence for the editor |
| `choice` | The words that are possible |
| `range` | Least and most of a number |

A game can describe folders of its own in the same way, in `folders.toml` beside `game.toml`. The folders `scenes`, `scripts`, `prefabs`, `screens`, `bots` and `packages` belong to the engine.

### Pages of its own

`skald docs lanterns` prints `docs/lanterns.md`, and the search of `skald docs` and of the manual in the editor goes through the pages of all packages the game uses. The pages of the game in `docs/` count first, then those of the packages, then those of Skald. The full name always works: `skald docs lanterns/lanterns` for a page of the package, `skald docs engine/racing` for the one of Skald. A package without a page of its name shows its `README.md`.

### Texts, keys, options and effects

- `texts/<language>.toml` holds the [texts](texts.md) of the package. A game that is written in another language gets them in that language, else in English. If the game changes a text in its own language, the translation of the package no longer counts for it, because it says something else. Which languages there are is up to the game, and `skald text export` lists only the texts of a package that the game has changed.
- `input.toml` adds [actions](settings.md#keys-inputtoml) with their keys. `only`, `fixed` and `[look]` are up to the game. `only` in the game does not take away actions of a package: give them `keys = []` for that.
- `settings.toml` adds [options](settings.md#a-games-own-options-settingstoml) and their groups. The game changes a default under `[defaults]`, or replaces the option by an `[[option]]` with the same key.
- `effects/<name>.toml` adds an [effect](effects.md).

What the engine has already, such as the keys of `attack`, the default of `sound.music` or the effect `bullet`, a package changes only if the game [says so](#names-of-the-engine).

Put the name of the package in front here too: `lanterns.on`, `lanterns_switch`, `lanterns.glow`.

## Words for texts

Conditions in dialogues, quests and other text files know words such as `has("coin")`. A package brings its own with `scripts/words.luau`:

```lua
return {
    words = { lit = "@lanterns/night", glow = "@lanterns/night" },
    soft = { "glow" },
}
```

`words` says which script brings the word. It is loaded only when a text of the game uses the word, and adds it with `require("skald/logic").add("lit", f)`. `skald check` knows the words without loading the script. If the game has a [fact](quests.md#facts) called `lit` as well, the word of the package counts. With words listed under `soft` the fact counts.

Two packages with the same word are an error that names both. So is a word that the engine has, unless the game [allows it](#names-of-the-engine).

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

## The same packages on all sides

Who plays together needs the same packages, wherever they lie: beside the game or in the `packages/` of the workspace. Skald compares their versions and every file that changes the game: scripts, components, rules for the network, scenes and all other TOML. Pictures, sounds, models, `texts/`, `docs/`, `example/`, `settings.toml`, `check.luau` and `folders.toml` may differ, and so may packages that the game does not use.

Whoever has something else cannot come in and reads which package it is:

```text
the package 'lanterns' is 1.0.0 here and 1.1.0 on the server: copy the game with its packages from one side to the other
```

*Here* is the side that wants to join. If a package was changed without a new version, the message says that the version is the same and the files are not. So raise `version` whenever you give a package away.

A finished game does not contain the example scenes of its packages. So they are compared only if both sides have them, and a game that runs from its folder can join the one from `skald build`.

## Commands

| | |
|---|---|
| `skald package list` | The packages there are and who uses them |
| `skald package new <name>` | A small package that works, to begin from |
| `skald package add <name>` | Write it into `game.toml` |
| `skald package check <name>` | Check it alone, with its example scenes |

`skald check` also checks every package a game uses: version, needs, clashes, unknown keys, scripts that do not compile, and what its [`check.luau`](#a-check-of-its-own) finds. `skald build` packs only what the game uses.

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
| `…: a package name has only a-z, 0-9 and _, and is not 'skald'` | No capital letters, no hyphen |
| `'…' is not a version, write three numbers: "1.2.0"` | `version` always has three, a wish in `[packages]` one to three |
| `the packages '…' and '…' both bring the model '…'. Rename one, or put the one that counts into models/ of the game` | See [Which file counts](#which-file-counts) |
| `the packages '…' and '…' both bring the text '…' in texts/en.toml. …` | The same for a text, an action, an option or a folder. Write the one that counts into the file of the game |
| `with: the packages '…' and '…' both bring net/….toml. …` | Copy the one that counts into `net/` of the game |
| `the package '…' is … here and … on the server: …`, `… is missing here and … on the server: …` | See [The same packages on all sides](#the-same-packages-on-all-sides) |
| `with: '…' and '…' both bring [thing.…]. …` | Write the entry into `net.toml` yourself, or leave out one of the two parts |
| `with: the package '…' brings net/….toml without saying that it uses the network. …` | Write the line into `package.toml`, see [A package that uses the network](#a-package-that-uses-the-network) |
| `packages/…/check.luau has to return a table …` | `return` is missing at its end, or one of the lists has another form, see [A check of its own](#a-check-of-its-own) |
| `check.luau cannot use the network. …` | A module that it requires brings `skald/net`. Put what the check needs into a script without it |
| `…/….toml: there is no key '…', …` | A mistake in the key, or `folders.toml` of the package does not know it |
| `the package '…' and the package '…' both have a page '…'. …` | Use one of the two names in the message |
| `the package '…' and the engine both have the effect '…'. …` | Rename it in the package, or allow it in `game.toml`, see [Names of the engine](#names-of-the-engine) |
| `game.toml, [replaces] "…": …` | The line names a package or a thing that is not there |
| `packages/…/components/….luau: …` | A mistake in a component of the package. `skald check` of the game and of the package find it |
| `a package cannot say only, …`, `… cannot say fixed, …`, `… cannot say [look], …`, `… cannot set languages, …` | These are up to the game. Take the line out of the package |
| `'…' cannot be a package, a name has only a-z, 0-9 and _, and is not 'skald'` | A mistake in `[packages]` or `[needs]`. Write the name of the folder |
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
