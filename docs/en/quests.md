# Story: facts, quests, belongings

All of it is one state in `store`: saves contain it, conditions everywhere read it, and `skald story` shows it.

```sh
skald story                    # facts, quests, bag, codex, running conversation
skald story --filter ketil
skald eval "facts.beacon.lit = true"
```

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

| Key of a step | |
|---|---|
| `done` | Condition. Without `done` and `count` a script reports it: `quests.finish_step("beacon", "light")` |
| `note` | Added to the journal once it is done |
| `together` | Begins together with the step before. The next one begins when all of them are done. |
| `optional` | |
| `next` | Another next step: an id, `"end"`, or an expression that returns one |

A quest can also have `fail` (condition) and `order`.

`require("skald/quests")`: `begin`, `finish`, `fail`, `finish_step`, `state(id, step)` → `"none"`, `"active"`, `"done"`, `"failed"`, `follow(id)`, `followed`, `journal()`, `targets()`. Events: `quest` and `quest_step` with `id`, `step`, `text`, `state`.

In conditions: `quest(id)`, `step(id, s)`, `done(id, s)`, `begin(id)`, `fail_quest(id)`.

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

`key = true` marks things that cannot be thrown away.

## Codex and skills

`codex/<id>.toml` has `title`, `text`, `group`, `picture`, `order` and `unlock`, a condition that discovers the entry. `learn("runa")` does it by hand, `knows("runa")` asks.

`skills.toml` has `name`, `text`, `cost` (points per level), `levels`, `needs = ["other"]`, `stats`, `group`, `icon`. `require("skald/skills")`: `points(add)`, `can(id)`, `learn(id)`, `level(id)`, `stat(name)`, `list()`.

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
