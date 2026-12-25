# Saving

The engine writes down what has changed in the world. A script does not have to do anything for a thing that was moved, opened, broken or switched off to be so again after loading. What a script has to do is short: say when to save, keep its own numbers in `store`, and not build up things twice after loading.

This page is about the saves of one player on one computer. A server that keeps its world for weeks has [worlds that stay](worlds.md), and what belongs to the player and not to one save, such as volume and keys, are the [settings](settings.md).

```lua
local save = require("skald/save")
save.write("slot1", { name = "The camp" })
save.load("slot1")
save.auto()                  -- as soon as no conversation and no cutscene runs
save.checkpoint("Bridge")    -- the same for save.retry()
```

## A game that saves, complete

A hero, a counter, one save made by hand and one that comes by itself. It is the script of a scene that has a thing called `hero`:

```lua
-- scripts/start.luau
local player = require("skald/player")
local menu = require("skald/menu")
local save = require("skald/save")
local me = player.new(world:find("hero"), { kind = "third" })

store.steps = store.steps or 0                   -- lives in the save

function save.place() return "The meadow" end    -- name of saves that have none

function start()
    if world.restored then return end            -- loaded: everything stands where it was
    save.checkpoint()                            -- something to go back to from the first second
end

local function pause()
    local latest = save.latest()
    local items = {
        { "Resume", "back" },
        { "Save", function() save.write("slot1") end },
    }
    if latest then table.insert(items, { "Load", function() save.load(latest.slot) end }) end
    table.insert(items, { "New game", function() save.fresh("start", { "steps" }) end })
    menu.pause({ items = items })
end
function tick(dt)
    if input:pressed("jump") then store.steps += 1 end
    if input:pressed("pause") then pause() end
end
```

Walk somewhere, press Escape, *Save*, walk on, press Escape, *Load*: the hero stands where the save was made, and `store.steps` has its value of that time. A small sign appears in the upper right corner whenever the game saves by itself.

