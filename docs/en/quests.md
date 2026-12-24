# Story: facts, quests, belongings

A story game has to remember what is true, what the player has to do, and what they carry. This page has a file for each of these: `facts.toml`, `quests/<id>.toml`, `items.toml`, and beside them files for shops, crafting, experience, hints, achievements and maps. You write what there is, the engine watches the conditions, saves the state and draws the pages.

All of it is one state in `store`: saves contain it, conditions everywhere read it, and `skald story` shows it.

Use these files for a story, a role-playing game, an adventure. A game that counts one number, such as laps or points, needs only `store.points` or [`skald/score`](building-blocks.md#skaldscore). What people say is in [Dialogue](dialogue.md).

```sh
skald story                    # facts, quests, bag, codex, running conversation
skald story --filter ketil
skald eval "facts.beacon.lit = true"
```

## The smallest quest

Two small files and a few lines in the script of a scene:

```toml
# facts.toml
[gate]
open = false
```

```toml
# quests/gate.toml
title = "The gate"
text = "Someone has to open it."
start = "true"
[[step]]
id = "open"
text = "Open the gate"
done = "gate.open"
```

```lua
-- scripts/start.luau
require("skald/hud")
function tick(dt)
    if input:pressed("use") then facts.gate.open = true end
end
```

The game shows *New quest: The gate* in the middle and the step in the upper left corner. Press E, and *Quest complete* appears. Nothing in the script speaks of the quest: it changes a fact, and the quest reads it. All files on this page work together in this way.

`skald/hud` loads the quests with it. A game without it calls `require("skald/quests")`, otherwise nobody watches the conditions.

## Facts

`facts.toml` declares what can be true, with the value it has at the beginning. A name that is not in there is an error, so a typing mistake cannot stay unnoticed.

```toml
[beacon]
lit = false
[ketil]
trust = { value = 0, min = -2, max = 2, note = "Below 0 he keeps things to himself" }
```

```lua
facts.beacon.lit = true
if facts.ketil.trust > 0 then … end
on("fact", function(e) print(e.name, e.old, e.value) end)
```

Conditions in text files write `beacon.lit and ketil.trust > 0`.

A fact is true or false, a number or a text, and stays what it is in the file: a text in a number is an error.

| Key of a fact written as a table | Default | Meaning |
|---|---|---|
| `value` | required | The value at the beginning |
| `min`, `max` | – | Limits of a number. A value beyond them is set to the limit, without an error |
| `note` | – | What it means, for whoever reads the file |

| In scripts | |
|---|---|
| `facts.beacon.lit` | Read and write. `= nil` puts the first value back |
| `facts()` | A table with all facts and their present values |
| `facts:has("beacon.lit")` | Is there a fact of this name? |

Only facts that differ from their first value are kept, in `store.facts["beacon.lit"]`. Setting a fact to the value it already has does nothing and fires no event.

A fact, or `store`? What conversations, quests or texts ask for is a fact. What only one script needs, such as how often a lamp was lit, is a value in `store`.

## Quests

One file per quest, `quests/<id>.toml`:

```toml
title = "The beacon"
text = "The fire on the rock has been dark for two nights."     # in the journal
after = "It burns again."                                       # once it is done
main = true
start = "seen('camp/meet')"     # begins by itself. Without it: begin("beacon")
reward = "give('salt', 2)"

[[step]]
id = "wood"
text = "Pick up dry wood"
count = "count('wood')"         # shows 1 / 3 and is done at 3
of = 3
mark = ["bundle0", "bundle1"]   # entities or [x, y, z] for compass and markers
hint = "One lies behind the cart."
hint_after = 60
[[step]]
id = "light"
text = "Light the beacon"
done = "beacon.lit"
run = "take('wood', 3)"         # when the step is done
```

| Key of `quests/<id>.toml` | Default | Meaning |
|---|---|---|
| `title` | required | |
| `text` | `""` | In the journal |
| `after` | `""` | In the journal once it is done |
| `main` | false | Belongs to the main story and stands on top |
| `order` | 0 | Place in the list, small numbers first |
| `start` | – | Condition: it begins by itself. Without it a script or a conversation calls `begin("beacon")` |
| `fail` | – | Condition: it has failed |
| `reward` | – | What runs once it is done |

All conditions and lines are Luau with the words listed under [Conditions](dialogue.md#conditions).

| Key of `[[step]]` | Default | Meaning |
|---|---|---|
| `id` | required | Name of the step for scripts and conditions |
| `text` | required | What there is to do |
| `done` | – | Condition. Without `done` and `count` a script reports it: `quests.finish_step("beacon", "light")` |
| `count` | – | Expression that counts. The step is done at `of`. |
| `of` | – | How many it takes |
| `mark` | – | An entity, `[x, y, z]` or a list of them, for compass and markers |
| `note` | `""` | Added to the journal once it is done |
| `hint` | `""` | Help for those who do not get on |
| `hint_after` | – | Seconds until the hint appears |
| `together` | false | Begins together with the step before. The next one begins when all of them are done. |
| `optional` | false | The quest can end without it |
| `run` | – | What runs when the step is done |
| `next` | – | Another next step: an id, `end` for the end of the quest, or an expression that returns one of them |

`require("skald/quests")`: `begin`, `finish`, `fail`, `finish_step`, `state(id, step)` → `"none"`, `"active"`, `"done"`, `"failed"`, `follow(id)`, `followed`, `journal()`, `targets()`. Events: `quest` and `quest_step` with `id`, `step`, `text`, `state`.

In conditions: `quest(id)`, `step(id, s)`, `done(id, s)`, `begin(id)`, `fail_quest(id)`.

### How a quest runs

- When it begins, its first step is open, and every step after it with `together = true`. When all steps of such a group are done that are not `optional`, the next one opens. After the last one the quest is done.
- Conditions are looked at in the tick after a fact or an item has changed. Otherwise one quest is looked at per tick, so a condition that asks for something else, such as another quest, is noticed a moment later.
- A step with `count` and without `of` never ends by itself: `quests.finish_step` ends it.
- A quest begins once. `begin` returns false if it is running, done or failed.
- `finish(id)` ends it whatever steps are open, and begins it first if it has not begun. `finish_step` returns false if the quest is not running or the step is already done.
- The first quest that begins is *followed*: its steps stand in the corner, and its marks are on the compass. When it ends, another running one takes its place. The player chooses in the journal, a script with `follow(id)`.
- `mark` may name entities that are hidden or gone: only those that are there and visible get a marker. A list of three bundles loses its markers one by one as they are picked up.
- `text` of a step may contain facts: `text = "Ketil waits for {beacon.wood} bundles"`.

| Function of `skald/quests` | |
|---|---|
| `begin(id)`, `finish(id)`, `fail(id)` | As above. `fail` does something only while the quest is running |
| `finish_step(id, step)` | For a step without `done` and `count` |
| `state(id)`, `state(id, step)` | `"none"`, `"active"`, `"done"`, `"failed"`. A step is never failed |
| `steps(id)` | The open steps: `id`, `text`, `count`, `of`, `optional`, `hint` (only once it is time), `mark` |
| `count(id, step)` | The number and `of`, nil for a step without `count` |
| `title(id)`, `text(id, step)` | In the language of the player |
| `journal()` | All that have begun, running ones first, `main` on top: `id`, `title`, `state`, `main`, `order`, `notes`, `steps` |
| `follow(id)`, `followed` | |
| `targets(id)` | `{ pos, step, optional }` for every mark of the open steps. Without `id` those of the followed quest |

`next` makes branches. This quest ends in two ways:

```toml
# quests/letter.toml
title = "A letter for the abbot"
[[step]]
id = "ask"
text = "Bring the letter to the abbot, or read it"
done = "letter.read or letter.given"
next = "if letter.read then 'hide' else 'end'"
[[step]]
id = "hide"
text = "Seal the letter again"
done = "letter.sealed"
```

### What a script does with it

The quest itself changes nothing in the world. Listen to its events:

```lua
on("quest_step", function(e)
    if e.id == "beacon" and e.step == "light" and e.state == "done" then world:find("beacon").power = 40 end
end)
on("quest", function(e)
    if e.state == "done" then audio:play("bell") end
end)
```

After loading a save the events do not come again. Entities keep what a script changed on them, so the fire still burns, see [Saving](saving.md#what-is-in-a-save).

## Belongings

```toml
# items.toml
[wood]
name = "Dry wood"
text = "Split pine, tied with bast."
icon = "wood"         # from ui.toml. picture = a picture from ui/
kind = "supplies"
stack = 3
[coat]
name = "Coat"
slot = "body"         # can be worn
stats = { warmth = 2 }
[bread]
name = "Bread"
use = "hunger -= 1"
used = true           # using it uses it up
```

`require("skald/bag")`: `give(id, n)` returns how many fitted, `take(id, n)` all or nothing, `has`, `count`, `use`, `wear`, `worn(slot)`, `stat("warmth")` over everything worn, `list(kind)`. Events `item`, `item_used`, `worn`. In conditions: `has`, `count`, `give`, `take`, `worn`.

A thing in the scene that is picked up needs no script, the part [`pickup`](building-blocks.md#pickup) puts it into the bag:

```toml
[[entity]]
name = "bundle0"
model = "slab"
pos = [4, 0.3, -6]
parts.pickup = { item = "wood" }
```

| Key of `items.toml` | Default | Meaning |
|---|---|---|
| `name` | `""` | |
| `text` | `""` | What it is |
| `icon` | – | From `ui.toml` |
| `picture` | – | From `ui/`, instead of an icon |
| `kind` | `"things"` | Group in the bag |
| `stack` | 99 | So many of them fit |
| `slot` | – | Where it is worn. Without it, it is not worn. |
| `stats` | `{}` | What changes while it is worn |
| `use` | – | What runs when it is used |
| `used` | false | Using it uses it up |
| `key` | false | Cannot be thrown away, sold or put into a chest |
| `weight` | 0 | Of one of them. Counts only if `bag.toml` or a chest has a `weight` |
| `value` | 0 | What one is worth, for [shops](#shops) |
| `rare` | – | `"fine"`, `"rare"`, `"epic"`, `"legend"`: the color of its name and tile. More with `[style.rare_<name>]` in [ui.toml](ui.md#text) |

The names of groups, places and values on the pages can be written out in [`texts/`](texts.md): `ui.kind_supplies`, `ui.slot_body`, `ui.stat_warmth`. Without that the word from the file stands there.

### Functions of `skald/bag`

| | |
|---|---|
| `give(id, n)` | Returns how many fitted and, if not all did, why: `"stack"`, `"places"`, `"weight"` |
| `take(id, n)` | True, or false and nothing is taken |
| `has(id, n)`, `count(id)` | |
| `use(id)` | Runs `use` of the item, or puts it on or off if it has a `slot`. False if it can do neither |
| `wear(id)` | Puts it on. The second time takes it off |
| `worn(slot)` | The id of what is worn there, or nil |
| `drop(id, n)` | Throws it away, with the event `dropped`: your script puts something on the ground if it wants. Nothing for `key` items |
| `droppable` | False. Set to true, the page of the bag offers *Drop* |
| `stat(name)` | Sum of this value over everything worn |
| `list(kind)` | Sorted by group and name: `id`, `name`, `count`, `kind`, `worn`, `icon`, `picture`, `rare` |
| `room(id)` | How many more fit, and what holds them back |
| `fits({ wood = 2 }, { coin = 5 })` | Would the first fit once the second is out? |
| `weight()`, `limit()` | What is carried, and what can be. 0 = no limit |
| `slots()` | The places for things to wear |
| `item(id)`, `name(id)`, `text(id)` | The entry of `items.toml`, and name and text in the language of the player |
| `mine` | The bag of the player |
| `of(name)` | Another bag, such as a chest: `bag.of("cellar"):give("wood", 4)` |
| `mine:move(bag.of("cellar"), "wood", 2)` | From one into the other, as many as fit. Returns how many |

What worn things change is up to your script. The engine adds up, you use the sum:

```lua
local bag = require("skald/bag")
local function warmth() return 1 + bag.stat("warmth") end
```

One value has a meaning of its own: `carry` raises the weight a player can carry.

| Event | Values |
|---|---|
| `item` | `id`, `count` (now), `change`. Only the bag of the player |
| `bag` | `bag`, `id`, `count`, `change`. Every other bag |
| `item_used` | `id`, `bag` |
| `worn` | `id`, `slot`, `on`, `bag` |
| `dropped` | `id`, `count`, `bag` |

### What one can carry: `bag.toml`

Without this file everybody carries as much as the `stack` of each item allows, and begins with nothing.

```toml
# bag.toml
weight = 40
places = 24
money = "coin"
slots = ["hand", "body"]
[items]                         # what a new game begins with
coin = 3
bread = 1
[box.cellar]
title = "Old chest"
items = { wood = 6, coat = 1 }
when = "has('cellar_key')"
shut = "It needs a key."
```

| Key of `bag.toml` | Default | Meaning |
|---|---|---|
| `weight` | 0 | The most one can carry, in the unit of `weight` in `items.toml`. 0 = no limit |
| `places` | 0 | So many different things, 0 = no limit |
| `money` | – | The item one pays with. It has no limit and takes no place |
| `slots` | `[]` | Places for things to wear, in the order of the page. Empty: every `slot` in `items.toml` |
| `[items]` | – | What a new game begins with |

| Key of `[box.<name>]` | Default | Meaning |
|---|---|---|
| `title` | `"Chest"` | Heading of the page |
| `weight`, `places` | 0 | Limits of the chest. `stack` does not count in a chest |
| `items` | `{}` | What is in it at the beginning |
| `when` | – | Condition for opening it |
| `shut` | `"Locked"` | What appears if `when` is not true |

A chest is a thing in the scene with the part `offer`. The part brings the key prompt with it:

```toml
[[entity]]
name = "chest"
model = "slab"
pos = [2, 0.4, -5]
parts.offer = { box = "cellar" }
```

| Key of the part `offer` | Default | Meaning |
|---|---|---|
| `box`, `shop`, `craft` | – | One of them: a chest of `bag.toml`, a shop, a workshop |
| `text` | `"Open"`, `"Trade"` or `"Craft"` | The word beside the key |
| `reach` | 1.9 | Metres |

The page shows the chest on the left and the bag on the right. Confirming moves all of a thing, `menu_more` (F) asks how many, `menu_reset` (R) takes everything out. From a script `require("skald/bag/chest").open("cellar")` opens it, with the event `box` and its `id`.

### Quick selection

`skald/quick` is a ring of eight things: hold a key, time slows down, point, let go. It uses or puts on what is chosen.

```toml
# input.toml
[[action]]
name = "quick"
label = "Quick selection"
keys = ["KeyC"]
```

```lua
local quick = require("skald/quick")
quick.start("quick")        -- the name of the action
quick.slow = 0.15           -- speed of time while it is open
quick.put(1, "bread")       -- place 1 is at the top, then clockwise
```

The player fills it on the page of the bag with `menu_reset`. Free places take what is there. `slots` is the number of places (8), `radius` the size (210). `has(id)`, `list()`, event `quick` with `id`.

## Shops

One file per merchant. What one pays with is `money` in `bag.toml`.

```toml
# shops/mara.toml
title = "Mara's stall"
text = "Everything here has had an owner before."
buys = 0.5
kinds = ["supplies"]
purse = 60
restock = 1800
[[stock]]
item = "bread"
[[stock]]
item = "coat"
count = 1
price = 18
when = "ketil.trust > 0"
```

| Key of `shops/<id>.toml` | Default | Meaning |
|---|---|---|
| `title`, `text` | `""` | Head of the page |
| `picture` | – | From `ui/` |
| `money` | that of `bag.toml` | The item one pays with here |
| `sells` | 1.0 | Price as a multiple of `value` in `items.toml`, rounded up, at least 1 |
| `buys` | 0.4 | What the merchant pays, as a multiple of `value`, rounded down and never more than the price. 0 = buys nothing |
| `kinds` | `[]` | Groups of items the merchant buys. Empty = all |
| `purse` | – | How much money the merchant has. It grows and shrinks with trade. Without it: endless |
| `restock` | 0 | Played seconds until stock and purse are as at the beginning, 0 = never |

| Key of `[[stock]]` | Default | Meaning |
|---|---|---|
| `item` | required | From `items.toml` |
| `count` | – | How many there are. Without it: endless |
| `price` | – | Instead of `sells` × `value` |
| `when` | – | Offered only while this is true |

`parts.offer = { shop = "mara" }` on a person or a stall opens it. A script can do it at the end of a conversation:

```lua
local shop = require("skald/shop")
on("talk_end", function(e)
    if e.talk == "mara" then shop.open("mara") end
end)
```

| Function of `skald/shop` | |
|---|---|
| `open(id)` | The page |
| `buy(id, item, n)`, `sell(id, item, n)` | Without the page. True, or false and a word: `"money"`, `"gone"`, `"kind"`, `"needs"`, `"purse"`, `"stack"`, `"places"`, `"weight"` |
| `price(id, item)`, `pays(id, item)` | What one costs, and what the merchant gives for one, nil if they do not want it |
| `stock(id)` | What is offered now. What the player has sold is in it and can be bought back |

Event `traded` with `shop`, `item`, `count` (negative when the player sold) and `money`.

## Crafting

```toml
# recipes.toml
[torch]
needs = { wood = 1, resin = 1 }
secs = 1.5
[lamp]
needs = { iron = 2, glass = 1 }
tools = ["hammer"]
at = "forge"
secret = true
```

| Key of `recipes.toml` | Default | Meaning |
|---|---|---|
| `needs` | `{}` | What it uses up |
| `gives` | one of the item named like the recipe | What comes out: `gives = { nail = 10 }` |
| `tools` | `[]` | Have to be there and stay |
| `at` | – | The workshop it needs. Without it: everywhere |
| `group` | `""` | Heading on the page |
| `secs` | 0 | How long a bar fills on the page before the thing is there. `craft.make` does not wait |
| `when` | – | Condition |
| `locked` | `"Not possible yet"` | What appears while `when` is not true |
| `secret` | false | Not on the page before it was learned |
| `order` | 0 | Small numbers first |
| `run` | – | What runs when it is made |

`parts.offer = { craft = "forge" }` turns a thing into the workshop `forge`. Recipes without `at` are also a page of the journal.

`require("skald/craft")`: `make(id, n)` → true, or false and why, `can(id, n, at)`, `most(id)` how often it would work (at most 99), `list(at)`, `learn(id)`, `knows(id)`. In conversations `~ recipe("lamp")` teaches one. Events: `crafted` with `id`, `count`, `item`, and `recipe` with `id`, `item`. The reasons are `"at"`, `"when"`, `"tools"`, `"needs"`, `"stack"`, `"places"`, `"weight"`.

## Experience and levels

```toml
# experience.toml
first = 100         # what level 2 costs
grow = 1.25         # every further one costs this many times more
most = 30
points = 1          # points for skills with every level
[[gift]]
level = 5
text = "You can climb higher"
run = "hero.climbs = true"
```

| Key of `experience.toml` | Default | Meaning |
|---|---|---|
| `first` | 100 | Experience from level 1 to 2 |
| `grow` | 1.25 | Factor from level to level. From level n to n + 1 it takes `first` × `grow`^(n − 1), rounded |
| `most` | 50 | The highest level |
| `points` | 1 | Points for [skills](#codex-and-skills) with every level |
| `[[gift]]` | – | `level`, `text` for the display, `run` |

```lua
local level = require("skald/level")
level.gain(40)
print(level.now())      -- 1
print(level.xp())       -- 40   100: what is there, and what the next level takes
```

A bar appears at the bottom for four seconds, and *Level 2* with the text of the gift when a level is reached. `level.shown = true` keeps the bar, `level.loud = false` hides both for a display of your own. `share()` is the way to the next level from 0 to 1, `cost(n)` what the step from level n takes. Events: `xp` with `change` and `level`, `level` with `level` and `text`. In conditions and lines: `level() >= 3`, `xp(20)`, for example `reward = "xp(50)"` in a quest.

## Codex and skills

| Key of `codex/<id>.toml` | Default | Meaning |
|---|---|---|
| `title` | `""` | |
| `text` | `""` | |
| `group` | `""` | Heading it stands under |
| `picture` | – | From `ui/` |
| `order` | 0 | Place in its group, small numbers first |
| `unlock` | – | Condition that discovers the entry |

`learn("runa")` discovers an entry by hand, `knows("runa")` asks.

```toml
# codex/runa.toml
title = "Runa"
group = "People"
text = "She keeps the ferry, and has not crossed the river herself for eleven years."
unlock = "seen('ferry/meet')"
```

`require("skald/codex")` has `learn(id)`, `knows(id)`, `read(id)` (takes the sign for "new" away) and `list()`. Event `codex` with `id` and `title`. Conditions in `unlock` are looked at when a fact, an item or a quest changes or a conversation ends, and only once the module is loaded. The journal loads it when its page is opened. A game that wants to show *Codex: Runa* at the moment of discovery loads it itself with `require("skald/codex")`.

| Key of `skills.toml` | Default | Meaning |
|---|---|---|
| `name` | `""` | |
| `text` | `""` | |
| `icon` | – | From `ui.toml` |
| `group` | `""` | |
| `cost` | 0 | Points per level |
| `levels` | 1 | So many levels it has |
| `needs` | `[]` | Skills that have to be learned before (texts) |
| `stats` | `{}` | What each level changes |
| `from` | 0 | From this [level](#experience-and-levels) of the player on |

```toml
# skills.toml
[climbing]
name = "Climbing"
text = "Longer reach on rock."
icon = "up"
group = "Body"
cost = 1
levels = 3
stats = { reach = 0.2 }
[dive]
name = "Diving"
cost = 2
needs = ["climbing"]
from = 4
```

`require("skald/skills")`: `points(add)`, `can(id)`, `learn(id)`, `level(id)`, `stat(name)`, `list()`.

`can` and `learn` return true, or false and why: `"points"`, `"skill"` (one of `needs` is missing), `"level"`, `"full"`. `stat("reach")` is the sum over all learned levels, here 0.4 with two levels of climbing. `reset()` forgets all skills and gives the points back. Events: `skill` with `id` and `level`, `skill_points` with `points` and `change`. The journal draws the skills of a group as a tree, with lines to what each one needs.

## Hints

Hints teach the player how to play. Each appears when it is needed, goes as soon as the player has done what it says, and does not come back, not even in a new game.

```toml
# hints.toml
[jump]
title = "Jumping"
text = "<key:jump> takes you over low walls."
icon = "up"
when = "visits('camp/meet') > 0"
after = 2
action = "jump"
```

| Key of `hints.toml` | Default | Meaning |
|---|---|---|
| `text` | required | May contain facts, icons and keys |
| `title` | `""` | |
| `icon` | – | From `ui.toml` |
| `when` | – | Condition that brings it up. Without it a script does: `hints.show("jump")` |
| `after` | 0 | Seconds `when` has to be true before |
| `action` | – | Pressing this [action](settings.md#keys-inputtoml) shows that it was understood |
| `times` | 1 | How often. A bar shows how many of them are done |
| `done` | – | Condition that shows it instead |
| `secs` | 8 if there is neither `action` nor `done` | Goes after so many seconds |
| `order` | 0 | Small numbers first |
| `again` | false | Comes back in a new game |

```lua
local hints = require("skald/hints")    -- without this line none appears
hints.corner = "left"                   -- also "bottom right", "top" …
```

| `skald/hints` | |
|---|---|
| `show(id)`, `done(id)` | Bring one up, or say that it was understood |
| `known(id)`, `shown()` | Was it understood, and the id of the one on the screen or nil |
| `forget()` | All from the beginning, for an entry in the menu |
| `on` | True. False shows none |
| `corner`, `w`, `margin` | `"left"`, 400 wide, 56 from the edge |

One appears at a time, and none during conversations, cutscenes and menus. If `done` is already true when a hint would come, it counts as understood and does not appear. Event `hint` with `id` and `done`.

For a word beside a key that is there only while the player stands somewhere, use `hud.hint`, see [Display](#display).

## Achievements

```toml
# feats.toml
[friend]
name = "A friend"
text = "Win Ketil's trust."
when = "ketil.trust >= 2"
[lumberjack]
name = "Lumberjack"
text = "Collect 50 bundles of wood."
icon = "flag"
count = "hero.wood"         # a fact that a script counts up
of = 50
secret = true
```

| Key of `feats.toml` | Default | Meaning |
|---|---|---|
| `name` | required | |
| `text` | `""` | What to do for it |
| `icon` | `"trophy"` | From `ui.toml` |
| `when` | – | Condition |
| `count`, `of` | – | A number and how much it takes. Both or none |
| `secret` | false | Name and text stay hidden until it is reached |
| `order` | 0 | Small numbers first |
| `run` | – | What runs when it is reached |

```lua
local feats = require("skald/feats")    -- without this line no condition is looked at
feats.sound = "bell"
feats.give("friend")                    -- by hand, for one without `when`
```

`has(id)`, `count(id)`, `list()`, `total()` → reached, all, `forget()` for trying out. `corner` (`"bottom right"`) and `margin` (48) place the message, it stands for five seconds. The journal has a page with all of them, `require("skald/feats/page").open()` shows it alone. Event `feat` with `id` and `name`, for a script that passes it on.

Achievements belong to the player, not to the save: they stay in a new game. A counted one keeps the best number there ever was.

## Maps

A map of a scene is a file with the name of the scene. The engine paints it from above, with ground, water, roads and walls, or you give a picture.

```toml
# maps/start.toml
title = "The valley"
from = [-60, -60]         # x and z of the upper left corner, in metres
to = [60, 60]
fog = 18
[[place]]
id = "mill"
name = "Old mill"
text = "It has not turned since the flood."
at = "mill"
icon = "flag"
```

| Key of `maps/<scene>.toml` | Default | Meaning |
|---|---|---|
| `title` | `""` | |
| `picture` | – | From `ui/`, instead of the painted one |
| `from`, `to` | `[-60, -60]`, `[60, 60]` | Upper left and lower right corner in metres, x and z |
| `fog` | 0 | So many metres around the player are uncovered. 0 = no fog |
| `size` | 768 | Points along the longer side of the painted picture |
| `floor` | – | Height of the floor inside a building, in metres |
| `cut` | 2.2 | So many metres above the floor a building is cut open |
| `contour` | 0 | Metres between lines of height, 0 = none |
| `walls` | true | Draw walls |

| Key of `[[place]]` | Default | Meaning |
|---|---|---|
| `id` | required | |
| `at` | required | An entity or `[x, y, z]` |
| `name`, `text` | `""` | |
| `icon` | `"mark"` | From `ui.toml` |
| `known` | false | On the map from the beginning |
| `near` | 12, with fog 0.7 × `fog` | Metres at which it is discovered |
| `when` | – | Only while this is true |

```lua
local map = require("skald/map")
map.mini.on = true                   -- small, in the corner
map.mini.span = 70                   -- metres it shows
function tick(dt)
    if input:pressed("lock") then map.open() end
end
```

Load `skald/map` when the scene begins: only then the map uncovers and discovers while the player walks.

| `skald/map` | |
|---|---|
| `open()` | The large map |
| `mini` | `on` (false), `size` (210), `span` (70 metres), `corner` (`"top right"`) |
| `reveal(pos, metres)` | Uncovers by hand, `reveal()` everything |
| `explored()`, `known(pos)` | Share that was seen, 0 to 1. Was this place seen? |
| `discover(id)`, `discovered(id)`, `places()` | |
| `mark(pos)` | A waypoint that the compass shows too. `mark(nil)` removes it, and it goes when the player is within 3 metres |
| `redraw()` | Paints again, after something was built |
| `define({ from, to, fog, place })` | A map without a file |
| `figure` | Whom it follows, if that is not the player |

Events: `place` with `id`, `name`, `scene`, and `waypoint` with `pos`. The colors are `map_land`, `map_water` and so on in [ui.toml](ui.md#colours-and-boxes).

A game without these files does not pay for them, and the journal does not show their pages.

## Display

```lua
local hud = require("skald/hud")        -- objective, messages, compass, markers
hud.show.compass = false
hud.mark("camp", { pos = v3(3, 0, 36), icon = "star", name = "Camp" })   -- nil removes it
hud.hint("use", "Talk to Ketil")        -- call it in every tick while it holds
hud.toast("item", "Something found")

local journal = require("skald/journal")
if input:pressed("lock") then journal.open() end     -- or journal.open("bag")
journal.map({ picture = "map", from = { -40, -10 }, to = { 40, 70 }, who = hero })
```

Loading `skald/hud` is enough, it draws by itself and disappears during conversations and cutscenes. `journal.map` takes a picture from `ui/` and the world position (x, z) of its upper left and lower right corner.

| `skald/hud` | |
|---|---|
| `show` | `objective`, `toasts`, `compass`, `markers`, `hint`: set one to false to switch it off |
| `alpha`, `hidden` | How visible everything is from 0 to 1, and `hidden = true` for not at all |
| `mark(name, { pos, icon, color, name, far })` | A marker of your own. `pos` is a place or an entity: the marker goes with it and vanishes with it. `far`: shown only within so many metres. Within 3.2 metres no marker is shown |
| `hint(action, text)` | Key and word at the bottom, as long as it is called in every tick |
| `toast(kind, text)` | A message in the middle: `new`, `done`, `failed`, `item`, `codex`, `recipe`, `place`. Quests and places stand for 4.2 seconds, the others for 2.6 |

Things that come into the bag, codex entries, recipes and places announce themselves. Money does not.

| `skald/journal` | |
|---|---|
| `open(page)`, `close()`, `shown()` | Pages: `quests`, `bag`, `craft`, `skills`, `map`, `codex`, `feats`, `history`. Only those the game has something for are shown |
| `tabs`, `pages` | For a page of your own, see below |

Q and E, or LB and RB, turn the pages. The game stands still meanwhile, except when others play along.

```lua
local U = require("skald/ui")
local journal = require("skald/journal")
table.insert(journal.tabs, { "notes", function() return "Notes" end })
journal.pages.notes = function()
    return U.column({ h = 600, U.text("Day 3. Still no wind.", "body", { w = "grow" }) })
end
```

These pages can also be opened alone: `require("skald/bag/page").open()`, `skald/craft/page`, `skald/skills/page`, `skald/feats/page`. Their look comes from [ui.toml](ui.md#colours-and-boxes).

## Example: wood for the beacon

All of it together: three bundles lie around, the beacon can be lit once they are in the bag, and the reward is salt.

```toml
# facts.toml
[beacon]
lit = false
```

```toml
# items.toml
[wood]
name = "Dry wood"
icon = "flame"
kind = "supplies"
stack = 3
[salt]
name = "Salt"
kind = "supplies"
value = 4
```

```toml
# quests/beacon.toml
title = "The beacon"
text = "The fire on the rock has been dark for two nights."
after = "It burns again."
main = true
reward = "give('salt', 2)"
[[step]]
id = "wood"
text = "Pick up dry wood"
count = "count('wood')"
of = 3
mark = ["bundle0", "bundle1", "bundle2"]
hint = "One lies behind the cart."
hint_after = 60
[[step]]
id = "light"
text = "Light the beacon"
done = "beacon.lit"
run = "take('wood', 3)"
mark = "beacon"
```

```lua
-- scripts/start.luau
local parts = require("skald/parts")
local quests = require("skald/quests")
require("skald/hud")

for i = 0, 2 do
    local e = world:find("bundle" .. i)
    if e then parts.add(e, "pickup", { item = "wood" }) end
end
parts.add(world:find("beacon"), "use", {
    text = "Light",
    reach = 2.5,
    free = function() return quests.state("beacon", "light") == "active" end,
    run = function() facts.beacon.lit = true end,
})
function start()
    if not world.restored then quests.begin("beacon") end
end
```

The scene needs the entities `bundle0` to `bundle2` and `beacon`, and a player, see [`skald/player`](building-blocks.md#skaldplayer). `free` offers the key only while it makes sense. [Your first story game](first-story-game.md) builds a game like this one from the beginning, with a conversation and an ending.

## Checking

```sh
skald check                                  # names in all conditions, without playing
skald story                                  # where the game is
skald story --filter beacon
skald story --changed                        # only what differs from the beginning
skald eval "facts.beacon.lit = true"
skald eval "require('skald/quests').begin('beacon')"
skald eval "require('skald/bag').give('wood', 3)"
```

`skald story` answers with what this page is about: `facts`, `quests` with their steps, `following`, `bag`, `skills`, `codex`, the running `conversation` and the nodes that were `visited`.

`skald check` reads every condition and line in quests, items, codex, recipes, shops, hints, achievements, maps, cutscenes and conversations. A fact, a quest or an item that does not exist is reported with the file. Names in scripts are not read this way: they are an error when the line runs, so let a bot run it.

A bot can play a quest to its end, see [Testing](testing.md). The shortest kind sets the facts itself:

```lua
-- bots/beacon.luau
local quests = require("skald/quests")
local bag = require("skald/bag")
local step = 0
return function(dt)
    step += 1
    if step == 5 then bag.give("wood", 3) end
    if step == 20 then
        if quests.state("beacon", "light") ~= "active" then fail("three bundles did not finish the first step") end
        facts.beacon.lit = true
    end
    if step == 40 then
        if quests.state("beacon") ~= "done" then fail("the quest is not done") end
        if bag.count("salt") ~= 2 then fail("the reward is missing") end
        pass("the beacon burns")
    end
    return {}
end
```

## When something is wrong

| Message or what one sees | Why, and what to do |
|---|---|
| `facts.toml does not declare 'beacon.lid'. Did you mean 'beacon.lit'?` | A name in a condition or a script is not in `facts.toml` |
| `'x' is neither a fact in facts.toml nor a function for conditions` | A condition uses a word that does not exist |
| `there is no quests/beacon.toml. Available: …` | The name of the file is the id of the quest |
| `[[step]] 2 needs 'id' and 'text'` | Both are required in every step |
| `step 'wood': 'of' needs 'count'` | `of` alone says nothing. `count` is the expression that counts |
| `quests/letter.toml, step 'ask': 'next' gives '…', which is not a step` | The expression returned something else than an id or `'end'` |
| `items.toml has no item 'wod'. Available: …` | |
| `shops/mara.toml: name the item people pay with: money = "…"` | Write `money` into `bag.toml` or into the shop |
| `feats.toml: [x] 'count' and 'of' belong together` | One of the two is missing |
| `skald/quick needs an action 'quick': …` | Add the action to `input.toml` |
| The quest never begins | No module is loaded that watches it: `require("skald/hud")` or `require("skald/quests")`. Or it has no `start`, and nobody calls `begin` |
| A step does not end although everything was collected | `stack` in `items.toml` is smaller than `of`, so not all of them fit into the bag |
| No hint, no achievement | `require("skald/hints")` or `require("skald/feats")` is missing. Or it was reached in an earlier game: `skald eval "require('skald/feats').forget()"` |
| No marker for a step | The entity in `mark` does not exist, is not visible, or is nearer than 3.2 metres. Or another quest is followed |
| A quest of an old save is gone | Its file was renamed. Quests, items and skills that no longer exist are left out when loading |
| Facts are not back at the beginning after *New game* | Use `save.fresh`, see [Slots](saving.md#slots) |

## Limits

- The state belongs to one player. In a [network game](networking.md) quests and facts are not shared by themselves. Bags, chests, shops, recipes, skills and levels are with `with = ["goods"]` in `net.toml` and `require("skald/goods").start()`.
- A quest runs once. A task that repeats is made by a script, or counts its rounds in a fact.
- Conditions are asked often. Keep them to facts and the words above, and do longer searches in a script that sets a fact.

Next: [Dialogue](dialogue.md), [Interface](ui.md), [Saving](saving.md), [Building blocks](building-blocks.md), [Your first story game](first-story-game.md).
