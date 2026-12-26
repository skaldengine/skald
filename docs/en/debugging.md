# Stopping a script

When a script does something else than you meant, stop it in the middle and look. A stop shows the line that comes next, every value the script knows there, and which function called which. Then you go on line by line until you see where it goes wrong.

> The ways to stop a script are in the source of the engine and its nightly builds, no released version has them yet.

There are three ways: with the mouse in the [editor](editor.md) of Skald or in VS Code, or with commands beside the running game. All three do the same.

## In the editor

1. Open a script in the panel *Scripts*.
2. Click left of a line number. A red dot appears: the breakpoint. A line without code gives it to the next line that has some.
3. Press F5 to play.

As soon as a script comes to this line, everything stands still. The line is marked, it has not run yet.

![A game stopped at a breakpoint: a cube hangs in the picture, below it the script with a red dot at line 5, beside it the values of angle and side](../media/site/editor-stop.webp)

Beside the text you now see:

| Where | What you see |
|---|---|
| The buttons at the top | Go on (F6), next line (F10), into the function that this line calls (F11), on until this function ends (Shift+F11) |
| *Calculate or change* | Write a piece of Luau and press Enter: `hp * 2` shows the result, `hp = 100` changes the value |
| *Locals* | Variables of this function, made with `local`, and its arguments |
| *Captured* | Variables from further out in the file that this function uses |
| *Globals* | Variables of your scripts without `local` |
| *Called from* | Which function called which, the innermost first. Click one to see its line and its values |
| *What waits meanwhile* | Everything `go` started that waits at the moment. Click one to see where |

Click a table or a thing of the engine to open it, double-click a value to change it.

Right-click a red dot, or the place where one should be:

- *Stop only when …* takes a condition, for example `hp < 10`.
- *Stop from the nth time on …* `5` lets the script pass four times.
- *Write instead of stopping …* `hp is {hp}` writes into the console, with the value in the place of `{hp}`, and the game goes on.

*Tools* › *Play* has the rest: *Stop where a script goes wrong* stops at a mistake before anything is cleaned up, so you see the values that led to it. *Stop at the next line of a script* is for a game that runs and never comes by your breakpoint. *Remove all breakpoints* removes them in every file. F9 sets or removes one in the line with the cursor.

The dots stay when you close the editor, and they move with their line while you write. The first one you set counts from the next start of the game: only then the scripts run in a way that can be stopped, which is slower. A ring instead of a dot says that it does not count yet. With several players at once nothing stops.

## In VS Code

Once:

```sh
skald vscode
```

That installs a small extension into VS Code. After an update of Skald, call it again.

Then, each time:

1. Open the folder of your game in VS Code and in it a script, for example `scripts/start.luau`.
2. Click left of a line number. A red dot appears: the breakpoint.
3. Press F5. The first time VS Code may ask what to use: choose *Skald*.

The game starts, and as soon as a script comes to this line, everything stands still. VS Code marks the line that comes next.

| Where | What you see |
|---|---|
| *Variables*, on the left | All values this line knows. Click a table or a thing of the engine to open it, double-click a value to change it |
| *Watch* | Calculations you want to see at every stop, for example `#enemies` |
| *Call Stack* | Which function called which. Click one to see its values. Coroutines that wait are listed below |
| *Breakpoints* | All red dots, and *Mistakes*: stop where a script goes wrong. This is on from the start |
| *Debug Console*, below | What `print` writes. Type Luau into the last line to run it right there |
| The mouse over a name | Its value |

The buttons at the top: go on (F5), next line (F10), into the function (F11), out of it (Shift+F11), begin the scene again (Ctrl+Shift+F5), end (Shift+F5).

Right-click a red dot to edit it: *Expression* stops only when something is true, for example `hp < 10`. *Hit Count* `5` stops from the fifth time on. *Log Message* `hp is {hp}` does not stop, it writes.

If the game already runs with `skald dev`, F5 uses that one and begins its scene again. To keep the moment it is at, choose *Skald: debug the running game* under *Run and Debug*, *create a launch.json file*. A `launch.json` is only needed for such wishes, also for another scene:

```json
{
  "version": "0.2.0",
  "configurations": [
    { "type": "skald", "request": "launch", "name": "Boss", "scene": "boss" }
  ]
}
```

So far the extension was only tested through the protocol it speaks, not in a running VS Code. If something is odd there, use the editor of Skald or the commands below, and tell us.

