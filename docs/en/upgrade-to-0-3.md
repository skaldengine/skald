# From 0.2 to 0.3

> Skald 0.3 is not released yet. The nightly builds contain everything on this page.

You have a game made with Skald 0.2 and a new Skald. One command or one click brings the game along, and one command takes it back.

Make a copy of the folder of the game first, or commit it. Skald keeps the old files as well, but in `cache/`, which many people empty.

## With the editor

Open the game in the new editor. If it needs something, it says so in the picture:

- *Bring the game up to date* does everything of the next section.
- *Add the package platformer*, or another name, appears if the game only lacks a [package](packages.md).

If neither is there, the game runs as it is.

## With the command line

In the folder of the game:

```sh
skald upgrade --packages
skald check
skald test
skald play
```

`skald upgrade` does this:

- It gives everything that had a German name [its English one](changed-names.md), for example `ease = "weich"` becomes `ease = "smooth"`.
- It writes `engine = "0.3.0"` into `game.toml`, a nightly writes `"nightly"`.

With `--packages` it also adds what the engine no longer brings itself: `platformer` for 2D platform games, `cars` and `racing` for everything that drives, `effects` for some of the ready-made effects. They are loaded once from the internet and belong to the game from then on. Without `--packages` the command only names them, and asks if you run it in a terminal.

`skald upgrade --dry` says what would change and changes nothing.

## Objects, if you want them

In 0.3 everything in a scene is an [object](objects.md). The older form with `[[entity]]` and `[[light]]` still runs, so there is no hurry. Whoever wants the new one runs a second command, when the game runs in the new Skald:

```sh
skald upgrade --objects
skald check
skald test
```

It rewrites scenes, prefabs and scripts. Comments and order stay. [From the old form](objects.md#from-the-old-form) lists what becomes what. The button in the editor never does this step.

## What is left for you

The answer of `skald upgrade` has a list `look_at`, with file, line and reason. Mostly it is empty. Otherwise it names what no program can decide:

- a script that puts names together while it runs
- a program of your own that writes scenes: it has to write the new names too
- a package you copied into `packages/`: it stays as it is, `skald package update` takes a newer one
- a mistake that was in a file before

Then play the game once from beginning to end.

Over a network everybody needs the same Skald: a player with 0.2 cannot join a game of 0.3. If your game is published, build and publish it again for everybody.

## Saved games

After `skald upgrade` players go on where they were. Only if the main figure of your game was called `held`, read [The main figure](changed-names.md#the-main-figure) first.

After `skald upgrade --objects` their saved games still load, but doors stand as at the beginning and health is full. If that spoils your game, stay with the older form until your next game, or raise the version of the saved games and [lift them yourself](saving.md#a-new-version-of-the-game).

## Back again

```sh
skald upgrade --undo
```

takes the last upgrade back, together with the packages it added. If you ran two, run it twice. Then every file is as it was, and Skald 0.2 opens the game again. The editor may stay open.

If you changed one of these files in the meantime, nothing happens and the message names it, so that your work is not lost. The files from before are in `cache/upgrade/`.

If the power went out in the middle of an upgrade, the same command puts everything back.

## If something does not work

| What you see | What to do |
|---|---|
| `This game still uses names from before Skald 0.3.0` | `skald upgrade` |
| `… is a package now` or `needs the package 'cars'` | `skald upgrade --packages` |
| `unknown ease 'weich'` | `skald upgrade` was not run, or a script puts the name together. [All new names](changed-names.md) |
| `The upgraded game does not load, so the old files are back` | Nothing was changed. The message says which file has the mistake. Correct it and run the command again |
| Blows no longer hurt | Look for `name = "an"` in `anims/` and write `"on"` |
