# Saving

The engine writes down what has changed in the world. A script does not have to do anything for a thing that was moved, opened, broken or switched off to be so again after loading.

```lua
local save = require("skald/save")
save.write("slot1", { name = "The camp" })
save.load("slot1")
save.auto()                  -- as soon as no conversation and no cutscene runs
save.checkpoint("Bridge")    -- the same for save.retry()
```

In a save are:

- `store`, and with it [facts, quests and belongings](quests.md)
- every entity of the scene whose position, rotation, scale, visibility, name, glow, light with all its values, [channels](lights.md), fire, tint, dirt, snow, `dissolve`, [paint](materials.md), `climb`, [shader values](shaders.md#from-a-script), model, [effect](effects.md) (over or stopped, or with another rate, color or values), collider (also one from [`e:loosen`](physics.md) or changed with `e:nature`) or attachment differs from the scene file, those that are cracked or broken, and those that are gone. Of a broken thing the parts that still stand and large pieces come back, small rubble does not, except that of a [building](physics.md#buildings), which lies where it lay. In a 2D scene also its picture with order, outline and the other values of `sprite`, the clip it shows, whether it is flipped, its `gravity`, and what a script turned, reached for or swapped on a [figure of parts](2d.md#figures-of-parts-and-bones)
- [joints, ropes and vehicles](physics.md) of the scene: which joints are torn, cut or removed, where the links of a rope are, and the motor, length and strength a script gave a joint. Joints from `world:joint` belong to your script
- the line of a boat from `e:moor`
- who [rides](riding.md) on which animal, and with `skald/mount` its trust, its breath and whom it follows
- [cars](cars.md): tyres with wear and punctures, fuel, damage, scratches, dirt, lost parts, lights, and laps with their times. A motorcycle that fell over still lies there. Like everything that moves, a car stands still after loading. [Traffic](traffic.md) is not in the save, other cars are on the roads then. Its driver, and a race of `skald/race`, belong to your script
- in a 2D scene: tiles of a [map](2d.md#tiles) that a script has changed, what it changed with `canvas:set`, `canvas:layer` and `canvas:air`, and which links of the scene it cut
- entities from `world:spawn` with `save = true`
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
| `save.checkpoint(name)`, `save.retry()` | The slot `checkpoint`, and back to it. Without one `retry` begins the scene again |
| `save.list()` | Newest first: `slot`, `name`, `scene`, `played` (seconds), `when` (seconds since 1970), `count`, `auto`, `version`, `game_version`, `info`. `game_version` is the `version` of `game.toml` that wrote it, empty if there is none. It is only information; what decides whether a save has to be lifted is `version` |
| `save.latest()` | For "Continue" |
| `save.fresh(scene, { "door" })` | For "New game": forgets facts, quests, belongings, skills, codex, conversations and minds, what happened in scenes and zones (`remember`), and what else the game names in `store`, then loads the scene. Saves stay. |
| `save.picture(slot)` | Name for `ui:image`, nil if there is none |
| `save.exists(slot)`, `save.delete(slot)` | |
| `save.slots`, `save.version` | From `[save]` in `game.toml`, read only. Your menu decides how many slots it shows |
| `save.every = 300` | Automatic save every five minutes |
| `save.hold(true)`, `save.hold(false)` | No automatic save meanwhile |
| `save.place = function() return "Camp" end` | Name of saves that have none |
| `save.played` | Seconds played |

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

Saves are in the folder of the player, `<slot>.save` with a head, a checksum and the content. A file is written beside the old one and then takes its place, and the last one stays as `.bak`: a crash or a full disk costs at most the newest save. A damaged file is reported and the older one is used. Before the game replaces a file that it cannot read, because it is damaged or was written by a newer version, it keeps a copy as `<slot>.kept`, and a later one as `<slot>.kept2`. Each slot is one file, so cloud services can copy it. Two slots may not differ only in capital letters. `player.key` in the same folder is how [servers recognise](worlds.md#who-somebody-is) this player: keep it when you tidy up. In dev mode they are in `cache/saves/<game>/`, those from playing in the editor in `cache/editor/<game>/saves/`.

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

A save of a newer version than the game is refused. The same file lifts [worlds that stay](worlds.md#saving).

## Commands

```sh
skald save list
skald save show slot1       # what is in it
skald save write test
skald save load test
skald save delete test
```

A bot can save and load too: `save.write("bot"); save.load("bot")`, see `games/labor/bots/story.luau`. Recordings and `skald rewind` never read or write the slots of the player.
