# Climbing, ropes and swimming

Characters can cross everything that is not a stair: walls, ledges, rock faces, tree trunks, narrow gaps, ladders, ropes and water. The engine feels its way along the real geometry, the same triangles and terrain that characters walk on. No markers are needed. Hands and feet are placed on what is found there, and the body stays outside of it.

```lua
local traverse = require("skald/traverse")
local hero = world:find("hero")
local body = traverse.new(hero)

function tick(dt)
    if not body:control(dt) then walk(dt) end   -- your own walking
    body:camera(nil, dt)                        -- instead of camera.follow
end
function draw() body:draw() end                 -- stamina and breath
```

That is all a game needs. A complete example is the scene `climbing` of the game `lab`: `scenes/climbing.toml` with its folder, `scripts/climbing.luau` and the bot `bots/climbing.luau` that plays the course.

A scene without a traversing character pays nothing for this.

Take something else if

- the figure only jumps from platform to platform: [`skald/move`](building-blocks.md#skaldmove) with coyote time, double jumps and wall jumps feels more direct,
- the game is 2D: the package [`platformer`](2d.md#the-package-platformer) or [2D games](2d.md),
- somebody else should cross a gap, such as an enemy: characters that walk by themselves cross gaps, ledges and ladders with the [navigation](ai.md).

## Step by step

This takes the game of `skald new mygame --kind thirdperson` and lets its figure climb. The scene, the keys and the script change.

**1. Things to climb.** Five models from rules, no download:

```sh
skald model new box --like crate
skald model new low_wall --like wall --size 4,1,0.4
skald model new block --like crate --size 3,2.1,2
skald model new tower --like crate --size 3,2.9,2
skald model new ladder --like ladder --size 0.52,2.9,0.06
```

```toml
# scenes/start.toml, at the end
[[prefab]]
prefab = "box"
pos = [4, 0, 23.5]
ground = true
[[prefab]]
prefab = "low_wall"
pos = [5, 0, 21]
ground = true
[[prefab]]
prefab = "block"
pos = [8, 0, 22.5]
ground = true
[[prefab]]
prefab = "tower"
pos = [8, 0, 26]
ground = true
[[prefab]]
prefab = "ladder"            # climbed from its −z side, so it leans on the front of the tower
pos = [9.1, 0, 24.94]
ground = true
```

**2. Keys.** This game has only a few of the built-in actions, and its `jump` lies on the space bar, where the built-in `dodge` lies too. Traversal lets go with `dodge`, so give it a key of its own:

```toml
# input.toml, at the end
[[action]]
name = "dodge"
keys = ["KeyC"]
pad = ["East"]
[[action]]
name = "block"               # the rope key on a gamepad
keys = ["KeyF"]
pad = ["LeftTrigger"]
```

**3. The body.** In `scripts/start.luau`, `skald/player` moves the figure and the camera. Take out its `require` and the call `player.new(hero, { … })`, and write this in their place:

```lua
-- scripts/start.luau
local traverse = require("skald/traverse")
local body = traverse.new(hero)

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    if vector.magnitude(way) < 0.1 then
        hero.vel = v3()
        return
    end
    local speed = if input:down("sprint") then 4.5 else 1.9
    hero.vel = vector.normalize(way) * math.min(vector.magnitude(way), 1) * speed
    turn(hero, yaw_to(v3(), way), 540, dt)
end
```

The line with `traverse.new` has to stand below the one that finds `hero`.

**4. Every frame.** At the beginning of `tick` and of `draw` in the same file:

```lua
function tick(dt)
    if not body:control(dt) then walk(dt) end
    body:camera(nil, dt)
    -- what stood here before
end
function draw()
    body:draw()
    -- what stood here before
end
```

**5. Try it.**

| Do | You see |
|---|---|
| Walk against the box | The figure puts a hand on it and climbs up |
| Run against the low wall | It vaults over |
| Jump in front of the block | It grabs the edge and pulls itself up |
| Jump in front of the tower | It leaps, hangs, and the ring for stamina appears. Forward pulls it up, `C` lets go |
| Walk against the ladder | It climbs, and gets off at the top |
| Stand at the brink of the tower, press `E` | It lowers itself and hangs |

**6. A wall to climb freely.** Add `climb = true` to the entity in `prefabs/tower.toml`. Now the figure climbs its sides wherever a hand finds a hold.

**7. Falling hurts.** Add a line outside of all functions:

```lua
on("fall", function(ev) if ev.damage > 0 then hero:damage(ev.damage) end end)
```

## What a character does by itself

All lengths are for a person 1.80 m tall and grow with the character.

| Obstacle | Input | What happens | `e:moving()` |
|---|---|---|---|
| Up to `step` of the character | walk | An ordinary step | `foot` |
| Edge 0.42 to 1.3 m high | walk against it, or jump | Climbs up with one hand | `step_up` |
| Wall 0.42 to 1.3 m high and at most 0.95 m thick | run, or jump | Vaults over it with one hand on top | `vault` |
| Edge up to 2.3 m | jump | Pulls itself up | `mantle` |
| Edge up to 3.15 m, or no room on top | jump | Jumps and hangs | `leap`, `hang` |
| Gap | run and jump | The jump picks its landing place and adjusts its speed by up to 30 %. It catches the far edge if it falls short. | `foot` |
| Brink | rope key | Lowers itself and hangs | `let_down` |
| Rock with `climb = true` | walk against it, or jump | Free climbing, each hand and foot on a hold that is really there | `climb` |
| Gap 0.36 to 0.74 m wide | walk into it | Turns sideways and squeezes through | `squeeze` |
| Something narrow such as a trunk | walk | Balances, arms out | `foot` |
| Slope steeper than `slope` | – | Slides down, `jump` gets off | `foot` |
| [Ladder](#ladders) | walk against it, rope key at the top | Climbs | `ladder` |
| [Rope](#ropes) | jump at it, rope key at the top | Hangs, climbs, swings. Against a wall: abseils. | `rope`, `rappel` |
| Water deeper than 1.3 m | – | Swims, dives | `swim`, `dive` |

While hanging, the stick shimmies along the ledge and around inner and outer corners. Up pulls up if there is room. Jump leaps to the next ledge in the direction of the stick: up, sideways, or behind. Down lets the feet look for a lower ledge.

On the way from one state to the next `e:moving()` returns the name of that movement for a moment: `reach_up`, `climb_up`, `climb_on`, `climb_out`, `rope_on`, `drop_to` or `catch`.

The hold has to stay where it is. If a script removes the ledge or the rock, or sets `climb = false` on it, whoever hangs there falls. `e:teleport`, setting `e.pos` more than a metre away, `e:fall`, `e:sit` and `e:mount` let go as well. `e.frozen = true` keeps a climber in place.

## Keys

| Action | Default | Meaning |
|---|---|---|
| `jump` | `jump` | Jump, leap to the next hold, push off, swim up under water |
| `drop` | `dodge` | Let go. In water: dive. |
| `fast` | `sprint` | Climb and swim faster, swing on a rope, slide down a ladder |
| `rope` | `use`, on a gamepad `block` | Throw the hook, let go of a rope, climb down at a brink |

`traverse.keys` holds the names and can be changed, for example `traverse.keys.drop = "block"`.

## `skald/traverse`

`traverse.new(e, options)`

| Option | Default | |
|---|---|---|
| `climb` | `"marked"` | Free climbing on things with `climb = true`. `"soil"`: also on steep terrain. `"none"`: never. |
| `auto` | true | Steps up, squeezes and gets on ladders without a key |
| `swim` | true | Without it the character walks on the bottom |
| `grab` | true | Reaches for edges and ropes in the air |
| `jump` | 6.2 | Upward speed of a jump in m/s, about 1 m high |
| `stamina` | 1 | How fast stamina drains, 0 = endless |
| `breath` | 30 | Seconds under water |
| `rope` | – | Character file of the rope that the hook pulls along. Without it there is no grappling hook. |
| `hook` | 14 | Reach of the hook in metres |
| `effects` | true | Spray, dripping, dust |
| `input`, `cam`, `pane` | `input`, `cam`, 1 | Whose keys, camera and picture these are, see [several players](#several-players) |

| Member | |
|---|---|
| `body:control(dt, held)` | Read the input and move. Returns true while the body is busy and the game must not move it. `held` replaces single inputs, for bots and staged moments: `{ y = 1, jump = true }`. `rope = true` is the rope key. |
| `body:camera(lock, dt)` | `camera.follow` with distance, height and limits for each state. Set them in `traverse.view`. |
| `body:draw()` | Rings for stamina and breath, a circle on the point the hook would hit |
| `body:target()`, `body:throw(point)`, `body:let_go()` | The grappling hook |
| `body.mode`, `body.stamina`, `body.breath` | State, and two numbers from 0 to 1 |
| `body:pay(x)` | Take stamina, for your own actions |
| `traverse.cost`, `traverse.leap` | Stamina per second in each state, and per jump |
| `traverse.fall_damage(speed)` | Speed on landing to damage. Replace it with your own rule. |

| Event | Fields | |
|---|---|---|
| `fall` | `who, height, speed, damage` | Landed after a fall. Below about 4 m `damage` is 0, from 12 m on it is above 100. |
| `exhausted` | `who` | Lost its grip |
| `drowning` | `who, dt` | Every frame without air |
| `traverse` | `who, what, value, speed` | Every change of state: `what` is the new `e:moving()`, `foot` when it lets go, or `jump`, `land` (`value` = height of the fall) and `splash` |

```lua
on("fall", function(ev) hero:damage(ev.damage) end)
```

#### Stamina and breath in numbers

`body.stamina` and `body.breath` go from 1 to 0. `traverse.cost` holds what a second in each state costs. The time in the last column is for the whole ring with `stamina = 1`:

| State | `traverse.cost` | Lasts |
|---|---|---|
| `climb` | 0.055 | 18 s |
| `hang` | 0.035 | 29 s |
| `rope` | 0.03 | 33 s |
| `dive` | 0.02 | 50 s |
| `rappel` | 0.015 | 67 s |
| `ladder`, `swim` | 0.012 | 83 s |

With `fast` it costs 1.8 times as much, without moving 0.45 times. Each jump and each leap takes `traverse.leap`, 0.06, on top. On the ground 0.35 a second comes back, so an empty ring is full after 3 s. Hanging, climbing and on a rope the figure lets go when nothing is left (`exhausted`). Swimming, diving and on a ladder it does not.

Breath drains only under water and is empty after `breath` seconds. Then the figure swims up by itself and `drowning` comes every frame. Above water it is full again after 2 s.

```lua
traverse.cost.climb = 0.03                   -- a stronger climber
traverse.leap = 0
local body = traverse.new(hero, { stamina = 0 })     -- or no stamina at all
```

`traverse.cost`, `traverse.view`, `traverse.keys` and `traverse.leap` are the same for all bodies of the game.

#### Falls in numbers

A fall is measured by the speed on landing. Bodies with traversal fall with 19 m/s². `fall_damage(speed)` is `((speed − 12.5) / 9) ^ 1.4 × 100`, never below 0 and at most 129:

| Height | Speed | `damage` |
|---|---|---|
| 4 m | 12.3 m/s | 0 |
| 6 m | 15.1 m/s | 18 |
| 8 m | 17.4 m/s | 43 |
| 10 m | 19.5 m/s | 70 |
| 12 m | 21.4 m/s | 98 |

`speed` and `damage` are only numbers in the event. Nobody is hurt until your script does it. From 7 m/s on the camera shakes.

#### The camera in numbers

`traverse.view.<state>` is `{ distance, height, side, fov }` in metres and degrees:

| State | Distance | Height | Side | Angle |
|---|---|---|---|---|
| `foot` | 4.2 | 1.45 | 0.35 | 52 |
| `hang` | 4.4 | 1.35 | 0.25 | 54 |
| `climb` | 4.6 | 1.30 | 0.25 | 54 |
| `ladder` | 4.2 | 1.35 | 0.35 | 54 |
| `rope` | 5.6 | 1.10 | 0 | 58 |
| `rappel` | 5.0 | 1.20 | 0.45 | 56 |
| `swim` | 4.6 | 1.30 | 0 | 55 |
| `dive` | 4.4 | 1.05 | 0 | 60 |
| `squeeze` | 2.4 | 1.50 | 0.30 | 54 |

All other states use `foot`. On a wall the camera turns by itself so that the way is visible. It waits for 1.6 s after the player has looked around.

```lua
traverse.view.foot = { 3.6, 1.5, 0.4, 55 }
```

#### How fast it goes

For a person of 1.80 m without `fast`: along a ledge 1.05 m/s, on a wall 0.85, on a ladder 0.95, up a rope 0.85 and down it 1.5, through a crack 0.75.

### Several players

Each player has a body of their own. In a [split screen](building-blocks.md#skaldplayers) it gets the device, the camera and the number of the picture:

```lua
players.start({
    most = 2,
    split = true,
    make = function(p)
        local e = world:spawn({ character = "runner", pos = v3(p.n * 2, 0, 0) })
        p.body = traverse.new(e, { input = p.input, cam = p.cam, pane = p.n })
    end,
    gone = function(p) p.body.e:remove() end,
})

function tick(dt)
    for _, p in players.list do
        local body = p.body
        body.cam, body.pane = p.cam, p.n                    -- the pictures move when somebody joins or leaves
        if not body:control(dt) then walk(body.e, p.input, dt) end
        body:camera(nil, dt)
    end
end
function draw()
    for _, p in players.list do p.body:draw() end
end
```

#### With a server

In a [network game](networking.md) the body takes the input of its player, and [`net.move`](networking.md#moving-the-own-figure) steers it. The server and the player's own program then both compute it, so the figure grabs a ledge at once, and the server corrects it if it was wrong:

```lua
local bodies = {}
local function body_of(e, p)
    if not bodies[e] then
        local eye = if p == net.me then cam else false      -- the camera only follows the own figure
        bodies[e] = net.keep(e, traverse.new(e, { input = p.input, cam = eye }))
    end
    return bodies[e]
end
net.move(function(e, input, dt, p)
    if not body_of(e, p):control(dt) then walk(e, input, dt) end
end)
function tick(dt)
    local e = net.me and net.me.figure
    if e and bodies[e] then bodies[e]:camera(nil, dt) end
end
```

- `net.keep` takes stamina and breath back with the figure when the server corrects it. They are not sent. Share them in an `e.net` field if others should see them.
- The view direction comes from `p.input.dir`, also for a body with a camera.
- `fall`, `exhausted` and `drowning` are heard on both sides. Take health away only where `net.server` is true.
- Only the server throws the grappling hook, because the rope is a new thing. Share it, for example with `match = "character:line"` in `net.toml`. The player sees it one ping later and climbs it ahead from then on.
- On a lift or a car the server and the player see the thing at slightly different places, so the figure is corrected more often there.
- Other players see the pose, the lean of the body and the rope, but not every hand on its hold.

Without `net.move` it works as well: switch traversal on only on the server, call `body:control(dt)` in its `tick`, share `body.free` in an `e.net` field, and leave the figure alone in `net.move` while it is false. Then everything on a wall answers one ping later. With `model = "rollback"` call `body:control(dt)` in `tick` everywhere.

## On things that move

Lifts, cars, crates above 25 kg and ladders fixed to any of them carry those who hang on or climb them. Whoever lets go or jumps off keeps the speed of the thing, up to 15 m/s.

## Ledges and rock

Anything with a collider can be climbed over. Use `shape = "mesh"` for rock, then hands find the edges that the picture shows. A ledge needs about 5 cm of depth to hang on.

| `[[entity]]` key | |
|---|---|
| `climb = true` | This surface can be climbed freely. Show it to the player with a material of its own. |
| `climb = false` | Nobody holds on to it, not even to its edges |

Scripts read and change it as `e.climb`. The holds for free climbing come from the surface: bulges, cracks and lips within reach of each hand and foot. A smooth wall works, but rock with relief of 5 to 15 cm looks best.

## Ladders

```toml
[[entity]]
model = "ladder"
pos = [4, 0, -2]                # its foot
rot = [90, 0, 0]
ladder = { height = 4.3 }
```

The ladder stands at `pos` and is climbed on its forward side (−z). It needs no collider, not even a model.

| `ladder` key | Default | |
|---|---|---|
| `height` | 3 | Metres up to where people get off |
| `width` | 0.44 | Between the stiles |
| `step` | 0.3 | From rung to rung, at least 0.05 |
| `first` | 0.3 | Height of the lowest rung |
| `round` | 0.016 | Radius of a rung, around which single fingers close |

Hands and feet go from rung to rung, so `step` and `first` have to match the model. Lean the entity with its pitch, and the climber leans along.

## Ropes

A rope is a character with a chain of bones, see [free-body creatures](scene-format.md#free-body-creatures), and a `rope` key:

```toml
[[entity]]
name = "swing"
character = "rope"              # characters/rope.toml: model = "rope", body = "spine"
pos = [0, 9, 4]                 # where it is tied
rope = {}
```

| `rope` key | Default | |
|---|---|---|
| `length` | 0 | Metres, 0 = as long as the model |
| `end` | – | Point where the other end is tied. Such a rope hangs in a curve and nobody climbs it. |
| `climb` | true | |
| `radius` | 0.018 | For lying on rock |

The rope hangs, swings in the wind, lies on edges and carries whoever holds on to it. With `fast` held, the stick swings in its direction. Jump leaves the rope with the speed it has. Several people can hang on one rope: each needs about 1.7 m of it, nobody climbs through anybody else, and whoever hangs further down pulls the others along. A free place on it has to be within reach, so wait until the one before has climbed up a little. A character next to a wall puts its feet against it and walks down. Ropes are calculated within 80 m of the camera and rest when nothing touches them. Further away, and on a server without graphics, a rope that somebody let go of still swings out.

**Grappling hook:** give entities the tag `grapple` and the module a rope: `traverse.new(hero, { rope = "line" })`. The model has to be at least as long as the reach of the hook. List it under `preload`. From your own code, `e:grapple(rope)` does the same with any rope whose start is within its length.

## Water

Every [`[[water]]`](scene-format.md#water-rivers-lakes-waterfalls) can be swum in. The current of a river carries swimmers along. They wade up to the chest, then swim. Under water the character goes where the camera looks. It climbs out at banks and walls whose edge is less than about 1 m above the water: swim against them.

Whoever was in the water is wet up to where it reached: darker, glossier cloth and skin that dry within a minute and a half. `e.wet` reads and sets it from 0 to 1, for rain for example. It works on every character and thing.

## Weapon, cape, clips

The weapon in the right hand goes to the back as soon as the hands are needed, and returns afterwards. Capes and skirts hang, and float under water.

The poses between the holds are ordinary [clips](animation.md) that come with the engine. A clip of the same name in the character's file replaces it:

`tr_vault`, `tr_mantle`, `tr_leap`, `tr_jump`, `tr_fall`, `tr_land`, `tr_hang` (feet on the wall), `tr_dangle` (feet free), `tr_climb` (also ladders), `tr_rope`, `tr_swing`, `tr_throw`, `tr_breast` (swimming), `tr_tread` (treading water), `tr_crawl` (fast), `tr_float` (under water), `tr_balance`, `tr_slide`, `tr_squeeze`.

### Recordings for climbing

Without anything else one pose serves every wall. With [recordings](motion.md) in the file of the character, each wall gets the one that fits it: by how high it goes, how far and how much the character turns.

```toml
# characters/hero.toml
[act.mantle]
clips = ["climb_1m", "climb_2m", "climb_from_hang"]
[act.vault]
clips = ["vault_*"]
```

| Name | When |
|---|---|
| `mantle` | Up onto something. Also for the next two, if they are not there |
| `step_up`, `climb_up` | A low step, and up from a ledge on which it hangs |
| `vault` | Over something, in one go |
| `leap`, `reach_up`, `catch` | From hold to hold, up to the next one, and out of the air to an edge |
| `let_down`, `drop_to` | Down over an edge, and to a hold further down |
| `climb_on`, `rope_on` | Onto a ladder or a rope |

A wall in a game is never as high as the one in the studio. So hands and feet are still on the holds of this wall, the body goes the way that was found for it, and the recording gives the rest: the trunk, the head, the elbows and knees, and the limbs that hold nothing. It keeps time with the climb. When the body pulls itself up, the recording does too, even if that takes twice as long there. The climb takes up to half as long again if the recording is slower, jumps up to 15 %. If nothing comes close, the built-in pose stays.

The recording should begin in front of the wall and end on top of it, with the hips rising on the way. A `tr_…` clip can be a recording as well. What repeats, hanging, going along a ledge or up a ladder, has one clip each and does not choose.

## Worked example: a tower with a hook

The hero climbs to a rope point, throws the hook, and a bot proves that it can be done. The rope is a character with a chain of bones, here `line`, at least as long as `hook`. `line` and `iron_ring` are models of your own, `skald model` has none of them.

```toml
# characters/line.toml
model = "line"
body = "spine"
radius = 0.02
height = 0.1
```

```toml
# scenes/tower.toml, in addition to ground, light and hero
preload = ["line"]           # above the first [section]: no other thing in the scene uses the model

[[entity]]
name = "ring"
model = "iron_ring"
pos = [0, 9, -6]
tags = ["grapple"]
```

```lua
-- scripts/tower.luau
local traverse = require("skald/traverse")
local hero = world:find("hero")
local body = traverse.new(hero, { rope = "line", hook = 12 })
local HELP = {
    foot = "", hang = "Jump: up or across", climb = "Jump: leap", rope = "Sprint: swing, jump: off",
}

on("fall", function(ev) if ev.damage > 0 then hero:damage(ev.damage) end end)
on("exhausted", function(ev) print(`{ev.who.name} lost its grip`) end)

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    hero.vel = if amount < 0.1 then v3() else vector.normalize(way) * amount * 4
    if amount >= 0.1 then turn(hero, yaw_to(v3(), way), 540, dt) end
end
function tick(dt)
    if not body:control(dt) then walk(dt) end
    body:camera(nil, dt)
end
function draw()
    body:draw()
    local text = if body.aim then "Rope key: throw the hook" else HELP[body.mode]
    if text and text ~= "" then ui:text(960, 960, text, { size = 28, align = 0.5 }) end
end
```

A thing is a target if it has the tag, is in the picture, 2.5 m to `hook` away from the shoulders of the hero and at least 1.2 m above them, and nothing stands between. `body.aim` is that thing, or nil. If several fit, the one that the stick or the view points at wins. After `let_go` the rope dissolves within half a second.

## Without the module

| Method | |
|---|---|
| `e:traverse(options)` | Switch it on: `climb, auto, swim, grab, jump` as above. `e:traverse(false)` switches it off. For people only, [animals](beasts.md) have no hands. |
| `e:steer{ x, y, view, jump, drop, fast, rise, sink }` | What it wants in this frame. `x` and `y` go from −1 to 1, `view` is the direction of the camera. Say it again every frame, or for every input in [`net.move`](networking.md#moving-the-own-figure). |
| `e:moving()` | State, see the table at the top. `"off"` without traversal |
| `e:leaps()` | How often it has jumped so far, from the ground or from one hold to the next |
| `e:release()` | Let go, whatever it is doing. The event `traverse` says `foot` |
| `e:grapple(rope)` | Throw a hook to the start of this rope entity. Returns false if it is too far. |
| `e:grips()` | Measures the last frame in metres: `deep` = how far a body part (`part`) is inside rock, `slip` = how far a hand or foot slid on its hold, `miss` = how far one is off its hold (`limb` names the worst). For bots. |
| `world:ledge(from, dir, { low, high, reach })` | The first edge in this direction: `{ pos, normal, depth, room, back, entity }`. `room` is a place to stand on top, nil if there is none. `low`, `high` and `reach` are at most 50 m. It measures with the body of a character that has traversal, so the scene needs one, otherwise the answer is nil. |

```lua
-- bots/climb.luau: fails if the hero sinks into the rock
local g = world:find("hero"):grips()
if g.deep > 0.03 then fail(`{g.part} is {g.deep} m inside the rock`) end
```

Bots, replays and rewinding work as everywhere else: the same input gives the same movement.

## Check it

```sh
skald eval "return world:find('hero'):moving()"       # "foot", "hang", "climb", …
skald eval "return world:find('hero'):grips()"        # deep, slip, miss in metres
skald press jump --move "0;1" --frames 30             # forward and jump
skald look --at hero --side left
```

In your own bot, say what should have happened, not only that nothing broke:

```lua
-- bots/tower.luau
-- scene: tower
-- time: 30
local hero = world:find("hero")
local low, hung = hero.pos.y, false
return function(dt)
    if hero:moving() == "hang" then hung = true end
    if hung and hero:moving() == "foot" and hero.grounded and hero.pos.y > low + 2 then
        pass("on top of the tower")
    end
    -- forward, and the jump button twice a second. Input is relative to the camera
    return { y = 1, jump = math.floor(time.now * 4) % 2 == 0 }
end
```

`skald test` fails it if it does not reach `pass` within the time.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| The figure runs against a wall and nothing happens | The wall has no `collider`, or `climb = false`. Above 1.3 m it needs `jump`, above 3.15 m a hold in between or `climb = true` |
| It hangs but does not pull itself up | No room on top: something lies there, or the top is narrower than the figure. It can still go sideways or leap |
| It does not grab the edge at all | The edge is round or slopes: a ledge needs about 5 cm that are nearly level. With `shape = "box"` the edge is where the box ends, not where the picture does |
| Hands grab the air beside the rock | The collider is larger than the model. Use `shape = "mesh"` |
| It steps onto every small wall by itself | `auto = false`, then only the jump key does |
| `drop` or the rope key does nothing | `only` in `input.toml` leaves the action out. See [step 2](#step-by-step) |
| Space jumps and lets go at the same time | `jump` and `dodge` lie on the same key |
| The figure stands still on the ground | `body:control` returned false and nobody walks: `walk` has to set `e.vel` |
| It walks while it hangs | The game sets `e.vel` although `control` returned true, or `skald/player` still moves the same figure |
| The hook finds no target | The tag `grapple` is missing, the point is less than 1.2 m above the shoulders, further than `hook`, outside the picture or behind something |
| The hook is thrown, but nobody hangs on it | The rope is shorter than the way to the point |
| It walks on the bottom of the lake | `swim = false`, or the water is less than 1.34 m deep |

| Message | What to do |
|---|---|
| `this character has no traversal yet. Call hero:traverse() once first` | `e:steer` and its relatives need `traverse.new(hero)` or `hero:traverse()` before |
| `hero:traverse: climb is "marked", "soil" or "none", not "all"` | |
| ``hero:traverse needs a character with arms and legs, not an animal or one with `body` `` | It works with a human skeleton. For animals see [Beasts](beasts.md) |
| `'crate' is not a character` | The entity has `model` instead of `character` |
| `ladder: height and width have to be greater than 0, step at least 0.05 m` | |

## Limits

- Only for figures with a human skeleton.
- Enemies do not use it by themselves. A script can steer any figure with `e:steer`. On its way with `e:go_to` a character takes the ledges, gaps and ladders of the [navigation](ai.md) instead, with clips of its own in the event `hop`.
- Edges are looked for up to 3.15 m above the feet. Nobody runs up or along walls: that is in [`skald/move`](building-blocks.md#skaldmove).
- In a network game other players do not see every hand on its hold.
