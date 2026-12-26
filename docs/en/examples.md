# Examples

An example is a whole small game: finished enough to be fun for a minute, short enough to be read in ten. You take a copy, look at how it is made, and change it into a game of your own. Examples are not part of the program. Skald loads each one from the internet when you ask for it, and keeps it on your computer.

```sh
skald new mygame --example puzzle
cd mygame
skald play
```

Without a name of your own the folder is called like the example: `skald new --example puzzle` makes `puzzle/`. In the editor the examples stand below the kinds under *New project*, each with a picture and one sentence.

```sh
skald new --list                    # the kinds and the examples as JSON
skald package search --kind example light     # only the examples that have this word
```

A copy is a game like any other. It has the title and the folder you gave it, a place of its own for saved games, and no connection to the example. If a newer version of the example appears, your game stays as it is.

## What an example can do that a kind cannot

The [kinds](kinds-of-games.md) `empty`, `thirdperson` and `topdown2d` are inside the program and work without a connection. They are beginnings. An example shows one kind of game to its end: with levels, menus, enemies and a bot that wins it.

If an example uses [packages](packages.md), they are loaded with it.

## Without a connection

What was loaded once can be used again without the internet: the list of the examples, their pictures, and every example you have taken before. They lie beside the [loaded packages](packages.md#how-packages-are-loaded). `skald package clean` lists examples among the things no game uses. That is right, because your games have copies. Deleted examples are loaded again when you ask for them.

## An example from a folder

`--example` also takes the folder of an example. It has to contain a `/` or `\`, so that it is not taken for a name:

```sh
git clone https://github.com/skaldengine/packages
skald new mygame --example ./packages/examples/puzzle
```

In that repository every example can also be played where it lies: `skald --game puzzle play`.

## Making one

An example is a game with a `package.toml` beside its `game.toml`:

```toml
# package.toml
format = 2
name = "puzzle"
version = "0.1.0"
kind = "example"
title = "Puzzle"
about = "Stones, mirrors and light on squares, levels as text, undo"
licence = "Apache-2.0"

[needs]
skald = "0.3"
```

| File | |
|---|---|
| `game.toml` | Has a `title`. A copy gets another one, also where a script has the whole title in quotes and in the first line of `README.md` |
| `picture.jpg` | 480 × 270 pixels, for the list |
| `README.md` | The keys, and what to change first |
| `CHANGELOG.md`, `LICENSE` | As in a [package](packages.md#the-folder) |
| `bots/` | At least one that plays the game to its end |

`package.toml`, `picture.jpg`, `CHANGELOG.md`, `LICENSE`, `packages.lock`, `cache/`, `dist/` and everything that begins with a dot are not copied into a new game.

The examples of Skald are in the folder `examples/` of [skaldengine/packages](https://github.com/skaldengine/packages). Every change there is tried with the bots, and every new state of the engine plays all of them.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| `'puzzle' is an example now and is loaded from the internet. Write --example instead of --kind: …` | Up to Skald 0.2 this game was a kind inside the program. Use the command in the message |
| `there is no example 'x'. There are: …` | The list that follows has the right names |
| `the example 'x' cannot be loaded: …` | The list or the files did not come. The rest of the message says why. Without a connection only examples you have taken before are there |
| `the example x 0.1.0 does not suit: nobody has tried it with Skald 0.4.0 yet. To take it anyway, add --untested` | It was made for another Skald. With `--untested` you get it all the same. Run `skald check` in the new game |
| `there is no example in …, an example has a package.toml beside its game.toml` | The path leads to another folder, or to a game that is no example |
