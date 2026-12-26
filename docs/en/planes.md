# Planes

`plane = { … }` gives a loose body wings and an engine. It climbs, turns, glides and stalls by what the air does to its wings, on every computer in the same way. Forward is −z, like everywhere.

Take it for aeroplanes, gliders, jets and seaplanes. A dragon or a bird that somebody rides is an animal, see [Riding](riding.md#flying). A drone or an enemy that only has to float from place to place needs no wings: move it with `e.pos` along a way from [`nav:fly`](ai.md#nav-in-scripts).

## The first flight

This needs nothing but `skald new wings --kind empty`. The cube of that game plays the plane. It starts 80 m up at 45 m/s, so you do not have to take off yet.

```toml
# input.toml
only = []
[[action]]
name = "throttle"
label = { en = "More power" }
keys = ["ShiftLeft"]
pad = ["RightTrigger2"]
hold = true
analog = true
[[action]]
name = "brake"
label = { en = "Less power" }
keys = ["ControlLeft"]
pad = ["LeftTrigger2"]
hold = true
analog = true
[[action]]
name = "rudder_left"
label = { en = "Rudder left" }
keys = ["KeyQ"]
pad = ["LeftTrigger"]
[[action]]
name = "rudder_right"
label = { en = "Rudder right" }
keys = ["KeyE"]
pad = ["RightTrigger"]
[[action]]
name = "flaps"
label = { en = "Flaps" }
keys = ["KeyF"]
pad = ["North"]
```

```toml
# scenes/flight.toml
[env]
sun_height = 40
sun_strength = 8
moon = false
aurora = 0
exposure = 1
snowfall = 0
snow_cover = 0
fog = 0.002
[[object]]
model = "plain"
[[object]]
name = "plane"
model = "cube"
pos = [0, 80, 0]
collider = { shape = "box", size = [0.5, 0.5, 0.5], offset = [0, 0.5, 0] }
body = { mass = 900 }
plane = { speed = 60, stall = 22, accel = 5 }
```

```lua
-- scripts/flight.luau
local fly = require("skald/fly")
local plane = world:find("plane")
local me = fly.seat(plane)
function start()
    plane.speed = v3(0, 0, -45)
    plane:fly{ throttle = 0.8 }
    me.lever = 0.8
end
function tick(dt)
    me:drive(dt)
    me:look(dt)
end
function draw() me:hud() end
```

`skald play --scene flight` starts it. A and D bank, S pulls the nose up, W pushes it down, Shift and Ctrl move the power lever, Q and E are the rudder. At the bottom stand the speed in km/h, the height above the ground in metres and the load in g, with the lever as a line below.

Try three things. Bank to one side and pull gently: the plane flies a circle. Take the power away: it goes on as a glider and loses one metre of height for about ten metres of way. Pull at low speed until `STALL` flashes: the nose drops, and it catches itself when you let go.

## Wheels, take-off, landing

A plane that stands on the ground needs something to roll on. The hull below has three wheels, and the script gives them to `fly.seat`, which steers with them and brakes:

```toml
# scenes/flight.toml, instead of the plane
[[object]]
name = "plane"
model = "plane"
pos = [0, 1.2, 0]
collider = { shape = "box", size = [0.6, 0.6, 3.2] }   # the hull, not the wings
body = { mass = 900 }
plane = { speed = 60, stall = 22, accel = 5 }
vehicle = { power = 0, stiffness = 60 }

# the landing gear
[[object]]
name = "plane/nose_wheel"
model = "wheel"
pos = [0, -0.8, -1.6]
wheel = { radius = 0.25, steer = true }

[[object]]
name = "plane/left_wheel"
model = "wheel"
pos = [-1.1, -0.8, 0.5]
wheel = { radius = 0.3 }

[[object]]
name = "plane/right_wheel"
model = "wheel"
pos = [1.1, -0.8, 0.5]
wheel = { radius = 0.3 }
```

```lua
-- scripts/flight.luau
local fly = require("skald/fly")
local me = fly.seat(world:find("plane"), { wheels = world:vehicle("plane") })
function tick(dt)
    me:drive(dt)
    me:look(dt)
end
function draw() me:hud() end
```

The models `plane` and `wheel` are not part of the engine: take your own, see [`skald import`](importing.md), or for a first try the `cube` that comes with `skald new mygame --kind empty`. A wheel without a model works too and is not to be seen.

- **Take-off:** full power, straight ahead. Pull when the speed is a little above `stall`. The way needed is about `stall²  / (2 · accel)`: 48 m with the values above, 96 m with half the power. One step of flaps shortens it.
- **Landing:** little power, flaps, down in a flat glide. Shortly above the ground pull until the wheels touch. Then lever all the way back and hold it: the wheels brake, and the engine with up to 0.3 of its power.
- **On the ground** the movement stick and the rudder steer the wheels with `steer = true`. The wings carry nothing yet, so banking does nothing.

## `plane` in the scene file

The keys are those of a brochure. The engine works out lift and drag from them, so that the plane reaches its top speed and glides as far as it says.

| Key | Default | Meaning |
|---|---|---|
| `speed` | 60 | Top speed in level flight, m/s |
| `stall` | 22 | Lowest speed at which the wings still carry, m/s. Flaps lower it by a sixth |
| `accel` | 5 | Acceleration at full power from standing, m/s². 0 = a glider |
| `glide` | 10 | Metres forward for each metre of height without power. A glider has 30 to 50 |
| `load` | 4 | Load when the stick is pulled all the way, in g |
| `roll` | 110 | Degrees per second around the long axis |
| `steady` | 0.5 | 0 = stays in any attitude it is brought into and can be stalled, 1 = levels out by itself and never stalls |
| `spool` | 0.8 | Seconds until the engine does what the lever says. A jet needs 3 |

`speed` has to be at least 1.2 times `stall`, `stall` more than 1, `glide` and `load` at least 1.

Some planes to start from. Change them until it feels right:

| | `speed` | `stall` | `accel` | `glide` | `load` | `roll` | `steady` | `spool` |
|---|---|---|---|---|---|---|---|---|
| Trainer that forgives everything | 50 | 18 | 4 | 10 | 3 | 80 | 1 | 0.5 |
| Glider | 55 | 17 | 0 | 40 | 4 | 60 | 0.6 | – |
| Stunt plane | 90 | 25 | 11 | 8 | 9 | 300 | 0 | 0.4 |
| Heavy transport | 120 | 45 | 2.5 | 16 | 2.5 | 30 | 0.8 | 2 |
| Jet | 250 | 60 | 14 | 9 | 8 | 220 | 0.3 | 3 |

How small a circle can be follows from the speed: `speed² / (9.81 · tan(bank))`. At 40 m/s and a bank of 45 degrees the radius is 163 m, at 80 m/s it is 652 m. Make the world large enough for the plane, or the plane slow enough for the world.

The object needs a `body` with a mass and a `collider`, or a [`boat`](scene-format.md#boats-and-things-that-float): that is a seaplane. A [`vehicle`](physics.md#vehicles) with its wheels is the landing gear. The wind of the scene and of every [volume](physics.md#volumes) carries it along; a volume with `wind = [0, 6, 0]` is a thermal:

```toml
# scenes/flight.toml, add at the end
[[volume]]
name = "thermal"
shape = "sphere"
size = [60]
pos = [0, 90, -300]
wind = [0, 6, 0]
```

A seaplane has a hull that floats instead of wheels, and takes off from [water](scene-format.md#water-rivers-lakes-waterfalls):

```toml
[[object]]
name = "plane"
model = "seaplane"
pos = [0, 0.2, 0]
collider = { shape = "box", size = [0.7, 0.1, 2.0], offset = [0, 0.6, 0] }
boat = { size = [6.5, 1.4, 0.9], mass = 900 }
plane = { speed = 55, stall = 20, accel = 5 }
```

A plane at rest without power sleeps and costs nothing. One that flies is computed wherever it is, also beyond `far` of `[physics]`.

## In scripts

| | |
|---|---|
| `e:fly{ throttle, pitch, roll, yaw, flaps }` | Lever and stick. Pulling, rolling right and yawing right are positive, −1 to 1; `throttle` 0 to 1, below 0 it brakes, down to −0.3. What is missing stays as it was |
| `e.flight` | nil for everything that is not a plane. A table: `speed` through the air in m/s, `angle` of the wings to the air in degrees, `load` in g, `stalled`, `grounded`, `throttle`, `thrust` (what the engine gives now), `flaps` |

`e:fly` keeps its values until the next call, so a script that calls it once sets a course and the plane flies on by itself. On an entity without `plane` it reports `this entity has no plane = { … } in the scene`.

With the stick let go the plane keeps its direction. The stick asks for a load, not for an angle: half of it pulls as hard at low speed as at high speed, until the wings cannot give more.

An autopilot is a few lines:

```lua
local function autopilot(e, goal)
    local to = vector.normalize(goal - e.pos)
    local turn = wrap(yaw_to(e.pos, goal) - yaw_to(v3(), e.forward))    -- left is positive
    local bank = clamp(turn / 40, -1, 1) * -0.8                          -- how far the right wing should hang
    e:fly{
        throttle = 0.8,
        roll = clamp((bank + e.right.y) * 2, -1, 1),
        pitch = clamp((to.y - e.forward.y) * 2 + math.abs(bank) * 0.2, -0.5, 1),
    }
end
```

Call it in `tick` with the plane and the next point of its route: `autopilot(bird, route[i])`. Go on to the next point when `dist(bird.pos, route[i]) < 60`, which measures on the map and not in height. The points should be further apart than the circle it flies.

### Rings in the air

A course as a flying game has it. Every entity with the tag `ring` is a gate, in the order of their names, and the one that comes next glows:

```lua
-- scripts/flight.luau, add at the end
local score, board = require("skald/score"), require("skald/board")
local rings = world:all("ring")
table.sort(rings, function(a, b) return a.name < b.name end)
local at, began = 1, time.now
on_tick(function()
    for i, r in rings do r.glow = if i == at then 3 else 0.2 end
    local r = rings[at]
    if not r or not plane.alive or vector.magnitude(plane.pos - r.pos) > 12 then return end
    at += 1
    score.add("rings", 1)
    if at > #rings then board.banner(string.format("%.1f seconds", time.now - began), 5) end
end)
on("touch", function(ev)
    if (ev.a == plane or ev.b == plane) and ev.speed > 12 then
        fx:play("explosion", { pos = plane.pos })
        plane:remove()
        go(function() wait(2) world:load("flight") end)
    end
end)
```

`touch` reports how fast the two things met. Below 12 m/s it is a landing, above it a crash.

## `skald/fly`

`fly.seat(e, { … })` is a person with a device, a camera and a part of the screen. `me:drive(dt)` reads the device, `me:look(dt)` moves the camera, `me:hud()` draws speed, height, load and the lever, `me:cut()` puts the camera behind the plane at once. The right stick or the mouse look around, and the camera comes back 0.8 seconds after you let go. It never goes below 1 m above the ground, and at high speed the view gets up to 12 degrees wider.

| Option | Default | |
|---|---|---|
| `input`, `cam`, `pane` | those of the only player | As in [`drive.seat`](https://github.com/skaldengine/packages/blob/main/packages/cars/docs/drive.md#seats) |
| `wheels` | – | The `vehicle` of the plane: steers and brakes on the ground |
| `invert` | false | Pushing the stick forward raises the nose |
| `back`, `up` | 13, 3.2 | How far behind and above the plane the camera flies, m |
| `fov` | 52 | Vertical field of view in degrees |

An option with another name is an error: `fly.seat has no option 'zoom', see planes.md`. So is a thing without wings: ``fly.seat needs an entity with `plane = { … }` ``.

| Field | |
|---|---|
| `me.e` | The plane |
| `me.lever` | The power lever, 0 to 1. Read it, or set it for a start in the air |
| `me.flaps` | 0, 0.5 or 1. The action `flaps` goes on to the next |
| `me.stick` | What the stick gives now: x roll, y pitch, z rudder |
| `me:place(n, view)` | Another part of the screen and another camera, [`skald/players`](building-blocks.md#skaldplayers) calls it when somebody joins |

The movement stick banks and pitches. The actions `throttle`, `brake`, `rudder_left`, `rudder_right` and `flaps` are read if [`input.toml`](settings.md) has them. Without them `sprint` pushes the lever forward and `jump` pulls it back. A game whose `input.toml` begins with `only = []` has neither, so it needs `throttle` and `brake` as in [The first flight](#the-first-flight).

`me:hud()` draws in the part of the screen that belongs to the seat. Speed turns red and `STALL` flashes when the wings have let go. For a display of your own read [`e.flight`](#in-scripts).

## What it does not do

The air acts on the plane as a whole, not on each wing, so it does not spin after a stall. There is no propeller wash, no ground effect and no thinner air at height. Damage does not change how it flies.

## How to check it

```console
$ skald check                                   # wrong keys, impossible values
$ skald press throttle --frames 60 --after 120
$ skald eval "return world:find('plane').flight"
{"angle": 3.1, "flaps": 0.0, "grounded": false, "load": 1.0, "speed": 51.7, "stalled": false, "throttle": 0.8, "thrust": 0.8}
```

The numbers are an example, the names are what you get. A [bot](testing.md#bots) can fly with the autopilot from above: it calls `e:fly` itself and passes when the last ring is done.

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| ``plane: the entity needs `mass` and a `collider`, or a `boat` to float on`` | One of them is missing | Add it. The mass belongs into `body = { mass = 900 }` |
| `plane: speed must be at least 1.2 times stall, or it never takes off` | The two are too close | Raise `speed` or lower `stall` |
| The lever does not move | `only = []` in `input.toml`, and no action `throttle` | Add the actions |
| It rolls but never lifts off | It does not reach `stall`: the runway is too short, or the wheels rub | More `accel`, or `roll = 0` in the `vehicle` |
| It does not move at all on the ground | No wheels: the box lies on the ground and its friction is stronger than the engine | A `vehicle` with wheels, or a start in the air |
| It tips onto its nose when it brakes | The front wheel is too close to the middle | Move it forward |
| It flies tail first | The model looks to +z | Turn the model so that its nose points to −z |
| It drops out of a tight turn | The circle needs more load than the wings give at this speed | Faster, or less bank. `steady = 1` does not let it stall |
| It does not stay in the attitude one gives it | `steady` levels it out | Lower it, down to 0 |

## Where to go on

- [Physics](physics.md#volumes) for wind and thermals, [Vehicles](physics.md#vehicles) for the keys of the wheels
- [Sky and weather](weather.md#flying-through-clouds) for clouds one can fly through
- [Landscapes](land.md) and [zones](scene-format.md#zone-parts-of-a-large-world) for a world that is large enough
- [Weapons](weapons.md) for guns on the wings, [Playing together](networking.md) for several planes
