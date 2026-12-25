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

## `skald/menu`

All menus work with the mouse, the keyboard and a gamepad, in the language of the player, and with the symbols of the device in use. While one is open, the game gets no input. Except behind a title the game also stands still: `time.scale` is 0 and every running `go` waits.

| Function | |
|---|---|
| `menu.settings({ tab, tabs, live, closed })` | The settings. `tab` = first page, `tabs` = only these pages: `graphics`, `picture`, `display`, `controls`, `keys`, `sound`, `access` and those of the game. `live = true` lets the game run on behind it, `closed` = function called afterwards. All of it is optional. |
| `menu.pause({ title, items, more, restart, note, closed, by, live })` | Resume, Settings, Quit, or your own `items`. `more` = items of your own above *Settings*. `live = true`: the game goes on behind it, as it has to when others play along ([`live = net.online`](networking.md)). `restart` = function for one more, *Start again*. `by` = one of [several players](building-blocks.md#skaldplayers): only this one steers the menu. `settings` and `ask` know it too |
| `menu.title({ title, sub, items, note, size, delay })` | Title screen. The world goes on behind it. |
| `menu.ask({ title, text, choices, back, time, at })` | A question. `choices = { { "Yes", f }, { "No" } }`, `back` = function for cancelling, which also happens after `time` seconds |
| `menu.pick({ title, values, value, pick, back, closed })` | A list. `values = { { value = 1, label = "One" }, … }`, `pick` = function that gets the `value` chosen. `missing = "full"` greys an entry out and says why. The list may change while it is open, as long as something is in it. `back` = function for leaving without a choice. `closed` = function that is called when it goes, before `pick` |
| `menu.enter({ title, text, value, keys, most, done, back })` | Something short to type, for example an address: on the keyboard, or with mouse and gamepad on the keys it shows. `keys` = the characters allowed (`"1234567890.:"`), `most` = how many (40), `done` = function that gets the text |
| `menu.is_open()`, `menu.close()`, `menu.wait()` | `wait` belongs into `go` and returns when everything is closed |
| `menu.style({ … })` | See below |

An item is `{ "Label", f }`. The menu closes and calls `f`. Three strings do something ready-made in place of a function: `"settings"`, `"back"` and `"quit"`. With `stay = true` the menu stays open.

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

A display setting that could leave the screen black has to be confirmed within 15 seconds, otherwise the old one returns.

### What the game has to do itself

- `access.flashes`, `access.aim_assist`, `access.team_colours`, `access.sounds`, `sound.voice` and `display.death_cam` appear only if the game lists them under `use` in its `settings.toml`, because only the game can make them work. `sound.voice` and `sound.microphone` also appear if `net.toml` has a [`[voice]`](networking.md#talking). `settings:get("access.aim_assist")` gives 0 to 100. In games with [matches](matches.md#for-everybody) `access.aim_assist`, `access.team_colours`, `access.sounds` and `display.death_cam` work by themselves and only have to be listed. `access.sounds` does so in every game that loads [`skald/earshot`](sound.md#sounds-to-see).
- Sounds sort themselves: loops with the key `music:…` are music, other loops ambience, names that begin with `ui_` interface, names that begin with `voice_` voices, everything else effects.
- Text the game draws itself does not grow with `access.text_size`. Read the option and multiply.

## Quality

At the first start a game measures the graphics card with a few pictures of its first scene, and chooses. That takes about half a second and never leads to `cinematic`. The player can measure again in the menu. `skald dev` does not measure, it begins with `high`.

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

### How weak cards are helped

`low` does not switch ray tracing off, it spends fewer rays. A ray is traced for every second or fourth pixel, in a pattern that changes with every frame, and the others take the light of their neighbours that lie on the same surface. The denoiser then has several frames to fill in the rest. Lamps cast no shadow inside a reflection, fog uses a coarser volume, and waterfalls are sampled in fewer steps.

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
| `plain` | Value for pictures and tests without a player, if it is not `default` |

A script reads its option with `settings:get("game.difficulty")` and hears about changes with `on("setting", function(e) … end)`. `e.key` is the option, a page, or empty if everything changed.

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
| `name` | Letters, digits and `_`, not a digit first, and not `x`, `y`, `look_x`, `look_y`, `pad` or `wheel`. Used in `input:pressed("name")` and by bots. |
| `label`, `group` | Text in the menu, and its heading there: `move`, `combat`, `world` (the default), `scene` or a `[[group]]` of the file |
| `keys`, `pad` | Any number. The menu shows and changes the first two. |
| `keys2` | Keys of a [second person](building-blocks.md#skaldplayers) at the same keyboard |
| `hold` | The action is held. The player may choose a toggle instead, and the script notices nothing of it. |
| `analog` | Also has a strength. Up to four actions. |
| `fixed` | Cannot be changed and does not appear in the menu |

`only` keeps a puzzle from offering keys for sword and shield: the other built-in actions lose their keys and do not appear in the menu. Walking, `pause`, the menus and everything that has its own `[[action]]` in the file stay. A script that asks for one of the others always gets `false`.

There can be 128 actions in total. Keys are named after their place on a US keyboard: `KeyA`…`KeyZ`, `Digit0`…, `F1`…, `Space`, `Enter`, `Escape`, `Tab`, `ShiftLeft`, `ControlLeft`, `AltLeft`, `ArrowUp`…, `Numpad0`…, `MouseLeft`, `MouseRight`, `MouseMiddle`, `MouseBack`, `MouseForward`, `WheelUp`, `WheelDown`. Buttons are named after their direction: `South`, `East`, `West`, `North`, `DPadUp`…, `LeftTrigger` (the upper one), `LeftTrigger2` (the lower one), `LeftThumb`, `LeftStickUp`…, `Start`, `Select`. A name that does not exist is an error that lists the possible ones.

The left stick always walks. The D-pad walks too, as long as no action of the game uses one of its four buttons.

When a player gives an action a key that another one uses, the menu asks: swap, use for both, or cancel. Actions that share a key by default do not disturb each other.

## `settings` in scripts

| Method | |
|---|---|
| `settings:get(key)`, `settings:set(key, value)` | `set` reports a value that is not allowed as an error |
| `settings:reset(what)` | An option, a page, or nothing for everything. The quality stays, and the keys come back with `controls` or everything |
| `settings.language` | `"en"`, `"de"` … |
| `settings.playstation` | True if buttons should look like those of a PlayStation gamepad |
| `settings:groups()`, `settings:list(page)` | Everything a menu of your own needs: label, help, value, range, cost, reason for being blocked |
| `settings:save_point()`, `settings:restore(point)` | Remember all settings and bring them back |
| `settings:actions()` | Actions as `{ name, label, group, group_label, hold, fixed, keys, keys2, pad }` |
| `settings:bind(action, device, slot, key)`, `settings:unbind(action, device, slot)`, `settings:reset_keys(action, device)` | `device` is `"keys"` or `"pad"`, `slot` counts from 1 |
| `settings:clashes(action, device, key)` | Who uses this key already, a list of `{ action, slot }`. Actions that share a key by default, or whose group is `alone`, do not count |
| `settings:key_name(key, device)` | What is printed on the key |
| `settings:listen(device)`, `settings:heard()` | Wait for the next key and fetch its name. `listen(nil)` stops waiting. |
| `settings:stats()` | `gpu_ms`, `fps`, `memory`, `memory_total` (MB), `render`, `output`, `card`, `measuring` |
| `settings:detect()` | Measure the graphics card again |

Settings are part of a recording, so a replay runs with the settings of that time. `settings:stats()` is not. Never let it decide anything in the game.

## Where the player's settings are

A finished game stores `settings.toml` in the user folder of the game, next to the [saved state](shipping.md). `skald dev` with a window uses `cache/settings-<game>.toml`. Without a window nothing is read or stored, so that pictures and tests are the same everywhere.

Only what differs from the default is stored. A better default in an update therefore reaches every player who never touched the option. If the file is damaged, the readable lines count. Unknown or impossible values are skipped with a warning, and the file as it was is kept as `settings.kept`. The game always starts.

`skald shot` and `skald film` take `--quality low` and `--set picture.motion_blur=0`, `skald play` takes `--set`. In dev mode, `skald settings graphics.preset low` switches the running game.

## Limits

- HDR output needs a display in HDR mode. The engine then writes scRGB or HDR10, whichever the driver offers. Screenshots are always SDR.
- The rates of a gamepad's motors differ from model to model. Triggers with their own motors stay still.
- Frame generation needs a graphics card with a second queue that can show pictures. Without one, the menu offers only `Off`.
