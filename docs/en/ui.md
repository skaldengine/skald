# Interface

`ui:text` and `ui:rect` in [Scripting](scripting.md) draw at a place you calculate. `skald/ui` arranges blocks by itself, moves them, and lets keys and controller choose.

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

| Key of every block | |
|---|---|
| `w`, `h` | Number, `"50%"`, `"grow"` (`"grow2"` = twice the share). Default: as large as the content |
| `pad`, `gap` | Space inside: number, `{ vertical, horizontal }` or `{ left, top, right, bottom }`. Space between children |
| `align`, `justify` | Children across and along: `"start"`, `"center"`, `"end"`, `justify` also `"between"` |
| `fill`, `line`, `edge`, `radius`, `soft` | Background, border and its width, corners, soft edge |
| `fade` | The background runs out towards the end of the row |
| `back`, `slice` | A picture as background, `slice = 24` keeps its corners (nine-slice) |
| `enter = { x, y, scale, time, delay }` | How it appears |
| `alpha`, `turn`, `scale`, `dx`, `dy` | |
| `id` | Keeps choice and movement when the order changes |
| `hidden`, `clip` | |

Buttons also have `focus = { fill, line, color, scale }`, `first = true` (chosen at the beginning), `focused` (runs when it is chosen), `turned = function(by)` for left and right, such as a slider.

## Layers

`U.show(name, build, options)`, `U.hide(name)`, `U.shown(name)`, `U.close()` (the uppermost with keys), `U.busy()`, `U.wait(name)` in `go()`.

| Option | |
|---|---|
| `modal` | Takes all keys: arrows, stick or `up`/`down`/`left`/`right` choose, `use` confirms, `dodge` and `pause` go back |
| `pause` | Stops time |
| `anchor`, `margin`, `x`, `y`, `w` | `"center"`, `"top left"`, `"bottom"` … |
| `dim` | Darkens the picture behind it |
| `order` | Larger is in front |
| `back` | Function for "back", `false` = not possible |

`U.draw(tree, { anchor = … })` draws a tree at once, inside `draw()`. `U.scale` enlarges everything, on top of the player's own `access.text_size`. Layers with `modal = true` can also be used with the mouse. `U.theme.panel` and `U.theme.button` hold the look of all panels and buttons.

`require("skald/motion")`: `spring(key, target, rate)` moves towards a value, `ease(key, secs)` runs from 0 to 1 once.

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

In a text, `<gold>word</gold>` or `<gold>word</>` changes the style, `<icon:star>` and `<key:use>` insert signs. `<key:use>` shows the key or button the player has for that action on the device in use. `<<` is a bracket.

## Drawing by hand

`y` is the upper edge here, unlike in `ui:text`.

| | |
|---|---|
| `ui:label(x, y, text, o)` | `style`, `size`, `max` (width, breaks lines), `align` 0 to 1, `alpha`, `shown`, `color`, `even` (lines of similar length). Returns width and height |
| `ui:size(text, o)` | Width, height, lines, letters |
| `ui:rows(text, o)` | A list: how many letters stand in each line |
| `ui:style(name)`, `ui:has_style(name)` | `font`, `size`, `line`, `spacing` and `color` of a style; is there one of this name? |
| `ui.language`, `ui.rtl` | The language of the texts, such as `"de"`, and whether it runs from right to left. Rows and lists turn around by themselves, what you draw by hand does not |
| `ui:image(name, x, y, w, h, o)` | From `ui/*.png` or `.jpg`. `color`, `radius`, `slice`, `uv = { u, v, u2, v2 }` |
| `ui:picture(name)` | Its width and height |
| `ui:icon(name, x, y, size, color, shadow)` | |
| `ui:key(action)` | The word `<key:action>` shows, for signs of your own |
| `ui:plain(text)` | The text without markup |
| `ui:box(x, y, w, h, o)` | `fill`, `radius`, `edge`, `line`, `soft` |
| `ui:line(x, y, x2, y2, thick, color, color2, soft)` | |
| `ui:lines(points, thick, color, o)` | Many lines in one call, for maps, dials and curves: a list of `v3(x, y, 0)` measured once. `x`, `y`, `scale` place it, `closed`, `pairs = true` (every two points are a line of their own), `first` and `last` (only these lines), `soft`. A map of 200 lines drawn one by one costs far more than the drawing itself |
| `ui:gradient(x, y, w, h, a, b, down)` | |
| `ui:push({ x, y, scale, turn, pivot, alpha })`, `ui:clip(x, y, w, h)`, `ui:pop()` | Applies to everything in between |
| `ui:panel(pos, o)` … `ui:pop()` | A panel in the world with its middle at `pos`: `size` (metres for 100 points), `yaw`, `pitch`, `fixed = true` (same size at every distance), `hide` (how visible it is behind things, 0.15). Without `yaw` it faces the camera. `turn = car.turn` turns it along with a thing, `yaw` and `pitch` then count from its axes. `view = 2` shows it only in the second picture of a [split screen](building-blocks.md#skaldplayers) |

Letters and icons are distance fields: they stay sharp at every size.
