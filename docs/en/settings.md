# Settings, menus and input

Every game made with Skald has a complete settings menu, a quality for weak and strong graphics cards, keys that can be changed, and options for people who hear, see or react differently. The game does not have to do anything for it except open the menu:

```lua
local menu = require("skald/menu")

function start()
    menu.title({ title = "My game", items = { { "Play", play }, { "Settings", "settings" }, { "Quit", "quit" } } })
end
function tick(dt)
    if input:pressed("pause") then menu.pause() end
end
```

This page has four parts: [`skald/menu`](#skaldmenu) for title, pause and questions, the [options](#options-a-game-gets-for-free) that are always there, [`settings.toml`](#a-games-own-options-settingstoml) for options of your own, and [`input.toml`](#keys-inputtoml) for the actions of your game and their keys. A window that belongs to the game, such as a shop or a list, is made with [`skald/ui`](ui.md).

## A game with a title and a pause menu

```lua
-- scripts/start.luau
local menu = require("skald/menu")
local player = require("skald/player")
local me = player.new(world:find("hero"), { kind = "third" })

function start()
    me.active = false
    menu.title({
        title = "The long way",
        sub = "A walk",
        items = {
            { "Begin", function() me.active = true end },
            { "Settings", "settings" },
            { "Quit", "quit" },
        },
    })
end
menu.on_pause({ title = "Pause", restart = function() world:load("start") end })
```

The game starts with its title in front of the running scene, and the hero stands still until *Begin* is chosen. Escape or Start opens the pause menu, *Settings* in both of them has all pages of the next section. Nothing has to be saved: the engine keeps what the player changes.

## `skald/menu`

All menus work with the mouse, the keyboard and a gamepad, in the language of the player, and with the symbols of the device in use. A mouse that lies still takes nothing away from the keys: it chooses again once it has moved or is clicked. While one is open, the game gets no input. Except behind a title the game also stands still: `time.scale` is 0 and every running `go` waits.

| Function | |
|---|---|
| `menu.settings({ tab, tabs, live, closed })` | The settings. `tab` = first page, `tabs` = only these pages: `graphics`, `picture`, `display`, `controls`, `keys`, `sound`, `access` and those of the game. `live = true` lets the game run on behind it, `closed` = function called afterwards. All of it is optional. |
| `menu.pause({ title, items, more, restart, note, closed, by, live })` | Resume, Settings, Quit, or your own `items`. `more` = items of your own above *Settings*. `live = true`: the game goes on behind it, as it has to when others play along ([`live = net.online`](networking.md)). `restart` = function for one more, *Start again*. `by` = one of [several players](building-blocks.md#skaldplayers): only this one steers the menu. `settings` and `ask` know it too |
| `menu.on_pause(o)` | The pause key opens the pause menu from now on, also in the middle of a [conversation](dialogue.md) or a [cutscene](cutscenes.md), which stand still until it is closed. Without this call the key belongs to the conversation, and a script that asks for it in `tick` does not hear it. `o` = `true`, the options of `menu.pause`, or a function that returns either of them each time and `nil` when there is nothing to open. An open menu or window of [`skald/ui`](ui.md) keeps the key for itself. `menu.on_pause(nil)` ends it |
| `menu.title({ title, sub, items, note, size, delay })` | Title screen. The world goes on behind it. |
| `menu.welcome({ only, title, closed, live, by, always })` | A window for the first start: language, brightness, subtitles and their size. It opens once for every player, in a finished game only, and calls `closed` when it is done, also when there was nothing to show. `only` = the [options](#all-keys) it shows instead, `always = true` opens it while you make the game too |
| `menu.ask({ title, text, choices, back, time, at })` | A question. `choices = { { "Yes", f }, { "No" } }`, `back` = function for cancelling, which also happens after `time` seconds |
| `menu.pick({ title, values, value, pick, back, closed })` | A list. `values = { { value = 1, label = "One" }, … }`, `pick` = function that gets the `value` chosen. `missing = "full"` greys an entry out and says why. The list may change while it is open, as long as something is in it. `back` = function for leaving without a choice. `closed` = function that is called when it goes, before `pick` |
| `menu.enter({ title, text, value, keys, most, done, back })` | Something short to type, for example an address: on the keyboard, or with mouse and gamepad on the keys it shows. `keys` = the characters allowed (`"1234567890.:"`), `most` = how many (40), `done` = function that gets the text |
| `menu.is_open()`, `menu.close()`, `menu.wait()` | `wait` belongs into `go` and returns when everything is closed |
| `menu.style({ … })` | See below |

The first start belongs in front of the title. The language is only asked for if the game has more than one:

```lua
function start()
    menu.welcome({ closed = title }) -- title() opens menu.title
end
```

`settings.fresh` is true until the window was closed. A script that asks for something of its own at the first start sets `settings.fresh = false` afterwards.

An item is `{ "Label", f }`. The menu closes and calls `f`. Three strings do something ready-made in place of a function: `"settings"`, `"back"` and `"quit"`. With `stay = true` the menu stays open: `{ "Label", f, stay = true }`.

`size` in `menu.title` is the height of the title, 96. `menu.pick` shows eleven entries at a time and scrolls.

`on("menu", function(e) … end)` reports with `e.open` when menus open and close.

| Key of `menu.style` | Default |
|---|---|
| `accent`, `text`, `dim`, `shade`, `warn`, `good` | Colours `{ r, g, b }`: selection, text, secondary text, background, warnings |
| `round`, `spacing` | 5, 1: corner radius and how far letters stand apart |
| `sounds` | `{ move = "…", ok = "…", back = "…", change = "…" }`, names from the folder `sounds/` |
| `version` | `false`. `true` shows the `version` of `game.toml` at the bottom left of the settings, for people who report a mistake |

The menus come in English and German. Add a language with `menu.words.fr = { settings = "Réglages", … }`; what is missing stays English. The list of words is in `crates/skald-core/lua/menu/words.luau`.

### Key symbols

```lua
local glyphs = require("skald/glyphs")
glyphs.hint("use", "Open", x, y)     -- the key for `use` and a text, returns the width
glyphs.action("dodge", x, y, 34)     -- only the key, 34 high
glyphs.hint("use", "Open", x, y, 34, 1, nil, p.input)  -- for one of several players: the button of their device
```

A whole row of keys with their meaning, or "press this key now", is one call of [`skald/board`](building-blocks.md#skaldboard): `board.keys` and `board.press`.

They show what the player really has to press: the key of their keyboard layout, or the button of an Xbox or PlayStation gamepad. All symbols are drawn by the engine. `glyphs.draw(name, x, y, height)` draws any key from the list in [`input.toml`](#keys-inputtoml). `glyphs.of("use", p.input)` returns its name. When several play at one computer, pass the device of the player as the last argument, otherwise the symbol follows whoever pressed something last.

## Options a game gets for free

`skald settings` prints all of them with their values, `skald settings graphics.water` explains one.

| Page | Options |
|---|---|
| Graphics | Quality, upscaling, render resolution, frame generation, shadows, indirect light, reflections, fog, water, weather, geometry, textures, texture memory, particles, vegetation, hair and fur, blur quality |
| Picture | Brightness, gamma, field of view, motion blur, depth of field, bloom, film grain, colour fringes, vignette, sharpness, HDR with peak and paper white |
| Display | Window, borderless or exclusive full screen, monitor, resolution, vertical sync, low latency, frame limit, limit and pause in the background, whether the next picture may be drawn beside the game, replay after the own death |
| Controls | Mouse and stick speed, inverted axes, stick curve, dead zones, swapped sticks, vibration, button symbols, hold or toggle for every action that is held |
| Key bindings | Two keys and two buttons per action |
| Sound | Overall, music, effects, ambience, voices, interface, output device, microphone, sound in the background |
| Language & access | Language, subtitles with size, background and speaker names, text size, colour vision filters, camera shake, flashes, aim assist, colours of the teams, signs for sounds |

The menu shows only what does something. When every scene of a game is 2D, the page *Graphics* is gone, and so are field of view, motion blur, depth of field and sharpness. In a [browser](browser.md) *Display* and *Controls* are gone too, with HDR, the output device, the microphone and the buttons of gamepads. A script reads and sets all of them as before.

A display setting that could leave the screen black has to be confirmed within 15 seconds, otherwise the old one returns.

### All keys

These are the names for `settings:get`, `[defaults]`, `use`, `hide`, `skald settings` and `--set`. "Asked" options appear only if the game names them under `use`.

| Key | Values | Default | |
|---|---|---|---|
| `graphics.preset` | `low`, `medium`, `high`, `ultra`, `cinematic`, `custom` | `high` | Sets all below at once, see [Quality](#quality) |
| `graphics.upscaler`, `graphics.upscale_mode` | see [Upscaling](upscaling.md) | `skald`, `auto` | Method, and the render resolution |
| `graphics.resolution` | 33 to 100 % | 67 | Only with `upscale_mode = "custom"` |
| `graphics.frame_generation` | what the card offers | `0` | Pictures between the rendered ones |
| `graphics.shadows` | `low`, `high` | `high` | Low shoots half as many rays and leaves out shadows inside reflections |
| `graphics.indirect` | `off`, `low` … `cinematic` | `high` | Light that bounces off walls and ground |
| `graphics.reflections` | `off`, `low` … `ultra` | `high` | How far mirrored rays reach, and on how rough a surface |
| `graphics.fog`, `graphics.water`, `graphics.effects` | `low` … `ultra` | `high` | Volume of fog, detail of waterfalls and rivers, smoothness of motion blur and depth of field |
| `graphics.weather`, `graphics.geometry`, `graphics.textures` | `low` … `cinematic` | `high` | Clouds and drops, triangles in the distance, sharpness up close |
| `graphics.texture_memory` | 50 to 90 % | 84 | Share of the graphics memory the game may fill |
| `graphics.particles` | `low`, `medium`, `high`, `cinematic` | `high` | |
| `graphics.smoke`, `graphics.hair` | `off`, `low` … `ultra` | `high` | |
| `graphics.plants` | `low`, `medium`, `high` | `high` | Grass, ferns and small stones away from the camera. On a card without ray tracing and mesh shaders `low` leaves grass only within 6 m |
| `picture.brightness` | 50 to 150 % | 100 | Exposure before the tone curve |
| `picture.gamma` | 0.7 to 1.4 | 1 | Middle tones |
| `picture.fov` | −10 to 25 degrees | 0 | Added to what the camera of the game chooses |
| `picture.motion_blur` | 0 to 100 % | 40 | 50 is the look of film. 0 in pictures and tests without a player |
| `picture.depth_of_field` | true, false | true | |
| `picture.bloom`, `picture.grain`, `picture.vignette`, `picture.sharpness` | 0 to 200 % | 100 | |
| `picture.aberration` | 0 to 100 % | 0 | Color fringes at the edges |
| `picture.hdr` | true, false | false | Only on a display with HDR |
| `picture.hdr_peak`, `picture.hdr_paper` | 400 to 4000, 80 to 400 cd/m² | 800, 200 | Brightest spot, and white paper |
| `display.mode` | `window`, `borderless`, `exclusive` | `borderless` | |
| `display.monitor`, `display.resolution` | what the computer offers | `auto` | |
| `display.vsync` | `off`, `on`, `adaptive`, `fast` | `on` | |
| `display.low_latency` | true, false | true | Begins every picture as late as possible. [Steps aside](upscaling.md#latency) for a while when frames keep coming late |
| `display.beside` | true, false | true | Prepares a picture while the game computes the next step |
| `display.fps_limit` | 0 to 360 fps | 0 | 0 = no limit |
| `display.background_fps` | 5 to 60 fps | 30 | While another window is active |
| `display.pause_in_background` | true, false | true | While another window is active. The first second of a scene still runs, so that there is something to see |
| `display.death_cam` | `eyes`, `shoulder`, `off` | `eyes` | Asked |
| `controls.mouse_speed` | 10 to 400 % | 100 | |
| `controls.pad_speed_x`, `controls.pad_speed_y` | 20 to 300 % | 100 | |
| `controls.mouse_invert`, `controls.pad_invert`, `controls.swap_sticks` | true, false | false | |
| `controls.pad_curve` | `linear`, `smooth`, `fine` | `smooth` | |
| `controls.deadzone_left`, `controls.deadzone_right` | 0 to 50 % | 16 | |
| `controls.vibration` | 0 to 100 % | 100 | |
| `controls.glyphs` | `auto`, `xbox`, `playstation` | `auto` | Symbols of the buttons |
| `steering.force` | 0 to 100 % | 40 | This and the following only with a [steering wheel](#steering-wheels), kept for each one |
| `steering.force_flip` | auto, normal, reversed | auto | Which way the device counts a force. `auto` finds it out, see [Force](#force) |
| `steering.invert` | true, false | false | The steering the other way round. Measuring left and right switches it off, because then the wheel is known to be right |
| `steering.range` | 180 to 2520 degrees | 900 | How far the wheel turns from stop to stop |
| `steering.lock` | 90 to 1440 degrees | 540 | From stop to stop, for full steering in a game that does not count degrees |
| `steering.dead`, `steering.curve` | 0 to 20 %, 0 to 100 % | 0 | Dead zone, and calmer around the middle |
| `controls.hold_<action>` | `hold`, `toggle` | `hold` | One for every action with `hold = true`, such as `controls.hold_sprint` |
| `sound.master`, `sound.interface` | 0 to 100 % | 80 | |
| `sound.music`, `sound.effects`, `sound.ambience` | 0 to 100 % | 100 | |
| `sound.voice` | 0 to 100 % | 100 | Asked |
| `sound.device` | what the computer offers | `auto` | |
| `sound.microphone` | what the computer offers | `off` | Asked |
| `sound.background` | true, false | false | Sound while another window is active |
| `game.language` | languages of the game | `auto` | On the page *Language & access* |
| `access.subtitles`, `access.speaker_names` | true, false | true | |
| `access.subtitle_size` | 70 to 200 % | 100 | |
| `access.subtitle_background` | 0 to 100 % | 0 | |
| `access.text_size` | 80 to 150 % | 100 | |
| `access.colour_vision` | `off`, `protan`, `deutan`, `tritan` | `off` | Moves colors apart that are hard to tell for this kind of sight |
| `access.colour_strength` | 10 to 100 % | 100 | How strongly |
| `access.camera_shake` | 0 to 100 % | 100 | |
| `access.flashes` | 0 to 100 % | 100 | Asked |
| `access.aim_assist` | 0 to 100 % | 50 | Asked |
| `access.team_colours` | `game`, `blue_orange`, `red_cyan` | `game` | Asked |
| `access.sounds` | true, false | false | Asked |

### What the game has to do itself

- `access.flashes`, `access.aim_assist`, `access.team_colours`, `access.sounds`, `sound.voice` and `display.death_cam` appear only if the game lists them under `use` in its `settings.toml`, because only the game can make them work. `sound.voice` and `sound.microphone` also appear if `net.toml` has a [`[voice]`](networking.md#talking). `settings:get("access.aim_assist")` gives 0 to 100. In games with [matches](matches.md#for-everybody) `access.aim_assist`, `access.team_colours`, `access.sounds` and `display.death_cam` work by themselves and only have to be listed. `access.sounds` does so in every game that loads [`skald/earshot`](sound.md#sounds-to-see).
- Sounds sort themselves: loops with the key `music:…` are music, other loops ambience, names that begin with `ui_` interface, names that begin with `voice_` voices, everything else effects.
- Text the game draws itself does not grow with `access.text_size`. Read the option and multiply.

## Quality

At the first start a game measures the graphics card with a few pictures of its first scene in 3D, and chooses. That takes about half a second and never leads to more than `high`: the first scene is often only a menu with little in it, and says little about the rest. Everything above `high` is the choice of the player, on a strong card too: in the menu, or by measuring again there, `settings:detect()` for a script, which can lead to `ultra`, never to `cinematic`. On a small card, one in the processor with less than 6 GB of memory, it begins with `low` and only tries more if that is fast enough. `skald dev` does not measure, it begins with `high`.

A scene in 2D is never measured. If a game begins with one, a careful value counts until the first scene in 3D is there: `low` on a small card or with less than 3.5 GB of memory, `medium` with less than 6 GB, `high` otherwise. It is not written into the settings of the player. Whoever measures in a menu in 2D gets the same careful value, and the next scene in 3D decides. A choice always counts more than a measurement: the one of the player, and `"graphics.preset"` under `[defaults]` in the `settings.toml` of the game. Then nothing is measured by itself.

| | `low` | `medium` | `high` | `ultra` | `cinematic` |
|---|---|---|---|---|---|
| Internal resolution at first, with `upscale_mode = "auto"` | 50 % | 59 % | 67 % | 77 % | 100 % |
| `graphics.shadows` | low | high | high | high | high |
| `graphics.indirect` | low | medium | high | ultra | cinematic |
| `graphics.reflections` | low | medium | high | ultra | ultra |
| `graphics.fog`, `water`, `smoke`, `hair`, `effects` | low | medium | high | ultra | ultra |
| `graphics.weather`, `geometry`, `textures` | low | medium | high | ultra | cinematic |
| `graphics.texture_memory` | 70 % | 80 % | 84 % | 84 % | 88 % |
| `graphics.particles` | low | medium | high | high | cinematic |
| `graphics.plants` | low | medium | high | high | high |
| Time of the graphics card in a large scene outdoors | 0.36 | 0.66 | 1 | 1.75 | for pictures and films |

Whoever changes one of these options has the quality `custom`. The other options stay with the quality chosen before.

A game can say what a quality means for it, in its [`settings.toml`](#a-games-own-options-settingstoml). If its scenes look the same with fewer rays, the time goes into a higher resolution:

```toml
[presets.high]
"graphics.indirect" = "medium"
```

The player then still has the quality `high`. Only options from the table above can stand there.

### A quality for one scene

A scene can say it for itself, with the same table in its [own file](scene-format.md#presets-what-a-quality-means-here). A dry track looks the same with fewer rays for its reflections, a wet road at night does not:

```toml
[presets.high]
"graphics.reflections" = "medium"
```

What counts, from the weakest to the strongest: the engine, the `settings.toml` of the game, the scene, and above all of them what the player chose. Somebody who set the reflections in the menu has them like that in every scene, also if they chose what was the default there.

The values of a scene count from its first picture to its last. In the next scene the game's values are back, and nothing of this is written into the settings of the player. The change happens while the scene loads and never waits for a shader: until the one for the new quality is ready, the usual one draws. The menu says below an option that its value belongs to the place, and `skald settings` names where each value comes from.

Three things cannot stand in a scene, and `skald check` names them: options that belong to no quality, `graphics.texture_memory`, because all scenes share the memory of the card, and in a 2D scene the options that only act in 3D.

### How weak cards are helped

`low` does not switch ray tracing off, it spends fewer rays. A ray is traced for every second or fourth pixel, in a pattern that changes with every frame, and the others take the light of their neighbours that lie on the same surface. The denoiser then has several frames to fill in the rest. In a snowy forest the light alone takes 1.6 ms at `low`, 2.7 at `medium`, 4.3 at `high` and 10.1 at `ultra`, each at its own resolution (Arc A750, 1080p). Lamps cast no shadow inside a reflection, fog uses a coarser volume, and waterfalls are sampled in fewer steps.

Cards without ray tracing and mesh shaders are often part of a processor and much slower. For them `low` also ends the grass 6 m from the camera: everything with `wind = true` in a [`[[scatter]]`](scene-format.md#scatter-many-copies) and the grass of a [landscape](land.md). It gets thinner towards that distance, so there is no hard edge, and the ground beyond shows its own texture. From `medium` on, grass goes as far as on every other card.

`graphics.indirect = "off"` is the last step. It replaces indirect light and reflections by the light of the sky. Outdoors that is acceptable. Caves and rooms lose their depth, because no light bounces in them any more.

The internal resolution is the strongest lever: half the width and height is a quarter of the pixels. With `graphics.upscale_mode = "auto"` it follows the frame rate. Which method enlarges the picture and what computed frames cost is under [Upscaling](upscaling.md).

Woods and meadows have a limit in milliseconds: 6 at `low`, 8 at `high`, 12 at `ultra`. Above it [distant trees](land.md#distant-trees) become pictures earlier, then fewer plants stand at once. It changes over seconds and comes back when there is room again.

### Everything changes while the game runs

No option needs a restart. Shader variants for all presets are part of the game and are created while loading, buffers of another size are made between two frames, and textures become finer or coarser over the next seconds. Only another resolution or full screen mode makes the display itself switch.

## A game's own options: `settings.toml`

The file is optional and stands next to `game.toml`.

```toml
languages = ["en", "de"]                 # languages to choose from, default: `languages` of game.toml
use = ["access.aim_assist"]              # the game makes these built-in options work
hide = ["picture.fov"]                   # these do not appear
[defaults]                               # other defaults for built-in options
"picture.motion_blur" = 30
[presets.high]                           # what a quality sets in this game, see Quality
"graphics.reflections" = "medium"

[[group]]                                # a page of its own
name = "game"
label = { en = "Game", de = "Spiel" }
[[option]]
key = "game.difficulty"                  # page.name
label = { en = "Difficulty", de = "Schwierigkeit" }
help = { en = "How hard enemies hit.", de = "Wie hart Gegner zuschlagen." }
values = ["easy", "normal", "hard"]
names = { easy = { en = "Easy", de = "Leicht" }, normal = "Normal", hard = { en = "Hard", de = "Schwer" } }
default = "normal"
[[option]]
key = "game.hints"
label = "Hints"
default = true                           # true or false makes a switch
[[option]]
key = "game.speed"
label = "Speed"
range = [50, 150]                        # a range makes a slider
step = 10
unit = "%"
default = 100
```

| Key of `[[option]]` | |
|---|---|
| `key`, `label`, `help` | Texts are a string or one string per language |
| `group` | Page, if it is not the first part of the key |
| `default` | Required |
| `values`, `names` | A choice, and what the values are called |
| `range`, `step`, `unit`, `sign` | A slider. `sign = true` puts a plus before positive numbers. |
| `zero` | Text shown for 0, for example `"Off"` |
| `presets` | Five values, one for each quality from `low` to `cinematic` |
| `gpu`, `memory` | Cost as 0 to 3 bars |
| `when` | `{ "game.hints" = true }`: greyed out otherwise. A list means one of these values. |
| `part` | `"3d"`: gone from the menu when every scene of the game is 2D. `"desktop"`: gone from the menu in a [browser](browser.md) |
| `plain` | Value for pictures and tests without a player, if it is not `default` |

The value of a slider always lies on a step: 73 becomes 70 with `step = 10`. Without `step` it is 1.

A script reads its option with `settings:get("game.difficulty")` and hears about changes with `on("setting", function(e) … end)`. `e.key` is the option, a page, or empty if everything changed.

The usual pattern reads the option once at the beginning and again whenever it changes:

```lua
-- scripts/start.luau
local hard = { easy = 0.6, normal = 1, hard = 1.5 }
local factor = 1
local function read() factor = hard[settings:get("game.difficulty")] end
read()
on("setting", read)
```

Options belong to the player and not to a save: they stay in a new game. What the player decides inside the story belongs into [facts](quests.md#facts).

## Keys: `input.toml`

The [built-in actions](scripting.md#cam-input-time) work without this file. It changes them and adds new ones:

```toml
only = ["jump", "use"]                   # built-in actions this game has. Without the line it has all of them
[look]
mouse = 0.075                            # degrees per mouse step at 100 %
pad = [190, 133]                         # degrees per second with the stick fully tilted

[[group]]                                # a heading on the page "Key bindings"
name = "glider"
label = { en = "Glider", de = "Gleiter" }
alone = true                             # never active together with other groups, so they may share its keys
[[action]]
name = "deploy"
label = { en = "Open the glider", de = "Gleiter öffnen" }
group = "glider"
keys = ["KeyG"]
pad = ["North"]
[[action]]
name = "throttle"
group = "glider"
keys = ["ShiftLeft"]
pad = ["RightTrigger2"]
analog = true                            # input:value("throttle") is 0 to 1
[[action]]
name = "dodge"                           # a built-in action: only what stands here changes
keys = ["KeyC"]
```

| Key of `[[action]]` | |
|---|---|
| `name` | Letters, digits and `_`, not a digit first, and not `x`, `y`, `look_x`, `look_y`, `pad`, `touch` or `wheel`. Used in `input:pressed("name")` and by bots. |
| `label`, `group` | Text in the menu, and its heading there: `move`, `combat`, `world` (the default), `scene` or a `[[group]]` of the file |
| `keys`, `pad` | Any number. The menu shows and changes the first two. |
| `wheel` | Buttons and pedals of a [steering wheel](#steering-wheels), any number. Without the line they follow from `name` and `pad` |
| `keys2` | Keys of a [second person](building-blocks.md#skaldplayers) at the same keyboard |
| `hold` | The action is held. The player may choose a toggle instead, and the script notices nothing of it. |
| `analog` | Also has a strength. Up to four actions. |
| `fixed` | Cannot be changed and does not appear in the menu |
| `touch` | Word on the button that this action gets [on a phone](browser.md#on-a-phone), such as `"Jump"`, also per language. Without it the button has the label, `""` = no button |

The built-in actions and what they begin with:

| Action | Keys | Gamepad | Group |
|---|---|---|---|
| `up`, `down`, `left`, `right` | W S A D, arrows | D-pad | `move` |
| `jump` | Ctrl left | South | `move` |
| `sprint` (held) | Shift | Left stick pressed, LT | `move` |
| `walk` (held) | Alt left | – | `move` |
| `attack` | Mouse left, J | West, RB | `combat` |
| `heavy` | Mouse right, K | North, RT | `combat` |
| `dodge` | Space, mouse back | East | `combat` |
| `block` (held) | F | LB | `combat` |
| `lock` | Q, Tab, mouse middle | Right stick pressed | `combat` |
| `heal` | R, H, mouse forward | – | `combat` |
| `use` | E, Enter | South | `world` |
| `pause` | Escape, P | Start | `scene` |
| `skip` | Space, Enter | South | `scene` |
| `menu_up`, `menu_down`, `menu_left`, `menu_right` | Arrows, W S A D | D-pad, left stick | `menu`, fixed |
| `menu_ok` | Enter, Space | South | `menu`, fixed |
| `menu_back` | Escape, Backspace | East | `menu`, fixed |
| `menu_prev`, `menu_next` | Q and Page up, E and Page down | LB, RB | `menu`, fixed |
| `menu_more`, `menu_reset` | F, Delete and R | West, North | `menu`, fixed |

`jump` is on Ctrl because `dodge` has Space in a game with fights. A game without `dodge` gives it back: put `jump` into the file with `keys = ["Space"]`, as every game from `skald new` that jumps does.

`only` keeps a puzzle from offering keys for sword and shield: the other built-in actions lose their keys and do not appear in the menu. Walking, `pause`, the menus and everything that has its own `[[action]]` in the file stay. A script that asks for one of the others always gets `false`. Actions of a [package](packages.md#texts-keys-options-and-effects) stay as well.

There can be 128 actions in total. Keys are named after their place on a US keyboard: `KeyA`…`KeyZ`, `Digit0`…, `F1`…, `Space`, `Enter`, `Escape`, `Tab`, `ShiftLeft`, `ControlLeft`, `AltLeft`, `ArrowUp`…, `Numpad0`…, `MouseLeft`, `MouseRight`, `MouseMiddle`, `MouseBack`, `MouseForward`, `WheelUp`, `WheelDown`. Buttons are named after their direction: `South`, `East`, `West`, `North`, `DPadUp`…, `LeftTrigger` (the upper one), `LeftTrigger2` (the lower one), `LeftThumb`, `LeftStickUp`…, `Start`, `Select`. A name that does not exist is an error that lists the possible ones.

The left stick always walks. The D-pad walks too, as long as no action of the game uses one of its four buttons.

## Steering wheels

On Windows a game reads steering wheels, pedals, handbrakes and shifters, also several at once and from different makers. They may be plugged in and out while it runs. Nothing of it was tried on a real device so far, see [Limitations](limitations.md#steering-wheels).

A game that can be driven with a gamepad can be driven with a wheel, nothing has to be added. Actions named `throttle`, `accelerate` or `gas`, `brake`, `clutch` and `handbrake` get the pedals. All others follow from `pad`:

| `pad` | `wheel` |
|---|---|
| `RightTrigger2`, `LeftTrigger2` | `Throttle`, `Brake` |
| `South`, `East`, `West`, `North` | `Button1` to `Button4` |
| `RightTrigger`, `LeftTrigger` | `Button5`, `Button6` |
| `Select`, `Start` | `Button9`, `Button10` |
| `DPadUp`, `DPadDown`, `DPadLeft`, `DPadRight` | `HatUp`, `HatDown`, `HatLeft`, `HatRight` |

With `wheel` an action says it by itself:

```toml
[[action]]
name = "horn"
group = "move"
keys = ["KeyH"]
pad = ["West"]
wheel = ["Button7", "044f_b66e:Button2"]
```

`Throttle`, `Brake`, `Clutch` and `Handbrake` are pedals and levers, whichever device they are on. `SteerLeft` and `SteerRight` are the wheel itself, `Button1` to `Button128`, `Axis1` to `Axis8` and the four directions of the hat belong to the wheel. In front of a colon stands another device, by the numbers of its maker and model. They stay the same at another USB port. The page for keys writes them by itself when the player presses a button there.

### What a script sees

| | |
|---|---|
| `input.steer` | −1 to 1, right is positive, with dead zone, curve and `steering.lock`. nil while the player steers with something else |
| `input.steer_degrees` | How far the wheel in the hands is turned from its middle, without dead zone and curve. nil like `steer` |
| `input.steer_range` | Its degrees from stop to stop. nil like `steer` |
| `input.steers` | Is a wheel in use? Stays true in a menu |
| `input:value("throttle")`, `input:value("brake")` | Each pedal by itself, 0 to 1, if the action is `analog` |
| `input.x` | The same as `steer` while a wheel steers, so a script that only knows `input.x` can be steered as well. The menus of the engine do not follow it: there only buttons, the hat and sticks choose. A menu of your own asks `U.focus.stick()` instead, which gives `x` and `y` without the wheel |
| `input:force({ torque = 0.3, damper = 0, shake = 0, shake_hz = 0 })` | Lets the wheel pull for this frame, `torque` −1 to 1, right is positive. [Cars](cars.md#a-steering-wheel-that-pushes-back) do it by themselves |
| `input.wheel_force` | What the wheel was asked for in this frame, for a bot or a display |
| `settings.wheel` | Name of the wheel that is connected, or nil |
| `settings.pad` | The same for a gamepad: the one that was used last, otherwise the first one. nil without any. It asks for nothing and separates nothing, other than [`input:device`](building-blocks.md#skaldplayers) |
| `input.last` | What the player used last: `"keys"`, `"pad"` or `"wheel"`. A wheel counts when it takes over, turns by 5 degrees or has something pressed. `input.pad` is true for the last two |
| `settings.wheel_pulls` | `"unknown"`, `"normal"` or `"reversed"`: is the [direction of its force](#force) known? nil without a wheel that can pull |

Wheel, gamepad and keyboard work side by side, and one of them steers:

- The wheel takes over when it is turned by more than 5 degrees from where it was left, or when one of its buttons or pedals goes down. A wheel that only lies there changes nothing.
- Keyboard or stick take over when they steer by more than 0.3. `input.steer` is nil in the same frame, and the force stops.
- After that the wheel has to rest for half a second before it can take over again. A key that is held always wins. So the two never alternate.

In a [network game](networking.md) `p.input` has `steer`, `steer_degrees` and `steer_range` too, on the server as well. Recordings keep them.

### Where the values come from

No device tells how many degrees it turns. 900 is the default, because most wheels are delivered like that. The page for keys has *Calibrate steering wheel and pedals* as soon as a wheel is connected: fully left, fully right, then a quarter turn from the middle, from which the range is computed, then a short push for the [direction of the force](#force), then each pedal. Whoever skips it can set the range by hand, as it stands in the driver of the wheel.

Which axis is which pedal is told by some devices. For the others the usual order counts: throttle on Y, brake on Rz and clutch on the slider, and brake and throttle exchanged for Thrustmaster. If a pedal does the wrong thing, calibrating puts it right. A pedal that has not been moved yet counts as not pressed. Everything that is measured and set is kept per device in the settings of the player, under `[devices.<maker>_<model>]`.

`settings:calibrate("left")` begins one step for a menu of your own: `left`, `right`, `quarter`, `force`, `throttle`, `brake`, `clutch` or `handbrake`. `settings:calibrated()` is true once when it is over. Its second value says whether something was found out. `force` can end without, and so can `quarter` when the wheel was turned to the left or the result is not between 180 and 2520 degrees. Then everything stays as it was, and you can begin the step again. Without a wheel `force` ends at once, and nothing was found out.

For a display of your own:

| | |
|---|---|
| `settings:measuring()` | The step that runs, nil if there is none: `what` (its name), `progress` 0 to 1, and as soon as something moves `device`, `axis` (counted like `Axis1`), `from` and `value`, both 0 to 1 as the device says them. Half of `progress` is the way, the other half holding still or letting go. `force` has no `progress` |
| `settings:sticks()` | Both sticks as the gamepad says them, `{ left = { x, y }, right = { x, y } }`: before dead zone and curve, and before they are exchanged. Of all gamepads the one that is pushed furthest |

Both are for looking at only. They are not in a recording, like everything about the device itself: a replay steers and presses, but measures nothing.

### Force

`steering.force` is the share of what the device can do, 40 % at first, and 0 switches it off. Whatever a game asks for and whatever the player chooses:

- More than 70 % of the force of the device is never used.
- It begins softly over half a second, each time, and no blow arrives at once.
- It stops in menus, while loading, without focus, when the wheel is unplugged, when something else steers, and at the end.
- Every effect runs for 0.2 seconds and is renewed while the game runs. A game that hangs or crashes lets go of the wheel.

No device tells whether it counts a force to the left or to the right, and a wheel that gets it the wrong way round does not go back to the middle, it runs to its stop. So the direction is found out first:

- Before the first drive with a device, and while calibrating, the wheel gets a push of 10 % to one side and back, twice, 0.2 seconds each. When it follows each time, the direction is known and kept for this device. Until then it never gets more than 15 %.
- A wheel that is held tight does not follow. Then nothing is decided, and it is tried again 3 seconds later, with up to 15 %. If that is not enough, the menu points to calibrating.
- While calibrating, where the player has let go of the wheel, the push may grow: 10, 15, 20, 25 %. It only grows when the wheel did not move at all, so a strong wheel never gets more than the first step, and it ends at once when the wheel turns further or faster than such a push explains. If nothing moves at 25 % either, the menu says so, the force stays weak, and the player can choose `normal` or `reversed`. After 30 seconds without an answer it ends as not found out.
- While driving, a wheel that runs away from the middle for 0.3 seconds, or lies at its stop, although the car wants it back, loses its force and gets the same push again. Only if it follows the wrong way round is the direction turned, with a line in the log. A player who turns into a corner looks the same at first, but does not follow the push. In a drift or a spin the car itself pulls away from the middle, so nobody asks.
- If a device has been turned round three times, it gets no more force until it is calibrated or the game starts again.

All these numbers come from a simulation, not from a device. One case is open: a very strong wheel whose direction was chosen wrongly by hand may run to its stop without being noticed.

When a player gives an action a key that another one uses, the menu asks: swap, use for both, or cancel. Actions that share a key by default do not disturb each other.

## `settings` in scripts

| Method | |
|---|---|
| `settings:get(key)`, `settings:set(key, value)` | `set` reports a value that is not allowed as an error |
| `settings:reset(what)` | An option, a page, or nothing for everything. The quality stays, and the keys come back with `controls` or everything |
| `settings.language` | `"en"`, `"de"` … |
| `settings.playstation` | True if buttons should look like those of a PlayStation gamepad |
| `settings.pads` | False in a browser, where gamepads do nothing yet |
| `settings:groups()`, `settings:list(page)` | Everything a menu of your own needs: label, help, value, range, cost, reason for being blocked. A page with `empty = true` has nothing to show |

An entry of `settings:list(page)` has `key`, `group`, `kind` (`"slider"`, `"choice"`, `"toggle"`, `"text"`), `label`, `help`, `unit`, `default`, `value`, `chosen`. `from` and `default_from` say where the value and the default [come from](#checking). Sliders also have `min`, `max`, `step`, `sign`, `zero`, choices have `values`, a list of `{ value, label, missing }`. `gpu` and `memory` are the bars, `blocked` is `"when"` or `"needs"` if the option cannot be used now.

| More methods | |
|---|---|
| `settings:save_point()`, `settings:restore(point)` | Remember all settings and bring them back |
| `settings:actions()` | Actions as `{ name, label, group, group_label, hold, fixed, keys, keys2, pad, touch }` |
| `settings:bind(action, device, slot, key)`, `settings:unbind(action, device, slot)`, `settings:reset_keys(action, device)` | `device` is `"keys"`, `"pad"` or `"wheel"`, `slot` counts from 1 |
| `settings:clashes(action, device, key)` | Who uses this key already, a list of `{ action, slot }`. Actions that share a key by default, or whose group is `alone`, do not count |
| `settings:key_name(key, device)` | What is printed on the key |
| `settings:listen(device)`, `settings:heard()` | Wait for the next key and fetch its name. `listen(nil)` stops waiting. The button or pedal that was heard does nothing else until it is let go, so it does not press *Select* in your menu as well |
| `settings:stats()` | `gpu_ms`, `fps`, `memory`, `memory_total` (MB), `render`, `output`, `card`, `measuring` |
| `settings:detect()` | Measure the graphics card again, in a scene in 2D as soon as the next one in 3D is there |

Settings are part of a recording, so a replay runs with the settings of that time. `settings:stats()` is not. Never let it decide anything in the game.

## Where the player's settings are

A finished game stores `settings.toml` in the user folder of the game, next to the [saved state](shipping.md). `skald dev` with a window uses `cache/settings-<game>.toml`. Without a window nothing is read or stored, so that pictures and tests are the same everywhere.

Only what differs from the default is stored, and every option of a quality that the player set, because a [scene](#a-quality-for-one-scene) can have another default. What a scene says is never stored. A better default in an update therefore reaches every player who never touched the option. If the file is damaged, the readable lines count. Unknown or impossible values are skipped with a warning, and the file as it was is kept as `settings.kept`. The game always starts.

`skald shot` and `skald film` take `--quality low` and `--set picture.motion_blur=0`, `skald play` takes `--set`. In dev mode, `skald settings graphics.preset low` switches the running game.

## Checking

```sh
skald settings                             # all options and their values
skald settings picture                     # one page
skald settings game.difficulty             # one option, with what is allowed
skald settings game.difficulty hard
skald settings keys.jump                   # its keys, "pad.jump" its buttons
skald settings --reset                     # everything back to the default
```

One option looks like this:

```json
{
  "key": "graphics.water",
  "label": "Water",
  "help": "Detail of waterfalls, rivers and what they mirror.",
  "kind": "choice",
  "value": "high",
  "from": "engine",
  "default": "high",
  "default_from": "engine",
  "allowed": ["low", "medium", "high", "ultra"]
}
```

`from` says who set the value that counts now, and `default_from` who set the one that would count without the player:

| | |
|---|---|
| `player` | Chosen in the menu, by a script or with `skald settings`, or measured on this card and kept |
| `card` | A careful guess from the memory of the card, until a scene in 3D was measured |
| `scene` | `[presets.…]` in the file of this scene. `scene` then has its name |
| `game` | `[defaults]` or `[presets.…]` in the `settings.toml` of the game or of a package |
| `engine` | Nobody, this is what Skald does |

A list has the same under `from`, without the options that come from the engine.

An option that cannot be used now also has `blocked` with the reason. `skald check` reads `settings.toml` and `input.toml`, and a bot can walk through a menu with `menu_down` and `menu_ok`, see [Testing](testing.md#bots).

## When something is wrong

| Message or what one sees | Why, and what to do |
|---|---|
| `There is no option 'x'. …` | A misspelled key in `settings:get`, `[defaults]`, `use` or `hide`. `skald settings` lists all of them |
| `Option 'x': the key has the form group.name` | `key = "difficulty"` needs a page: `game.difficulty` |
| `Option 'x': there is no [[group]] named 'game'` | An option on a page of its own needs a `[[group]]` with that name |
| `'game.speed' is a number from 50 to 150, not 'fast'` | The value has another kind than the option |
| `'game.difficulty' cannot be 'extreme'. Allowed: easy, normal, hard` | |
| `Unknown action 'x'. Allowed: …` | `input:pressed("x")` without an `[[action]]` of this name in `input.toml` |
| `Action 'x': there is no [[group]] named 'g'` | Add the group, or use `move`, `combat`, `world` or `scene` |
| `The keys of 'menu_ok' cannot be changed` | Actions with `fixed` stay as they are |
| `menu.style: unknown key 'x'. Known keys: …` | |
| `use` or `jump` does nothing | `only` in `input.toml` leaves the action out. A script that asks for it gets `false` |
| The game stands still although no menu is open | Another layer has the keys, see [Interface](ui.md#when-something-is-wrong) |
| `'x' does not belong to a quality, so a scene cannot change it. …` | `[presets.…]` of a scene takes only the options in the table under [Quality](#quality) |
| A changed default does not show | The open [scene](#a-quality-for-one-scene) says something else, `from` in `skald settings <key>` tells. Or the player, or you in dev mode, has set the option once. `skald settings <key> --reset` |

## Limits

- HDR output needs a display in HDR mode. The engine then writes scRGB or HDR10, whichever the driver offers. Screenshots are always SDR.
- The rates of a gamepad's motors differ from model to model. Triggers with their own motors stay still.
- Frame generation needs a graphics card with a second queue that can show pictures. Without one, the menu offers only `Off`.

Next: [Interface](ui.md), [Texts and languages](texts.md), [Upscaling](upscaling.md), [Performance](performance.md), [Shipping](shipping.md).
