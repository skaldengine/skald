# Your first character

You make the figure of a new game your own: its colours, how heavy it is, how it stands and walks. Then it learns a blow, and in the end an opponent with the same body and a head of its own fights back. It takes about twenty minutes and needs nothing but Skald.

You need `skald` in your terminal, see [Get Skald](getting-started.md#get-skald). If you have never opened a scene or a script before, do [Getting started](getting-started.md#your-first-game) first. For waves of enemies, winning and losing, [Your first action game](first-3d-game.md) is the other guide: there a script decides who is hit, here the fist does.

The first line of every block says which file it is and where the text belongs. If it names only the file, replace everything in it, or make the file if there is none.

## 1. A new game, and what a character is made of

```sh
skald new sparring
cd sparring
skald play
```

A wooden figure in a red cape stands in a meadow. Walk a little, then close the game with *Quit* in the menu of Esc. These files make the figure:

| File | What it says |
|---|---|
| `characters/wanderer.toml` | Which model, which animations, how wide, high and heavy |
| `models/` | The model `wanderer`: a skin with bones, and the names of its surfaces: `wood`, `joint` and `cloak` |
| `materials.toml` | What `wood`, `joint` and `cloak` look like |
| `anims/wanderer.toml` | Its movements. At the moment only one, `stand` |
| `scenes/start.toml` | Where it stands: an entity with `character = "wanderer"` |
| `scripts/start.luau` | Who controls it, how fast it runs |

There is no walk in this list. The engine works out walking, running, jumping, breathing and where each foot stands, from the speed and the ground.

## 2. A yard to practise in

A character is easier to judge in a small place than in a whole game. This one is a second scene beside the meadow. Both use the same files for the figure, so everything you change here also changes there.

```toml
# game.toml
title = "Sparring"
start = "yard"              # scenes/yard.toml
height = "terrain.hgt"      # height map for the ground and for feet, belongs to the model terrain
```

```toml
# scenes/yard.toml
[env]
sun_angle = 118             # compass direction in degrees
sun_height = 24
sun_color = [1.0, 0.70, 0.43]
sun_strength = 8.5
sun_size = 1.4
moon = false                # these four begin as a winter night if they are missing
aurora = 0.0
snowfall = 0.0
snow_cover = 0.0
sky = 0.9
clouds = 0.42
zenith = [0.055, 0.140, 0.360]
horizon = [0.42, 0.42, 0.48]
fog = 0.0022
fog_height = 14
exposure = 1.0
contrast = 1.12
vignette = 0.3
wind = 0.8

[camera]
pos = [0, 2.2, 10]
target = [0, 1.2, 0]
fov = 52

[nav]                       # ways for the opponent of step 7: metres from x, z to x, z
area = [-14, -14, 14, 14]

[[entity]]
name = "terrain"
model = "terrain"
[[entity]]
name = "mountains"
model = "mountains"
rt = false                  # only a backdrop: casts no shadow and has no reflection

[[entity]]
name = "hero"
character = "wanderer"      # characters/wanderer.toml
pos = [0, 0, 5]
ground = true               # pos counts from the ground

# Four columns mark the yard. One row, one column: x, height above the ground, z
[[place]]
model = "column"
ground = true
collider = { shape = "cylinder", size = [0.42, 1.8], offset = [0, 1.8, 0] }
rows = """
-6 -0.05 -6
 6 -0.05 -6
-6 -0.05  6
 6 -0.05  6
"""

[[scatter]]                 # grass: random, but always the same
models = ["meadow0", "meadow1", "meadow0"]
count = 900
seed = 3
radius = [1, 22]
scale = [0.8, 1.35]
spacing = 0.85
clump = 0.35
align = 0.9
max_slope = 34
wind = true
rt = false
```

Every scene has a script of the same name:

```lua
-- scripts/yard.luau
local player = require("skald/player")
player.new(world:find("hero"), { kind = "third" })
```

Now start the game in a way that shows every file as soon as you save it, and leave it open until the end of this page:

```sh
skald dev
```

If you misspell something, the picture goes on with the last version that worked, and the terminal names the file, the line and what to do.

## 3. How it looks

The cape first. This makes a checked wool in the folder `textures/`. `skald material list` shows what else there is:

```sh
skald material new plaid --like tartan
```

A surface of the model gets it in `materials.toml`. Replace the section `[cloak]`, up to the next line in square brackets or the end of the file:

```toml
# materials.toml, instead of the section [cloak]
[cloak]
a = { set = "plaid", size = 0.5, detail = 0 }   # size: metres until the pattern repeats
cloth = true
two_sided = true
folds = 0.3
```

The wood gets darker. `tint` is multiplied with the picture, so 1 leaves a colour as it is:

```toml
# materials.toml, instead of the section [wood]
[wood]
grain = true
a = { set = "wood", size = 0.35, tint = [0.52, 0.38, 0.27], rough = 0.8 }
```

Then the body itself. The capsule of `radius` and `height` is what bumps into walls. `hurt` is where a blow can land, and without it nobody can hit the figure:

```toml
# characters/wanderer.toml
model = "wanderer"
anims = "wanderer"          # anims/wanderer.toml
idle = "stand"              # the clip for doing nothing
scale = 1.0                 # 1.1 = ten per cent taller, movements grow with it
radius = 0.30
height = 1.8
weight = 95                 # kg: who pushes whom when two touch
gap = 0.15                  # m that a step forward leaves free before an opponent
breath = 1.0                # how deeply it gasps after running, 0 = not at all
print = [0, 0, 0]           # no footprints
# From bone to bone, and the radius in metres
hurt = [["hips", "chest", 0.20], ["chest", "head", 0.17], ["leg_l", "foot_l", 0.10], ["leg_r", "foot_r", 0.10]]

[life]
weight = 1.4                # starting, braking and landing go deeper into the knees. 1 = as a person

[cloth.cape]                # heavy wool instead of thin cloth
weight = 0.9                # kg per square metre
stiff = 0.25                # 0 = silk, 1 = leather
```

Look at it from the front without walking around it. In a second terminal, in the folder of the game:

```sh
skald look --at hero --side front
```

The picture is `cache/dev/look.png`. Run and stop: the cape swings on, and the knees give way more than before.

All keys are in [Characters](scene-format.md#characters), more about cloth in [Capes, coats and hair](moves.md#capes-coats-and-hair).

## 4. How it stands

A movement is a list of poses with a time in seconds. A pose says where hands, feet and hips are, not how the bones turn. x is right, y is up, forward is negative z, and lengths are for a person of 1.80 m. Angles are `[turn, bend, tilt]` in degrees: turn is positive to the left, **bend is negative forward** and positive back, tilt is positive to the left.

This figure waits with its weight on the left leg and the left hand on the hip:

```toml
# anims/wanderer.toml
# Axes: x right, y up, forward is negative z. Angles: turn, bend, tilt. More: skald docs animation
[stand]
loop = true
key = [
  { t = 0.0, hips = [-0.03, -0.03, 0], hips_rot = [-10, 0, 2], spine = [4, -2, 0], chest = [4, 0, -2], head = [2, -2, 0], hand_l = [-0.25, -0.42, -0.03], elbow_l = 45, hand_r = [0.27, -0.52, -0.05], elbow_r = 10, foot_l = [-0.10, 0, 0.02, 10], foot_r = [0.17, 0, -0.10, -22], knees = [2, 10], grip = [0.6, 0.35] },
  { t = 2.2, hips = [-0.035, -0.036, 0], chest = [4, 1.5, -2], head = [-4, -3, 0], hand_r = [0.28, -0.51, -0.05] },
  { t = 4.4, hips = [-0.03, -0.03, 0], chest = [4, 0, -2], head = [2, -2, 0], hand_r = [0.27, -0.52, -0.05] },
]
```

Save, and the figure takes the new pose. The second pose only names what changes, everything else stays as in the one before. The last pose is like the first, so that the round has no jump.

Now change one number and save again, for example `hand_l = [-0.25, -0.10, -0.03]`: the hand rises to the chest. This is how clips are made, one number after the other.

## 5. How it walks

The walk is added to the pose of `stand`. The left hand therefore stays near the hip and swings with the steps, and a figure that stands bent also walks bent. How fast it goes and how it starts and stops is in the script:

```lua
-- scripts/yard.luau
local player = require("skald/player")
player.new(world:find("hero"), {
    kind = "third",
    -- metres per second, times faster with the sprint key, and m/s² for starting and stopping
    move = { speed = 1.7, sprint = 2.4, jump = 4.8, accel = 9, stop = 12 },
    view = { dist = 3.8, pitch = 12 },
})
```

`accel = 9` makes a heavy figure that needs a moment. Try 40: it feels light and quick. Below about 2.4 m/s the figure walks, above it begins to run, and at 4.6 m/s it runs fully. Steps get longer by themselves, so the feet do not slide.

A few poses are played by themselves if there is a clip with the right name: `jump`, `land`, `dash`, `slide`, `crouch`, `wall` and `air`, see [`skald/move`](building-blocks.md#skaldmove). Recorded walks come later, with [Movement from recordings](moves.md).

## 6. A blow

Four more movements: how the figure stands in a fight, the blow, how it reels when it is hit, and how it falls.

```toml
# anims/wanderer.toml, add at the end
[guard]                     # turned to the right, so that the right arm has a way to go. Fists closed
loop = true
key = [
  { t = 0.0, hips = [0, -0.07, 0], hips_rot = [-24, -4, 0], spine = [6, -5, 0], chest = [6, -4, 0], head = [12, 4, 0], hand_l = [-0.12, -0.16, -0.36], hand_r = [0.16, -0.18, -0.26], elbow_l = 10, elbow_r = 12, foot_l = [-0.14, 0, -0.18, 8], foot_r = [0.16, 0, 0.18, -36], knees = [6, 12], grip = [1, 1] },
  { t = 0.8, hips = [0, -0.09, 0], hand_l = [-0.12, -0.18, -0.36], hand_r = [0.16, -0.20, -0.26] },
  { t = 1.6, hips = [0, -0.07, 0], hand_l = [-0.12, -0.16, -0.36], hand_r = [0.16, -0.18, -0.26] },
]

[jab]                       # draws back, strikes, returns
base = "guard"              # begins with the first pose of guard
key = [
  { t = 0.0 },
  { t = 0.16, ease = "raus", hips_rot = [-38, -2, 0], chest = [-8, -2, 0], head = [30, 2, 0], hand_r = [0.26, -0.14, -0.08], elbow_r = 24 },
  { t = 0.28, ease = "rein", hips = [0, -0.09, -0.10], hips_rot = [12, -8, 0], spine = [14, -6, 0], chest = [16, -6, 0], head = [-26, 6, 0], hand_r = [0.02, -0.06, -0.60], elbow_r = 8, foot_l = [-0.14, 0, -0.30, 8], move = [0, 0.30] },
  { t = 0.38, ease = "linear", hand_r = [0.00, -0.09, -0.58], move = [0, 0.34] },
  { t = 0.72, hips = [0, -0.07, 0], hips_rot = [-24, -4, 0], spine = [6, -5, 0], chest = [6, -4, 0], head = [12, 4, 0], hand_r = [0.16, -0.18, -0.26], elbow_r = 12, foot_l = [-0.14, 0, -0.18, 8] },
]
event = [{ t = 0.18, name = "drehen_aus" }, { t = 0.20, name = "an" }, { t = 0.38, name = "aus" }, { t = 0.50, name = "frei" }]

[reel]                      # hit hard: the trunk goes back, one step back
base = "guard"
key = [
  { t = 0.0 },
  { t = 0.10, ease = "raus", hips = [0, -0.12, 0.10], hips_rot = [-14, 12, 5], spine = [6, 14, 4], chest = [6, 10, 0], head = [4, -20, -6], hand_l = [-0.36, -0.22, -0.20], hand_r = [0.40, -0.26, -0.12], move = [0, -0.18] },
  { t = 0.32, hips = [0, -0.15, 0.06], hips_rot = [-18, -8, 0], spine = [6, -8, 0], chest = [6, -6, 0], head = [6, 8, 0], move = [0, -0.35] },
  { t = 0.75, hips = [0, -0.07, 0], hips_rot = [-24, -4, 0], spine = [6, -5, 0], chest = [6, -4, 0], head = [12, 4, 0], hand_l = [-0.12, -0.16, -0.36], hand_r = [0.16, -0.18, -0.26] },
]
event = [{ t = 0.55, name = "frei" }]

[fall]                      # onto the back
key = [
  { t = 0.0 },
  { t = 0.22, ease = "raus", hips = [0, -0.12, 0.12], hips_rot = [0, 10, 0], spine = [0, 12, 0], chest = [6, 14, 0], head = [0, -12, 0], hand_l = [-0.42, -0.10, -0.16], hand_r = [0.44, -0.06, -0.12] },
  { t = 0.62, ease = "rein", hips = [0, -0.76, 0.30], hips_rot = [8, 78, 0], spine = [0, 4, 0], chest = [4, 4, 0], head = [14, -4, 0], hand_l = [-0.52, -0.08, 0.02], hand_r = [0.56, -0.08, 0.04], exact = 1, foot_l = [-0.16, 0.05, -0.52, 14], foot_r = [0.20, 0.03, -0.46, -20] },
  { t = 0.74, hips = [0, -0.79, 0.32] },
]
```

`raus` and `rein` say how a pose is reached: slowing down, and speeding up. That is what gives the blow its weight. They are two of the [German words](getting-started.md#german-words-you-will-meet) in the formats, and so are the markers under `event`:

| Marker | At | Means |
|---|---|---|
| `drehen_aus` | 0.18 s | From here the figure no longer turns after its opponent: time to dodge |
| `an` | 0.20 s | The fist hurts from here |
| `aus` | 0.38 s | and no longer from here |
| `frei` | 0.50 s | The next blow may begin, before this one has ended |

`move` is the way forward in metres since the start of the clip, 0.34 m in the end. The figure stops before an opponent instead of walking through them.

Two sounds, one for the fist in the air and one for wood on wood:

```sh
skald sound new swing --like swing_stick
skald sound new thud --like hit_wood
```

A key:

```toml
# input.toml, add at the end
[[action]]
name = "attack"
keys = ["MouseLeft"]
pad = ["East"]
```

And the script. [`skald/combat`](scripting.md#skaldcombat) keeps the life of a fighter, listens to the markers and finds out whom the fist meets:

```lua
-- scripts/yard.luau
local player = require("skald/player")
local combat = require("skald/combat")
local board = require("skald/board")
local menu = require("skald/menu")

local hero, rival = world:find("hero"), world:find("rival") -- the rival comes in step 7, until then it is nil
local me = player.new(hero, {
    kind = "third",
    -- metres per second, times faster with the sprint key, and m/s² for starting and stopping
    move = { speed = 1.7, sprint = 2.4, jump = 4.8, accel = 9, stop = 12 },
    view = { dist = 3.8, pitch = 12 },
})
local f = combat.fighter(hero, { hp = 100, poise = 20, team = "player" })

-- The blow. The right hand hits everything within 0.3 m of it, and the figure turns after the opponent
local JAB = { clip = "jab", damage = 20, poise = 12, bone = "hand_r", radius = 0.3, turn = 300,
    swing = "swing", sound = "thud" }

local function again() world:load("yard") end

on("damage", function(ev) -- somebody was hit: splinters fly
    fx:burst({ kind = "funke", pos = ev.pos, count = 14, vel = ev.dir * 2, spread = 2, size = 0.01, life = 0.4,
        gravity = 6, color = { 6, 3, 1, 1 } })
end)
on("stagger", function(ev) -- too many blows in a short time
    if ev.f == f then f:action("reeling", "reel") end
end)
on("death", function(ev)
    hero:base("stand")
    if ev.f ~= f then
        board.banner("Well fought", 3)
        return
    end
    me.dead = true
    hero:play("fall", { hold = true })
    board.banner("You lie in the grass", 3)
end)
on("ai:level", function(ev) -- the rival has seen the hero, or gives up
    if not f:dead() then hero:base(if ev.level == "combat" then "guard" else "stand") end
end)

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again }) end
    f:update(dt, rival)
    if input:pressed("attack") and f:ready() then f:attack(JAB) end
    -- While a clip leads the body, the stick does not
    local busy = f.act ~= nil or f:dead()
    if me.held and not busy then me.move:reset() end
    me.held = busy
end
function draw()
    board.bar(f.hp / f.max_hp, { at = "bottom left", text = "Health", low = 0.35 })
    board.keys({ { "move", "Walk" }, { "attack", "Strike" }, { "sprint", "Run" } }, { secs = 14 })
end
```

Save and press the left mouse button. The figure draws back, strikes and takes a step. There is nobody to hit yet.

To see the blow at rest, photograph it. In the second terminal, `skald strip --code "world:find('hero'):play('jab')" --at hero --side right` puts its most important moments side by side into one picture and rewinds the game afterwards. If the arm is late or the feet stand oddly, change a number and take the picture again.

## 7. An opponent with the same body

The opponent uses the same model and the same movements. It gets a file of its own for what is different:

```toml
# characters/rival.toml
model = "wanderer"
anims = "wanderer"          # the same clips
idle = "stand"
radius = 0.30
height = 1.8
weight = 80
print = [0, 0, 0]
hurt = [["hips", "chest", 0.20], ["chest", "head", 0.17], ["leg_l", "foot_l", 0.10], ["leg_r", "foot_r", 0.10]]
```

Two colours, so that one can tell them apart:

```toml
# materials.toml, add at the end
[rival_body]
grain = true
a = { set = "wood", size = 0.35, tint = [0.95, 0.90, 0.80], rough = 0.8 }
[rival_cloak]
a = { set = "cloth", size = 0.16, tint = [0.05, 0.09, 0.22] }
cloth = true
two_sided = true
folds = 0.3
```

What it wants stands in a file too. `like = "melee"` is a finished fighter: it waits at its place, looks around, comes when it sees somebody, waits for an opening, strikes and searches when it has lost you. The file only says what this one does differently:

```toml
# minds/rival.toml
like = "melee"
team = "rivals"             # it fights every other team
hp = 60
poise = 20                  # so much a blow may shake it before it reels
speed = 2.8                 # m/s when it comes running
combo = 2                   # up to two blows in a row
rest = [1.2, 2.6]           # seconds of rest after them

[senses]
range = 8                   # metres it can see
fov = 150                   # degrees

[clips]
calm = "stand"
combat = "guard"
hurt = "reel"
death = "fall"

[[attacks]]                 # the same blow as yours, a little weaker
clip = "jab"
damage = 8
poise = 6
reach = [0, 1.3]            # metres to the opponent at which it is used
bone = "hand_r"
radius = 0.3
turn = 240
swing = "swing"
sound = "thud"
```

And it stands in the yard. `parts.mind` gives it its head, the script does not have to know about it:

```toml
# scenes/yard.toml, add at the end
[[entity]]
name = "rival"
character = "rival"         # characters/rival.toml
pos = [0, 0, -5]
rot = [180, 0, 0]           # looks at the hero
ground = true
paint = { wood = "rival_body", cloak = "rival_cloak" }   # other surfaces than the model has
parts.mind = { is = "rival" }                            # minds/rival.toml
```

Go closer. From about eight metres on it notices you, both take their guard, and it comes. Your three blows are enough, after two in a short time it reels. It needs thirteen.

When you ask yourself why it does something, ask it: `skald ai why rival` in the second terminal answers in a few sentences, with the reasons against what it did not do.

Now make it yours. `speed = 4.5` and `rest = [0.3, 0.8]` give an opponent that hardly leaves you a moment. `range = 3` gives one that can be surprised. A second one needs nothing but another `[[entity]]` with another `name` and place: their blows come at least 0.6 s apart, so that you can answer both.

## 8. A bot that tests it

A bot is a player made of a few lines. It goes to the rival and strikes, and tells whether the fight still works after your next change:

```lua
-- bots/yard.luau
-- scene: yard
-- time: 60
local hero, rival = world:find("hero"), world:find("rival")
on("death", function(ev)
    if ev.f.e == hero then fail("the hero fell") else pass("the rival fell") end
end)
return function()
    local way = flat(rival.pos - hero.pos)
    local far = vector.magnitude(way)
    if far < 0.01 then return {} end
    -- Like a stick: relative to the camera
    local to, ahead = way / far, vector.normalize(flat(cam.target - cam.pos))
    return {
        x = vector.dot(to, vector.cross(ahead, UP)),
        y = vector.dot(to, ahead),
        attack = far < 1.3 and math.floor(time.now * 4) % 2 == 0, -- press and let go
    }
end
```

```sh
skald check       # is everything there, and does every scene start?
skald test yard   # let the bot play, without a window
```

`skald check` may give the hint that `skald/combat` plays a sound `hieb` where a script names no other. Here every blow names its own under `swing`, so there is nothing to do. `skald test` without a name also runs the two bots of the meadow.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| `the idle clip 'stand' is missing in anims/wanderer.toml` | The name in `idle` and the name in square brackets are not the same |
| `times must ascend` | A `t` is smaller than the one before it |
| The figure leans back where it should lean forward | The middle number of the angle has the wrong sign: negative is forward |
| The blow goes through the opponent | `hurt` is missing in its file in `characters/`, or the clip has no marker `an`, or both have the same `team` |
| After one blow no other is possible | The clip has no marker `frei` and does not end, for example because it has `loop = true` |
| The rival stands and does nothing | The scene has no `[nav]`, `range` is smaller than the distance, or it looks the other way. `skald ai why rival` says which |
| Feet float or sink in | `ground = true` is missing at the entity. See [What characters walk on](scene-format.md#what-characters-walk-on) |

## What next

| You want | |
|---|---|
| your own model | `skald import figure.glb`, then `model` in `characters/wanderer.toml`: [Characters of your own](own-characters.md) |
| a sword in the hand | `[weapon]` in the [character file](scene-format.md#characters), and leave out `bone` in the attack: then the blade hits. `skald new duel --kind tactics` brings swords and clubs with it |
| all keys of a pose, layers, markers of your own | [Animation](animation.md) |
| recorded movements, also from Mixamo | [Recorded motion](motion.md) |
| to drag hands and feet with the mouse | [`skald edit`](editor.md#posing-by-hand) |
| opponents that guard, call each other, take cover | [Characters that think](ai.md), [Squads](squads.md) |
| an opponent with phases and announced blows | [Bosses](bosses.md) |
| somebody who fights at your side | [Companions](companions.md) |
| a face that looks and speaks | [Faces](faces.md) |