Other editors work too if they speak the Debug Adapter Protocol: `skald debug` without anything else is the server, over standard input and output, started in the folder of the game.

## With commands

You need the running game for this: `skald dev` in one terminal, the commands below in a second one. A coding agent uses the same commands.

### The first stop

```sh
skald debug on
skald debug break scripts/start.luau:12
```

The first command turns the debugger on. The second one sets a breakpoint: the game stops as soon as a script comes to line 12 of this file. A line without code moves to the next line that has some, the answer names it.

Now play until it happens. The picture stands still and says `STOPPED AT scripts/start.luau:12`. Line 12 has not run yet.

```sh
skald debug where
skald debug vars
```

`where` answers with the line, and with the functions that led there, the innermost first. `vars` shows the values:

- **Locals**: variables of this function, made with `local`, and its arguments.
- **Captured**: variables from further out in the file that this function uses.
- **Globals**: variables of your scripts without `local`.

A table or a thing of the engine has a number behind `inside`. `skald debug vars --inside 7` opens number 7.

### Going on

| Command | Goes on until |
|---|---|
| `skald debug over` | the next line of this function |
| `skald debug into` | the next line, also inside a function that this line calls |
| `skald debug out` | this function has ended |
| `skald debug go` | the next breakpoint |
| `skald debug pause` | the next line of any script. For a game that runs and never comes by your breakpoint |

A line with `wait(2)` is no obstacle: `over` lets the game run for these two seconds and stops at the line behind it.

Steps stay in your files. Functions of the engine, for example `tween` or everything from `skald/…`, run through as one step.

### Trying something

```sh
skald debug eval "hero.pos.y - ground"
skald debug eval "hp, armour"
skald debug set hp 100
```

`eval` calculates with the values at the stopped line and `set` changes one. Both take any piece of Luau, so you can also call a function. Only waiting is impossible while everything stands still.

For another function of the list from `where`, add its number: `skald debug vars --frame 10002`.

### Stopping at a mistake

With the debugger on, a mistake in a script stops the game where it happens, before anything is cleaned up. `where` shows the message, `vars` the values that led to it. After `skald debug go` the usual error message appears.

`skald debug errors none` turns this off, `skald debug errors all` also stops at mistakes that a `pcall` catches.

### Stopping only sometimes

```sh
skald debug break scripts/start.luau:12 --if "hp < 10"
skald debug break scripts/start.luau:12 --hits 5
skald debug break scripts/start.luau:12 --log "hp is {hp}, at {hero.pos}"
```

The first stops only when the condition is true, the second from the fifth time on. The third does not stop at all: it writes the text into the log, with the values of what stands in `{…}`. That is `print` without touching the file.

`skald debug break` alone lists all breakpoints, `skald debug clear scripts/start.luau:12` removes one, `skald debug clear` all.

### Several things at once

Everything that `go` started runs beside the rest. When one of them stops, all others wait. `where` lists them under `courses`, each with the line it waits in. `skald debug stack --course 2` shows the functions of the second one.

### Stopping at the start

`skald debug on` keeps the moment you are at: the game is calculated again up to there. `start` and the top of the file have already run by then. To stop there, set the breakpoint and begin again:

```sh
skald debug on --again
```

### Turning it off

```sh
skald debug off
```

Without the debugger scripts run at full speed again, and nothing of it is left. It is not part of a finished game either.

## What it cannot do

- **Speed.** With the debugger on, scripts take several times as long, because they are no longer translated into machine code. Measure with [`skald perf`](performance.md) only when it is off.
- **`skald eval`, `skald rewind`, `skald inspect`, films and tests** run through breakpoints. Only the running game stops.
- **Other players do not wait.** A stopped server or player answers nobody, and after a few seconds the connection breaks. Try the script alone first.
- **The interface** of a stopped picture is only drawn as far as the script got.
- **A step backwards** does not exist. `skald debug go` and [`skald rewind 2`](cli.md) bring you two seconds back, then stop again.
- **The first line of a loop.** `over` goes from the last line of a `for` loop directly to its first line inside, not to the line with `for`.
- **An endless loop** is stopped after three seconds as always, see [Scripting](scripting.md#when-something-is-wrong). A debugger that stands still does not count.
- **One line with several functions**, such as `a(function() b() end)`: the breakpoint belongs to the outer one. Put the inner one into a line of its own.
