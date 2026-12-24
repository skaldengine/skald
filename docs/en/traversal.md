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

That is all a game needs. A complete example is the scene `klettern` of the game `labor`: `scenes/klettern.toml` with its folder, `scripts/klettern.luau` and the bot `bots/klettern.luau` that plays the course.

A scene without a traversing character pays nothing for this.

## What a character does by itself

All lengths are for a person 1.80 m tall and grow with the character.

| Obstacle | Input | What happens | `e:moving()` |
|---|---|---|---|
| Up to `step` of the character | walk | An ordinary step | `foot` |
| Edge 0.42 to 1.3 m high | walk against it, or jump | Climbs up with one hand | `step_up` |
| Thin wall 0.35 to 1.3 m high | run, or jump | Vaults over it with one hand on top | `vault` |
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