`store` holds numbers, texts, true, false and tables of them, at most 100 tables inside each other, see [`store`](scripting.md#store). A local variable of a script is not in the save. If something was forgotten after loading, it was a local variable.

## What is in a save

In a save are:

- `store`, and with it [facts, quests and belongings](quests.md)
- every entity of the scene whose position, rotation, scale, visibility, name, glow, light with all its values, [channels](lights.md), fire, tint, dirt, snow, `dissolve`, [paint](materials.md), `climb`, [shader values](shaders.md#from-a-script), model, [effect](effects.md) (over or stopped, or with another rate, color or values), collider (also one from [`e:loosen`](physics.md) or changed with `e:nature`), parent, attachment or `active` differs from the scene file, those that are cracked or broken, and those that are gone. Of a broken thing the parts that still stand and large pieces come back, small rubble does not, except that of a [building](physics.md#buildings), which lies where it lay. In a 2D scene also its picture with order, outline and the other values of `sprite`, the clip it shows, whether it is flipped, its `gravity`, and what a script turned, reached for or swapped on a [figure of parts](2d.md#figures-of-parts-and-bones)
- [joints, ropes and vehicles](physics.md) of the scene: which joints are torn, cut or removed, where the links of a rope are, and the motor, length and strength a script gave a joint. Joints from `world:joint` belong to your script
- the line of a boat from `e:moor`
- who [rides](riding.md) on which animal, and with `skald/mount` its trust, its breath and whom it follows
- [cars](cars.md): tyres with wear and punctures, fuel, damage, scratches, dirt, lost parts, lights, and laps with their times. A motorcycle that fell over still lies there. Like everything that moves, a car stands still after loading. [Traffic](traffic.md) is not in the save, other cars are on the roads then. Its driver, and a race of `skald/race`, belong to your script
- in a 2D scene: tiles of a [map](2d.md#tiles) that a script has changed, what it changed with `canvas:set`, `canvas:layer` and `canvas:air`, and which links of the scene it cut
- entities from `world:spawn` with `save = true`
- the [tree](objects.md): a child is kept with its parent and its place measured from it, so moving a parent writes down the parent alone. If what it hung below no longer exists when the save is loaded, a child from the scene file stays where the file puts it, and one from `world:spawn` is left out with everything below it. The log names them. A child whose parent came from `world:spawn` without `save = true` is kept where it stood, without a parent
- [doors of the navigation mesh](ai.md#navdoor): how far they are open, whether they are locked or held open
- [minds](ai.md#saves) of `skald/ai`: mood, what they know about whom, health, simple values in `me.data`
- felled trees of a [landscape](land.md); ways lead through where they stood
- where its ground was [dug](land.md#digging) or piled up. Leaving the scene and coming back keeps that as well
- the last 8,000 tracks of feet, wheels and loose things in snow, mud and sand
- the [simulation](simulation.md#saving), if the scene has one
- values of `world.env` that a script has changed, the time of day and other values of `[sky]`, the power of `[fire]`, the weather with wetness, puddles and snow, the [mood](scripting.md), gravity, the camera
- the level, swell, springs and storm of a [pool](scripting.md) that a script has changed, and what it changed on a [volume](physics.md) of the scene. The computed water of a `sim` begins as the scene says
- the conversation that is running, up to the line
- the music: the track of `play_music`, or the piece of [`music:play`](sound.md) with the part and intensity a script gave it. It begins again after `start()`, unless `start()` has chosen another one
- a small picture without the interface

Not in a save: running coroutines, local variables, other loops, effects from `fx:play`, marks from `fx:decal` and those a hit leaves, tears and pins of [cloth](physics.md), [snapshots](sound.md) and values of `audio:set`, and what a character is doing at that moment: its clip, a jump, a [ladder or rope](traversal.md) it climbs. It is put where it was and begins from there: whoever hung on a ladder falls. A figure that lay dead without a mind of `skald/ai` stands again: keep that in `store` or remove it. Whoever stands in a volume enters it again, so `enter` fires once more. `world.restored` is true in `start()` after loading. Do not build up things a second time then:

```lua
-- loops that start() does not name fade out within a second
function start()
    if store.lit then audio:loop("fire", "fire", 0.8) end    -- sounds of the present state
    if world.restored then return end
    bag.give("lantern")                                      -- only at the beginning
end
```

`on("saving", f)` comes right before a save, to put something into `store`, `on("saved", f)` right after it. Both have `e.slot`, `saved` also has `e.auto`. A server with a [world that stays](worlds.md) calls only `saving`, with the slot `world`.

## Slots

| | |
|---|---|
| `save.write(slot, { name, info, auto, picture })` | `slot` has up to 40 letters, digits, `-` and `_`. `info` is a table of your own for the list, `picture = false` leaves out the small picture |
| `save.load(slot)` | An error if there is no such save |
| `save.auto(name)` | On the next of the automatic slots, `auto1`, `auto2` and so on. It waits for `save.hold` and until the picture is not dark |
| `save.checkpoint(name)`, `save.retry()` | The slot `checkpoint`, and back to it. Without one `retry` begins the scene again. Waits for a quiet moment like `auto` |
| `save.list()` | Newest first: `slot`, `name`, `scene`, `played` (seconds), `when` (seconds since 1970), `count`, `auto`, `version`, `game_version`, `info`. `game_version` is the `version` of `game.toml` that wrote it, empty if there is none. It is only information; what decides whether a save has to be lifted is `version` |
| `save.latest()` | For "Continue" |
| `save.fresh(scene, { "door" })` | For "New game": forgets facts, quests, belongings, skills, codex, conversations and minds, what happened in scenes and zones (`remember`), and what else the game names in `store`, then loads the scene. Saves stay. |
| `save.picture(slot)` | Name for `ui:image`, nil if there is none |
| `save.exists(slot)`, `save.delete(slot)` | |
| `save.damaged()` | Names of slots whose file can no longer be read, nor the version before it. They are missing from `save.list()`, so a menu of your own can say *damaged* instead of *empty*. Writing to such a slot or deleting it ends that |
| `save.slots`, `save.version` | From `[save]` in `game.toml`, read only. Your menu decides how many slots it shows |
| `save.failed()` | True if the last save did not reach the disk because it is full or write-protected. The file is written beside the game, so ask a moment later or whenever your menu is drawn |
| `save.every = 300` | Automatic save every five minutes |
| `save.hold(true)`, `save.hold(false)` | No automatic save meanwhile. Calls are counted: two times true needs two times false. Conversations and cutscenes do this by themselves |
| `save.place = function() return "Camp" end` | Name of saves that have none |
| `save.played` | Seconds played, over all scenes of this save. A pause does not count (`time.scale` 0) |
| `save.notice` | Seconds the sign for saving is still shown, for a sign of your own. Set it to 0 in `on("saved", f)` to hide the one of the engine |

`auto` takes the automatic slot that was written longest ago. `write` saves at once, also during a conversation or a fight. The state is copied in that moment, the file is written beside the game, so the picture does not stop for the disk.

### A list to choose from

The engine brings a finished page of all saves with picture, name, date and time played:

```lua
require("skald/save/page").open("load")      -- or "save"
```

*Save* asks before it writes over an old save, `menu_more` (F) deletes one. A second argument may have `title` and `closed`, a function that runs when the page is closed without loading.

For a page of your own `save.list()` and `save.picture` are enough. This one shows every slot:

```lua
-- scripts/slots.luau
local U = require("skald/ui")
local save = require("skald/save")
local M = {}

local function clock(secs) return string.format("%d:%02d h", secs // 3600, secs // 60 % 60) end

function M.open()
    U.show("slots", function()
        local rows = { gap = 8, w = 640, h = 560 }
        for i = 1, save.slots do
            local slot, head = "slot" .. i, nil
            for _, h in save.list() do
                if h.slot == slot then head = h end
            end
            local picture = save.picture(slot)
            table.insert(rows, U.button(nil, function()
                U.close()
                if head then save.load(slot) else save.write(slot) end
            end, {
                id = slot, w = "grow", gap = 16, first = i == 1,
                if picture then U.image({ image = picture, w = 160, h = 90 }) else U.icon({ icon = "save", size = 40 }),
                U.text(if head then head.name else "Empty", "small", { w = "grow" }),
                if head then U.text(clock(head.played), "small", { wrap = false }) else nil,
            }))
        end
        return U.panel({ pad = 30, gap = 16, U.text("Saves", "heading"), U.scroll(rows) })
    end, { modal = true, pause = true, dim = 0.5 })
end

return M
```

`require("slots").open()` in another script opens it. An empty slot is written, a full one is loaded.

## Settings in `game.toml`

```toml
# game.toml
[save]
version = 1
slots = 10
autos = 3            # automatic saves that take turns
remember = "none"    # "zones": zones keep what happened in them. "all": scenes too
```

| Key of `[save]` | Default | Meaning |
|---|---|---|
| `version` | 1 | Raise it when old saves have to be lifted, see [below](#a-new-version-of-the-game) |
| `slots` | 10 | Saves the player can make, for the menu as `save.slots` |
| `autos` | 3 | Automatic saves that take turns |
| `remember` | `"none"` | `"none"`, `"zones"`: zones keep what happened in them, `"all"`: scenes too |

With `remember`, a zone that is unloaded and comes back looks the way it was left, and its [parts](building-blocks.md) go on where they were. `"all"` does the same for a scene the game returns to.

## Files

Saves are in the folder of the player, `<slot>.save` with a head, a checksum and the content. A file is written beside the old one and then takes its place, and the last one stays as `.bak`: a crash or a full disk costs at most the newest save. A damaged file is reported and the older one is used. Before the game replaces a file that it cannot read, because it is damaged or was written by a newer version, it keeps a copy as `<slot>.kept`, and a later one as `<slot>.kept2`. Each slot is one file, so cloud services can copy it.

| File | |
|---|---|
| `<slot>.save` | Text: a head for the list, a checksum, and `store` as JSON |
| `<slot>.bak` | The one before |
| `<slot>.kept` | Only if a file could not be read when the slot was written again: that file as it was |
| `<slot>.png` | The small picture |
| `profile/player.save` | What belongs to the player and not to a save: [achievements](quests.md#achievements) and [hints](quests.md#hints) that were understood. `save.fresh` leaves it alone |
| `player.key` | How [servers recognise](worlds.md#who-somebody-is) this player: keep it when you tidy up |

Slots are called `slot1`, `slot2` and so on by custom only, every name with up to 40 letters, digits, `-` and `_` works. `auto1` and so on and `checkpoint` are used by the engine.

In dev mode the saves are in `cache/saves/<game>/`, those from playing in the editor in `cache/editor/<game>/saves/`.

## A new version of the game

New facts, quests and entities need nothing: they start with their first value. Items, quests and skills that no longer exist are left out. If the meaning of something in `store` changes, raise `version` and lift old saves in `scripts/migrate.luau`:

```lua
return {
    [2] = function(store)
        store.facts["beacon.lit"] = store.fire == "on"
        store.fire = nil
    end,
}
```

Each function lifts a save by one version, `[2]` from 1 to 2. An old save runs through all of them in turn, and a missing step is an error. The function changes the table it gets or returns another one. Facts are in there under their full name, `store.facts["beacon.lit"]`, and only those that differ from their first value.

A save of a newer version than the game is refused. The same file lifts [worlds that stay](worlds.md#saving).

## Commands

```sh
skald save list
skald save show slot1       # what is in it
skald save write test
skald save load test
skald save delete test
```

`skald save list` answers with the heads of all saves and the folder they are in:

```json
{
  "saves": [
    { "slot": "slot1", "name": "The meadow", "scene": "start", "played": 312.4, "when": 1767225600, "count": 4,
      "version": 1, "game_version": "", "auto": false, "info": null, "picture": null }
  ],
  "folder": "cache/saves/mygame"
}
```

`skald save show slot1` prints `head` and the whole `store`. Everything the engine keeps itself begins with `_`, `_world` is what has changed in the scenes.

A bot can save and load too: `save.write("bot"); save.load("bot")`, see `tests/lab/bots/story.luau`. Recordings and `skald rewind` never read or write the slots of the player.

The pattern for a bot: `store` survives loading, local variables do not, so the bot keeps in `store` how far it is.

```lua
-- bots/saving.luau
local save = require("skald/save")
local hero = world:find("hero")
return function(dt)
    if not store._bot then
        store.steps = 7
        store._bot = { x = hero.pos.x }
        save.write("bot")
        store.steps = 0
        save.load("bot")
    elseif world.restored then
        if store.steps ~= 7 then fail("the steps were lost in the save") end
        if math.abs(hero.pos.x - store._bot.x) > 0.5 then fail("the hero stands somewhere else") end
        pass("saved and loaded")
    end
    return {}
end
```

## When something is wrong

| Message or what one sees | Why, and what to do |
|---|---|
| `save slot 'my save': use up to 40 letters, digits, - and _` | The name of a slot is the name of a file. Put the text for the player into `name` |
| `save slot 'anna': there is 'Anna' already. …` | Two slots may not differ only in capital letters. If players name their slots, turn the names into small letters first: `string.lower(name)` |
| `there is no save 'slot2'. Available: …` | Ask `save.exists(slot)` first |
| `save 'slot1' comes from a newer version of the game` | `version` in `[save]` was lowered, or the save is from a newer build |
| `scripts/migrate.luau has no step [3] for save 'slot1'` | Every version needs its step, also one that does nothing: `[3] = function(store) end` |
| `the checksum does not match, the file is damaged` … `Using the version before it.` | The `.bak` was loaded. Whoever changes a save by hand gets the same message. Use `skald eval` and `skald save write` instead |
| `written by a newer version of the engine` | The save was made with a newer Skald |
| `store.run.hero is a userdata. A saved game holds numbers, texts, true, false and tables of them.` | An entity or a vector was put into `store`. Keep its name, or `{ pos.x, pos.y, pos.z }` |
| `store.list is nested more than 100 tables deep` | Every entry holds the next one. Keep a list and let its entries name each other by number |
| Something stands there twice after loading | `start()` makes it again. Leave early with `if world.restored then return end` |
| Something is missing after loading | It came from `world:spawn` without `save = true`, or was a local variable |
| The automatic save never comes | `save.hold(true)` without `false`, a conversation that does not end, or `world.fade` at 0.5 or below |
| The old game is still there after *New game* | `save.fresh` forgets what the engine keeps. Your own names in `store` go into its second argument |

Next: [Story: facts, quests, belongings](quests.md), [Menus](settings.md#skaldmenu), [Testing](testing.md), [Shipping](shipping.md).
