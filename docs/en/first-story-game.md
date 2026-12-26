# Your first story game

Evening on a hill. The light that shows people the way down has gone, and a woman waits beside the empty stone. You talk to her, look for the light, and decide what becomes of it. The game has a title, a conversation with answers, a quest, something to find, two endings and saved games. It takes about twenty minutes and needs nothing but Skald: models and textures come with the new game.

You need `skald` in your terminal, see [Get Skald](getting-started.md#get-skald). If you have never opened a scene or a script before, do [Getting started](getting-started.md#your-first-game) first.

The first line of every block says which file it is. Every file is shown whole: where it exists already, replace what is in it, otherwise create it, with its folder. Only once there is something to add at the end of a file, and then its first line says so.

## 1. A new game

```sh
skald new hill
cd hill
skald play
```

That is the game you begin with: a figure in a meadow, seen from behind. Look around, then close it with *Quit* in the menu of Esc.

You will build a second scene beside the one that is there. This file says that the game begins with yours:

```toml
# game.toml
title = "The Hill Light"
format = 2                  # the scenes are made of objects
start = "hill"              # scenes/hill.toml
height = "terrain.hgt"      # height map for the ground and for feet, belongs to the model terrain
```

## 2. The place

Three small things come before the scene, because the scene asks for them. The first is what can be found:

```toml
# items.toml
[light]                     # the name in conditions: has('light')
name = "The light"
text = "Warm on one side. It weighs less than it should."
```

The second is Ilva, the woman at the stone. She uses the same model and the same movements as the hero:

```toml
# characters/ilva.toml
model = "wanderer"
anims = "wanderer"          # anims/wanderer.toml
idle = "stand"
scale = 0.93
radius = 0.30
height = 1.8
weight = 70
print = [0, 0, 0]           # no footprints
```

The third is what makes her somebody else: two surfaces of her own. **Add** these lines at the end of `materials.toml` and leave the rest of that file as it is:

```toml
# materials.toml, add at the end
[ilva_body]
grain = true
a = { set = "wood", size = 0.35, tint = [0.62, 0.55, 0.52] }
[ilva_cloak]
a = { set = "cloth", size = 0.16, tint = [0.10, 0.17, 0.15] }
cloth = true
two_sided = true
```

Now the scene:

```toml
# scenes/hill.toml
[env]
sun_angle = 96              # compass direction in degrees
sun_height = 9              # low: evening
sun_color = [1.0, 0.52, 0.28]
sun_strength = 5.0
sun_size = 1.8
moon = false                # these four begin as a winter night if they are missing
aurora = 0.0
snowfall = 0.0
snow_cover = 0.0
sky = 0.75
clouds = 0.55
zenith = [0.040, 0.085, 0.230]
horizon = [0.40, 0.31, 0.34]
fog = 0.0065
fog_height = 9
exposure = 1.25
contrast = 1.12
vignette = 0.35
wind = 0.6

[camera]
pos = [1.6, 2.4, 15]
target = [0, 1.4, 0]
fov = 52

[[object]]
name = "terrain"
model = "terrain"
[[object]]
name = "mountains"
model = "mountains"
rt = false                  # only a backdrop: casts no shadow and has no reflection

[[object]]
name = "hero"
character = "wanderer"      # characters/wanderer.toml
pos = [0.6, 0, 10]
ground = true               # pos counts from the ground

[[object]]
name = "ilva"
character = "ilva"          # characters/ilva.toml
pos = [1.9, 0, 3.2]
rot = [196, 0, 0]           # she looks towards the hero
ground = true
paint = { wood = "ilva_body", cloak = "ilva_cloak" }    # her surfaces instead of those of the model

# The stone in the middle, and the light on it, which nobody sees until the story allows it
[[object]]
name = "stone"
model = "pedestal"
ground = true
collider = { shape = "box", size = [0.42, 0.5, 0.42], offset = [0, 0.5, 0] }
[[object]]
name = "beacon"
model = "crystal"
pos = [0, 1.85, 0]
ground = true
visible = false
light = { pos = [0, 1, 0], color = [0.25, 0.85, 1.0], power = 0, radius = 0.15, range = 18 }

# What the hero has to find. Whoever touches it has it in the bag
[[object]]
name = "light"
model = "crystal"
pos = [-14.5, 0.75, -7.5]
ground = true
scale = 0.36
glow = 1.2
light = { pos = [0, 1, 0], color = [0.25, 0.85, 1.0], power = 2.5, radius = 0.1, range = 5 }
pickup = { item = "light", reach = 1.1, spin = 40, color = [0.2, 0.8, 1.0] }

# The stones that lead there. One row, one stone: x, height above the ground, z, degrees
[[place]]
model = "menhir1"
ground = true
collider = { shape = "box", size = [0.42, 1.45, 0.3], offset = [0, 1.45, 0] }
rows = """
 -5.0 0   2.8  40
 -5.2 0  -4.0 215
 -9.0 0  -0.4  70
 -9.2 0  -7.0 240
-12.6 0  -3.2  35
-13.0 0 -10.0 200
-17.0 0  -9.4 120
"""

[[scatter]]                 # grass: random, but always the same
models = ["meadow0", "meadow1", "meadow0"]
count = 1500
seed = 3
radius = [1, 30]
scale = [0.8, 1.35]
spacing = 0.85
clump = 0.35
align = 0.9
max_slope = 34
wind = true
rt = false
[[scatter]]                 # trees around it
models = ["tree0", "tree1", "tree0"]
count = 160
seed = 9
radius = [28, 90]
scale = [0.75, 1.45]
sink = 0.1
align = 0.0
tilt = 3
spacing = 3.4
clump = 0.6
max_slope = 38
wind = true
collide = 0.3
```

Every scene has a script of the same name. This short one is enough to walk around, step 5 replaces it:

```lua
-- scripts/hill.luau
local player = require("skald/player")
player.new(world:find("hero"), { kind = "third" })
```

Now start the game in a way that shows every file as soon as you save it, and leave it open until the end of this page:

```sh
skald dev
```

You stand in front of the empty stone, and Ilva stands beside it. To your left a row of standing stones leads away. Follow it: something small and blue turns above the grass where it ends. Walk into it, and it is gone. It is in your bag now, although nothing in the game says so yet.

If you misspell something, the picture keeps running with the last version that worked, and the terminal names the file, the line and what to do. *Save* and *Load* do not exist yet: to begin again, close the window and type `skald dev` once more.

## 3. What is true, and what there is to do

A story has to remember what happened. Everything that a conversation or a quest may ask for is a **fact**, and all facts are in one file with the value they have at the beginning:

```toml
# facts.toml
[hill]
lit = { value = false, note = "The light is back on the stone" }
over = { value = false, note = "The hero has decided" }
[ilva]
told = { value = false, note = "She has spoken of the one who is still up there" }
```

A **quest** is a list of steps. Each step has a condition, and the engine watches it. No script has to say that a step is done:

```toml
# quests/light.toml
title = "The light on the stone"
text = "Every evening a light stood on the stone, so that people on the mountain found the way down. Now it is gone."
after = "It is decided."
main = true
[[step]]
id = "find"
text = "Look where the standing stones end"
done = "has('light')"       # an item from items.toml
mark = "light"              # the compass points at the thing with this name in the scene
note = "It lay in the grass, behind the last stone. It was still warm."
hint = "The row of stones begins to the left of Ilva."
hint_after = 60             # seconds
[[step]]
id = "back"
text = "Take it to Ilva"
done = "hill.over"          # a fact from facts.toml
mark = "ilva"
```

Nothing begins this quest yet. That is what the conversation does.

## 4. The conversation

First the cast: who speaks, and which thing in the scene that is.

```toml
# dialogue/cast.toml
[Ilva]
name = "Ilva"
entity = "ilva"
color = [0.93, 0.74, 0.44, 1]
[Hero]
name = "You"
entity = "hero"
player = true               # answers are spoken by this one
color = [0.72, 0.82, 0.95, 1]
```

Then the words. This is a file of its own kind, and it ends in `.talk`:

```c
// dialogue/ilva.talk
== start
if has("light"): -> found
if quest("light") == "active": -> waiting
if seen("meet"): -> again
-> meet

== meet
Ilva: Careful, there is a step. Nobody has seen it since yesterday.
Hero: Who are you waiting for?
Ilva (close): Whoever is still up there. I never know who, until they are down.
-> ask

== again
Ilva: You came back. Most people only say goodbye once.
-> ask

== ask
* What happened to the light?
    Ilva: The wind took it. Forty years it sat there, and then it rolled off like an apple. #look:stone
    -> ask
* Is somebody up there now?
    Ilva: One cup is missing from the hut. So, one.
    ~ ilva.told = true
    -> ask
+ I'll find it.
    -> promise
+ I have to go.
    Ilva: Mind the step.
    -> end

== promise
Ilva: I heard it stop where the standing stones end. #look:light
Ilva (close): I would go myself. But then nobody would be here.
~ begin("light")
-> end

== waiting
sequence:
    - Ilva: Along the stones, to the last one.
    - Ilva: I say good evening every few minutes. In case somebody hears it.
-> end

== found
~ begin("light")
if seen("meet"):
    Ilva: There it is. I can see my own hands again.
else:
    Ilva: You carried that all the way here without asking whose it is.
if ilva.told:
    Ilva (close): The one with the cup is not down yet.
Ilva: It would show you the way home, too. I won't tell you what to do with it.
* Put it back. | Put it back. I know the way, more or less.
    ~ take("light", 1)
    ~ hill.lit = true
    Ilva: More or less is how everybody knows it.
* Keep it. | I need it. It is a long way down.
    Ilva (sad): Then go now, while it is bright. I'll keep talking. A voice is better than nothing.
~ hill.over = true
@ event decided
-> end
```

What you see in it:

| | |
|---|---|
| `== meet` | A node, a place to jump to. A conversation begins at `start` |
| `-> ask` | Go to that node. `-> end` ends the conversation |
| `* …` | An answer that is gone once it was chosen |
| `+ …` | An answer that stays |
| `Keep it. \| I need it. …` | The short text is in the list, the long one is what the hero says |
| `~ ilva.told = true` | Changes a fact |
| `~ begin("light")` | Begins the quest `quests/light.toml`. If it runs already, nothing happens |
| `if has("light"): -> found` | Only if the condition holds |
| `(close)`, `(sad)` | The camera goes near, or how it is said |
| `#look:light` | The speaker looks at this thing |
| `@ event decided` | Tells the script, see `on("decided", …)` in the next step |

The lines below an answer are indented by four spaces. A tab is an error. The whole format is in [Dialogue](dialogue.md#the-format).

`start` asks for the light first. So the story also works for somebody who walks past Ilva, finds the light, and only then speaks to her. Think of this in every story: players do things in the order they like.

## 5. The script that brings it together

The words, the facts and the quest know nothing of keys, menus and pictures. This file does that part:

```lua
-- scripts/hill.luau
-- What is said is in dialogue/ilva.talk, what is true in facts.toml, what there is to do in quests/light.toml
local player = require("skald/player")
local dialogue = require("skald/dialogue")
local journal = require("skald/journal")
local board = require("skald/board")
local save = require("skald/save")
local menu = require("skald/menu")
local hud = require("skald/hud") -- quest, messages and compass

local hero, ilva, beacon = world:find("hero"), world:find("ilva"), world:find("beacon")
local playing, over, glow = false, false, 0
local me = player.new(hero, {
    kind = "third",
    move = { speed = 2.2, sprint = 2.4, jump = 5.4, accel = 16, stop = 20 },
    view = { dist = 3.6, pitch = 8 },
})

-- Beginning, saving, loading ---------------------------------------------------
function save.place() return "On the hill" end -- the name of a saved game
local function new_game()
    save.fresh("hill") -- forgets facts, quest, bag and conversations, then loads the scene
    store.begins = true -- so that start() knows it, the scene begins from nothing after this
end
local function load_latest() save.load(save.latest().slot) end

local function title(name, sub, again)
    local items = { { "New game", new_game }, { "Settings", "settings" }, { "Quit", "quit" } }
    if save.latest() then table.insert(items, 1, { again, load_latest }) end
    menu.title({ title = name, sub = sub, items = items })
end
menu.on_pause(function() -- the pause key, also in the middle of a conversation
    if not playing or over then return nil end
    if dialogue.active then return true end -- the short menu: nothing to save or load while somebody talks
    local items = { { "Resume", "back" }, { "Save", function() save.write("slot1") end } }
    if save.latest() then table.insert(items, { "Load the last save", load_latest }) end
    table.insert(items, { "Settings", "settings" })
    table.insert(items, { "Quit", "quit" })
    return { items = items }
end)

function start()
    playing = world.restored or store.begins == true
    store.begins = nil
    if world.restored then return end -- loaded: everything stands where it was
    if not playing then return title("The Hill Light", "Somebody is still up there", "Continue") end
    world.fade = 0
    go(function() fade_to(1, 1.6) end) -- go() runs beside the rest of the game, so it may wait
end

-- Talking ----------------------------------------------------------------------
ilva:add("use", {
    text = "Talk",
    offset = UP * 1.5, -- where the word stands: metres above her feet
    reach = 2.2,
    run = function() dialogue.start("ilva") end,
})
-- The game saves by itself when the hero has found something
on("item", function(ev)
    if ev.change > 0 then save.auto() end
end)

-- The end ----------------------------------------------------------------------
on("decided", function()
    over = true
    go(function()
        while dialogue.active do
            wait(0.1)
        end
        wait(2.5) -- time to see what has become of the stone
        if not facts.hill.lit then
            title("You got down well", "You were the only one who could see", "Load the last save")
        elseif facts.ilva.told then
            title("Good evening", "Before midnight somebody came down, with a cup", "Load the last save")
        else
            title("Good evening", "Before midnight somebody came down. You never asked who", "Load the last save")
        end
    end)
end)

-- The engine calls these two for every picture ---------------------------------
function tick(dt)
    me.active = playing and not over and not dialogue.active
    hud.hidden = not playing or over
    if me.active and input:pressed("journal") then journal.open() end
    ilva:look(if dist(hero.pos, ilva.pos) < 7 then hero else nil) -- she looks up when somebody comes near
    -- The light on the stone fades in as soon as the fact is true
    glow = damp(glow, if facts.hill.lit then 1 else 0, 1.2, dt)
    beacon.visible = glow > 0.01
    beacon.glow, beacon.power = 2.5 * glow, 30 * glow
    beacon.yaw = time.now * 20
end
function draw()
    if not me.active then return end
    board.keys({
        { "move", "Walk" }, { "look", "Look around" }, { "sprint", "Run" }, { "journal", "Journal" },
        { "pause", "Menu, save" },
    }, { secs = 16 })
end
```

The keys that the script asks for:

```toml
# input.toml
only = ["sprint", "skip"]   # the built-in actions this game keeps. Walking, pause and the menus come in addition
[[action]]
name = "jump"
keys = ["Space"]
pad = ["South"]
[[action]]
name = "use"
keys = ["KeyE", "Enter"]
pad = ["West"]
[[action]]
name = "journal"
label = { en = "Journal" }  # its name in the settings of the game
group = "world"
keys = ["KeyJ", "Tab"]
pad = ["Select"]
```

Save both files, and the title appears. Choose *New game* and play it through:

1. Walk to Ilva. *Talk* appears beside her with the key for it. During the conversation the camera belongs to the engine. Ask her both questions, then say that you will find it.
2. The quest appears, its step stands in the corner, and the compass at the top points along the stones. J opens the journal.
3. Take the light. The sign in the upper right corner says that the game was saved.
4. Go back to Ilva and decide.
5. In the title that follows, take *Load the last save* and decide the other way.

Close the window, start the game again and choose *Continue*: you stand where the last save was made.

### Three things worth knowing

**Facts decide, not the script.** The conversation writes `hill.lit = true`. The script makes the stone shine from it, the last title reads it, and a save contains it. Nobody has to tell anybody else. When you add something to the story, ask first which fact it is.

**A loaded game is not a new one.** `world.restored` is true after loading. The light that was taken is still gone, the quest is where it was, and the hero stands where he stood. `start()` leaves early, otherwise it would show the title again. More in [Saving](saving.md#what-is-in-a-save).

**`store` outlives the program.** Facts, bag and quest are still there when somebody starts the game the next day, while the scene begins from its file. That is why the game begins with a title: *Continue* loads a save, in which both belong together, and *New game* forgets both.

## 6. A bot that plays it through

A story breaks quietly: one changed name, and the ending can never be reached. A bot is a player made of a few lines. This one begins a new game, asks Ilva everything, finds the light, saves and loads on the way, and puts the light back:

```lua
-- bots/hill.luau
-- scene: hill
-- time: 150
local dialogue = require("skald/dialogue")
local quests = require("skald/quests")
local save = require("skald/save")
local menu = require("skald/menu")
local bag = require("skald/bag")
local hero, ilva = world:find("hero"), world:find("ilva")
-- `store` survives a new game and loading, local variables do not
local want = store._bot or { phase = "title" }
store._bot = want
local since, taps = 0, 0

local function phase(name)
    want.phase, since = name, 0
    store._bot = want
end
-- Press and let go
local function tap(name)
    taps += 1
    return { [name] = taps % 20 == 0 }
end
-- Like a stick: relative to the camera. nil once the hero is near enough
local function to(p, near)
    if dist(hero.pos, p) < near then return nil end
    local d, ahead = vector.normalize(flat(p - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
-- Goes to Ilva, speaks to her and takes the first of these answers that is offered
local function talk(answers)
    if not dialogue.active then return to(ilva.pos, 1.8) or tap("use") end
    if #dialogue.choices() == 0 then
        dialogue.next()
        return {}
    end
    for _, a in answers do
        if dialogue.choose(a) then return {} end
    end
    fail(`none of the expected answers: {table.concat(dialogue.choices(), ", ")}`)
    return {}
end

local PHASES = {}
function PHASES.title()
    if menu.is_open() then
        want.seen = true
        store._bot = want
        return tap("menu_ok")
    end
    if want.seen then phase("ask") end
    return {}
end
function PHASES.ask()
    if quests.state("light") == "active" and not dialogue.active then
        if not facts.ilva.told then fail("Ilva never spoke of the cup") end
        phase("search")
        return {}
    end
    return talk({ "What happened", "Is somebody", "I'll find it" })
end
function PHASES.search()
    if bag.has("light") then
        phase("load")
        save.write("bot")
        save.load("bot")
        return {}
    end
    return to(world:find("light").pos, 0.3) or {}
end
function PHASES.load()
    if since < 0.5 then return {} end
    if not world.restored then fail("the scene does not know that it was loaded") end
    if not bag.has("light") then fail("the light was lost in the save") end
    phase("back")
    return {}
end
function PHASES.back()
    if facts.hill.over and not dialogue.active then
        if not facts.hill.lit then fail("the stone is still dark") end
        -- The quest notices it a moment later, the last title comes after 2.5 seconds
        if quests.state("light") == "done" and menu.is_open() then pass("the light is back") end
        return {}
    end
    return talk({ "Put it back" })
end
return function(dt)
    since += dt
    if since > 40 then fail(`stuck in '{want.phase}' at {hero.pos}`) end
    return PHASES[want.phase]()
end
```

In a second terminal, in the folder of the game:

```sh
skald check       # is everything there, and does every scene start?
skald test hill   # let the bot play, without a window
```

`skald check` finds nodes that do not exist, speakers who are not in the cast, facts nobody declared and items that are missing, in all conversations and quests, also in those that nobody reaches. `skald test` finds what is left: a story that does not go on.

`skald test` without a name also runs the two bots of the meadow, which is still in `scenes/start.toml`. When you no longer want it, delete `scenes/start.toml`, `scripts/start.luau`, `bots/walk.luau`, `bots/climb.luau`, `pictures.toml` and `playtest.toml`.

While `skald dev` runs, `skald story` in the second terminal shows all facts, the quest and the bag, and `skald eval "facts.hill.lit = true"` changes a fact without playing up to it.

## 7. Make it yours

Change one thing after the other and look at it at once:

- **Another line.** Write into `dialogue/ilva.talk` what you want and save the file. The next conversation has it.
- **A third question.** Add this below the second `*` answer of the node `ask`, with a fact of its own in `facts.toml` if something should follow from it: `* Do you live here?`, and indented below it what Ilva says and `-> ask`.
- **A search without help.** Delete `mark = "light"` in `quests/light.toml`. The compass is silent then, and only Ilva's words lead the way.
- **Another evening.** `sun_height`, `sun_color` and `fog` in `scenes/hill.toml`.

## 8. The finished game

```sh
skald build
```

This makes the folder `dist/The Hill Light`. Start `The Hill Light.exe` in it. The folder is all that other people need, they do not need Skald. [Shipping a game](shipping.md) has the rest: icon, version, licences.

## When something is wrong

| What you see | Why |
|---|---|
| *Talk* does not appear | The hero is farther than 2.2 m away or looks elsewhere, or `use` is missing in `input.toml` |
| The quest does not appear | `~ begin("light")` was not reached. `skald story` shows which quests run |
| An answer is missing | It begins with `*` and was chosen before. *New game* brings it back |
| Two lights after a new start | The script was changed so that it plays on without a title. The bag still has the light, the scene begins from its file. See `store` in step 5 |
| The bot is `stuck in 'search'` | Something stands in its way, for example a stone you have moved. It walks in a straight line |

## What next

| You want | |
|---|---|
| gestures, voices, a camera you choose | [Dialogue](dialogue.md) |
| more quests, shops, a journal with pages, hints | [Quests](quests.md) |
| a scene that plays like a film | [Cutscenes](cutscenes.md) |
| several save slots with pictures | [Saving](saving.md#slots) |
| the same game in another language | [Texts](texts.md) |
| another look for all texts and menus | [Interface](ui.md) |
| wind, steps and music | [Sound](sound.md), and without a download: [Making sounds](making-sounds.md) |
| a figure of your own instead of the wanderer | [Your first character](first-character.md), [Characters of your own](own-characters.md) |
| people who walk about, work and sleep | [Residents](residents.md) |
| a bigger example | `skald new evening --kind story`: gestures, a cutscene, three things to find |
