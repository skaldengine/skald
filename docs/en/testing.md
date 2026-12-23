# Testing

Five commands answer five questions.

| Command | Question | Needs a GPU |
|---|---|---|
| `skald check` | Is every file valid, and does every scene start? | No |
| `skald test` | Can the game be played through? | No |
| [`skald playtest`](playtest.md) | What goes wrong when people play it? | Only for pictures |
| `skald compare` | Do fixed views still look the same? | Yes |
| `skald rewind`, `skald replay` | What exactly happened there? | Yes, dev mode |

`check`, `test`, `playtest` and `compare` exit with code 1 if something is wrong.

## `skald check`

It compiles every script and every [shader of the game](shaders.md), reads all scenes, materials, characters, clips, cutscenes, [landscapes](land.md), [simulations](simulation.md), [weapons](weapons.md), conversations and quests, looks up all models, texture sets, sounds and the hooks of cutscenes, and then runs every scene for three seconds of game time without drawing. The [packages](packages.md) of the game are included. All errors are listed at once. If nothing is wrong it prints `Everything is fine`.

If models or texture sets are missing, no scene can start. The message then names the first five. `skald check --all` names every one, each in a line of its own.

Lines that begin with `Hint:` are no errors: a scene file that has grown too long, scenes that put things on the ground although the game has no height map, effects whose smoke is missing, and sounds that a module such as `skald/combat` plays by itself but the game does not have.

## Bots

A bot is a script in `bots/` that returns a function. The engine calls it every frame and uses the result as input. It sees the same world as the game's own scripts.

```lua
-- scene: arena
-- time: 180
-- Walks to the altar and fights.
return function(dt)
    local hero = world:find("held")
    if store.gewonnen then pass("boss defeated") end
    if hero.clip == "tod" then fail("the hero died") end
    return { x = 0, y = 1, sprint = true, attack = math.floor(time.now * 8) % 2 == 0 }
end
```

| | |
|---|---|
| `-- scene:` | Scene to start, default is the game's start scene. This and the other lines with `--` count only within the first eight lines of the file. |
| `-- time:` | Limit in seconds of game time, default 120 |
| `-- net: players=4 loss=5 delay=80` | Run the bot once per client, all connected to a server over a simulated line, see [Playing together](networking.md#commands) |
| `-- sound: true` | Compute the sound too, so that the bot can [measure it](sound.md#tests) |
| Result | `x`, `y`, `look_x`, `look_y` and every action as `true`, or as a number from 0 to 1 if it is `analog`. For menus `pointer_x`, `pointer_y` and `wheel`. The bot counts as a gamepad, `pad = false` makes it a keyboard. nil = no input |
| Several players | One table for each device beside or instead of it: `{ keys = { x = 1 }, pad2 = { jump = true } }`, names as in [`input:device`](building-blocks.md#skaldplayers) |
| `pass(text)`, `fail(text)` | End the test. The first verdict counts: a `pass` after a `fail` in the same frame changes nothing. |

Each bot begins with an empty `store` and saved games of its own that are gone afterwards. `skald test` runs all bots side by side, as fast as the processor allows and without drawing. `skald test <bot>` runs one. Without a name, the files in `balance/` are [played](matches.md#balance) too. As many run at the same time as there are cores and free memory for, `--jobs 2` allows at most two: each one holds its scene in memory, 2 to 3 GB for a large one. The result shows what one step cost on average, and a game can [limit that](performance.md#limits-for-a-scene). With characters in the scene it also shows what walking and posing them takes per frame, in processor time of one core, so that other programs on the machine do not change the number. In the game the work is spread over several cores. A bot also fails if a script reports an error, if the time runs out, or after ten minutes of real time.

A press counts only when a key goes down. A bot that wants to attack repeatedly has to let go in between, as in the example.

A failed run is saved as `cache/tests/<bot>.replay`. Look at it in dev mode:

```sh
skald replay load cache/tests/fighter.replay
```

`skald bot <name>` lets a bot play in the running dev mode, `skald bot off` stops it.

## Rewind and replay

Dev mode records every input and every `skald eval`. Going back means building the world again and playing the recording up to an earlier moment.

```sh
skald rewind --seconds 5
skald step --frames 10
skald look --at boss
```

`skald replay save <file>` writes everything since the start, `load` plays a file. A recording is text. The first line holds the seed of the random numbers and the scene. A line `store {…}` holds the `store` at the start, if it was not empty, and `settings {…}` the player's options that differ from the default. Then follows one line per change, with the number of frames, the length of each frame, movement, camera and actions. A line `eval "…"` is a command that ran before the next frame.

A recording is only valid for the version of the game it was made with.

## Finding mistakes

`skald inspect` looks for floating, sunk or doubled things, holes, missing colliders, flicker and more in the running dev mode. See [Seeing, measured](seeing.md#skald-inspect). `python scripts/test_inspect.py` checks it against the scene `augen` of the game `labor`, a gallery of deliberate mistakes.

`python scripts/eyes/run.py` measures how well an agent solves twenty fixed tasks with and without these commands.

## Comparing pictures

`pictures.toml` lists views that should not change by accident:

```toml
[[picture]]
name = "altar"
scene = "arena"
at = 3
cam = [1.7, 1.6, 2.3]
target = [0, 0.8, 0]
fov = 42
limit = 2.0
max_ms = 18
```

`skald compare` renders each view at 1280 × 720 and compares it with `pictures/<name>.png` [as the eye does](seeing.md#comparing-pictures-as-the-eye-does). If a difference is visible on more than `limit` percent of the image (2), or if its mean is above `flip` (0.1), it names the regions with their probable cause and writes the old image, the new one and a map of the difference to `cache/compare/<name>.png`. If `max_ms` is set, it also reports a view that has become too slow.

Without `pictures.toml` every scene is compared at 1, 4 and 10 seconds. A missing reference is created. `skald compare --accept` replaces all of them, `skald compare altar` looks at one, `skald compare altar --accept` replaces one.

Reference images belong to one graphics card. Another vendor or driver may well give small differences.

All keys are listed in [the format reference](scene-format.md#picturestoml).
