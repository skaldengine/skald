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

A game changes at many places at once, and what worked yesterday is broken today by a number in another file. These commands find that without anybody playing. `check` takes seconds to a minute and belongs after every change, `test` before you stop for the day, `compare` after everything that touches light, materials or the renderer, `playtest` before other people get the game.

For one certain moment that you want to see with your own eyes, use the dev mode instead: [`press`, `step` and `strip`](cli.md).

## The first test

Every game from `skald new` has at least one bot. This one is written in two minutes. In a new game of the kind `thirdperson` there is a crystal, and touching it sets `store.touched`:

```sh
skald new mygame
cd mygame
```

```lua
-- bots/first.luau
-- scene: start
-- time: 30
-- Stands still. The crystal must not be touched by itself.
return function()
    if store.touched then fail("touched without anybody there") end
    if time.now > 5 then pass("five quiet seconds") end
end
```

```console
$ skald test first
OK      first             5.0 s game time in   0.4 s  0.31 ms a step   five quiet seconds
```

This shows the format, the times are not a measurement. Five seconds of the game passed in less than one. Now write a wrong name, `store.touchd`, and nothing changes: a test that cannot fail tests nothing. So break the game once on purpose, write `store.touched = 1` at the end of `scripts/start.luau`, see the word `FAILED`, and take it out again.

## `skald check`

It compiles every script and every [shader of the game](shaders.md), reads all scenes, materials, characters, clips, cutscenes, [landscapes](land.md), [simulations](simulation.md), [weapons](weapons.md), conversations and quests, looks up all models, texture sets, sounds and the hooks of cutscenes, and then runs every scene for three seconds of game time without drawing. The [packages](packages.md) of the game are included. All errors are listed at once. If nothing is wrong it prints `Everything is fine`.

If models or texture sets are missing, no scene can start. The message then names the first five. `skald check --all` names every one, each in a line of its own. A `sky_image` without its file is named together with its scene. The pictures of a texture set have to fit together: `<set>_norm.png`, `_orm.png` and `_height.png`, and `_alpha.png` and `_mask.png` if they are there, need the size of `<set>_base.png`, with a power of two at each edge. `skald check` names the material, the file and the size it needs, in the words of `skald dev`. It does the same for skies, [light pictures](lights.md) and [colour tables](picture.md) that dev mode would refuse. It reads only the head of a picture, so one that breaks off in the middle is found when it is drawn. A material that the graphics card would refuse, such as one with an unknown `special`, is a mistake here too, and so is a cave in a land without a `[[ground]]` as long as the material `rock` is missing.

