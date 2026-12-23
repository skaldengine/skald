# Planes

`plane = { … }` gives a loose body wings and an engine. It climbs, turns, glides and stalls by what the air does to its wings, on every computer in the same way. Forward is −z, like everywhere.

```toml
[[entity]]
name = "plane"
model = "plane"
pos = [0, 1.2, 0]
collider = { shape = "box", size = [0.6, 0.6, 3.2] }   # the hull, not the wings
mass = 900
plane = { speed = 60, stall = 22, accel = 5 }

[[vehicle]]             # the landing gear
name = "gear"
body = "plane"
power = 0
stiffness = 60
wheel = [
  { model = "wheel", at = [0, -0.8, -1.6], radius = 0.25, steer = true },
  { model = "wheel", at = [-1.1, -0.8, 0.5], radius = 0.3 },
  { model = "wheel", at = [1.1, -0.8, 0.5], radius = 0.3 },
]
```

```lua
local fly = require("skald/fly")
local me = fly.seat(world:find("plane"), { wheels = world:vehicle("gear") })
function tick(dt)
    me:drive(dt)
    me:look(dt)
end
function draw() me:hud() end
```

The models `plane` and `wheel` are not part of the engine: take your own, see [`skald import`](importing.md), or for a first try the `cube` that comes with `skald new mygame --kind empty`.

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

The entity needs a `mass` and a `collider`, or a [`boat`](scene-format.md#boats-and-things-that-float): that is a seaplane. A [`[[vehicle]]`](physics.md#vehicles) is its landing gear. The wind of the scene and of every [volume](physics.md#volumes) carries it along; a volume with `wind = [0, 6, 0]` is a thermal.

A plane at rest without power sleeps and costs nothing. One that flies is computed wherever it is, also beyond `far` of `[physics]`.

## In scripts

| | |
|---|---|
| `e:fly{ throttle, pitch, roll, yaw, flaps }` | Lever and stick. Pulling, rolling right and yawing right are positive, −1 to 1; `throttle` 0 to 1, below 0 it brakes, down to −0.3. What is missing stays as it was |
| `e.flight` | nil for everything that is not a plane. A table: `speed` through the air in m/s, `angle` of the wings to the air in degrees, `load` in g, `stalled`, `grounded`, `throttle`, `thrust` (what the engine gives now), `flaps` |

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

## `skald/fly`

`fly.seat(e, { … })` is a person with a device, a camera and a part of the screen. `me:drive(dt)` reads the device, `me:look(dt)` moves the camera, `me:hud()` draws speed, height, load and the lever, `me:cut()` puts the camera behind the plane at once.

| Option | Default | |
|---|---|---|
| `input`, `cam`, `pane` | those of the only player | As in [`drive.seat`](racing.md#several-people) |
| `wheels` | – | The `[[vehicle]]` under it: steers and brakes on the ground |
| `invert` | false | Pushing the stick forward raises the nose |
| `back`, `up` | 13, 3.2 | How far behind and above the plane the camera flies, m |
| `fov` | 52 | |

The movement stick banks and pitches. The actions `throttle`, `brake`, `rudder_left`, `rudder_right` and `flaps` are read if [`input.toml`](settings.md) has them. Without them `sprint` pushes the lever forward and `jump` pulls it back.

## What it does not do

The air acts on the plane as a whole, not on each wing, so it does not spin after a stall. There is no propeller wash, no ground effect and no thinner air at height. Damage does not change how it flies.
