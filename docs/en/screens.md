# Screens as files

A menu, a window or a display that stands still can be a file in `screens/`. It has the blocks, the keys and the layout of [`skald/ui`](ui.md), because the same code arranges it. What has to be computed stays in Luau, and both can be mixed. The file can be written by hand, clicked together in the window [Screens](editor.md#menus-and-displays) of the editor, or changed with [commands](#commands). All three change the same text, and comments stay. [Your first screen](first-screen.md) builds a small one in five steps.

> Screens as files and their editor are in the source of the engine and its nightly builds, no released version has them yet.

![The window Screens: the blocks of the menu The stall as a list, beside it the menu with the button Buy bread for 2 selected, then the text, the function and the size of this button](../media/site/editor-menu.webp)

```toml
# screens/stall.toml
[screen]
modal = true
pause = true
dim = 0.4

[[block]]
name = "stall"
kind = "panel"
w = 460
pad = 30
gap = 14
narrow = { w = "grow", pad = 18 }

[[block]]
name = "stall/title"
kind = "text"
text = "The stall"
style = "heading"

[[block]]
name = "stall/coins"
kind = "text"
text = "Coins: {coins}"

[[block]]
name = "stall/buy"
kind = "button"
text = "Buy bread for 2"
on = "buy"
w = "grow"
first = true
disabled = "{poor}"

[[block]]
name = "stall/leave"
kind = "button"
text = "Leave"
on = "close"
w = "grow"

[preview]
coins = 5
poor = false
```

```lua
local U = require("skald/ui")
U.show("stall", U.screen("stall", {
    values = function() return { coins = store.coins, poor = store.coins < 2 } end,
    buy = function()
        store.coins -= 2
        store.bread += 1
    end,
}))
```

## The file

| Table | |
|---|---|
| `[screen]` | The options of `U.show`. May be missing |
| `[[block]]` | One block. The first one is the outermost, all others stand in it |
| `[preview]` | Sample values, for the editor and for tests. The game never reads them |

`name` is the path of a block: `stall/buy` stands in `stall`, and `stall` has to stand above it in the file. The order in the file is the order on the screen. There is exactly one outermost block, for several corners of the screen take a `stack` with `w = "grow"` and `h = "grow"`. The path is also the `id`, so the choice survives when blocks come and go: `U.focus.set("stall/buy")`.

If there is a `[preview]`, every name in braces has to be in it. That finds misspelled names before the game runs.

A saved file is reloaded while the game runs, like a scene or a script. `skald check` reads every file in `screens/` and looks up the styles, fonts, icons, pictures, boxes, colors and actions it names. It cannot see whether the script has the functions: `U.screen` says that when the screen opens.

### Options of the screen

`modal`, `pause`, `dim`, `anchor`, `margin`, `x`, `y`, `w`, `order`, `time` and `rise` are those of [`U.show`](ui.md#layers). `closed` and `page` name a function of the script. `back` names one too, or is `false`: then the key for back does nothing. `narrow` is the width below which the [values for small screens](#small-screens-and-large-text) count, 1080 if it is missing.

## Blocks

| `kind` | | It needs |
|---|---|---|
| `column`, `row`, `stack` | Children below, beside, on top of each other | |
| `grid` | Columns of equal width | |
| `scroll` | A column with more in it than there is room for, so give it an `h`. Follows the chosen button | |
| `list` | Repeats the one block in it for every entry of a list | `each` |
| `panel` | A column with the look of `[box.panel]` | |
| `button` | Has a `text`, children, or both, and runs `on` | |
| `text` | Words | `text` |
| `hint` | The key of an action and a word | `action`, `text` |
| `icon` | A sign from `ui.toml` | `icon` |
| `image` | A picture from `ui/` | `image` |
| `rule` | A thin line | |
| `bar` | A bar, full at 1 | `value` |
| `space` | An empty place | |
| `fill` | Takes the rest of a row or a column | |
| `custom` | Drawn by a function of the script | `draw` |
| `slot` | Blocks that a function of the script returns | `make` |

Only `column`, `row`, `stack`, `grid`, `scroll`, `list`, `panel` and `button` hold other blocks.

| Key | On | |
|---|---|---|
| `w`, `h` | all | A number, `"50%"`, `"grow"`, `"grow2"`. As large as the content without it |
| `min_w`, `min_h`, `max_w`, `max_h` | boxes, `max_w` also texts | Limits |
| `pad`, `gap`, `align`, `justify`, `clip` | boxes | Space inside: a number, `[vertical, horizontal]` or `[left, top, right, bottom]`. Space between children, where they stand across and along, cut off what sticks out |
| `at`, `valign`, `left`, `top` | all | The place of one block in its parent, as in [Interface](ui.md#blocks) |
| `ltr` | all | True: not mirrored in languages that run from right to left |
| `box` | all but texts, hints and bars | The look of a `[box.<name>]` of `ui.toml`: `box = "card"`. The keys of the block itself win |
| `fill`, `line`, `edge`, `radius`, `soft`, `fade` | the same | Background, border, its width, corners, soft edge, runs out to the side |
| `back`, `slice`, `tint` | the same | A picture as background |
| `color` | all | Text and signs in it. For a `bar` its full part, for a `rule` the line |
| `alpha`, `turn`, `scale`, `dx`, `dy` | all | Change the drawing, not the room |
| `enter` | all | `{ x, y, scale, time, delay }`: how it appears. `x`, `y`, `scale`, `time`, `delay` as in [Interface](ui.md#blocks) |
| `hidden` | all | Keeps its room and draws nothing |
| `when` | all | False: the block is not there and takes no room |
| `narrow` | all | [Other values for small screens](#small-screens-and-large-text) |
| `text`, `key` | texts, hints, buttons | Words, and their name in `texts/` if it is not to be the path |
| `style`, `font`, `size`, `spacing`, `line_height`, `shadow`, `bold`, `even`, `tight`, `shown`, `wrap` | texts, hints | As in [Interface](ui.md#text). A button has only `style` |
| `cols` | `grid`, `list` | Columns, 2 |
| `flow` | `list` | `"column"`, `"row"` or `"grid"` |
| `quiet`, `follow` | `scroll` | No bar at the edge; `"end"` stays at the bottom |
| `thick`, `tall` | `rule` | Thickness, upright |
| `size` | `icon` | 24 |
| `uv` | `image` | The part that is shown, `[0, 0, 1, 1]` |

A color is four numbers, or the name of a `[color]` in `ui.toml`: `"accent"`, `"accent 0.5"` with half the opacity. Names are better: whoever changes `ui.toml` changes all screens.

## Values

`{coins}` is a name from `values`. The function runs in every frame, so the screen always shows the present state. `values` can also be a table that never changes. If the function returns nil, nothing is drawn.

- In a `text` names stand between words. Everything a [translation](texts.md) can do works here too: `{coins, number}`, `{n, plural, one {# apple} other {# apples}}`. `{{` is a bracket.
- Any other key takes one name and nothing beside it: `disabled = "{poor}"`, `value = "{health}"`, `color = "{tone}"`, `w = "{wide}"`. Only the name of a picture, an icon, a style and the like may be put together: `icon = "{weapon}"`, `image = "face_{who}"`.
- There is no calculation. `"{coins < 2}"` is an error, `poor = store.coins < 2` in `values` is the way.

Keys that run something hold the name of a function, without braces.

| Key | Runs | It gets |
|---|---|---|
| `on` | on confirm | |
| `more`, `other` | on `menu_more`, `menu_reset` | |
| `focused` | when the block is chosen | |
| `turned` | on left and right | −1 or 1 |
| `draw` | in every frame, for `custom` | `x, y, w, h` |
| `make` | in every frame, for `slot` | |
| `closed`, `page`, `back` in `[screen]` | as in `U.show` | `page`: −1 or 1 |

In a list the entry and its number follow after these. `on = "close"` closes the screen, unless the script has a `close` of its own. `U.screen` reports a name the script does not have at once, not only when somebody presses the button.

## Lists

`each` names a list in `values`. The one block in the list is made for every entry, and in it the names of the entry count first, then those around it. `{index}` is the number of the entry, `{item}` the entry itself if it is a plain word or number.

```toml
# screens/chest.toml
[screen]
modal = true

[[block]]
name = "chest"
kind = "panel"
w = 700

[[block]]
name = "chest/things"
kind = "scroll"
w = "grow"
h = 400

[[block]]
name = "chest/things/all"
kind = "list"
each = "things"
gap = 8
w = "grow"

[[block]]
name = "chest/things/all/thing"
kind = "button"
on = "take"
stay = true
w = "grow"

[[block]]
name = "chest/things/all/thing/title"
kind = "text"
text = "{title}"
w = "grow"

[[preview.things]]
id = "rope"
title = "Rope"

[[preview.things]]
id = "lamp"
title = "Oil lamp"
```

`take = function(item, index) … end` gets the entry. If the entries have an `id`, the choice stays with the entry when the list changes: the row is called `chest/things/all/thing:rope`. Without `id` its number stands there.

## Keys and gamepad

A screen with `modal = true` takes the keys, as [every layer](ui.md#layers). Whatever has `on` can be chosen. Arrow keys, stick and mouse go to the nearest block in that direction, so the order of the choice comes from the places on the screen and is right on a phone too, where they are others. Four keys change it:

| Key | |
|---|---|
| `first` | Chosen at the beginning, otherwise the first one in the file |
| `stay` | If it vanishes, the nearest one is chosen |
| `disabled` | Cannot be chosen |
| `focus` | `{ fill, line, color, scale }`: its look while it is chosen |

A `hint` shows the key or button that the player has for an `action` on the device in use.

## Languages

Every `text` is translated, and `skald text export` collects them. Its key in `texts/<language>.toml` is made of file and path: `screen.stall.stall.buy`. Two blocks with the same words share a translation if both have `key = "menu.back"`. A text that is only a name, such as `"{title}"`, is not looked up: translate it where it comes from.

Rows and lists turn around in languages that run from right to left. `ltr = true` prevents that.

## Small screens and large text

All sizes are for a height of 1080. A monitor is then 1920 wide, a phone in the hand 486, and larger text (`access.text_size`) makes it narrower still. If there is less room than `narrow` in `[screen]`, 1080 without it, the `narrow` values of the blocks replace their own:

```toml
[[block]]
name = "chest/foot"
kind = "row"
gap = 28
narrow = { kind = "column", gap = 8 }
```

A box can become another box. `name`, `text`, `key` and `each` stay as they are: for other words take two blocks with `when`.

## The layout without a window

`skald_screen::arrange` computes where every block of a file stands, for any size of the screen, without a graphics card. It runs the Luau modules of `skald/ui`, not a copy of them. The size of a text, of a picture and of a style is asked from outside. The answer knows what does not fit: a block outside of the screen, one that sticks out of its parent, a text without enough room.

`skald_screen::change` changes a value of a block, of the screen or of `[preview]`, adds, removes, renames, copies and moves blocks in the text of a file. Comments and everything else stay as they were.

## Commands

The commands for [objects](cli.md#skald-object-component-prefab-data-edit-git-editor) also work on the blocks of a screen, with `--in` and the name of the file. The path of a block is its address, `/` means `[screen]`.

```sh
skald screen new pause                                   # a panel with a title
skald screen list
skald object list --in pause
skald object add kind=button --parent pause --name go text="Go on" --in pause
skald object set pause/go w=300 on=close --in pause
skald object set / dim=0.4 preview.coins=5 --in pause    # options of the screen, sample values
skald object move pause/go --before pause/title --in pause
skald object copy pause/go --in pause
skald object unset pause/go w --in pause
skald object delete pause/go_2 --in pause
skald edit undo                                          # while the editor or skald dev runs
```

`list`, `get`, `add`, `set`, `unset`, `rename`, `move`, `copy` and `delete` take `--in`. `kind` decides what `add` makes, it starts with values one can see. `--dry` only says what would change. If a script names a block that is renamed or moved, `warnings` lists the lines: the script stays as it is. `skald screen new shop --like stall` copies a screen of the game, `--like menu`, `pause`, `health` and `dialogue` begin with a ready one. `skald screen script stall` prints the lines that open a screen, with a place for each of its functions.

The first sample value brings the others along: `[preview]` has to name them all, so each gets something of its kind. Agents have the same as the tools `object`, with `in`, and `screen`.

## What a file cannot do

| | Why, and what instead |
|---|---|
| Calculate, compare, format a number | Logic belongs in the script: put the result into `values` |
| Name the neighbours of a button | The choice follows the places on the screen. A fixed list would be wrong as soon as a block is hidden or stands elsewhere |
| `id` | The path is the id |
| Draw by hand, stand in the world (`ui:panel`), animate with `skald/motion` | A `custom` block runs your function, `enter` and `focus` move by themselves |
| The [finished pieces](ui.md#finished-pieces) as kinds | They are functions with lists of their own. A `slot` holds them: `make = function() return P.tile(…) end` |
| Hold another file | A `slot` can return the tree of another screen |
| Several layers | One file is one layer. `U.show` opens a second one |
| `U.scale`, `U.theme` | They count for the whole game, not for one screen. Colors and boxes stand in `ui.toml` |
| The [loading screen](ui.md#the-loading-screen) | It stands there before scripts run. `[loading]` in `ui.toml` |
| Keep away from the notch of a phone | The engine does not know where it is. `margin` keeps a distance on all sides |
| Other values for very wide screens | `max_w` and `anchor` are enough so far |

## When something is wrong

Every mistake is one sentence with file and line, and all mistakes of a file come at once.

| Message | What to do |
|---|---|
| `'a/b' belongs into 'a', and there is no block of this name above it` | Write the parent first, or correct the path |
| `'c' stands beside 'a', and a screen has one outermost block, such as a stack` | Put both into one |
| `'a/b' is a text, and 'pad' belongs to …` | The key exists, but not for this kind |
| `'a/b' takes 'coin' from values, and [preview] has only coins` | Correct the name, or add it to `[preview]` |
| `screens/stall.toml calls 'buy', but U.screen("stall", …) has no function of this name` | Add it to the table in the script |
| `ui.toml has no color 'pink'` | A name from `[color]`, or four numbers |
| `screens/stall.toml is a screen, its values are not set one by one here` | `skald object set … --in stall`, or `Project::change_screen` in a program |

Next: [Interface](ui.md), [Texts and languages](texts.md).
