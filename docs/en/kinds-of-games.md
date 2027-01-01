# Which kind of game

Start here. One command makes a small game of the kind you want. It is finished enough to be fun for a minute, and short enough to be read in ten.

```sh
skald new mygame --kind platformer
cd mygame
skald play
```

| `--kind` | What you get | Built from |
|---|---|---|
| `story` | A valley, somebody who asks for help, a conversation with choices, a quest, a cutscene, saving | [dialogue](dialogue.md), [quests](quests.md), [cutscenes](cutscenes.md), [saving](saving.md) |
| `thirdperson` | A meadow between mountains, a figure seen from behind, stairs, a bridge, a floating stone | `skald/player` third, parts |
| `firstperson` | Halls with switches, doors, beams, walls to run along, a clock | `skald/player` first, parts |
| `arena` | A walled yard for two teams of three, three guns, three kinds of match. At once with bots, over the network by *Host* and *Join* in its menu, or up to four people at one screen | [`skald/match`](matches.md), [weapons](weapons.md), [`net.toml`](networking.md) |
| `platformer` | Islands in the air, coins, springs, moving platforms, checkpoints | `skald/player` side, parts |
| `platformer2d` | A glowing forest in painted flat pictures: run, jump, swim, dash, collect lights | [`canvas`](2d.md), package [`platformer`](2d.md#the-package-platformer) |
| `metroidvania` | One connected cave in pixels: strike in four directions, find three relics that open new ways, rest at statues, a map that draws itself, a guardian before the way out | [`canvas`](2d.md), package [`platformer`](2d.md#the-package-platformer), [saving](saving.md) |
| `topdown` | A yard at night, enemies in five waves, a gun, barrels that explode | `skald/player` top, `skald/health`, `spawn.wave` |
| `topdown2d` | A meadow at dusk in pixels, seen from above: slimes to fight, crystals to bring home | [`canvas`](2d.md), `skald/topdown` |
| `rpg2d` | A small role-playing game in pixels, seen from above: a village that has lost its light, a vault below the hill, talks with portraits, three quests, a bag, a shop, chests, levels, a tax collector to argue with and a goose | [`canvas`](2d.md), `skald/topdown`, [dialogue](dialogue.md), [quests](quests.md), [bag](quests.md#belongings), [saving](saving.md) |
| `racing` | Karts on a small course, three laps against four drivers, best times | [cars](cars.md), [tracks](racing.md), packages [`cars`](cars.md#the-package-cars) and [`racing`](racing.md#the-package-racing) |
| `strategy` | Workers to select and send, ore to gather, towers to build, a core to defend against raids | `skald/view` over, `skald/pointer` |
| `town` | A hamlet of forty people who live by themselves: build homes, farms, mills, bakeries and streets until it is a town | [simulation](simulation.md), `skald/overview`, `skald/builder`, `skald/charts` |
| `factory` | Ore out of the ground, belts, arms, furnaces and power: one line stands there, build the rest until a hundred boards are sold | [factories](factories.md), `skald/overview`, `skald/builder`, `skald/charts` |
| `wildlife` | A meadow where hundreds of hares and their foxes live by themselves, and grass, hares and foxes rise and fall in waves: let it rain, bring in animals, keep both kinds alive | [simulation](simulation.md) with rules only, `skald/overview`, `skald/charts` |
| `survival` | A fire in the woods: fell trees, break rocks, pick mushrooms, build palisades, gates and stakes on squares, and hold out for three nights | `skald/player` top, `skald/grid`, `spawn.wave`, [`[sky]`](weather.md), [`[nav]`](ai.md) |
| `tactics` | Three figures against many on squares, turn by turn, without luck: ways, reach, sight, healing, a step back | `skald/grid`, `skald/phase`, `skald/pointer` |
| `football` | Three against three and two keepers in a cage under floodlights, a match of three minutes: alone, up to four people at one screen in one picture, or six over the network, together or against each other | [`net.toml`](networking.md) and [`net.person`](networking.md#two-people-at-one-computer), a ball in plain numbers |
| `cards` | A deck of cards against four foes, one after the other: energy, guard, poison, a new card after every fight | `skald/deck`, `skald/hand`, `skald/phase` |
| `rhythm` | Four keys, four lanes, two songs written in a text file: every key hit in time is a note of the melody | `skald/beat`, `skald/phase` |
| `empty` | Ground, sky, one cube | |
| `empty2d` | Sky and grass in pixels, seen from the side, and a runner, coins and a flag ready to be put in: the beginning of a 2D game of your own | [`canvas`](2d.md), three short [components](objects.md#your-own-components) |

More whole games to look at and to change are [examples](examples.md#what-there-is), loaded from the internet: `skald new mygame --example puzzle`.

Without `--kind` it is `thirdperson`. For anything that people play with each other over a network start with `arena`, or with `football`, where all rules stand in the scripts of the game: [two of you in five minutes](networking.md#two-of-you-in-five-minutes).

All of them run at once: models, textures and sounds are generated into the game folder as ordinary files. Only `racing`, `platformer2d` and `metroidvania` load [packages](packages.md) from the internet first, the others need no connection. All of them can be played with the keyboard and with a gamepad, show their keys on the screen for the first seconds, and have a pause menu with a new start and the settings. `README.md` in the new game lists the keys and says what to change first. All of them pass `skald check`, and a bot plays each of them to its end in `skald test`.

Whoever would rather build a small game file by file than read a finished one follows [Your first action game](first-3d-game.md), [Your first 2D game](2d.md#your-first-2d-game) or [Your first multiplayer game](first-online-game.md).

## What `skald new` writes

```sh
skald new mygame                        # thirdperson
skald new mygame --kind survival
```

```console
Creating mygame (survival) …
Done: wood, stone and mushrooms by day, walls around a fire, and three nights in which somebody comes for it
Next steps:
  cd mygame
  skald play     play it
  skald dev      open it, every saved file appears at once
  skald edit     open it in the editor
  skald check    check everything without a graphics card
  skald build    make a finished game of it that runs without Skald
```

The name becomes the folder, and the title too, with a capital letter and with spaces instead of `_` and `-`. Allowed are the letters a to z, digits, `_` and `-`. In a folder that holds several games, one with a `skald.toml`, the new game goes to `games/<name>/`. Nothing is overwritten: if the folder exists, the command stops.

| File or folder | What it is | In which kinds |
|---|---|---|
| `game.toml` | Title, first scene, height map | all |
| `scenes/start.toml`, `scenes/start/*.toml` | Light, camera, things. The files in the folder belong to the same scene | all, the folder where a scene is long |
| `scripts/start.luau` | The rules. Further files beside it are loaded with `require("name")` | all |
| `input.toml` | Keys and gamepad | all |
| `ui.toml` | The edge of letters, later your own [fonts, styles and icons](ui.md#text) | all |
| `materials.toml`, `models/`, `textures/` | Surfaces and models, generated once, from then on ordinary files | 3D kinds |
| `sprites/`, `tiles/` | Pictures and tiles | 2D kinds |
| `sounds/` | Generated sounds | all but `empty` and `thirdperson` |
| `characters/`, `anims/` | The figure and its movements | kinds with a figure in 3D |
| `balance.toml` and other files at the top | Numbers of the rules, read with `data("balance")` | most |
| `bots/*.luau` | Who plays the game in `skald test` | all |
| `pictures.toml` | Views for `skald compare` | all |
| `playtest.toml` | Goals for `skald playtest` | `firstperson`, `platformer`, `story`, `survival`, `thirdperson`, `topdown` |
| `README.md`, `AGENTS.md`, `.gitignore` | Keys and first changes, notes for a coding agent, what does not belong in version control | all |

## The kinds one by one

Each section says what the game is about, which keys it has, which files matter, what to change first and where to read on. *Pause* is Esc on the keyboard and Start on a gamepad in all of them. The menu behind it has a new start and the settings, where players may change every key. The keys themselves are in [`input.toml`](settings.md#keys-inputtoml). *Test* says what the bots of the kind play through, so you know what `skald test` still proves after a change.

Keep `skald dev` running while you try the changes: a number from a TOML file or a script counts as soon as the file is saved.

### arena

Two teams of three in a walled yard. *Play* begins a match at once, with bots in every place that nobody takes. Three kinds of match follow each other: *Clash* (first to 25), *Hold the deck* (80 seconds on the deck in the middle) and *Last ones standing* (nobody comes back before the round is over).

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk, look | W A S D or arrows, mouse | Left stick, right stick |
| Shoot, aim | Left and right mouse button | RT, LT |
| Run, jump | Shift, Space | Left stick pressed, A |
| Reload, change the gun | R, 1 2 3 or wheel | X, Y |
| First or third person | V | Right stick pressed |
| Show a place to the team, table of players | X or middle button, Tab | D-pad up, Select |
| Join or leave at this screen | | D-pad right |

| File | What is in it |
|---|---|
| `matches/clash.toml`, `hold.toml`, `last.toml` | Points, time, `size` per team, seconds until somebody comes back, teams, places to start |
| `weapons/repeater.toml`, `scatter.toml`, `longshot.toml` | The guns: shots per minute, damage, spread, recoil, reload |
| `scenes/start/walls.toml`, `scenes/start/things.toml` | The yard |
| `scripts/start.luau` | The order of the matches, how good the bots are |
| `scripts/robot.luau`, `scripts/title.luau` | The bots, the title with *Host* and *Join* |
| `net.toml` | How many may play and watch, the address of a relay |

**Change first.** `LEVEL` in `scripts/start.luau` is `"easy"`, `"normal"` or `"hard"`. Then `rate = 640` (shots per minute) and `damage = 17` in `weapons/repeater.toml`. A match of your own is a copy of `matches/clash.toml` under a new name, and that name in `MATCHES` at the top of `scripts/start.luau`. A fourth gun is a file in `weapons/`, and its name in `[loadouts]` of every match file that shall have it.

**Test.** One bot plays a match alone with five others, one plays with two people at one screen, one with three people over a line with loss and delay.

**Read on.** [Matches](matches.md), [weapons](weapons.md), [networking](networking.md), [your own server](your-own-server.md).

### cards

A deck of cards against four foes, one after the other. You draw five cards and have three energy per turn. Above the foe stands what it will do next. After every fight you choose one more card, and your wounds stay.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Play a card | Left mouse button | RT, the right stick points |
| The same without pointing | A D and Space | Left stick or D-pad, A |
| End the turn, take no card | E | Y |

| File | What is in it |
|---|---|
| `cards.toml` | Every card: `cost`, `damage`, `times`, `block`, `poison`, `weak`, `power`, `heal`, `draw`, `energy`, `once`, `start` |
| `foes.toml` | `[hero]` with health, energy and cards per turn, then the foes with their `moves` |
| `scripts/fight.luau` | What a card can do: `effects` |
| `scripts/face.luau`, `ui.toml` | How a card looks, its icons |

**Change first.** A new card needs no script. Its text is made from its numbers:

```toml
# cards.toml
[riposte]
name = "Riposte"
art = "blade"               # an icon from ui.toml
cost = 1
block = 4
damage = 7
start = 1                   # so many are in the first deck. A card with 2 or more is not offered after a fight
```

Something that no card can do yet is one more `if` in `effects` in `scripts/fight.luau`.

**Test.** The bot plays the card that is worth most for its energy, and may try three times.

**Read on.** [`skald/deck`](building-blocks.md#skalddeck), [`skald/hand`](building-blocks.md#skaldhand), [`skald/phase`](building-blocks.md#skaldphase), [interface](ui.md).

### empty

Ground, sky and one cube that turns. There is nothing to win. Take it when no other camera and control fits. For a 2D game there is [`empty2d`](#empty2d).

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Turn the view | Mouse | Right stick |
| Closer | Wheel | |

| File | What is in it |
|---|---|
| `scenes/start.toml` | Sky and light under `[env]`, the ground and the cube |
| `scripts/start.luau` | 22 lines: a camera that circles until somebody plays a figure, the pause menu, the hint with the keys |

**Change first.** A second thing is a copy of the cube with another place:

```toml
# scenes/start.toml
[[object]]
name = "cube2"
model = "cube"
pos = [1.6, 0.4, 0]
collider = { shape = "box", size = [0.5, 0.5, 0.5], offset = [0, 0.5, 0] }
```

`sun_height`, `sun_angle` and `fog` under `[env]` change the time of day. `skald material list` and `skald model list` show surfaces and models that need no download.

**Test.** The bot turns the view and looks whether the cube is still there. Without the cube, or once somebody plays a figure, it only looks whether the scene runs. It is 13 lines long, a good one to read first.

**Read on.** [Your first action game](first-3d-game.md), [scene format](scene-format.md), [building blocks](building-blocks.md), [scripting](scripting.md).

#### A figure in an empty game

If somebody should walk through your game, `thirdperson` is the shorter way: it has a figure, and what you do not need is quickly deleted. An empty game gets one from [stock](models.md#a-figure-to-play). In the editor it is *Object, Figure to play*. With commands:

```sh
skald new mygame --kind empty
cd mygame
skald model new hero --like figure
```

A place in the scene:

```toml
# scenes/start.toml, add at the end
[[object]]
name = "hero"
prefab = "hero"
pos = [0, 0, 4]
```

That is all: the prefab has the component [`player`](building-blocks.md#player), so whoever starts the game steers the figure, and the script of the empty game leaves the camera to it. The bot only looks whether the scene runs now. Let it walk:

```lua
-- bots/look.luau
-- scene: start
-- time: 10
local hero = world:find("hero")
return function()
    if hero.pos.z < 1.5 then pass("the figure walks to the cube") end
    return { y = 1 }
end
```

`skald test` lets it play. [Your first character](first-character.md) goes on from here: colours, weight, a blow and an opponent.

### empty2d

Sky, hills and grass in pixels, seen from the side. Nobody is there yet and there is nothing to win: put the hero in, paint platforms and coins, set the flag at the end. Everything for that is in the game itself, without a [package](packages.md).

| | Keyboard | Gamepad |
|---|---|---|
| Run | A D or arrows | Left stick or D-pad |
| Jump, hold for a higher one | Space, W or arrow up | A |
| Down through planks | S or arrow down | Stick or D-pad down |

| File | What is in it |
|---|---|
| `scenes/start.toml` | The sky, the hills and the map: one sign is one metre |
| `prefabs/hero.toml`, `coin.toml`, `goal.toml` | Hero, coin and flag to put into the scene |
| `scripts/components/` | What the three do, about 50, 20 and 40 lines |
| `scripts/start.luau` | The pause menu, the hint with the keys, no coins at the beginning |

**Change first.** `speed` in metres per second and `jump` in metres of `hero` in `prefabs/hero.toml`. A level is painted with signs, `#` is earth, `=` a plank, `o` a coin:

```toml
# scenes/start.toml, the hero stands at the left, the flag at the right
[[object]]
name = "hero"
prefab = "hero"
pos = [3, 2]

[[object]]
name = "goal"
prefab = "goal"
pos = [30, 2]
```

`coins = 5` for the component `goal` lets the flag count only once five coins are collected. `next = "cave"` leads to the scene `cave` afterwards.

**Test.** The bot runs to the right and jumps over gaps, up steps and onto planks until it stands at the flag. Without a hero or a flag it only looks whether the scene runs.

**Read on.** [2D games](2d.md), [2D scenes in the editor](editor.md#2d-scenes), [a page to play it](browser.md). Dashes, wall jumps and swimming are in the package [`platformer`](2d.md#the-package-platformer).

### factory

One line stands there already: it digs iron, melts it and sells the sheets. The goal is a hundred sold boards. A board needs an iron sheet and three coils, and coils are made of copper. The line at the top left says what holds everything up.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Build, choose, draw belts and pipes | Left mouse button | A, the right stick points |
| Put the tool away | Right mouse button | B |
| Move, turn, zoom the view | W A S D, Q E, wheel | Left stick, LB RB, RT LT |
| Turn the part | R | X |
| Stop the clock | Space | View |

| File | What is in it |
|---|---|
| `factory.toml` | `goal`, `good`, and one `[[tool]]` per button: what the player may build |
| `sims/works.toml` | Ore in the ground, goods, recipes, machines, power, prices |
| `scripts/desk.luau` | What stands on the screen |
| `scenes/start.toml` | The land |

**Change first.** `goal = 100` in `factory.toml`. Then a recipe in `sims/works.toml`:

```toml
[recipe.board]
from = { iron_sheet = 1, coil = 3 }
makes = { board = 1 }
seconds = 4
```

`skald sim run --ticks 2400 --books` lets the factory work for five minutes without a window and shows what was made and sold. `skald sim why` says what is stuck.

**Test.** The bot draws the first belt with the mouse, builds the line for boards, pays for every piece and lets the clock run fast.

**Read on.** [Factories](factories.md), [simulation](simulation.md).

### firstperson

A run through halls against the clock. Find three cores and the way out. The clock starts with the first step, and the best time stays saved.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk, look | W A S D or arrows, mouse | Left stick or D-pad, right stick |
| Run | Shift | Left stick pressed, or LT |
| Jump, push off a wall | Space | A |
| Crouch, slide while running | Ctrl or C | B |
| Use | E | X |

| File | What is in it |
|---|---|
| `scripts/start.luau` | Movement, clock, hints (`HINTS`), what happens at the end |
| `scenes/start/walls.toml` | The halls |
| `scenes/start/things.toml` | Doors, switches, plates, beams, checkpoints: [parts](building-blocks.md#parts) that need no script |

**Change first.** The line with `player.new` in `scripts/start.luau`. `speed` is in metres per second, `slide` and `wall` switch the slide and the run along walls:

```lua
local me = player.new(hero, { kind = "first", move = { speed = 4.6, slide = true, wall = true, jump = 6.8 } })
```

`CORES = 3` in the same file is how many cores open the way out.

**Test.** The bot runs the whole way and fails when it gets stuck or arrives without the cores.

**Read on.** [`skald/move`](building-blocks.md#skaldmove), [parts](building-blocks.md#parts), and for a shooter [weapons](weapons.md) and [matches](matches.md).

### football

Three against three and two keepers in a cage under floodlights. A match takes three minutes. The boards keep the ball inside, so only a goal stops the play. A draw is decided by the next goal. You are always the one who has the ball or is about to get it.

| | Keyboard | Second person at it | Gamepad |
|---|---|---|---|
| Run, sprint | W A S D, Shift | Arrows, right Ctrl | Left stick, RT |
| Pass, or take over the man nearest to the ball | Space | Enter | A |
| Shoot: hold, let go. Without the ball: tackle, volley | F or left mouse button | Right Shift | X |
| Join or leave at this screen | | P | Select |

| File | What is in it |
|---|---|
| `balance.toml` | The pitch, the match, ball, running, shot, pass, keeper, and three levels of the computer |
| `scripts/ball.luau`, `scripts/touch.luau` | How the ball flies and bounces, what one may do with it |
| `scripts/mind.luau`, `scripts/keeper.luau` | What the computer decides |
| `scripts/referee.luau`, `scripts/show.luau` | Goals and time, camera and screen |
| `net.toml`, `scripts/people.luau` | Who plays from where |

**Change first.** In `balance.toml` `secs = 180` under `[match]`, `speed = [13, 25]` in metres per second under `[shot]`, `bounce = 0.55` under `[ball]`. `LEVEL` in `scripts/start.luau` chooses `[level.easy]`, `[level.normal]` or `[level.hard]`. For another sport begin with `scripts/ball.luau` and `scripts/touch.luau`.

**Test.** One bot plays a whole match and starts another one, one plays with two people at one keyboard, one with three people over a line with loss and delay.

**Read on.** [Networking](networking.md), [two people at one computer](networking.md#two-people-at-one-computer).

### metroidvania

One connected cave in pixels. Three shrines teach you to climb, to jump once more in the air and to dash through veils, and each of them opens ways you have already seen. Statues heal, save and are where you wake after a defeat. Three crystal hearts are hidden beside the main way.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Run, swim, up and down for a stroke | W A S D or arrows | Left stick or D-pad |
| Jump, off a wall, once more in the air | Space | A |
| Strike | J or left mouse button | X or RB |
| Dash | Shift or K | B or RT |
| Rest at a statue | E or Enter | Y |
| Map, while you hold it | Tab or M | Select |

| File | What is in it |
|---|---|
| `scenes/start/ground.toml` | The map, one sign per tile. `c` is a crawler, `b` a bat, `S` a statue, `h` a heart |
| `rooms.toml` | Which part of the map is a room, its name and its light |
| `balance.toml` | Hearts, foes, the warden |
| `scripts/wanderer.luau` | How the hero moves, and `W.relics`: what a relic changes |
| `scripts/warden.luau` | `moves` and `PLAN` of the boss |
| `prefabs/`, `sprites/`, `tiles/` | Foes and things, their pictures |

**Change first.** `hearts = 5` in `balance.toml`. A new room is a hole in the map and an entry in `rooms.toml`. It appears on the map of the game by itself. The cave is 100 tiles wide and 48 high, and its rooms fill it, so this one stands on twelve new rows at the top of the map:

```toml
# rooms.toml
[[room]]
name = "The Forgotten Attic"
area = [0, 48, 20, 60]      # left, bottom, right, top in tiles
ambient = [0.24, 0.30, 0.50]
```

A relic is an entry in `W.relics` that sets values of the package [`platformer`](2d.md#the-package-platformer), such as `{ jumps = 2 }`.

**Test.** One bot finds the three relics, loads a saved game before the last hall, beats the warden and leaves through the gate. A second one fetches hearts beside the main way.

**Read on.** [2D games](2d.md), [saving](saving.md), and for a boss in 3D [bosses](bosses.md).

### platformer

Islands in the air, seen from the side. Reach the flag. Coins are extra, and the best time stays saved.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | A D or arrows | Left stick or D-pad |
| Run | Shift | Left stick pressed, or LT |
| Jump, in the air once more | Space or W | A |

| File | What is in it |
|---|---|
| `scripts/start.luau` | Jump and camera, what happens at the flag |
| `scenes/start/islands.toml` | One line per island: `x y z yaw` |
| `scenes/start/things.toml` | Coins, springs, burrs, moving stones, checkpoints: [parts](building-blocks.md#parts) that need no script |

**Change first.** The jump in `scripts/start.luau`. `speed` and `jump` are in metres per second, `jumps` counts the one from the ground too:

```lua
move = { speed = 5.6, sprint = 1.25, jump = 8.4, jumps = 2, gravity = 21, air = 0.55 },
```

After that see whether the islands still fit. A coin is one more line in the `rows` of the first `[[place]]` in `scenes/start/things.toml`.

**Test.** The bot runs right, jumps where the ground ends, waits for moving stones and spikes, and fails when it gets stuck. After a change to the jump it says whether the level can still be finished.

**Read on.** [`skald/move`](building-blocks.md#skaldmove), [parts](building-blocks.md#parts), [several people at one screen](building-blocks.md#skaldplayers), [playtest](playtest.md).

### platformer2d

A glowing forest at night in painted flat pictures. Eight lights open the gate at the end.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Run, swim | A D or arrows | Left stick or D-pad |
| Jump, in the air once more, off a wall | Space or W | A |
| Dash | Shift, K or X | B or RT |

| File | What is in it |
|---|---|
| `scenes/start.toml` | `[canvas]`, the layers from the sky to the front, and the map with one character per tile |
| `scenes/start/forest.toml` | What stands around |
| `prefabs/beetle.toml`, `thorns.toml`, `wisp.toml` | Foe, trap, light |
| `scripts/start.luau` | Movement, `NEED`, what stands on the screen |
| `sprites/`, `tiles/` | The pictures. `_n` is the relief of a picture, `_g` what shines |

**Change first.** `NEED = 8` and the movement in `scripts/start.luau`:

```lua
local hero = platformer.new(who, { jumps = 2, dashes = 1, height = 2.7, speed = 7 })
```

`height` is how high a jump goes in metres, `speed` is in metres per second. Then the pictures: paint over them and keep the size.

**Test.** The bot runs through the whole forest, collects lights and opens the gate.

**Read on.** [2D games](2d.md), the package [`platformer`](2d.md#the-package-platformer), [your pictures and maps in a ready game](2d.md#your-pictures-and-maps-in-a-ready-game).

### racing

Karts on a small course, three laps against four drivers. The best lap stays saved and drives along as a ghost.

| | Keyboard | Gamepad |
|---|---|---|
| Steer | A D or arrows | Left stick |
| Throttle, brake and reverse | W S or arrows | Right and left trigger |
| Handbrake | Space | A |
| Camera, back on the road | C, R | Y, B |

A [steering wheel](settings.md#steering-wheels) works too: the pedals are throttle and brake, button 1 is the handbrake. Nobody has tried it on a real one yet. Triggers and pedals count as far as they are pressed: `analog = true` in `input.toml`.

| File | What is in it |
|---|---|
| `scripts/start.luau` | `LAPS`, `RIVALS`, `SKILLS`, driving aids, the results |
| `cars/kart.toml` | The kart: `preset = "kart"` and what differs from it |
| `tracks/loop.toml` | The course: points in metres, width, kerbs, walls of tyres |
| `scenes/start.toml` | Light and what stands around |

**Change first.** `LAPS, RIVALS = 3, 4` and `SKILLS`: `level` 1 uses all the grip there is, `pace` is a limit in metres per second. Then the `points` of the track. `skald track check loop` says what is wrong with it, `skald track show loop` draws it from above and estimates a lap time. `preset` in `cars/kart.toml` may also be `hatchback`, `muscle`, `gt`, `rally` or `truck`.

**Test.** The bot drives with wheel and pedals like a player and must not come last.

**Read on.** [Cars](cars.md), [tracks and opponents](racing.md), [a racing game](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md) with workshop, championships and weather, [traffic](traffic.md).

### rhythm

Four keys, four lanes. Press a key when its note crosses the line, and you play the melody. Missed notes cost spirit, and without spirit the song is over.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| The four lanes | D F J K or arrows | D-pad left and right, X, B |
| Go on | Enter or Space | A |

| File | What is in it |
|---|---|
| `songs.toml` | The songs as text: what you play, chords, bass, drums, speed |
| `scripts/play.luau` | One song: `SPEED` of the notes, `WORTH` in points |
| `scripts/start.luau` | Choosing a song, the result |
| `anims/dance.toml` | How the figure dances |

**Change first.** `bpm` of a song. Then a bar of `play`: a word is half a beat, a dot is a rest, the digits before the note are the keys. `2E5` is E5 on the second key, `14C5` is C5 on the first and fourth key together. With wireless headphones the sound comes late: write by how many seconds into `late` at the top of the file.

**Test.** The bot plays every song, leaves out a note now and then and is a little early or late.

**Read on.** [`skald/beat`](building-blocks.md#skaldbeat), [sound](sound.md), [making sounds](making-sounds.md).

### rpg2d

A small role-playing game in pixels. Somebody has taken the light out of the great lamp of Tallow and left a receipt. Talk to people, go under the hill, bring it back. Three quests, a bag, a shop, chests, levels and a boss.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | W A S D or arrows | Left stick or D-pad |
| Talk, read, open | E or Enter | A |
| Strike, also ink that flies towards you | Space, J or left mouse button | X or RB |
| Roll, nothing hurts you meanwhile | Shift or K | B or RT |
| Drink a red bottle, bag and quests | Q or R, Tab or I | Y, Select |

| File | What is in it |
|---|---|
| `dialogue/*.talk`, `dialogue/cast.toml` | What people say, their names, portraits and voices |
| `quests/`, `facts.toml` | The quests, and what they ask about |
| `items.toml`, `shops/odo.toml`, `loot.toml` | What there is to carry, to buy, to find in chests |
| `balance.toml`, `experience.toml` | Hearts, foes, the collector, levels |
| `places.toml` | Doors between the scenes, names of rooms, where one wakes and where the game saves |
| `scenes/start.toml`, `scenes/vault.toml` and their folders | The village and the vault |
| `scripts/` | Twelve files, one per topic: hero, foes, collector, people, places and so on |

**Change first.** A line in `dialogue/marrit.talk`. A new person is four small things: an entity with `parts.use` in `scenes/start.toml`, a line in `TALK` in `scripts/people.luau`, an entry in `dialogue/cast.toml` and a file in `dialogue/`.

**Test.** The bot talks to everybody, finishes the quests, saves and loads on the way and beats the collector.

**Read on.** [2D games](2d.md), [dialogue](dialogue.md), [quests and belongings](quests.md), [saving](saving.md), [texts](texts.md) for a translation.

### story

A valley and somebody who needs help. A conversation with choices, a quest with three steps, a cutscene, a journal, saving and loading.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk, look around | W A S D or arrows, mouse | Left stick or D-pad, right stick |
| Run, jump | Shift, Space | Left stick pressed or LT, A |
| Talk, hold up the splinters | E | X |
| Journal | J or Tab | View |

| File | What is in it |
|---|---|
| `dialogue/wren.talk`, `dialogue/cast.toml` | The conversation and who speaks |
| `quests/stone.toml` | The quest, step by step |
| `cutscenes/kindle.toml` | The cutscene |
| `facts.toml`, `items.toml` | What the story remembers, what one can carry |
| `scenes/start.toml` | The valley |

**Change first.** One more answer under `== ask` in `dialogue/wren.talk`. `*` is an answer that can be given once, `+` one that stays, `~` changes a fact, `->` leads on:

```c
* Is it always this foggy?
    Wren: Only when somebody asks.
    -> ask
```

`skald story` shows how far the story is, `skald eval "facts.stone.lit = true"` jumps ahead.

**Test.** The bot talks to Wren, finds the three splinters, saves and loads on the way, lights the stone and comes back.

**Read on.** [Dialogue](dialogue.md), [quests](quests.md), [cutscenes](cutscenes.md), [faces](faces.md), [saving](saving.md), [texts](texts.md).

### strategy

Gather ore, build towers and keep the core alive through five raids.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Choose workers | Left mouse button, drag for several | A, the right stick points |
| Send them: onto ore they gather | Right mouse button | X |
| Move the view | W A S D, arrows or the edge of the screen | Left stick |
| Zoom | Wheel | |
| Build a tower, make a worker | 1, 2 | D-pad up, D-pad down |

| File | What is in it |
|---|---|
| `balance.toml` | Costs, health, damage, the raids |
| `scenes/start.toml` | Ore, rocks, where raiders come from |
| `scripts/towers.luau`, `scripts/workers.luau` | What towers and workers do |

**Change first.** In `balance.toml` `start = 90` is the ore at the beginning, and `count = [4, 7, 11, 16, 22]` under `[waves]` says how many raiders come. A sixth number is a sixth raid.

**Test.** The bot plays with mouse and keys: frames the workers, sends them to the ore, builds towers where the next raid comes from. The core has to stand after the last raid.

**Read on.** [`skald/pointer`](building-blocks.md#skaldpointer), [`skald/view`](building-blocks.md#skaldview), [navigation and minds](ai.md), and for thousands of units [simulation](simulation.md).

### survival

A fire in the woods, three nights. By day you fell trees, break rocks, pick mushrooms and build. At night somebody comes for the fire.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk, aim | W A S D or arrows, mouse | Left stick or D-pad, right stick |
| Swing the axe, place what you hold | Left mouse button | RT |
| Dash | Space | B or LT |
| Put wood on the fire | E | A |
| Palisade, gate, stakes, stone wall | 1 2 3 4 | D-pad |
| Take down | 5 | Y |

| File | What is in it |
|---|---|
| `balance.toml` | Nights, hunger, axe, trees, fire, length of the day, raiders, and one `[[piece]]` per thing to build |
| `scenes/start.toml` | The woods, the sky with day and night |
| `scripts/build.luau`, `scripts/raiders.luau`, `scripts/axe.luau` | Building on squares, the raiders, the axe |

**Change first.** `secs = 62` under `[day]`, and `count = [4, 7, 11]` under `[night]`: raiders per night. A new thing to build is a `[[piece]]` with a model, its price, health and height, and an action of the same name in `input.toml`.

**Test.** The bot fells trees, builds three sides of a wall, picks mushrooms, keeps the fire burning and fights beside it for two nights.

**Read on.** [Weather and time of day](weather.md), [navigation and minds](ai.md), [`skald/grid`](building-blocks.md#skaldgrid), [playtest](playtest.md).

### tactics

Three against many on squares, in three battles. Each figure walks once and strikes once per turn. Nothing depends on luck.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Choose, walk, strike | Left mouse button | RT, the right stick points |
| The same with the ring | W A S D and Space | Left stick or D-pad, A |
| Next figure | Tab | RB |
| Take the way back | Z or Backspace | X |
| End the turn | E | Y |

| File | What is in it |
|---|---|
| `battles.toml` | The battles as text: `#` pillar, `o` rock, `B S M` your three, `r s b` the others |
| `units.toml` | Every figure: `hp`, `move`, `reach`, `damage`, `heal` |
| `scripts/field.luau` | The rules: ways, reach, sight |
| `scripts/foes.luau` | What the others do, 33 lines |

**Change first.** `move = 4` or `reach = [1, 1]` of a figure in `units.toml`, both in squares. A new kind of figure is an entry there with a letter of its own as `sign`, which may then stand in the maps.

**Test.** The bot plays every battle with the mouse. Because nothing depends on luck, one changed number may be what makes it lose. Then decide whether the number or the bot is wrong.

**Read on.** [`skald/grid`](building-blocks.md#skaldgrid), [`skald/phase`](building-blocks.md#skaldphase), [`skald/pointer`](building-blocks.md#skaldpointer).

### thirdperson

A figure in a meadow between mountains, stairs, a bridge, a slab that floats up and down, and a crystal to touch. Begin here when a character shall walk through a landscape. It is the kind you get without `--kind`.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk, look around | W A S D or arrows, mouse | Left stick or D-pad, right stick |
| Run, jump | Shift, Space | Left stick pressed or LT, A |
| Touch | E | X |

| File | What is in it |
|---|---|
| `scripts/start.luau` | 35 lines: movement, camera, pause menu |
| `scripts/components/crystal.luau` | What the crystal does: a [component](objects.md#your-own-components), which any object can have |
| `scenes/start.toml` | Light, weather, what stands where |
| `characters/wanderer.toml`, `anims/wanderer.toml` | The figure and its movements |

**Change first.** In `player.new` in `scripts/start.luau` `speed = 1.9` is a walk in metres per second, `sprint = 2.75` the factor for a run, `dist = 3.6` how many metres the camera is away. What happens at the crystal is `Crystal:answer` in `scripts/components/crystal.luau`. Another figure is `skald import figure.glb` and its name under `model` in `characters/wanderer.toml`.

**Test.** One bot walks through the gate and touches the crystal, one climbs over stairs, bridge, slab and rocks and fails when the figure is at a wrong height.

**Read on.** [Your own characters](own-characters.md), [animation](animation.md), [moves](moves.md), [land](land.md), [enemies](ai.md).

### topdown

A yard at night, seen from above. Hold out for five waves. The barrels explode, and some of the fallen leave health behind.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk, aim | W A S D or arrows, mouse | Left stick or D-pad, right stick |
| Shoot | Left mouse button | RT |
| Dash | Space | B or LT |

| File | What is in it |
|---|---|
| `balance.toml` | Gun, enemies, waves, barrels |
| `scenes/start.toml` | The yard |
| `scripts/start.luau` | Camera, dash, and `hunt`: what an enemy does |

**Change first.** `every = 0.13` under `[gun]` is the time between two shots in seconds. `count` and `together` under `[waves]` say how many come and how many at once. Both lists need the same length.

**Test.** The bot shoots the nearest it can see, keeps away from it and has to survive three waves.

**Read on.** [`skald/player`](building-blocks.md#skaldplayer), [minds from a file](ai.md#behaviour-as-a-text-file), [weapons](weapons.md), [effects](effects.md).

### topdown2d

A meadow at dusk in pixels. Bring three crystals to the stone circle. One of them belongs to somebody large.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | W A S D or arrows | Left stick or D-pad |
| Strike | Space, J or left mouse button | A or X |
| Roll, nothing hurts you meanwhile | Shift or K | B or RT |

| File | What is in it |
|---|---|
| `scenes/start.toml`, `scenes/start/` | The maps with one character per tile, trees and bushes |
| `scripts/start.luau` | The hero, crystals, hearts |
| `scripts/components/slime.luau` | What a slime does: a [component](objects.md#your-own-components) |
| `prefabs/`, `sprites/`, `tiles/` | Things and pictures. Health, speed and sight of the slimes and their king are in `prefabs/slime.toml` and `prefabs/king.toml` |

**Change first.** `topdown.new(who, { speed = 5.2 })` in `scripts/start.luau`, then `hp`, `speed` in metres per second and `sees` in metres of `slime` in `prefabs/slime.toml`.

**Test.** The bot walks to the crystals, fights whatever comes near and brings them home.

**Read on.** [2D games](2d.md), [`skald/topdown`](2d.md#skaldtopdown). The larger game with the same view is [`rpg2d`](#rpg2d).

### town

Forty people who live by themselves. Make the hamlet a town: a hundred people who like to live here. The hints on the left say what is missing. Click somebody to read what they do and why.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Build, choose | Left mouse button | A, the right stick points |
| Put the tool away | Right mouse button | B |
| Move, turn, zoom the view | W A S D, Q E, wheel | Left stick, LB RB, RT LT |
| Turn the house | R | X |
| Stop the clock | Space | View |

| File | What is in it |
|---|---|
| `town.toml` | `goal`, `mood`, `gift`, `few`, and one `[[tool]]` per button |
| `sims/town.toml` | Houses, work, goods, needs, prices, streets |
| `scripts/desk.luau` | What stands on the screen |

**Change first.** `goal = 100` and `mood = 0.5` in `town.toml`, `gift = 28` is what the king pays for everybody who comes on top. Then a price or a need in `sims/town.toml`, and see without a window what follows:

```sh
skald sim run --days 10
skald sim balance --days 10 --try KEY=1,2,4
```

**Test.** The bot builds the first house with the mouse and then does what the hints on the screen say.

**Read on.** [Simulation of a town](simulation.md#town), [the modules for building and charts](simulation.md#scripts), [villages](villages.md).

### wildlife

Hares eat grass, foxes eat hares. Keep both alive for five days. Rain, hares and foxes cost a favour each, and favours come back slowly.

| | Keyboard and mouse | Gamepad |
|---|---|---|
| Help here, choose an animal | Left mouse button | A, the right stick points |
| Put the tool away | Right mouse button | B |
| Move, turn, zoom the view | W A S D, Q E, wheel | Left stick, LB RB, RT LT |
| Stop the clock | Space | View |

| File | What is in it |
|---|---|
| `wildlife.toml` | `goal` in days, favours, and what each help does: `radius`, `count` |
| `sims/wildlife.toml` | How grass, hares and foxes live, as rules |
| `scripts/desk.luau` | What stands on the screen |

**Change first.** `again = 0.5` in `wildlife.toml` is how many days pass until the next favour, `start = 3` how many there are at the beginning. The rules in `sims/wildlife.toml` decide whether the numbers rise and fall in waves or one kind dies out: `skald sim balance` tries values.

**Test.** The bot lets it rain with the mouse, then helps whichever kind gets rare.

**Read on.** [Simulation](simulation.md#kinds), [formulas](simulation.md#formulas), [numbers over time](simulation.md#numbers-over-time).

## In a landscape of your own

`skald land sketch "river from the north, village on the plateau" --land valley --scene` writes a landscape of 2 × 2 km into a game you have, and a scene in which its character walks there: [A first landscape](land.md#a-first-landscape). It fits `thirdperson` and `story`, which have a character, trees and grass. Others get plain colours for what they lack.

## None of them fits

Kinds are starting points, not modes. The engine does not know which one you took: there is no "racing mode" in a file. What a kind consists of is on the page [Building blocks](building-blocks.md), and every block works in every game. A platformer with conversations takes `skald/dialogue`, a story with a race takes the car.

Begin with the kind whose camera and control fit, and take blocks from the others.

Several people at one screen are [`skald/players`](building-blocks.md#skaldplayers), several computers are [`net.toml`](networking.md). `arena` has both. `football` too, but everybody at one screen looks at the same picture.

## Is it any good?

A bot proves that one way through the game works. [`skald playtest`](playtest.md) sends made-up players who do what people do, and reports holes, dead ends and places where nothing happens. They steer a figure on foot, so they learn little about a game with a pointer like `strategy`. What they are after, how much life the hero has and when the game is won stands in `playtest.toml`; without it they only wander about, and nobody dies or wins in the report.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| `There is no kind 'x'. There are: …` | The list that follows has the right names |
| `… already exists, nothing was overwritten. Take another name` | A folder of that name is there. Delete it or take another name |
| `'My Game' cannot be used as a name. Allowed: letters a–z, digits, _ and -. Take 'my_game', for example` | The name is also a folder and a key. The title on the screen may have any letters: `title` in `game.toml` |
| `'games/a' cannot be used as a name, it is a path. Go into the folder that should hold the game and give only its name` | Do that |
| `… is a game already. Go to another folder and create the new one there.` | You stand inside a game. A game does not lie in another one |
| `The game could not be written to …. Check that you may write there and that the disk has room` | A half-written game is removed again, so repeat the command after that |
| `skald test` fails after a change to the numbers | The bot can no longer win. Either the change went too far, or the bot needs another way: [testing](testing.md) |

More of this kind: [Troubleshooting](troubleshooting.md).

## Adding a kind to Skald

A kind is a folder in `crates/skald-start/games/`. Every folder there with a `kind.toml` is found when the program is built, there is no list to extend. The other files are copied into the new game, with `TITLE` and `NAME` replaced by its name where they stand alone as a word. They have to be text. A picture `kind.jpg` of 480 × 270 pixels appears in the editor under *New project*: `python scripts/kind_pictures.py mykind` takes it.

```toml
# crates/skald-start/games/mykind/kind.toml
title = "My kind"                    # name in the editor
about = "one sentence for skald new"
scene = "start"                      # first scene, this is the default
models = ["plain", "crystal"]        # generators in src/models
textures = ["grass", "steel"]        # generators in src/textures
sounds = ["coin"]                    # generators in src/sounds.rs
art = ["meadow"]                     # anything else that is computed: src/art/<name>.rs writes files into the game
```

`cargo test -p skald-start` finds names that do not exist. A kind needs a bot in `bots/`, a `README.md` with its keys and what to change first, a row in the table above, and has to pass `skald check` and `skald test`.

## Coming from another engine

[Coming from Unity](from-unity.md), [Coming from Unreal](from-unreal.md) and [Coming from Godot](from-godot.md) say what is called what, and what is missing.
