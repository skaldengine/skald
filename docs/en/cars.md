# Cars

A car is a text file. `cars/gt.toml` holds masses, springs, tyres, engine, gearbox, brakes and wings in the units of a data sheet, and the car then drives the way such a car drives: weight shifts under braking, tyres slide when they are asked for too much, get hot and wear, the turbo comes late, a kerb kicks. Tracks, opponents and races have a page of their own: [Racing](racing.md). So do cars that fill the roads of an open world: [Traffic](traffic.md).

Cars are switched on by the package [`cars`](#the-package-cars): `skald package add cars` in the folder of the game. Games of the kind `racing` have it already.

```toml
# cars/kestrel.toml
preset = "gt"                # start from hatchback, muscle, gt, rally, kart, truck, bike, bicycle or tank
title = "Kestrel R"
model = "kestrel"            # the body, wheels are models of their own
mass = 1435
[engine]
torque = [[1000, 280], [3000, 400], [6250, 470], [8400, 430], [9000, 400]]
```

```toml
# scenes/ring.toml
[[entity]]
name = "player"
car = "kestrel"
pos = [0, 0, 0]
ground = true
```

```lua
local drive = require("@cars")
function tick(dt)
    local car = world:find("player").car
    drive.input(car, dt)                 -- keyboard or gamepad
    drive.camera(car, dt)                -- chase, cockpit, bonnet, TV
end
```

Sound, tyre marks, dust, spray and sparks come with the car, no script is needed for them. In snow and other soft ground the wheels press ruts next to the camera, and grass bends under a car and in its wind.

For carts, wagons and trolleys that only have to roll there is the simpler [`[[vehicle]]`](physics.md#vehicles).

The physics takes at least 480 steps per second inside every frame. It uses no random numbers and no clock of its own, so recordings, rewinding and tests stay exact. A scene without cars pays nothing.

## Your first car on your own track

Ten minutes, five small files, starting from a game that already has karts, colours for the road and keys:

```sh
skald new mycup --kind racing
cd mycup
```

**1. The car.** It takes everything from the kart and gets a stronger engine. The models come with the game.

```toml
# cars/mine.toml
preset = "kart"
title = "Mine"
model = "kart"
[front]
wheel = "kart_front"
[rear]
wheel = "kart_rear"
[engine]                     # rpm and Nm at full throttle
torque = [[2500, 11], [5000, 18], [7000, 23], [9500, 27], [11500, 25], [13000, 20], [15500, 12]]
```

`skald car compare kart mine` puts both side by side, without opening a window. The numbers are explained [below](#measuring-a-car).

**2. The track.** A line of points in metres, with x to the right and z towards you. The first ones lie on a straight, and the last one leads back to the first.

```toml
# tracks/mine.toml
title = "Mine"
width = 9
start = 45                   # the line, this many metres after the first point
columns = "x z y"
points = """
 0   50 0.03
 0    0 0.03
 0  -40 0.03
14  -72 0.03
44  -74 0.03
60  -50 0.03
52  -20 0.03
58   12 0.03
76   40 0.03
62   72 0.03
30   84 0.03
 6   76 0.03
"""
[grid]
slots = 8
gap = 4
[[kerb]]
from = "auto"                # at every corner
```

`skald track check mine` says what is wrong with it and how to fix it, `skald track show mine` draws it from above with the speed your car reaches. Move a point and look again.

**3. The scene.** Ground, light and your car. The others are added by the race.

```toml
# scenes/mine.toml
track = "mine"
[env]
sun_angle = 238
sun_height = 38
sun_color = [1.0, 0.88, 0.70]
sun_strength = 8.5
moon = false
aurora = 0.0
zenith = [0.085, 0.20, 0.46]
horizon = [0.60, 0.58, 0.56]
fog = 0.0028
exposure = 0.95
snowfall = 0.0
snow_cover = 0.0
[sound]
ground = "grass"             # what the wheels meet beside the road
[camera]
pos = [-4, 2, 40]
target = [0, 1, 20]
[[entity]]
name = "plain"               # the ground, 3 cm below the road
model = "plain"
pos = [37, 0, 4]
[[entity]]
name = "player"
car = "mine"
pos = [0, 0.05, 20]
```

**4. The race.** The script has the name of the scene.

```lua
-- scripts/mine.luau
local drive = require("@cars")
local race = require("@racing")
local menu = require("skald/menu")
local player = world:find("player")

function start()
    race.start({ cars = { player }, rivals = 3, laps = 3, level = 0.7 })
end
function tick(dt)
    if input:pressed("pause") then menu.pause() end
    drive.input(player.car, dt)
    drive.camera(player.car, dt)
end
function draw()
    race.hud({ names = { player = "You" } })
    drive.hud(player.car)
end
```

**5. Drive.** `skald check` reads all files, `skald play --scene mine` starts the race. With `skald dev --scene mine` instead, every file you save shows at once, the track and the car included. `start = "mine"` in `game.toml` makes it the scene the game begins with.

From here: other tyres, wings or a gearbox are a line each in `cars/mine.toml`, see the tables below. For a road car take `preset = "gt"` and your own models: [`skald import`](importing.md) brings them in. Walls, gravel traps, pit stops and opponents are on the page [Racing](racing.md).

## `cars/<name>.toml`

Everything is optional. What is missing comes from `preset`, and without one from the hatchback. `skald car list` shows all cars, `skald car test <name>` drives one over a test field and prints its [numbers](#measuring-a-car).

A car that stands in a scene is loaded with it. One that only a script creates has to be listed under [`preload`](scene-format.md#gametoml). If the player chooses it, name it with the [change of scene](scripting.md#models-for-one-visit) instead, then only the cars of this race are loaded.

The origin of a car is on the ground, in the middle between the axles. Forward is −z. With `height = ""` in `game.toml` or in the scene a car stands on flat ground at height 0 without any collider, with `"none"` only on roads and colliders.

| Key | Meaning |
|---|---|
| `preset` | Starting values |
| `title` | Name for menus |
| `mass` | kg, ready to drive, with driver |
| `balance` | Share of the weight on the front axle, 0.5 = even |
| `centre` | Height of the centre of gravity above the ground, m |
| `size` | Length, width, height in m. The body that hits walls, and the base for the inertia |
| `clearance` | Free space under the floor, m |
| `wheelbase` | Distance between the axles, m |
| `tank` | Litres of fuel. 0 = never runs dry. A dry tank stops the engine. The weight of the fuel is not simulated |
| `inertia` | Around pitch, yaw and roll in kg m². Without it, it is estimated from size and mass |
| `model`, `paint` | Model of the body, materials to exchange as in [`[[entity]]`](scene-format.md#entity-a-thing). A preset brings none: without `model` nobody sees the car, though it drives |
| `eyes` | Eyes of the driver for the cockpit camera, `[x, y, z]` |

### `[front]` and `[rear]`

| Key | Meaning |
|---|---|
| `track` | Distance between the two wheels, m |
| `radius`, `width`, `wheel_mass` | Of one wheel: m, m, kg |
| `wheel` | Model, its axle lies along x and its outside faces +x. It is turned by 180° for the left side |
| `caliper` | Model that steers and springs but does not turn. It is turned for the other side as well, so one behind the axle on the right lies before it on the left |
| `wheel_left`, `caliper_left` | Models for the left side, so that writing reads the right way round and a caliper lies on the same side of its axle. They are used as they are and not turned: the outside faces −x. Without them the left side shows the model of the right one, turned. Not with [`[lean]`](#lean) |
| `tyre` | `road`, `sport`, `semi`, `slick`, `rain`, `gravel`, `offroad`, `kart`, `truck`, `bike`, `bicycle`, `belt`, or one of the game's [own](#tyres) |
| `spring` | N/mm at the wheel |
| `damping` | `[pressing in, letting out]`, 1 = critical. Fast bumps are damped less, as in a real damper |
| `bar` | Anti-roll bar, N/mm at the wheel. More at the front makes the car push, more at the rear makes it turn |
| `travel` | `[in, out]` in m from standing |
| `camber`, `toe` | Degrees. Negative camber leans the top inwards, positive toe points the front inwards |
| `gain` | How much of the roll of the body the suspension takes out of the camber, 0–1 |
| `roll_centre` | Height in m |
| `anti` | How much of the diving and squatting the links take up, 0–1 |

### `[lean]`

Motorcycles and bicycles lean into a bend. Start from `preset = "bike"` or `preset = "bicycle"`.

| Key | Meaning |
|---|---|
| `most` | 48. Degrees it leans at most. A little later the pegs touch down |
| `quick` | 150. How many degrees per second the rider throws it over |
| `rider` | 0. Share of the rider in `mass`. 0.3 on the motorcycle, 0.86 on the bicycle |
| `reach` | 0. How far the rider moves to the inside of a bend, m. With their weight there, the machine needs less lean for the same bend |
| `throws` | 0 = never. Speed of a crash in m/s from which it falls over and [throws the rider off](#thrown-off) |

In a jump the rider brings both wheels down together. With the steering help, and for drivers of the computer, they also turn the bars into a slide instead of being thrown off.

```toml
# cars/hornet.toml
preset = "bike"
model = "hornet"              # with the rider on it, or the rider as cabin.driver
[front]
wheel = "hornet_front"        # one wheel per axle, in the middle
[rear]
wheel = "hornet_rear"
```

It is computed with two half wheels per axle, close together, so `spring`, `wheel_mass` and the `spring` of the tyre are those of one half. `steer` is the lean the rider wants, the handlebar follows the lean the machine really has. The rider keeps the balance with a limited force: who leans farther than the tyres hold, or gets hit, falls and slides on. `car.fallen` tells it, `car:reset()` on a track or `car:place(car.pos)` picks it up; drivers do so by themselves. With `help` from 0.5 it leans only as far as the tyres hold, and the wheels stay on the ground when you brake or accelerate; with 1 it does not fall. No model comes with the engine, but `skald recipe vehicle_two` shows a motorcycle, a bicycle and a bulldozer with everything that belongs to them.

The rider is not a statue. They hang off to the inside of a bend, push back when they brake, crouch at high speed, and stand up over bumps, in a jump and to push off on a bicycle. That moves the model `cabin.driver`, and in the same way a character that [sits](#getting-in) on the machine. `car.rider` tells how far, from −1 to 1: `x` to the right, `y` up from the saddle, `z` back.

The bicycle has legs instead of an engine: `electric = true`, no `drag` so that it rolls freely, a `torque` that ends at the fastest pedalling, and `sound = "none"`. Its rpm are those of the pedals, and `cabin.crank` turns with them.

### Thrown off

When the machine falls over, `on("thrown", …)` reports `e.who` (the machine), `e.by` (the character on it, or nil), `e.speed` (m/s before the crash) and `e.pos`. With `throws` above 0, a character that sat on it with `e:sit` flies on at the speed it had, falls, and gets up again. Getting back on is up to the script:

```lua
on("thrown", function(e)
    if not e.by then return end
    go(function()
        wait(4)                                    -- it falls and gets up
        e.who.car:place(e.who.car.pos)             -- stands the machine up
        e.by:sit(e.who, SEAT)                      -- the same seat as at the start
    end)
end)
```

### `[belts]`

Belts instead of wheels, for a tank, a digger, a snow groomer. Start from `preset = "tank"`. Both belts turn at their own speed: it steers with the difference, turns on the spot with `steer` alone, and scrubs across the ground as it does. A belt bridges ditches shorter than itself and climbs steps up to about `clearance`.

```toml
# cars/digger.toml
preset = "tank"
model = "digger"
[belts]
roller = "digger_roller"      # one road wheel
link = "digger_link"          # one link
links = 72
front = { at = [-2.65, 0.80], radius = 0.33, model = "digger_idler" }
rear = { at = [2.60, 0.76], radius = 0.31, model = "digger_sprocket" }
```

| Key | Meaning |
|---|---|
| `turn` | Degrees per second it turns on the spot. The faster it drives, the less it turns, so that it does not slide |
| `force` | kN the steering puts into each belt at most. Too little, and a heavy one only turns while it drives |
| `rollers`, `roller` | Road wheels on each side, 2–20, and the model of one: the axle along x, the outside towards +x |
| `links`, `link` | Links in one belt, 8–160, and the model of one: it lies flat along z, its tread down, with the origin in the tread. Every link is a thing of its own, so use few and long ones for a vehicle that appears often |
| `front`, `rear` | The wheels at the ends: `at = [z, height]` of the axle from the origin of the car, `radius`, `model` |

Each of the four wheels of the [car](#carsnametoml) is one half of a belt here. `wheelbase` is therefore half of the length on the ground: the belt lies from −`wheelbase` to +`wheelbase`. `track`, `radius` and `width` are those of the road wheels and the belt, `spring` and `wheel_mass` belong to one half. The tyre `belt` holds well on loose ground and rolls heavily; belts sink in less than wheels. `drive.layout` stays `all`. `car.belts` is `{ left, right }`, the speed of both belts in m/s.

Drivers and `car:course` steer it like any other car. A tank does not crush other cars: it pushes them.

### `[steering]`

`lock` (degrees at the wheel), `ackermann` (0–1), `caster` (degrees), `scrub` (m between the steering axis and the middle of the tyre: with much caster it lifts the inner rear wheel, which is how a kart turns), `turns` (of the steering wheel from end to end: 2 = 720 degrees. The wheel in the cockpit turns that far, and so does a [real one](#a-steering-wheel-that-pushes-back)).

`[steering.force]` sets what a [steering wheel with force feedback](#a-steering-wheel-that-pushes-back) tells the hands.

### `[engine]`

| Key | Meaning |
|---|---|
| `torque` | `[[rpm, Nm], …]` at full throttle, with a turbo at full pressure |
| `idle`, `limit` | rpm |
| `inertia` | kg m² of everything that turns with the crank |
| `drag` | Nm of the engine brake at the limit |
| `turbo` | `{ share = 0.45, from = 2500, lag = 0.4 }`: this share of the torque needs pressure, which builds up from this speed within this many seconds |
| `electric` | true = no idle, no gears needed, torque from standstill |
| `sound` | `i3`, `i4`, `i5`, `i6`, `f4`, `f6`, `v6`, `v8`, `v8flat`, `v10`, `v12`, `diesel`, `kart`, `electric`, `none` |
| `loud`, `rough` | 0–1: exhaust and character |

### `[gearbox]`

`gears` (list of ratios), `final`, `reverse`, `shift` (seconds without drive), `kind` (`manual`, `auto`, `dual`: no gap in the drive), `efficiency`.

### `[drive]`

`layout` (`front`, `rear`, `all`), `split` (share of the front with `all`), and three locks `front`, `rear`, `centre`, each `{ power = 0.4, coast = 0.2, preload = 60 }`: the share of the torque that locks the two sides, on and off the throttle, and Nm that always do.

### `[brakes]`

`torque` (Nm of all wheels together), `balance` (share of the front), `hand` (Nm of the handbrake), `abs` (whether the car has it).

### `[aero]`

`drag` (c·A in m²), `front`, `rear` (downforce c·A in m², negative = lift), `draft` (0–1, how much of a hole it leaves for the car behind).

### `[cabin]` and `[lamps]`

Models that belong to the car but are not part of its body. All are optional and use the axes of the car.

| Key | Meaning |
|---|---|
| `cabin.wheel`, `cabin.at`, `cabin.tilt` | Steering wheel, which turns: its middle is the origin of the model and the side towards the driver faces +z. Place in the car and degrees it leans forward |
| `cabin.driver` | Who sits in it. Not drawn from the cockpit camera, nor with `car.manned = false` |
| `cabin.crank`, `cabin.crank_at` | Model of the crank with its pedals, the axle along x through the origin, and its place. It turns while the car is driven, so it is for a bicycle |
| `cabin.glass` | The windows: single sheets of [thin glass](transparency.md#which-kind-for-what), so that one sees the inside. Not drawn from the cockpit camera |
| `cabin.clear` | false. true = drawn from the cockpit camera too, with drops, dirt and reflections. Only for windows of real glass; it costs what [a windscreen](transparency.md#cost) costs |
| `cabin.glass_holds` | 0 = never. Speed of a crash in m/s at which all windows burst. Their model must be in [`breakables.toml`](physics.md#panes), best with `pattern = "crumbs"`. The event `part` then has the name `glass`, `car:repair()` puts new ones in |
| `lamps.brake`, `lamps.front`, `lamps.reverse` | Models with an `emissive` material. In the body of the car such a material always glows: instruments. Their [`glow`](scene-format.md#entity-a-thing) follows the pedal, `car.lights` and the reverse gear |
| `lamps.beam`, `lamps.beam_at` | 0, `[0, 0.65, -2.1]`: power of the light both headlamps throw together, 1 = 10 candela, and where it starts. 1500 is a good low beam |
| `lamps.glow` | `[0.12, 1.0]`: of the brake lamps with the lights on, and when braking |
| `lamps.breaks` | 0 = never. Speed of a crash in m/s from which the lamps at that end stay dark until `car:repair()`. Reported as `on("part", …)` with the name `front lamps` or `rear lamps` |

### `[[wiper]]`

```toml
[[wiper]]
model = "kestrel_wiper"     # lies along +x, pivot in its origin, the glass on its −z side
at = [0, 0.82, -0.87]       # pivot, in the axes of the car
rot = [180, -63, 0]         # at angle 0
reach = [0.1, 0.56]         # m from the pivot: this part of the blade touches the glass
swing = [22, 158]           # degrees: at rest and at the other end
```

Wipers clear the drops from `cabin.glass`. They start by themselves when it rains, slowly with pauses in a drizzle, without a pause in a downpour. `car.wipers = 0.5` sets them by hand, 0 = off, 1 = fastest, `nil` = by the rain again.

### `[[part]]`: what can come off

```toml
[[part]]
name = "front bumper"
model = "kestrel_bumper"
at = [0, 0, 0]              # in the axes of the car
side = "front"              # front, rear, left, right, top
holds = 5                   # speed of a crash in m/s that tears it off, 6 without it
mass = 6
half = [0.8, 0.15, 0.2]     # the box it collides as once it lies on the road: half its edges, [0.4, 0.1, 0.2] without it
middle = [0, 0.4, -2.0]     # and its middle, seen from the origin of the model
```

Below that speed it hangs askew first. `car:repair()` puts everything back. A car that gets stuck on top of such a part, or on a tree it knocked over, slides off it after a second on the pedals.

What a car hits gives way too. Things in [`breakables.toml`](physics.md#things-that-break) break, and a car that goes through a fence loses only the speed the fence cost and is hurt accordingly. The trunks of a [landscape](land.md#biomes) snap if they are thin: about 20 km/h for 10 cm, 130 km/h for 20 cm, and nothing gets through 30 cm. In `impacts.toml` the body of a car is the material `car`.

### Tyres

A tyre is a table in the car file or a file in `tyres/`:

```toml
[tyre.rain2]
like = "rain"
grip = 1.02
```

| Key | Meaning |
|---|---|
| `like` | Starting values |
| `grip` | Friction at normal load on dry asphalt |
| `peak` | `[degrees, slip]` at which it holds best |
| `slide` | Share of the grip that is left when it slides |
| `stiff` | How sharply the force rises before the peak, 1.5–3 |
| `load` | Grip lost when the load doubles, 0–0.4 |
| `heat` | `[best, window]` in °C |
| `wear` | 1 = a road tyre |
| `wet`, `loose` | Grip on wet asphalt and on gravel, grass, sand, relative to `grip` |
| `spring` | N/mm of the tyre itself |
| `roll` | Rolling resistance, as a share of the load |
| `round` | 0 = flat like on a car, 1 = round like on a motorcycle: leaning costs no grip |

Tyres get warm where they slide and roll, wear down, and hold less when they are cold, too hot or worn. A road tyre lasts for an evening; `car.thirst` or `wear` of [`race.start`](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/race.md#a-race) makes it matter in a short race. One that is worn through goes flat, and so does one that `car:puncture(wheel)` or, in a race with [pit stops](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/race.md#pit-stops), a hard crash next to it slits open.

In standing water a tyre begins to float: the deeper the water and the faster the car, the less of it touches the road. Rain tyres hold on longer (`wet`), worn ones less long, and the rear wheels run where the front ones have pushed the water aside. `wheels[i].float` tells how far it has got.

## Help for the driver

`car.help` is one number from 0 to 1, and `assist` in the scene sets it as a word:

| | `help` | |
|---|---|---|
| `simulation` | 0 | Only what the car itself has. Gears by hand if `car.auto = false` |
| `sport` | 0.5 | Anti-lock brakes, traction control, the stick never turns the wheels past their best angle |
| `arcade` | 1 | Also stability control, counter-steering, a little more grip, and a slide that waits for you |

Single helpers can be set apart: `car.abs`, `car.traction`, `car.stability`, `car.steer_help`, each 0–1. Setting `car.help` sets all of them.

## A steering wheel that pushes back

With a steering wheel the front wheels follow the hands at once. What helps a thumb on a stick is off then, whatever `steer_help` says: the limit at the best angle of the tyres, the slower steering at speed, the counter-steering of `arcade`. Brakes, traction and stability control stay as they are set. A motorcycle and a tank keep their own way of steering. For a stick and the keyboard nothing changes.

A script that passes on the value of the wheel needs nothing else:

```lua
function tick(dt)
    if input.steer then car.car.steer = input.steer end
end
```

The value has to arrive as it is. Whoever smooths or bends it steers like a stick, with the helpers and without force. `car.direct` tells which of the two it is.

The wheel in the hands turns as far as the one in the cockpit: 90 degrees here are 90 degrees there. `car.lock_turn` is the angle at which the front wheels are at full `lock`, to one side, half of `turns`. What happens at the ends depends on the device:

| | |
|---|---|
| The device turns further than the car, for example 900 degrees from stop to stop and a car with `turns = 2` | Full lock is reached before the stop, here at 360 degrees to each side. Beyond it nothing more happens |
| The device turns less, for example 540 degrees for the same car | Its whole range is the full lock of the car: 270 degrees are full lock, and the wheel in the cockpit turns faster than the hands |

`car.wheel_turn = degrees` steers with an angle of your own. It is always one to one. After either of them `car.steer` reads how far the front wheels are asked to turn, −1 to 1.

The engine sends the force to the wheel by itself, and only from the car that the person at this wheel steers in this moment: a script has to set `car.steer` to `input.steer`, or `car.wheel_turn` to `input.steer_degrees`, in every step. Whoever gets out, watches or hands the car to a driver feels nothing any more. Cars that a script or somebody else steers never pull at the wheel, neither on a split screen nor in a network game. If the same wheel steers several cars, the nearest to the camera counts. With a [split screen](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/race.md#several-people), `car.wheel_player = 2` says whose car it is, 1 to 4.

What the hands feel comes from the physics of the front tyres:

- **Torque.** The side force of the front tyres turns the wheels back to the middle, behind the steering axis by `caster` and by the trail of the tyre itself. That trail disappears as the tyre begins to slide. So the wheel gets lighter just before the front lets go. More grip, more load and more downforce make it heavier, rain and ice lighter.
- **Pull.** If one front wheel brakes harder than the other, or runs through gravel, the wheel is pulled to that side. `scrub` is the lever.
- **Damper.** Heavy while the car stands, light once it rolls. A standing car pushes nowhere.
- **Shaking.** Kerbs, loose ground, holes, locked front wheels, the limiter of the engine and crashes, each small.

The torque is measured against the most that these tyres can do on dry asphalt without downforce. A kart and a truck therefore use the same range of the wheel, and `strength` does not have to be found for each car.

```toml
[steering.force]
strength = 1.2
kerb = 0.5
```

All of them are shares: 1 = as usual, 0 = none, at most 4. None is required.

| | |
|---|---|
| `strength` | The whole torque |
| `trail` | The part of the tyre, which disappears in a slide. More = the wheel gets lighter more clearly. 2 for the kart |
| `pull` | One front wheel that is held back more than the other |
| `damper` | Resistance against turning |
| `kerb` | Shaking on hard ground that is not smooth: kerbs, cobbles |
| `loose` | Shaking on gravel, dirt, grass, sand, snow |
| `bumps` | Blows of single holes and edges |
| `locked`, `limiter`, `hit` | Locked front wheels, engine at its limit, crashes and kicks |

How strongly and how fast a surface shakes the wheel follows from its `rough` and `wave`. `shake` in [`surfaces.toml`](racing.md#surfaces) sets it directly.

`car.wheel_force` is what the wheel gets in this step: `torque` (−1 to 1, + turns right), `damper` and `shake` (0–1) and `shake_hz`. It is there without a wheel as well, for a display or a test:

```sh
skald eval "return world:find('car').car.wheel_force"
```

## `entity.car` in scripts

nil if the thing is not a car. Inputs stay until they are changed.

| Field | |
|---|---|
| `throttle`, `brake`, `handbrake`, `clutch` | 0–1. Holding the brake at a standstill engages reverse if `auto` is on |
| `steer` | −1 (left) to 1 |
| `gear`, `car:shift(n)` | −1, 0, 1 …; `shift(1)` = up |
| `auto` | Shifts by itself (true) |
| `help`, `abs`, `traction`, `stability`, `steer_help` | See above |
| `held` | true = the brakes hold it, whatever the pedals say |
| `speed`, `kmh` | Forward, m/s and km/h |
| `pos`, `vel`, `spin` | Where it is, m/s and rad/s, as vectors |
| `forward`, `right`, `up` | Its directions, `car:point(p)` = where a point in the axes of the car is in the world |
| `make`, `title`, `size` | Name of its file, name for menus, `v3(width, height, length)` |
| `rpm`, `limit`, `boost` | Engine speed, its limit, turbo pressure 0–1 |
| `g` | v3 in g: x to the right, y up, z back. Braking is negative z |
| `slip` | Largest sliding of a wheel: 1 = at its best, more = it slides |
| `angle` | Degrees between where it points and where it goes: drifting |
| `wheels` | Four tables, front left, front right, rear left, rear right: `load` (N), `slip`, `angle`, `heat`, `wear`, `surface` (nil in the air), `wet`, `touching`, `travel` (0–1), `spin` (rad/s), `float` (0–1, how much of it swims on water), `flat` (0–1, how much air is missing), `pos` |
| `fuel`, `tank` | Litres left, and how many fit in |
| `thirst` | 1. Tyres and fuel go this many times as fast |
| `tyres`, `make_tyres` | Names of the tyres front and rear, now and as built |
| `car:fit(name)` | New tyres: a name, `{ front = …, rear = … }`, or nothing for the same again |
| `car:puncture(wheel, seconds)` | Wheel 1–4 loses its air within this time (1) |
| `limiter` | m/s the engine does not go beyond, for pit lanes. nil = off |
| `car:mend(share)` | Takes away this share of the damage (1) |
| `frail`, `wounds` | 0–1: how much of the damage is felt while driving (0), and what is broken, see [Damage](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md#damage) |
| `car:rebuild(changes)`, `built` | [Parts and tuning](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md#without-the-workshop) on a car that stands there, nothing = as built; does it have any? |
| `car:spec(path, stock)` | A value of its file as it is now, for example `"rear.bar"`, with true as built |
| `car:rating(changes)` | [How fast it is](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md#how-fast-is-a-car) |
| `car:guide(mode, view)` | The [ideal line](https://github.com/skaldengine/packages/blob/main/packages/cars/docs/drive.md#driving-aids) on the road: `"full"`, `"brake"` or `"off"` |
| `airborne` | Seconds since the last wheel left the ground |
| `slide` | Fastest rubber over the road, m/s |
| `kick` | Hardest blow of the road on a wheel, m/s |
| `bang` | 0–1: the last crash, fades within a third of a second. For shaking a camera or a gamepad |
| `align` | What the front tyres themselves do to the steering, Nm. `wheel_force` is the whole of it, ready for a wheel |
| `wheel_turn` | Degrees the steering wheel is turned. Can be set, for a [steering wheel](#a-steering-wheel-that-pushes-back) |
| `lock_turn` | Degrees of the steering wheel at full lock, to one side: 360 with `turns = 2` |
| `direct` | true = the front wheels follow a steering wheel, without help |
| `wheel_force` | What a steering wheel tells the hands: `torque`, `damper`, `shake`, `shake_hz` |
| `wheel_player` | 1–4: whose car it is on a split screen. It gives force only while the steering wheel steers this car. nil = it is found |
| `abs_works`, `traction_works` | 0–1: how much the brake or the engine is held back right now, for the lamps on the dashboard |
| `shifted` | true in the step in which it changed gear |
| `turn` | How it is turned, `{ x, y, z, w }`. `thing:turn_to(x, y, z, w)` turns another thing the same way, for ghosts |
| `draft` | 0–1: slipstream of a car in front |
| `ghost` | true = other cars and it pass through each other, and drivers take no notice of it. After `car:reset()` that is so for 2.5 s, and longer while it still stands inside another car. Can be set |
| `lean`, `fallen` | Degrees it leans to the right; does a [motorcycle](#lean) lie on its side? |
| `rider` | How the rider has [moved](#lean), as a vector |
| `belts` | m/s of the left and the right [belt](#belts), nil on wheels |
| `damage` | 0–1 |
| `scratches` | Front, rear, left, right, each 0–1: paint that crashes and walls have scraped off. Can be set |
| `dirt` | 0–1, comes from loose ground and wet roads. Can be set, `car.dirt = 0` washes it |
| `things` | Everything that belongs to it: wheels, calipers, windows, driver, parts, lamps. [`cam:hide(car)`](building-blocks.md#skaldplayers) hides all of them with the car. Only the body goes with `car.unseen = true`, in every picture, and `cam:hide(thing)` hides one of the things in one picture. `thing.visible = false` takes it out of every picture with its shadow and reflection, until a script sets it to true. The view from the seat needs neither, see `inside` |
| `lights` | 0–1, headlamps and tail lamps |
| `wipers` | 0–1, or nil = as the rain needs it, see [`[[wiper]]`](#wiper) |
| `inside`, `car:sit(n, on)` | true = the camera sits in the car, so the driver is not drawn. `n` is a picture of a [split screen](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/race.md#several-people): the others still see somebody at the wheel. `drive.camera` sets it |
| `manned` | false = the model `cabin.driver` is not drawn, because somebody else sits there or nobody |
| `track`, `lap`, … | See [Racing](racing.md) |
| `car:place(pos, yaw, speed)` | Put it somewhere, standing or rolling |
| `car:course(points, o)` | A driver for a way of its own, see [Without a track](racing.md#without-a-track) |
| `car:repair()` | New tyres, all parts back |
| `car:clear_laps()` | Laps, times and sectors begin anew, for the next race. |
| `car:state()`, `car:restore(t)` | Everything that moves, as a table, for ghosts and networks |

`on("crash", function(e) … end)` reports collisions: `e.who`, `e.with`, `e.speed`, `e.pos`, `e.normal`. The road and the land are not among them: a car that scrapes over them with its underside or lands on its roof reports no `crash` and no `touch`. `on("part", …)` reports a part that came off: `e.who`, `e.name`, `e.thing`.

A car that has stood still for a second without a driver and without gas rests and costs next to nothing, so a full car park is cheap. It wakes up as soon as somebody touches a pedal or something pushes it, and about twice a second it looks whether the ground is still there.

## Pushing a car

A script pushes a car as it pushes any loose body, on the entity and not on `entity.car`:

```lua
car:kick(v3(0, 6000, 0))                    -- Ns: 6000 Ns lift 1500 kg with 4 m/s
car:kick(v3(3000, 0, 0), car.car:point(v3(0, 0.5, 2)))   -- against the tail, it turns
car:force(v3(0, 0, -8000))                  -- N, every frame: a rocket, a magnet, a gust
car:torque(v3(0, 20000, 0))                 -- Nm, every frame
car:push(v3(0, 0, 5))                       -- adds 5 m/s, whatever it weighs
car.speed = v3(0, 0, -20)                   -- sets the speed, car.spin how it turns
```

The tyres, springs and helpers of the car answer in the same step, so a weak force on a standing car is held by its tyres. A push alone does no damage and reports no `crash`. A car that follows a recording or the computer of another player cannot be pushed, a line in the log says so once: push it where it is driven. `world:blast` throws loose bodies, not cars; add a `kick` for those.

## Getting in

A character can sit in anything that moves: a car, a boat, a cart, a lift. It climbs in from where it stands, sits down and goes along with every movement of the thing.

```lua
local buggy = world:find("buggy")
guard:sit(buggy, { at = v3(-0.4, 0.5, 0.1), legs = { 0.6, 0.3 }, out = v3(-1.6, 0, 0.1) })
on("done", function(e)
    if e.who == guard and e.clip == "mount" then buggy.car.held = false end
end)
```

| | |
|---|---|
| `e:sit(thing, o)` | `at`: middle of the seat, in metres from the origin of the thing. `yaw`: where the seat faces, 0 = ahead. `legs`: the feet are this far in front of it and below it. `out`: where the character stands after getting out. `wheel`: see below. `seconds`: how long it takes, 0.9, 0 = at once. Ends with the event `done` and `clip = "mount"`. From one seat to another of the same thing takes no time. |
| `e:sit_aim(dir)` | The hands hold the weapon in this direction instead of the steering wheel. nil = back to the wheel. |
| `e:dismount(seconds, side)` | Gets out, `"left"` or `"right"`. Ends with `clip = "dismount"`. |
| `e.mounted`, `e.seated` | The thing, and 0 = beside it to 1 = sits. As with [animals](beasts.md#riding). |

Whoever sits behind the `cabin.wheel` of a car holds it: the hands turn with the rim, take a new grip one after the other when the wheel goes further, and the fingers close around it. How big and thick the rim is, is measured on the model. On other seats the hands lie on the thighs. Anything else that is steered gets `wheel = { at = v3(0, 0.9, -0.5), tilt = 25, radius = 0.18, round = 0.014 }`: the middle in the axes of the thing, degrees it leans forward, radius of the rim and of the tube it is made of. `wheel = false` means there is nothing to hold.

One seat holds one character; `e:sit` reports an error if somebody is there. Whoever sits does not collide and is not pushed. The [senses](ai.md#senses) of others see them as if the thing around them were open, and they see out of it. The car itself does not know who drives it: a script sets the pedals.

## The package `cars`

A game needs the package `cars` as soon as it has a car, a track or [traffic](traffic.md): it switches them on. It also brings what stands between a person and a car: pedals and steering from keys, stick or triggers, cameras, instruments, a mirror, driving aids, seats for several people. Fetch it once, in the folder of the game; `skald new mygame --kind racing` has it already:

```sh
skald package add cars
```

```lua
local drive = require("@cars")
function tick(dt)
    drive.input(player.car, dt)
    drive.camera(player.car, dt)
end
function draw() drive.hud(player.car) end
```

The page [Driving](https://github.com/skaldengine/packages/blob/main/packages/cars/docs/drive.md), in the game `skald docs drive`, lists everything.

## Measuring a car

```sh
skald car test gt
skald car test gt --chart cache/gt.png     # with a picture: speed and gears, steering and cornering
skald car compare gt muscle
```

| Number | | Changes with |
|---|---|---|
| `power_kw`, `kg_per_kw` | Most power, and how many kg each kW has to move | `engine.torque`, `mass` |
| `to_100`, `to_200`, `quarter_mile` | Seconds from standing. `null` = it never gets that fast | power, `mass`, grip of the driven tyres, `gearbox` |
| `top_kmh` | Top speed | power, `aero.drag`, `gearbox.final` |
| `brake_100` | Metres from 100 km/h to standing | tyres, `brakes` |
| `corner`, `corner_fast` | g in a circle of 50 m radius (18 m for a kart) and of 180 m | tyres, `centre`; the fast one also `aero.front` and `aero.rear` |
| `wet_corner` | The same as `corner` on a wet road | `wet` of the tyre |
| `roll` | Degrees it leans in that circle | `spring`, `bar`, `centre` |
| `understeer` | Degrees per g it has to be steered further: positive pushes, negative turns in by itself | `bar` front against rear, `balance`, tyres |

`notes` says in words what the numbers do not: that the last gear ends before the power does, or that the car has no model.

It runs without a graphics card in about a second. The built-in cars are checked against cars of their class in every test run.