Lines that begin with `Hint:` are no errors: a game that still uses [names from before 0.3.0](changed-names.md), a scene file that has grown too long, scenes that put things on the ground although the game has no height map, effects whose smoke is missing, materials with [`cutout`](scene-format.md#materials) without the picture of their shape, `<set>_alpha.png`, [shaders of the game](shaders.md#values) with an `Image` that nobody names, and sounds that a module such as `skald/combat` plays by itself but the game does not have.

```console
$ skald check
Hint: scenes/start.toml has 612 lines. 'skald --game mygame scene split --scene start' divides it
Model 'lantern' needs material 'brass', which is missing in materials.toml
scenes/start.toml: there is no surface 'gravl'. Available: …
2 error(s) found
```

Hints come first, then one line for each error, then the number of them.

| Part of the game | What is checked besides its keys |
|---|---|
| Scenes | Every name of a model, material, prefab, sound and surface. Things that stand in the same place as something solid: the message ends with `The nearest free place is pos = […]`. Start places, zones and flags of matches. That every scene runs for 180 steps without an error |
| Scripts | That each one can be read as Luau, also those in `bots/`. Names of sounds that are written in the script |
| Sounds | That a file or a [`synth:` sound](sound.md#computed-sounds) of this name exists |
| Cutscenes, conversations, quests | Speakers, nodes, facts, commands, clips and the functions that a cutscene calls |
| Weapons, abilities, matches, cars, tracks, lands, simulations | That the files fit together: a weapon names a clip that exists, a race a track |
| [Screens](screens.md) | Styles, fonts, icons, pictures, boxes, colors and actions. Not the functions of the script |
| Packages | That versions fit and no two bring the same thing |
| `budget.toml` | That it can be read. The limits themselves are for `skald test` |

What it does not see: whether the game can be won, whether it looks right, and everything that happens after the first three seconds.

## Bots

A bot is a script in `bots/` that returns a function. The engine calls it every frame and uses the result as input. It sees the same world as the game's own scripts.

```lua
-- scene: arena
-- time: 180
-- Walks to the altar and fights.
return function(dt)
    local hero = world:find("hero")
    if store.won then pass("boss defeated") end
    if hero.clip == "die" then fail("the hero died") end
    return { x = 0, y = 1, sprint = true, attack = math.floor(time.now * 8) % 2 == 0 }
end
```

| | |
|---|---|
| `-- scene:` | Scene to start, default is the game's start scene. This and the other lines with `--` count only within the first eight lines of the file. |
| `-- time:` | Limit in seconds of game time, default 120 |
| `-- net: players=4 loss=5 delay=80` | Run the bot once per client, all connected to a server over a simulated line, see [Playing together](networking.md#commands) |
| `-- sound: true` | Compute the sound too, so that the bot can [measure it](sound.md#tests) |
| Result | `x`, `y`, `look_x`, `look_y` and every action as `true`, or as a number from 0 to 1 if it is `analog`. For menus `pointer_x`, `pointer_y` and `wheel`. The bot counts as a gamepad, `pad = false` makes it a keyboard, `pad = "My gamepad"` gives it a name for `settings.pad`. nil = no input |
| `steering` | A [steering wheel](settings.md#steering-wheels) for the bot: `{ turn = -90, throttle = 1, brake = 0, clutch = 0, handbrake = 0, buttons = { 5 }, hat = 90 }`. `turn` and `hat` in degrees, pedals 0 to 1. It goes the way of a real one, through the `wheel` keys of the actions, and turns 900 degrees. `input.wheel_force` is the force it gets |
| `steering` with `name` | A wheel that is [plugged in](#a-steering-wheel-that-is-plugged-in) for as long as the bot returns it |
| Several players | One table for each device beside or instead of it: `{ keys = { x = 1 }, pad2 = { jump = true } }`, names as in [`input:device`](building-blocks.md#skaldplayers) |
| `pass(text)`, `fail(text)` | End the test. The first verdict counts: a `pass` after a `fail` in the same frame changes nothing. |

Each bot begins with an empty `store`, in the first language of the game, and with saved games of its own that are gone afterwards. `language:set` in one bot leaves the others alone. Only the players of one bot with `-- net` share their language. `skald test` runs all bots side by side, as fast as the processor allows and without drawing. `skald test <bot>` runs one. Without a name, the files in `balance/` are [played](matches.md#balance) too. As many run at the same time as there are cores and free memory for, `--jobs 2` allows at most two: each one holds its scene in memory, 2 to 3 GB for a large one. The result shows what one step cost on average, and a game can [limit that](performance.md#limits-for-a-scene). With characters in the scene it also shows what walking and posing them takes per frame, in processor time of one core, so that other programs on the machine do not change the number. In the game the work is spread over several cores. A bot also fails if a script reports an error, if the time runs out, or after ten minutes of real time.

### A steering wheel that is plugged in

With a `name` the bot does not only steer, it has a device. `settings.wheel`, `settings:calibrate`, `settings:listen("wheel")` and the force then work as with a real one, and nothing is opened on the computer. So a page for calibrating can be played through:

```lua
-- bots/calibrate.luau
local hands = { name = "Test wheel", range = 540, turn = 0 }
local now, begun = 0, false
return function(dt)
    now += dt
    if begun then
        hands.turn = -270
        local over, found = settings:calibrated()
        if over and found then pass("left is measured") end
    elseif now > 1 then
        begun = true
        settings:calibrate("left")
    end
    return { steering = hands }
end
```

| Key | |
|---|---|
| `name` | Another name is another device. No `steering`, or none with a name, unplugs it |
| `turn` | Degrees, held tight. Without it nobody holds the wheel, and it turns where the force pulls it. That is what the step `force` needs |
| `range` | How far this device turns from stop to stop, 180 to 2520, default 900. The game does not know it until it is measured |
| `force` | `false` = a wheel without force |
| `reversed` | `true` = it counts a force the other way round |
| `throttle`, `brake`, `clutch`, `handbrake`, `buttons`, `hat` | As above |

It follows the [rules for taking over](settings.md#what-a-script-sees): half a second after plugging in, by more than 5 degrees or with a button. It stands beside the tables of several players, not in them, and it stays plugged in over a change of scene.

### Reading the result

```console
$ skald test
OK      walk             14.2 s game time in   1.9 s  0.62 ms a step   crystal touched after 14 s
FAILED  climb            60.0 s game time in   7.5 s  0.60 ms a step   no pass() after 60 s. State: {"animation":…}
        Recording: skald replay load …/cache/tests/climb.replay
1 of 2 bots failed
```

This shows the format, the times are not a measurement. From left to right: result, name of the file, how long the game lasted, how long the computer needed for it, the mean cost of a step without drawing, and the text of `pass` or `fail`.

| Text after `FAILED` | Meaning |
|---|---|
| Your own | A `fail` in the bot, or in a script of the game: `fail` works there, too |
| `no pass() after 120 s. State: …` | The time ran out. Behind it stands where every character is and what it does. Most of the time the bot is stuck somewhere |
| A file and a line | A script stopped with an error |
| `over the limits in budget.toml. …` | The game works, but a step costs more than allowed. Such a bot has been run once more alone before it is reported |
| `player 2: …`, `server: …` | A bot with `-- net:`. This one of them failed |
| `no pass() after 90 s from player 3 (…)` | All others passed |
| `-- net: 'x' has to look like loss=5`, `-- net: '…' is unknown. Possible: players, loss, delay, jitter, reorder, duplicate, limit, seed` | A mistake in the first lines |

`Characters per frame on one core: … ms walking, … ms posing, … of … new poses` below a line is information, not an error.

If there is `balance/`, a line `OK      balance/<name> in 1.2 s` follows for each plan, and `Weapons are out of balance:` with the reasons if one fails.

The values of `-- net:` and what counts if one is left out:

| Key | Default | |
|---|---|---|
| `players` | 4 | Clients, each with a bot of its own |
| `loss` | 0 | Percent of the packets that get lost |
| `delay` | 60 | Milliseconds there and back |
| `jitter` | 5 | Milliseconds by which that varies |
| `reorder`, `duplicate` | 0 | Percent that arrive in another order, or twice |
| `limit` | 0 | kB per second, 0 = no limit |
| `seed` | 1 | Luck of the line |

### Bots that are worth having

**One that wins.** It plays the shortest way through the game. If it passes, nothing on that way is broken. All kinds of `skald new` have one, and [Which kind of game](kinds-of-games.md) says for each what its bot does.

**One for each rule.** Small, with a text that says what is wrong:

```lua
-- bots/locked_gate.luau
-- scene: start
-- time: 20
-- The gate stays closed for somebody without the key.
local gate = world:find("gate")
local closed = gate.pos.y

return function()
    if gate.pos.y > closed + 0.2 then fail("the gate opened without a key") end
    if time.now > 8 then pass() end
    local hero = world:find("hero")
    local d = vector.normalize(flat(gate.pos - hero.pos))
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    -- Movement counts from the camera: x to its right, y away from it
    return {
        x = vector.dot(d, vector.cross(ahead, UP)),
        y = vector.dot(d, ahead),
        use = math.floor(time.now * 2) % 2 == 0,
    }
end
```

**One that begins in the middle.** Nobody has to walk for five minutes to test the last door. A bot is a script like any other, so it may move the hero, set `store` and load a scene:

```lua
-- bots/finale.luau
-- scene: temple
-- time: 60
store.keys = 3
world:find("hero").pos = v3(0, 0, -40)
return function()
    if store.open then pass() end
    return { y = 1, use = math.floor(time.now * 2) % 2 == 0 }
end
```

**One that measures.** `pass` takes any text, so a bot can count and report: how many coins were on the way, how much life was left, how long it took. Compare the text from one week to the next.

Code above `return function` runs once at the beginning, the function in every step, 60 times per second of the game. A bot sees where everything is and needs no eyes. If you want to know how a person does who has to look, take the [playtest](playtest.md).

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

A mistake that a player had is worth a file. Save it at once, while the game still runs, then look at the moment as often as needed:

```sh
skald replay save trouble.replay           # everything since the start
skald replay load trouble.replay           # later: back at the same moment
skald rewind --seconds 2
skald step --frames 1                      # one frame at a time
skald eval "return world:find('boss').clip"
```

Randomness (`rand`, `math.random`), time (`time.now`, `os.clock`) and `wait` belong to the engine and come out the same each time. If a recording leads somewhere else, a file of the game has changed since: a number in a scene is enough. An online game cannot go back while it is connected: `Others play along, so this game cannot go back in time. Call net.leave() first.`

## Finding mistakes

`skald inspect` looks for floating, sunk or doubled things, holes, missing colliders, flicker and more in the running dev mode. See [Seeing, measured](seeing.md#skald-inspect). `python scripts/test_inspect.py` checks it against the scene `eyes` of the game `lab`, a gallery of deliberate mistakes.

`python scripts/eyes/run.py` measures how well an agent solves twenty fixed tasks with and without these commands.

## Checking the denoiser

Light is traced with few rays per pixel and then cleaned. `skald compare --reference 1000` says how close that comes to the truth. It draws each view of `pictures.toml` as the player sees it, then averages 1000 frames of the same moment without the denoiser, and compares the two:

```sh
skald compare gate --reference 1000
```

| Column | Meaning | Good |
|---|---|---|
| `error` | Difference from the averaged picture, in steps of brightness from 0 to 255 | small |
| `detail` | The same for fine structure only, smaller than three pixels | small |
| `sharp` | Fine structure as a share of what the averaged picture has | near 1. Below it is blurred, above it is noisy |
| `flicker` | Difference between two frames in a row while nothing moves | small |
| `cut` | `error` five frames after a cut, when there is no history yet | near `error` |
| `moving` | `error` at the end of half a second of moving sideways | near `error` |
| `light`, `denoise`, `total` | Milliseconds of the graphics card for these two passes and for the frame | |

The last line is the average of all views. The four pictures of each view are in `cache/compare/reference/`: `gate.png`, `gate_cut.png`, `gate_moving.png` and `gate_reference.png`. Nothing is stored in the game and no view can fail: the numbers are there to compare two states of a shader, on the same card.

The averaged picture still has the noise of its own number of frames. If more of them change `error`, take more. The game stands still meanwhile, so water and fire are compared at one moment. For flicker while the camera moves there is [`skald calm`](calm.md).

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

Without `pictures.toml` every scene is compared at 1, 4 and 10 seconds. A missing reference is created. `skald compare --accept` replaces all of them, `skald compare altar` looks at one, `skald compare altar,gate` at two, `skald compare altar --accept` replaces one.

Reference images belong to one graphics card. Another vendor or driver may well give small differences.

```console
$ skald compare
OK      altar            FLIP 0.012, visible on 0.10 % of the picture,   8.1 ms
FAILED  gate             FLIP 0.148, visible on 6.32 % of the picture,   8.4 ms
        …
        old, new, difference: …/cache/compare/gate.png
Pictures differ. If that is intended: skald compare --accept
```

| Line | What to do |
|---|---|
| `NEW` | There was no reference, now there is one. Look at it, a wrong picture is kept as faithfully as a right one |
| `FAILED  … there is no picture: …` | The scene or the `eval` of this view stopped with an error. The others were still compared |
| `FAILED  … the stored picture has another size. Replace it with --accept` | |
| `…, too slow: limit 18 ms` | The picture is right, but takes longer than `max_ms` |
| `pictures.toml has no picture '…'. Available: …` | A typing mistake in the name |

Good views have something to say: one with the hero close up, one far away, one at night, one with water. Choose a moment at which nothing moves by chance, or a small `at`. Five views are looked at, fifty are accepted without looking.

## All of it in one go

This is the order that finds the cheap mistakes first. Each command ends with 1 if something is wrong, so a server for automatic tests stops there:

```sh
skald check && skald test && skald playtest --runs 8 --pictures 0 && skald compare
```

A server without a graphics card runs the first three. In PowerShell, `skald check; if ($?) { skald test }` does the same as `&&`.

The [editor](editor.md#tests) has a panel that lists the bots and runs one or all of them, after reading every file and trying every scene.

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `No bot in …/bots`, `… with the name '…'` | The file is somewhere else or has another name | `bots/<name>.luau`, and the name without the ending |
| The bot stands still | Its input is `nil`, or a menu is open | `skald bot NAME` in the dev mode shows it at work |
| It attacks once and never again | The button never goes up | `math.floor(time.now * 8) % 2 == 0` |
| It runs in circles | The movement counts from the camera, not from the world | Turn the direction as in the example above |
| It passes here and fails on another computer | The files are not the same: something is missing there or was not committed | `skald check` on that computer. Bots run by the clock of the game, a slow computer changes nothing |
| It fails only with many bots at once | Too little memory | `--jobs 2` |
| `check` finds nothing and the game breaks after a minute | It plays only three seconds of each scene | That is what bots are for |
| `compare` fails after an update of the driver | Other rounding | Look at the pictures, then `--accept` |

All keys are listed in [the format reference](scene-format.md#picturestoml).
