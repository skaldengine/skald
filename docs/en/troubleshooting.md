# Troubleshooting

This page is sorted by what you see. Every section names the usual reasons, the most frequent one first, with the messages of the engine word for word and the way out. `…` in a message stands for a name, a path or a number of your game.

Most pages about one topic have a section *When something is wrong* of their own. This page is the one to open when you do not know yet which topic it is.

## Look here first

Five commands answer most questions. They need no knowledge of the engine and change nothing.

```sh
skald doctor      # can this computer run it? Look at "warnings"
skald check       # reads every file and plays every scene for 3 seconds, without a graphics card
skald state       # the running game: errors, warnings and the last lines of print
skald inspect     # what is wrong in the picture and in the scene, each with a way to fix it
skald describe    # what is visible and around, in words
```

`check` and `doctor` run by themselves. `state`, `inspect` and `describe` ask the running game, so `skald dev`, `skald dev --headless` or the editor has to be open.

If `skald check` reports something, begin there. One mistake often causes several effects, and the message names the file.

| Where messages are | |
|---|---|
| The terminal in which `skald play` or `skald dev` runs | Everything the engine says |
| In the window, over the picture | A red box in dev mode: `SCRIPT ERROR, THE GAME IS STOPPED` or `ERROR IN A FILE, THE LAST WORKING STATE KEEPS RUNNING`, with the message below. It goes away when the file is repaired |
| `skald state` | `error` and `warnings` of the running game |
| `cache/dev/log.txt` | The same as the terminal, if a coding agent started the dev mode through [MCP](agents.md) |
| `cache/crash/<time>/crash.txt` | After a [crash](#it-ends-by-itself-or-crashes) |

`SKALD_LOG=debug` in the environment makes the engine say more.

## The program does not start

### No graphics card, or the wrong one

| Message | What to do |
|---|---|
| `No suitable graphics card found. Skald needs Vulkan 1.3 (GTX 900, RX 400, Intel HD 600 or newer), and 3D games show everything from RTX 20, RX 6000 and Arc A on. …` | The end of the message says what is missing on each card. The lines below are such ends |
| `… Vulkan finds no card at all here: install or update the graphics driver.` | Take the driver from the maker of the card. The one that Windows installs by itself is often without Vulkan |
| `… lacks Vulkan 1.3: install the newest driver from …, and if that does not help, it is too old.` | Do that. The one that Windows installs by itself is often older |
| `This scene is 3D, and … cannot draw it because it lacks …: update the graphics driver, and if that does not help, use a computer with a GTX 900, RX 400, Intel HD 600 or newer.` | If the newest driver does not help: there is no replacement for this in the engine. [2D scenes](2d.md) run on this card |
| `Vulkan is not installed. Update the graphics driver` | The same. On Linux: `Vulkan is not installed. It needs a graphics driver and libvulkan.so.1, often a package libvulkan1`. [One command](getting-started.md#on-linux) installs both |
| `A library for windows is missing. …` | Only on Linux. [One command](getting-started.md#on-linux) installs what the message names |
| `There is no desktop here on which a window could open: …` | Only on Linux, for example over SSH. Start it in a terminal of the desktop, or work [without a window](cli.md#without-a-graphics-card) |
| `Vulkan could not be started. Install or update the graphics driver` | The same |
| `SKALD_CARD asks for '…', but this computer has: ….` | Take a name from the list, or remove the variable |
| `… cannot show pictures in this window. If the computer has another graphics card, name it in the environment variable SKALD_CARD; …` | On a laptop the screen hangs on one of two cards. Name the other one, see [Which card is used](graphics-cards.md#which-card-is-used) |

Without a card you can still work on a game: [`skald dev --headless`](cli.md#without-a-graphics-card) answers in words, `skald check` and `skald test` play it, and `skald build` builds it.

`skald doctor` says all of that at once and also works where nothing else starts. If Skald ends without a message, or with `The program died with code …`, [`skald-try.exe`](graphics-cards.md#when-skald-ends-as-soon-as-it-starts) finds out which step the graphics driver dies in.

### Files of the engine are missing

| Message | What to do |
|---|---|
| `The files of the engine are missing: there is no shaders/ beside …. Unpack the whole ZIP file of Skald into a folder, leave its files together and start it from there, or set SKALD_HOME to its folder.` | `skald.exe` was started from inside the ZIP, or moved out of its folder |
| `SKALD_HOME is …, but the engine is not there: shaders/ is missing` | The variable points to an old place. Correct it or delete it |
| `The shader compiler slangc could not be started (…). It belongs into tools/slang of the engine: unpack Skald again, or in its repository run scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux). …` | A virus scanner may have removed it. In the repository it is not there before `scripts/setup` ran once |

### No game, or too many

| Message | What to do |
|---|---|
| `There is no game here. Create one with 'skald new mygame', go into the folder of a game, or name its folder: skald --game path/to/mygame …` | The terminal is in the wrong folder. The right one contains `game.toml` |
| `Which game? Here are: a, b. …` | Several games are here. Go into the folder of one, or `skald --game a …` |
| `There is no game '…'. …` | A typing mistake after `--game` |
| `A dev mode is already running for this project (process …). End it with 'skald quit'.` | Use the one that runs. All commands go to it |
| `… is already open in the editor, in another window (process …). Go on there, or close that window first. Nothing was changed or lost.` | The live commands reach the editor too |

### Something in the game stops it

The dev mode starts even if a file is broken and waits for its repair. `skald play` ends with the message.

| Message | What to do |
|---|---|
| `error in scenes/start.toml: TOML parse error at line …` | The lines below it show the place with a mark. `unknown field` means that the key does not exist there, and the message lists those that do. `[[scene]]` names several files: the right one is in the message |
| `… characters/….toml is missing. Available: …` | A scene or a script names a character that has no file |
| `Model '…' does not exist. Expected: …`, `Texture set '…' does not exist. Expected: …`, `Sky '…' does not exist. Expected: …` | The message names the file that is looked for. Demo games need [their downloads](demos.md#when-a-file-is-missing) |
| `the height map … is missing in …` | `height` in `game.toml` names a file that is not there. For flat ground write `height = ""` |
| `env.… does not exist. Available: …`, `this scene has no [sky] table` | See [the scene file](scene-format.md#env-light-weather-look) |

### Windows warns, or the window closes at once

Skald is not signed, so Windows may say that it protected the computer: *More info*, then *Run anyway*. A window that opens and closes again was started with a double click and had something to say: open a terminal in the same folder and start it there. A finished game shows its last message in a window with the title *The game could not start*.

## The picture is black or far too dark

Look at the same place with other eyes. `--debug 2` shows the directions of the surfaces, without any light:

```sh
skald look --debug 2      # is anything there at all?
skald look --debug 4      # does light arrive?
skald inspect --only too_dark,stuck,hole
```

| `--debug 2` | `--debug 4` | So |
|---|---|---|
| Shows the scene | Dark | There is no light. See below |
| Shows the scene | Bright | The surfaces are black, or the exposure is too low. `skald set env.exposure 2`, then look at `base` in `materials.toml` |
| Black, or one colour | – | The camera sees nothing. It is inside a thing, below the ground or looks at the sky |

| Why | What to do |
|---|---|
| No sun and no lamp | `sun_strength` in `[env]`, or a [first lamp](lights.md#the-first-lamp) |
| It is night because nobody chose anything else | The defaults of `[env]` are a winter night with a moon. Set a sun, or a [state of the sky](weather.md#states) |
| The place lies in a [`[[indoor]]`](scene-format.md#indoor-houses-and-caves) box | The sky does not reach in there. It needs lamps |
| The camera is inside a wall or a tree | `inspect` says `stuck` with the text `the camera is inside it`. Move `pos` in `[camera]`, or give the thing a collider so that the [camera modules](scripting.md#skaldcamera) keep out |
| A script fades the picture and never opens it again | `skald eval "return world.fade"`: 0 is black. Look for `world.fade` or `fade_to(0, …)` without the way back. `skald restart` shows the scene from its start |
| Everything is black after a driver message | The [optional features](graphics-cards.md#optional-features) one by one: `SKALD_WITHOUT=async_compute,async_loading` |

Lamps that are there and give no light have [a table of their own](lights.md#when-something-is-wrong). For a picture that is not black but wrong in brightness or colour see [The picture](picture.md#when-something-is-wrong).

## A model is invisible

Ask the running game first:

```sh
skald query crate         # does it exist, where is it, and how large is it?
skald look --at crate     # goes there
```

| What `query` says | Why | What to do |
|---|---|---|
| `there is no entity named 'crate'` | The name is written differently, the file of a long scene lies outside of `scenes/<name>/`, or a script removed it | `skald describe` lists what is there |
| Another `pos` than expected | `y` is up, forward is −z, metres | Numbers from Blender have y and z swapped and forward turned |
| `y` below the ground | `pos` counts from height 0, not from the terrain | `ground = true`, or `skald place`, which finds the ground |
| Everything is right | It is too small or too large by a factor of 100 | `skald import` with [another scale](importing.md), or `scale` |
| `visible` is `false` | A script or a cutscene hid it | |

| Other reasons | What to do |
|---|---|
| `Model '…' is not loaded. Add it to preload in game.toml.` | Only a script makes this model, so nobody knew that it would be needed. Add it to `preload` |
| `Prefab '…' is not loaded. Add it to preload in the scene file. Loaded: …` | The same for a prefab |
| `Model '…' needs material '…', which is missing in materials.toml` | Add the table. `skald import` writes it for you. A running `skald dev` says the same about a mesh, keeps the last working state and goes on by itself as soon as the material is there |
| It disappears a few metres away | `far` at the entity or in `[[scatter]]` |
| One can look through from one side | The faces are one-sided and turned around, `inspect` calls that `hole`. Turn them in the modelling program, or write `two_sided = true` in the material |
| `The scene has … visible entities, only the nearest … are drawn. …` | More than the [fixed limits](performance.md#fixed-limits) allow |
| `Too much geometry is visible at once, some of it is missing in the picture. …` | `far` in `[[scatter]]`, or look at fewer things |

## A character floats, sinks or falls

Characters walk on [colliders](scene-format.md#what-characters-walk-on), not on what is drawn. Most of the time one of the two is missing or has another size.

```sh
skald inspect --only floats,sunk,no_floor,no_collider,stuck,slides
```

| What `inspect` says | Why | What to do |
|---|---|---|
| `stands on a collider … m above what is visible` | The box is larger than the model | `collider = "mesh"`, or a smaller `size` |
| `its feet are … m above the ground` | `pos` in the file is wrong | It names the right number: `set pos y = …` |
| `hangs in the air, nothing is below it` | | `move it onto the ground or attach it to something` |
| `characters walk through … m² of it` (`no_collider`) | The model has no collider, so for characters it is air | `add collider = "box" or "mesh", or accept it if it is soft` |
| `no_floor` | A collider without anything to see, or the other way round | `put visible ground there or take the collider away` |
| `stands inside the collider of … at …` | It was placed into a wall or the ground | `move it out, or make the collider smaller` |

| What you see | Why | What to do |
|---|---|---|
| Everybody falls at once when the scene begins | There is no ground. `height = "none"` in `game.toml` means exactly that | `height = ""` for flat ground at 0, or a floor with a collider |
| Falls through one bridge or roof | It has no collider | `collider = "mesh"` |
| Falls through a platform that a script moves | It jumped more than 2 m in one frame, which nobody follows | Move it a little in every `tick` |
| Walks on the terrain and through all houses | `solid = false` | Remove it |
| Cannot get up a stair | The steps are higher than `step` of the character, or the collider is a ramp steeper than `slope` | Lower steps, or a larger `step` in `characters/<name>.toml` |
| A loose thing falls out of the world | It is thin and fast, or it was placed half inside the ground | `skald check` says so for places in the scene file: `… The nearest free place is pos = […]` |
| A tower or a wall falls apart at the start | The things overlap a little and push each other away | See [Things that break](physics.md#things-that-break) |
| `the body of entity #… stands still now, its position or speed is not a number. Look for a division by zero in the script` | A script divided by 0 or took the direction of a vector without length | `skald eval "return world:find('…').pos"`, and look for `.unit` or `/` |

A foot that slides although the character stands well is a matter of [moves](moves.md#when-something-is-wrong) or of the [clip](animation.md#when-something-is-wrong).

## A script does nothing

| Check | |
|---|---|
| Is it the right file? | `scripts/<scene>.luau` belongs to the scene of the same name, unless the scene file has `script = "…"`. Other files run only when somebody writes `require` |
| Does it run at all? | `print("here")` in the first line. It appears in the terminal and in `skald state` |
| Did it end with an error? | An error stops the game, and the last picture stays. The message has the file and the line |
| Is it paused? | `skald state` says so. `skald resume`. In the editor nothing runs before *Play* |
| What does it do step by step? | `skald debug on`, then `skald debug break scripts/start.luau:12`: the game [stops there](debugging.md) and shows all values |
| Are the names right? | `function tick(dt)`, `function start()`, `function draw()` in small letters, and not `local` |

| Message | What to do |
|---|---|
| `the script runs for more than 3 s: probably an endless loop without wait()` | A loop needs `wait(0)` and has to run inside `go(function() … end)` |
| `attempt to index nil with '…'` | `world:find` found nothing. Compare the name with the scene file |
| `there is no entity named '…'` | The same, from a function that wants a name |
| `the entity no longer exists` | A variable outlived its thing. Ask `e.alive` first |
| `'…' is not a character` | Only characters walk, play clips and take hits. A crate does not |
| `[[…]] only works in a 2D scene, one with a [canvas]. See: skald docs 2d` | And the other way round: `… belongs to 3D scenes, this one has a [canvas] and is flat. See: skald docs 2d` |
| `a loose thing needs a mass in kg` | `mass` at the entity |
| `net: only the server changes the scene, world:load("…") is ignored` | In an online game rules run on the server. See [Networking](networking.md#messagename-remote-calls) |

The errors that only scripts have are listed in [Scripting](scripting.md#when-something-is-wrong).

**A key does nothing.** `Unknown action '…'. Allowed: …` names those that exist. If the action exists, the player may have given it another key: `cache/settings-<game>.toml` keeps such changes in dev mode, and deleting it restores the defaults. `skald press jump` presses the action without a keyboard: if that works, the key is the problem, otherwise the script.

**A change does nothing.** `skald change` waits for the file to be read again and says what became of it. Values given with `skald set` lie above the file until it is saved once more, those of `skald eval` until `skald restart`. In a [scene of several files](scene-format.md#a-scene-in-several-files) the same thing may be set twice, and a saved game may put an old value back: `skald restart`.

## There is no sound

| Why | What to do |
|---|---|
| The dev mode runs without a window | `skald dev --headless` never plays sound. `skald sound --seconds 3` records what would be heard |
| `No sound: …` in the terminal | The computer has no output device. The game runs silently and begins to play when one appears |
| The player turned it down | The settings: volume, music, voices. `skald settings` shows them |
| `There is no sound '…'. Available after synth: are …` | Neither a file in `sounds/` nor a computed sound. `skald check` finds all of these: `sound '…' is neither in sounds/ nor in cache/art/sounds` |
| `Sound '…' stays silent, because its file cannot be read` | The file is damaged or in a format that [Skald does not read](sound.md#files) |
| `Music: the track '…' stays silent: …` | The rest of the line says why |
| `There is no snapshot '…' in sound.toml. Available: …` | A typing mistake in a [position of the mixer](sound.md#snapshotname-positions-of-the-mixer) |
| It is too far away | A sound with a `pos` gets quieter with distance and through walls. `skald sound` without options lists what is playing and what is hidden |
| A blow makes no sound | `Hint: skald/combat plays the sound 'swing' where a script names no other, and there is none. Put swing.wav into sounds/, or several versions as swing_1.wav, swing_2.wav` |

More in [Making sounds](making-sounds.md#when-something-is-wrong) and [Hearing by looking](sound.md#hearing-by-looking).

## It is slow

First find out who is slow. `skald state` has it in `warnings`:

| Warning | Who | Next |
|---|---|---|
| `The GPU needs … ms, the target is … ms. 'skald perf' shows which pass costs most` | The graphics card | [Reading `skald perf`](performance.md#reading-skald-perf) has a table: pass, usual cause, what helps |
| `Scripts need … ms per frame, most of it here: …` | Your script, with the line | `skald perf scripts`. Usually a search through all entities in every frame |
| `The world needs … ms per frame besides the scripts (…). 'skald perf cpu' shows every part` | Physics, characters, particles | [Processor](performance.md#processor) |
| `Graphics memory is almost full: … of … MB. 'skald perf --memory' shows the largest allocations` | Memory | Smaller textures, or fewer different ones |
| `Graphics memory does not hold the geometry in view, detail was reduced. Fewer different models help` | Memory | |

| What you see | Why | What to do |
|---|---|---|
| Only the very first start takes long | Textures, models and shaders are converted once | Wait. They are kept in `cache/cooked` and `cache/shaders` |
| Slow since you changed something | | `skald change` prints the cost before and after, `skald perf history` keeps it over days |
| A short stop now and then | Something is loaded or built at that moment | `skald perf hitches` lists those moments with `causes`, see [Stutters](performance.md#stutters) |
| Fast here, slow for somebody else | Another card | A [report](graphics-cards.md#a-report-from-somebody-elses-computer) from that computer. `SKALD_VRAM=6000` makes a large card behave like a small one |
| Never faster than 60 | The screen decides | `skald play --no-vsync` to measure |
| On a laptop everything is slow | The card in the processor is used | `skald doctor` marks the one in use, [`SKALD_CARD`](graphics-cards.md#which-card-is-used) names another |

`skald settings graphics.preset low` shows at once how the game looks and runs at the lowest quality.

## Something flickers

| What flickers | Why | What to do |
|---|---|---|
| Two patterns in one plane change places | Two surfaces lie in the same spot. `skald inspect --only z_fighting` finds them | Lift one by 1 cm, or remove it |
| Leaves, grass and thin bars in the distance | Things smaller than a pixel | `skald calm --without all` says which part of the renderer is at work, [Your own things](calm.md#your-own-things) what helps |
| Dots in dark rooms | Few rays find the light | Smaller `range` of the lamps, see [Lights](lights.md#when-something-is-wrong) |
| A model changes its shape at a distance | Levels of detail | `skald calm` names it under `restless` |
| A thing jumps between two places | Two scripts, or a script and physics, move it | Let one do it. Move [loose bodies](physics.md#moving-things-by-hand) with a push instead of `pos` |
| A thing leaves a trail behind | It is a new thing in every frame, so nobody knows where it was before | Move one thing instead of spawning a new one |
| An own shader sparkles | The pattern is finer than a pixel | `p.pixel()`, see [shaders](shaders.md) |
| The brightness goes up and down | The automatic exposure follows the sky | [`[env.meter]`](picture.md#envmeter-automatic-exposure) |

`skald strip 0.1,0.2,0.3` puts moments beside each other. A still picture never shows flicker.

## It ends by itself or crashes

| Message | What to do |
|---|---|
| `The crash was recorded in …` | The folder has the reason, the last messages and a recording that `skald replay load …` plays again. See [After a crash](graphics-cards.md#after-a-crash) |
| `The graphics card stopped working in step … of …: …` | The driver gave up. Update it. If it happens again at the same step, [report it](#none-of-this-helps) |
| `The graphics card stopped working. Start it once more: if it happens again, the message then names the step` | Do that. This start is a little slower and names the step |
| `The graphics memory is full: … does not fit into memory, … of … MB are in use. Lower the quality of textures or the resolution, or close other programs` | [When graphics memory is short](performance.md#when-graphics-memory-is-short) says what was already tried by then |
| `there are too many textures at once: at most … fit on the graphics card` | Fewer texture sets in one scene, and `carry` less into the next |
| Nothing at all, the window is gone | `SKALD_LOG=debug`: the last line names the pipeline that the driver was building |

## Saving does not work

| Message | What to do |
|---|---|
| `The save file could not be written, it is tried again every second: …` | The disk is full, the folder is read-only, or a backup program holds the file. As soon as it works again nothing is lost |
| `… Using the version before it.` | The newest file was damaged, for example after a power cut. The one before it was read |
| `the saved … does not fit this version of the game: …` | You renamed or removed what was saved. The rest is loaded. See [A new version of the game](saving.md#a-new-version-of-the-game) |
| `Skald keeps what it makes in the folder of the game, in cache/ and dist/. If you may not write there, move the game into a folder of your own. If you may, another program has the file open.` | Not in `C:\Program Files`, and not inside the ZIP |

## The build fails

`skald build` checks the whole game before it writes anything.

| Message | What to do |
|---|---|
| `Fix these errors first:` | The same list as `skald check` |
| `… contains other files, nothing was deleted. Choose another folder with --out` | The target folder holds something that no build put there |
| `could not delete …. Is the game running?` | Close the finished game |
| `The folder … cannot be created. Choose one you may write into with --out` | |
| `game.toml, [build] leave_out: there is no scene '…'. Scenes: …`, `…the game starts with '…', so it has to come along` | [Smaller games](shipping.md#a-smaller-game) |
| `The game has … bytes, one program file may have …. Use --split scenes instead.` | [Ways to split](shipping.md#ways-to-split) |
| `The server program for … is not here. Download … from … into …` | Do that once, or `skald build` for this system |
| `it belongs to Skald …, and this is …` | The program for the server is from another version. Download the one with the same number |
| `could not start cargo` | Only in the repository of the engine: Rust is missing |

And if the finished game does not run on another computer:

| Message | What to do |
|---|---|
| `… is missing. Copy all files of the game again.`, `… is damaged (…). …`, `… belongs to another version of the game. …` | The folder has to stay together. Files of an old and a new build must not be mixed |
| `This program plays finished games of Skald, but there is none beside it. To make a game, start skald.` | `.exe` was moved away from its data |
| `The game in … is incomplete, its build was interrupted. Run 'skald build' again.` | |
| `… contains the path of your user folder (…)` from `skald pack check` | A file of the game holds your name. Find it with a search, usually it is in an imported model or a note |
| `This game was built without its shader …. Build it again with skald build.` | |

## An online game does not connect

| Message | Why | What to do |
|---|---|---|
| `nobody answers at this address` | Wrong address, wrong port, or a router and a firewall in between | On the same computer try `--join 127.0.0.1` first, then the address inside the house, then the outer one. Without a free port take a [room](networking.md#rooms) |
| `the server answers but gives no seat` | It is busy or the connection is very bad | Again |
| `that server runs an older version of the engine and has to be updated`, `that server runs a newer version of the engine, update this game`, `the files of the game differ: both sides need the same version` | Both sides need the same build | Send everybody the same folder |
| `the package '…' is 1.0.0 here and 1.1.0 on the server: …` | A [package](packages.md#the-same-packages-on-all-sides) of the game differs. *Here* is the side that wants to join | Copy the game with its packages from one side to the other |
| `that server runs another game` | Another game of Skald uses this port | `--port` |
| `the game is full` | `players` in `net.toml` | |
| `too many players of that server share your address` | Many people behind one router | `per_address` in [`net.toml`](networking.md#nettoml) of the server, 8 without it, 0 for no limit |
| `the password is wrong` | | |
| `the server has another key than expected` | It was set up anew, or somebody else answers there | Ask the host. Do not go on if they know nothing about it |
| `this world is locked: only people who have been here before may join` | | [Who may do what](worlds.md#who-may-do-what) |
| `timeout` | Nothing came for a while | |
| `UDP port … cannot be opened, another program uses it` | The game already runs, often as a forgotten server | End it, or `--port` |
| `this room code has a typing error, compare it once more` | | |
| `a room needs a relay: write relay = "address" into net.toml, or name one with --relay. …` | Skald runs no relay for you | [Rooms](networking.md#rooms) |
| `the relay '…' cannot be found` | The name does not exist or there is no internet | |
| `'…' has no net.toml, so there is nothing to play together. See: skald docs networking` | The game was not made for it | [Your first online game](first-online-game.md) |
| `SKALD_NET=local is set, so only a relay on this computer is possible, not '…'` | A variable for tests | Remove it |

The port has to be open for **UDP**, not TCP. Most tests in a browser look at TCP and say nothing about it.

**They connect, but see different things.** `net: this game and the host differ at step …: …` in the terminal says where a [rollback](networking.md#rollback) game went apart. In every other game something is moved by a script on one side only, or is not listed in `net.toml`. `skald net sim --players 2` plays both on one computer, where you can look at both.

**It jerks.** `skald net sim --loss 5 --delay 80` shows how the game feels with a bad line, `skald net stats` what goes over it. [Your own server](your-own-server.md#when-something-does-not-work) has a list for servers.

## A command does not answer

| Message | What to do |
|---|---|
| `The dev mode is not running. Start it with 'skald dev' (window) or 'skald dev --headless'.` | This command asks the running game |
| `skald` is not recognised as a command | The folder of the engine is not in `PATH`, or the terminal was open before you added it. See [Commands in the terminal](getting-started.md#commands-in-the-terminal) |
| `x: --… needs a value`, or a value arrives cut off | The shell took `;`, `*` or a space for itself. Put the value in quotes |
| It waits for ever | The game is loading. `skald state` in a second terminal |

`skald <command> --help` lists the options. [Commands](cli.md) has all of them with an example.

## None of this helps

1. `skald docs WORD` searches the whole documentation, and `skald recipe` shows small examples that work. Compare yours with one.
2. Make it small. `skald new trial --kind empty`, add only what is needed to see the problem. Half of all problems are gone before the last step.
3. `skald rewind 3` and `skald replay` show the same moment as often as you like.
4. Look into [Known limitations](limitations.md). It may be missing on purpose.
5. Report it. `skald doctor --report` writes [one file](graphics-cards.md#a-report-from-somebody-elses-computer) with everything about the card and the last crash, without your name. Nothing is sent. [CONTRIBUTING.md](https://github.com/skaldengine/skald/blob/main/CONTRIBUTING.md) says what else helps.

The words of the engine are explained in the [glossary](glossary.md).
