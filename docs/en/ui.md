# Interface

`ui:text` and `ui:rect` in [Scripting](scripting.md) draw at a place you calculate. `skald/ui` arranges blocks by itself, moves them, and lets keys and controller choose.

Take the smallest tool that does the job:

| You want | Take |
|---|---|
| A number or a word in a corner | [`ui:text`](scripting.md) in `draw()` |
| A title screen, a pause menu, the settings | [`skald/menu`](settings.md#skaldmenu) |
| Quests, messages, a compass, the journal | [`skald/hud` and `skald/journal`](quests.md#display) |
| What people say | [`skald/dialogue`](dialogue.md) and `skald/subtitles` |
| A window, a list, a shop, a board of your own | `skald/ui`, this page |
| The same as a file, without calculating anything | [Screens as files](screens.md) |

```lua
local U = require("skald/ui")
U.show("shop", function()
    return U.panel({ w = 520, pad = 34, gap = 12,
        U.text("Shop", "heading"),
        U.row({ gap = 10, U.icon({ icon = "star", size = 20 }), U.text("Bread", nil, { w = "grow" }), U.text("2") }),
        U.button("Leave", U.close, { w = "grow" }),
    })
end, { modal = true, pause = true, dim = 0.4 })
```

The function runs in every frame, so it always shows the present state. All sizes are for a height of 1080, whatever the window has.

## A window, complete

A stall that sells bread. It is the whole script of a scene, `store` keeps the numbers:

```lua
-- scripts/start.luau
local U = require("skald/ui")
store.coins, store.bread = store.coins or 5, store.bread or 0

local function buy()
    if store.coins < 2 then return end
    store.coins -= 2
    store.bread += 1
end
local function stall()
    return U.panel({ w = 460, pad = 30, gap = 14,
        U.text("The stall", "heading"),
        U.row({ w = "grow", justify = "between",
            U.text(`Coins: {store.coins}`, "small"),
            U.text(`Bread: {store.bread}`, "small"),
        }),
        U.rule({ w = "grow" }),
        U.button("Buy bread for 2", buy, { w = "grow", id = "buy", first = true, disabled = store.coins < 2 }),
        U.button("Leave", U.close, { w = "grow", id = "leave" }),
    })
end
function tick(dt)
    if input:pressed("use") and not U.busy() then
        U.show("stall", stall, { modal = true, pause = true, dim = 0.4 })
    end
end
```

Press E: the picture gets darker, time stops, and a panel appears in the middle with *Buy bread for 2* chosen. Arrow keys, stick or mouse choose, Enter, E or A confirms. After the second bread one coin is left, the first button cannot be chosen any more, and the choice jumps to *Leave*.

No line redraws anything: `buy` changes `store`, and the next frame builds the panel from it. Keep a state of your own, such as an open page, in a variable outside of the function.

## Blocks

| Block | |
|---|---|
| `column`, `row`, `stack` | Children below, beside, on top of each other |
| `grid` | `cols` |
| `scroll` | `h`. Follows the chosen button, `follow = "end"` stays at the bottom |
| `text(text, style, more)` | `align`, `wrap = false`, `size`, `color`, `shown` (letters, for a typewriter) |
| `button(text, f, more)` | `f` runs on confirm. Its children can be blocks. |
| `icon`, `image`, `rule`, `bar` | `icon` and `size`; `image`, `w`, `h`; `thick`, `tall`; `value` from 0 to 1 |
| `panel` | A column with the look of `U.theme.panel` |
| `hint(action, text)` | Key and word |
| `fill()` | Takes the rest |
| `custom({ w, h, draw = function(x, y, w, h) … end })` | Your own drawing |
| `space({ w, h })` | An empty place |

| Key of a block | Default | Meaning |
|---|---|---|
| `grid`: `cols` | 2 | Columns of equal width. A row is as high as its highest child |
| `scroll`: `quiet` | false | No bar at the edge |
| `icon`: `size` | 24 | |
| `image`: `w` or `h` | size of the picture | One of the two is enough, the other follows |
| `rule`: `thick`, `tall` | 1, false | `tall = true` stands upright, for a row |
| `bar`: `w`, `h` | 200, 8 | `value` 0 to 1, `color` of the bar, `fill` behind it |
| `text`: `font`, `size`, `spacing`, `line_height`, `shadow`, `outline`, `bold` | from the style | Instead of the values of the [style](#text) |
| `text`: `even` | false | Lines of similar length |
| `text`: `max_w` | – | Not wider than this |
| `text`: `tight` | false | No room for what hangs below the line, for a word in the middle of a button |

A text needs a width to break its lines: `w = "grow"`, a number, or the width of the panel around it. In a row a text without `w` takes as much as it needs, and what stands after it may find no room: give it `w = "grow"`.

| Key of every block | |
|---|---|
| `w`, `h` | Number, `"50%"` (of the width there is, of 1080 for `h`), `"grow"` (`"grow2"` = twice the share). Default: as large as the content |
| `min_w`, `min_h`, `max_w`, `max_h` | Limits of a box with children |
| `pad`, `gap` | Space inside: number, `{ vertical, horizontal }` or `{ left, top, right, bottom }`. Space between children |
| `align`, `justify` | Children across and along: `"start"`, `"center"`, `"end"`, `align` also `"stretch"`, `justify` also `"between"` |
| `at` | On a child: its own place across, instead of `align` of the parent |
| `at`, `valign`, `left`, `top` | On a child of a `stack`: where it stands, by name or as a distance from the upper left corner |
| `anchor`, `x`, `y`, `room` | On a child: it leaves its parent and stands at this place of the screen, such as `"top right"`, moved by `x` and `y`. `room = { w, h }` is the gap it leaves among its neighbours |
| `ltr` | True: not mirrored in languages that run from right to left |
| `fill`, `line`, `edge`, `radius`, `soft` | Background, border and its width, corners, soft edge |
| `fade` | The background runs out towards the end of the row |
| `back`, `slice`, `tint` | A picture as background, `slice = 24` keeps its corners (nine-slice), `tint` colors it |
| `enter = { x, y, scale, time, delay }` | How it appears |
| `alpha`, `turn`, `scale`, `dx`, `dy` | Opacity, degrees, size, and moved by so much. They change the drawing, not the room the block takes |
| `id` | Keeps choice and movement when the order changes |
| `hidden`, `clip` | `hidden` keeps the room and draws nothing. `clip` cuts off what sticks out |

Buttons also have `focus = { fill, line, color, scale }`, `first = true` (chosen at the beginning), `focused` (runs when it is chosen), `turned = function(by)` for left and right, such as a slider.

| More keys of a button | |
|---|---|
| `disabled` | It cannot be chosen and does nothing |
| `more`, `other` | Functions for two more keys: `menu_more` (F, X on a gamepad) and `menu_reset` (R or Delete, Y) |
| `stay` | If this button vanishes, the nearest one is chosen, instead of the first. For a shelf that gets emptied |
| `on` | The function for confirm. Every block with `on` can be chosen, not only `button` |

A slider is a row with `turned`:

```lua
local function volume()
    return U.button(nil, function() end, { id = "volume", w = "grow", gap = 16,
        turned = function(by) store.volume = clamp(store.volume + by * 0.1, 0, 1) end,
        U.text("Volume", "small", { w = "grow" }),
        U.bar({ w = 160, value = store.volume }),
    })
end
```

Without `id` a button is known by its place in the tree. When a line above it appears or goes, the choice then stays at the place, not at the button. Give an `id` to everything in lists that change.

## Layers

`U.show(name, build, options)`, `U.hide(name)`, `U.shown(name)`, `U.close()` (the uppermost with keys), `U.busy()`, `U.wait(name)` in `go()`.

| Option | |
|---|---|
| `modal` | Takes all keys: arrows, stick or `up`/`down`/`left`/`right` choose, `menu_ok` or `use` confirms, `menu_back` and `pause` go back. The mouse pointer appears. It chooses only when it moves: a mouse that lies still under a layer that opens, or while keys choose, changes nothing until it has moved a few points or is clicked |
| `pause` | Stops time. When the last such layer closes, `time.scale` has its old value again |
| `anchor`, `margin`, `x`, `y`, `w` | `"center"`, `"top left"`, `"bottom"` … |
| `dim` | Darkens the picture behind it |
| `order` | Larger is in front |
| `back` | Function for "back", `false` = not possible |
| `closed` | Function that runs when the layer closes |
| `page` | `function(by)` with −1 or 1: Q and E or the shoulder buttons turn pages. E no longer confirms then |
| `time` | Seconds to appear and to vanish, 0.22 |
| `rise` | It comes up from so far below |

`U.show` with the name of a layer that is already there replaces its function and options. A function that returns nil draws nothing. While a layer vanishes, its last state stays on the screen and the function is not called any more.

Keys go to the layer opened last. The key that opened it does not count for it, so E can open a window without pressing its first button. A key held down repeats after 0.38 seconds, then every 0.11 seconds.

A layer without `modal` is a display: it takes no keys, and the game goes on.

```lua
U.show("time", function()
    return U.text(string.format("%d", math.ceil(store.left)), "title")
end, { anchor = "top", margin = 40 })
```

`U.focus` is the choice: `set("buy")` chooses a button of the uppermost layer by its `id`, `now()` returns the chosen one with `node`, `x`, `y`, `w`, `h`, `sound = "click"` is a sound for every move.

`U.draw(tree, { anchor = … })` draws a tree at once, inside `draw()`. `U.scale` enlarges everything, on top of the player's own `access.text_size`. Layers with `modal = true` can also be used with the mouse. `U.theme.panel` and `U.theme.button` hold the look of all panels and buttons.

`U.draw` also takes `margin`, `x`, `y`, `w` and returns where the tree lies: `x`, `y`, `w`, `h`. `U.corner("top right", w, h, margin)` returns the corner of a box of this size, for drawing by hand.

`require("skald/motion")`: `spring(key, target, rate)` moves towards a value, `ease(key, secs)` runs from 0 to 1 once.

| `skald/motion`, also `U.motion` | |
|---|---|
| `spring(key, target, rate, from)` | Follows `target` softly, without overshooting. `rate` 14, larger is faster. `from`: where it begins, otherwise at the target |
| `ease(key, secs, delay)` | From 0 to 1 in `secs` (0.3), beginning `delay` later |
| `age(key)` | Seconds since this key was asked for the first time |
| `forget(key)` | Begins again |
| `mix(a, b, k)` | Between two numbers or two colors |
| `now`, `dt` | Real seconds, also while the game stands still |

A key is a name you invent. A value nobody has asked for during 1.5 seconds is forgotten, so an animation begins anew when its window opens again.

```lua
function draw()
    local k = U.motion.spring("health", store.health / 100, 6)      -- the bar slides to its new length
    ui:rect(60, 1000, 300 * k, 12, { 0.8, 0.2, 0.15, 1 }, 6)
end
```

## Colours and boxes

All finished pages, such as journal, bag, shop, map and menus of saves, take their colors and boxes from `ui.toml`. A game that changes these few entries changes all of them. Your own panels and buttons follow too.

```toml
# ui.toml
[color]
accent = [0.55, 0.85, 0.80, 1]
text = [0.92, 0.95, 0.94, 1]
[box.panel]
fill = [0.02, 0.05, 0.06, 0.9]
line = [0.55, 0.85, 0.80, 0.3]
radius = 10
[box.button]
radius = 8
```

| Key of `[color]` | Default | Where |
|---|---|---|
| `accent` | `[0.95, 0.78, 0.46, 1]` | Headings, the chosen button, bars |
| `text` | `[0.93, 0.92, 0.89, 1]` | Text on pages |
| `dim` | `[0.72, 0.71, 0.68, 0.85]` | Less important text |
| `faint` | `[1, 1, 1, 0.12]` | Lines, things that are not possible |
| `good`, `bad` | green, red | Better and worse values, refusals |
| `map_land`, `map_high`, `map_water`, `map_road`, `map_wall`, `map_line`, `map_fog` | | The painted [map](quests.md#maps) |

A color of your own stands in the same table and is read as `U.color.name`.

| Box | What it is |
|---|---|
| `panel` | `U.panel`, hints, messages of achievements |
| `page` | A whole page: journal, bag, shop |
| `button` | `U.button` |
| `slot`, `card` | A tile of the bag, a card with a save |
| `talk` | The window of [`skald/dialogue/box`](dialogue.md#a-talk-window) |

| Key of `[box.<name>]` | Meaning |
|---|---|
| `fill` | Color of the background |
| `line`, `edge` | Color and width of the border |
| `radius` | Corners |
| `back`, `slice` | A picture from `ui/` as background, and how many of its points at every edge keep their size |

`U.themed("card", { … })` gives a block of your own the values of a box, except those it has itself. `U.faded(color, 0.5)` returns a color with half the opacity.

## The loading screen

It stands before there is a scene, a script or a shader, so `[loading]` in `ui.toml` describes it. Without that table it shows the title of the game over mountains that the engine paints.

```toml
# ui.toml
[icon]
star = "M12 0C13 8 16 11 24 12C16 13 13 16 12 24C11 16 8 13 0 12C8 11 11 8 12 0Z"
[loading]
title = ""                      # none
text = "Into the hills"         # one sentence, whatever is being loaded
back = [0, 0, 0]
place = "corner"
icon = "star"
[style.loading]
font = "title"
size = 22
```

| Key of `[loading]` | Default | Meaning |
|---|---|---|
| `title` | the one from `game.toml` | Large text, `""` = none. May have [markup](#text) |
| `text` | – | A sentence instead of the steps (Loading models, Loading textures, …) |
| `back` | painted mountains | A color `[r, g, b]`, or the name of a picture from `ui/`. It fills the window, what sticks out at the sides is cut off |
| `place` | `"middle"` | `"corner"`: at the lower left |
| `edge` | `[96, 96]` | With `"corner"`: distance of the text from the left and from the lower edge |
| `icon` | – | A sign from `[icon]` that breathes above the text, in the corner in front of it |
| `bar` | `true` | The progress bar, in the colors `accent` and `faint` |

Fonts, sizes and colors come from the styles `loading_title`, `loading`, `loading_note` (the line at the first start) and `loading_icon`, which you change like any [style](#text). The languages work as everywhere: `skald text export` lists `ui.loading_title`, `ui.loading_text`, the steps `ui.loading_card` to `ui.loading_ready`, `ui.loading_first`, the line that explains why only [the first start](shipping.md#the-first-start-on-another-computer) takes so long, and `ui.loading_left`, how many minutes are left. That one appears only while more than a minute is left, and once enough shaders are done to know how fast this computer is. The number never goes up. A language without these words shows the English ones, and `skald text check` names them. A finished game already speaks the language of the player here.

`skald shot --loading 0.4 -o cache/loading.png` shows it with its bar at 40 %, `--set game.language=de` in another language.

## Finished pieces

The pages of the engine are made of `skald/ui/pieces`. Pages of your own look like them if they use the same pieces:

```lua
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local function open()
    U.show("letters", function()
        return P.page({
            title = "Letters",
            hints = { { "menu_back", "Close" } },
            U.column({ h = 400, gap = 10, U.text("Nothing today.", "body") }),
        })
    end, { modal = true, pause = true, dim = 0.45, rise = 18 })
end
```

| `skald/ui/pieces` | |
|---|---|
| `page({ title, tabs, note, hints, foot, w, content })` | The frame of a whole page, 1240 wide. `note` stands at the upper right, `foot` at the lower left, `hints` are pairs of action and word. The content is the first child |
| `tile({ id, icon, picture, count, rare, worn, mark, off, new }, { id, on, more, other, size })` | One tile of a shelf, 84 large. The first argument may be nil for an empty one |
| `shelf(list, cols, rows, of, size)` | A shelf of tiles with empty ones to fill it. `of(entry)` returns the second argument of `tile` |
| `chosen(page)`, `forget(page)` | The `item` that is chosen on the layer `page`, also while a small window is open over it |
| `value(name, value, delta)` | A line with name and value, `delta` green or red |
| `detail(rows, w, h)` | A column that scrolls |
| `choice(list, now, f, id)` | A row of small buttons, one of them on: `{ { "all", "All" }, { "new", "New" } }` |
| `amount(title, most, f, line, from)` | Asks for a number, then runs `f(n)`. With `most` 1 it runs at once |
| `ask(text, yes, f)` | Yes or no, *Cancel* is chosen first |
| `nothing(text)` | A page that is empty |
| `number(v)`, `count(n)`, `rare(name)` | 2 or 2.5, 12k, the color of a rarity |

## Text

`ui.toml` holds styles, icons and [fonts](texts.md#fonts):

```toml
[style.heading]
font = "title"
size = 26            # height of the capitals
spacing = 3
color = [1, 0.95, 0.85, 1]
shadow = 0.8
outline = 0.05       # share of the size
upper = false
line = 1.6           # distance of lines
bold = 0.02          # -0.05 to 0.05, for fonts without a weight
[icon]
flame = "M12 2 C15 8 …"     # SVG path in a square of 24 × 24. Or { d = "…", size = 512 }
[key]
throw = "T"          # what <key:throw> shows if no key is bound to it
```

One key stands above all tables, because it belongs to [`ui:text`](scripting.md) and not to a style: `text_outline`, the dark edge of letters that name no `outline` themselves, as a share of their size, 0 to 0.12. `skald new` writes `text_outline = 0.04`, so white letters can be read in front of snow and a bright sky. In a game without the key there is no edge.

| Key of `[style.<name>]` | Default | Meaning |
|---|---|---|
| `font` | `"text"` | One of the [fonts](texts.md#fonts) |
| `size` | 22 | Height of the capitals in a picture of 1080 lines |
| `color` | `[1, 1, 1, 1]` | Red, green, blue and opacity |
| `spacing` | 0 | Extra distance of the letters |
| `line` | 1.85 | Distance of lines as a multiple of the size |
| `shadow` | 0.6 | |
| `outline` | 0 | Share of the size, at most 0.12 |
| `outline_color` | `[0, 0, 0, 1]` | |
| `upper` | false | Everything in capitals |
| `bold` | 0 | −0.05 to 0.05, for fonts without a weight |

A style only names what differs from `body`. Every game already has `title`, `heading`, `body`, `small`, `caption`, `button`, `speaker`, `subtitle`, `choice` and the words for markup `dim`, `gold`, `red`, `b`, and the icons `quest`, `mark`, `dot`, `circle`, `check`, `cross`, `left`, `right`, `up`, `down`, `arrow`, `star`, `save`, `book`, `skip`, `lock`, `flag`, `bomb`. An entry with the same name replaces single values.

More icons: `heart`, `clock`, `bag`, `coin`, `weight`, `sword`, `shield`, `helm`, `armour`, `glove`, `boots`, `ring`, `hammer`, `flask`, `drop`, `flame`, `skull`, `trophy`, `camera`, `pin`, `plus`, `minus`, `eye`, `bolt`.

| Style | Size | Where |
|---|---|---|
| `title` | 46, capitals | The name of the game, *Level 2* |
| `heading` | 26 | Head of a page |
| `subtitle` | 25 | What people say |
| `talk` | 23 | The same in a talk window |
| `body`, `choice`, `button` | 22 | Text, answers, buttons |
| `small`, `speaker` | 17 | Lists, names of speakers |
| `caption` | 14, capitals | Small words above something |
| `rare_fine`, `rare_rare`, `rare_epic`, `rare_legend` | | Only the color, for `rare` in [`items.toml`](quests.md#belongings) |

To change the size of all text, set `size` of the styles. `[style.body]` is the base of all others, so a `font` or `color` there reaches every style that does not name its own.

`ui.toml` and the folder `ui/` are read again while the game runs, as soon as a file is saved.

In a text, `<gold>word</gold>` or `<gold>word</>` changes the style, `<icon:star>` and `<key:use>` insert signs. `<key:use>` shows the key or button the player has for that action on the device in use. `<<` is a bracket.

`</>` closes the innermost style. Any style of `ui.toml` works as a word in a text, a name that does not exist changes nothing and is not shown. A single `<` stays a sign: `3 < 4`.

## Drawing by hand

`y` is the upper edge here, unlike in `ui:text`. These functions belong into `draw()`, `on_draw` or a `custom` block.

```lua
-- a sign above the well
local well = world:find("well")
function draw()
    ui:panel(well.pos + UP * 2.2, { size = 0.3 })
        ui:box(-160, -40, 320, 80, { fill = { 0, 0, 0, 0.7 }, radius = 8 })
        ui:label(0, -14, "The old well", { style = "heading", align = 0.5 })
    ui:pop()
end
```

| | |
|---|---|
| `ui:label(x, y, text, o)` | `style`, `size`, `max` (width, breaks lines), `align` 0 to 1, `alpha`, `shown`, `color`, `even` (lines of similar length). Returns width and height. Also `valign` 0 to 1, `font`, `spacing`, `line`, `shadow`, `outline`, `bold` instead of those of the style, `first` and `rows` (only these lines) |
| `ui:size(text, o)` | Width, height, lines, letters |
| `ui:rows(text, o)` | A list: how many letters stand in each line |
| `ui:style(name)`, `ui:has_style(name)` | `font`, `size`, `line`, `spacing` and `color` of a style; is there one of this name? |
| `ui:has_icon(name)`, `ui:theme()` | Is there an icon of this name? `{ color, box }` of `ui.toml` |
| `ui.language`, `ui.rtl` | The language of the texts, such as `"de"`, and whether it runs from right to left. Rows and lists turn around by themselves, what you draw by hand does not |
| `ui:image(name, x, y, w, h, o)` | From `ui/*.png` or `.jpg`. `color`, `radius`, `slice` (a number or `{ left, top, right, bottom }`), `uv = { u, v, u2, v2 }`. The picture of a save is `save.picture(slot)` |
| `ui:picture(name)` | Its width and height |
| `ui:video(name, x, y, w, h, o)` | [Plays a film](#films) from `videos/` |
| `ui:icon(name, x, y, size, color, shadow, outline)` | `outline` is a dark edge as a share of the size, at most 0.12 |
| `ui:key(action)` | The word `<key:action>` shows, for signs of your own |
| `ui:plain(text)` | The text without markup |
| `ui:box(x, y, w, h, o)` | `fill`, `radius`, `edge`, `line`, `soft` |
| `ui:line(x, y, x2, y2, thick, color, color2, soft)` | |
| `ui:lines(points, thick, color, o)` | Many lines in one call, for maps, dials and curves: a list of `v3(x, y, 0)` measured once. `x`, `y`, `scale` place it, `closed`, `pairs = true` (every two points are a line of their own), `first` and `last` (only these lines), `soft`. A map of 200 lines drawn one by one costs far more than the drawing itself |
| `ui:shader(name, x, y, w, h, values, o)` | A [shader of the game](shaders.md#the-interface) draws the rectangle. `o`: `color`, `image` |
| `ui:gradient(x, y, w, h, a, b, down)` | |
| `ui:push({ x, y, scale, turn, pivot, alpha })`, `ui:clip(x, y, w, h)`, `ui:pop()` | Applies to everything in between |
| `ui:panel(pos, o)` … `ui:pop()` | A panel in the world with its middle at `pos`: `size` (metres for 100 points), `yaw`, `pitch`, `fixed = true` (same size at every distance), `hide` (how visible it is behind things, 0.15). Without `yaw` it faces the camera. `turn = car.turn` turns it along with a thing, `yaw` and `pitch` then count from its axes. `view = 2` shows it only in the second picture of a [split screen](building-blocks.md#skaldplayers) |

Letters and icons are distance fields: they stay sharp at every size.

## Films

An intro, a scene that was rendered elsewhere, a picture that moves on a wall of the menu: `ui:video` plays a file from `videos/` of the game, with its sound. Convert the film once, for this step only you need [ffmpeg](https://ffmpeg.org):

```sh
skald video intro.mp4        # writes videos/intro.avi and videos/intro.ogg
```

Then draw it in every frame, like a picture. The first call starts it:

```lua
function draw()
    local film = ui:video("intro", 0, 0, ui.width, 1080)
    ui:label(ui.width - 60, 980, "<key:skip> Skip", { size = 26, align = 1 })
    if input:pressed("skip") then film:stop(0.6) end
    if film.ended then world:load("menu") end
end
```

What you draw after it lies on top. `skald recipe video` is this scene.

| `o` | |
|---|---|
| `vol` | 1. The sound also follows the volume in the settings |
| `bus` | `"master"`. With `"music"` it follows the slider for music too, see [buses](sound.md) |
| `paused` | `true` holds picture and sound where they are |
| `fill` | The film keeps its shape and lies in the middle of the rectangle. With `true` it fills it, and what sticks out is cut off |
| `color`, `radius` | As with `ui:image` |

| `film` | |
|---|---|
| `film.ended` | Its last picture has been on the screen. Also `true` after `stop` and for a film that cannot be played |
| `film.playing`, `film.paused` | |
| `film.time`, `film.length` | Seconds |
| `film.failed` | Why it cannot be played, otherwise `nil` |
| `film:stop(fade)` | Ends it. The picture and its memory go at once, the sound fades over these seconds, 0.1 without a number, also into the next scene |

- A film that is missing or broken is no error: a warning is in the log, nothing is drawn, and `film.ended` is `true` at once, so the scene above goes straight to the menu. `skald check` finds such a file, and names in `ui:video("…")` without one.
- A film that is not drawn for a frame is let go. The next call starts it from the beginning.
- It is read from the disk while it runs, and at most 20 pictures are kept in memory. They are decoded on a thread of their own, so the next scene can [load beside it](scripting.md#world). If a picture comes too late it is left out, the sound goes on and the picture follows it.
- `skald film`, bots and everything without a window show exactly the picture that belongs to the time of the game. `film.ended` counts that time as well, so a recording stays valid.
- Without `skald video`: a film is an AVI file with Motion JPEG, and its sound is a file of the same name next to it, in any format of [`sounds/`](sound.md). A film without one is silent. This is the whole line for ffmpeg, the filter keeps the colours right:

```sh
ffmpeg -i intro.mp4 -map 0:v:0 -vf "scale=in_color_matrix=bt709:out_color_matrix=bt601:out_range=pc,format=yuvj420p" -c:v mjpeg -q:v 3 videos/intro.avi -map 0:a:0 -c:a libvorbis -q:a 5 videos/intro.ogg
```

Such a file is larger than an mp4: count with 5 MB per second for 1920 × 1080 at 60 pictures, half of it at 30. `--quality 5`, `--height 720` and `--fps 30` make it smaller. [Why this format](internals/host.md#films).

## Checking

```sh
skald look --reset                 # the view of the player, with the interface
skald press use --frames 6 --after 30
skald press menu_ok --frames 6 --after 30
skald settings access.text_size 150
```

Look at a page in three ways before it is finished: with larger text, in the longest language or with [`language:set("xx")`](texts.md#pseudo-languages), and with a gamepad only.

`skald check` loads `ui.toml`, all icons, the pictures in `ui/` and the fonts, and runs every scene for 3 seconds. A window that only opens on a key is not seen by that. A bot opens it:

```lua
-- bots/stall.luau
local U = require("skald/ui")
local t = 0
return function(dt)
    t += 1
    if t == 10 then return { use = true } end            -- opens the stall
    if t == 40 then return { use = true } end            -- buys
    if t == 60 then
        if store.bread ~= 1 then fail("no bread was bought") end
        U.close()
    end
    if t == 90 then
        if U.busy() then fail("the stall does not close") end
        pass("one bread for two coins")
    end
    return {}
end
```

## When something is wrong

| Message or what one sees | Why, and what to do |
|---|---|
| `ui.toml has no style 'x'. Available: …` | A misspelled style in `U.text` or `ui:label`. In markup such as `<x>` an unknown style is ignored |
| `ui.toml has no icon 'x'. Available: …` | |
| `ui.toml: icon 'x' reaches far outside its square of 24 × 24` | The path was drawn in a larger square: `{ d = "…", size = 512 }` |
| `the folder ui/ has no picture 'x'. Available: …` | Only `.png` and `.jpg` directly in `ui/`, named without the ending |
| `ui.toml has no [box.x]` | `U.themed` with a name that is not there |
| `ui.toml: style 'x' uses an unknown font 'y'` | There is no `[font.y]` |
| `ui:pop() without ui:push, ui:clip or ui:panel` | One `pop` too many, often after an early `return` |
| The window is there, but no key works | `modal = true` is missing |
| The game cannot be controlled any more | A `modal` layer is still open. `U.busy()` tells, `U.close()` closes the uppermost |
| Everything stands still after closing | Something else has set `time.scale` to 0. A layer with `pause` gives back what was there before it opened |
| The choice jumps to the first button | The chosen one is gone or has another place. Give the buttons an `id` |
| A text runs out of its box | It has no width to break at. Give it `w = "grow"`, or `wrap = false` and a smaller `size` |
| Lower-case letters look like small capitals | The game has no font. Put one into [`fonts/`](texts.md#fonts) |

Next: [Screens as files](screens.md), [Texts and languages](texts.md), [Settings, menus and input](settings.md), [Story: facts, quests, belongings](quests.md), [Dialogue](dialogue.md).
