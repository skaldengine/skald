# Cars

A car is a text file. `cars/gt.toml` holds masses, springs, tyres, engine, gearbox, brakes and wings in the units of a data sheet, and the car then drives the way such a car drives: weight shifts under braking, tyres slide when they are asked for too much, get hot and wear, the turbo comes late, a kerb kicks. Tracks, opponents and races have a page of their own: [Racing](racing.md).

```toml
# cars/kestrel.toml
preset = "gt"                # start from hatchback, muscle, gt, rally, kart, truck or bike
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
local drive = require("skald/drive")
function tick(dt)
    local car = world:find("player").car
    drive.input(car, dt)                 -- keyboard or gamepad
    drive.camera(car, dt)                -- chase, cockpit, bonnet, TV
end
```

Sound, tyre marks, dust, spray and sparks come with the car, no script is needed for them. In snow and other soft ground the wheels press ruts next to the camera, and grass bends under a car and in its wind.

For carts, wagons and trolleys that only have to roll there is the simpler [`[[vehicle]]`](physics.md#vehicles).

The physics takes at least 480 steps per second inside every frame. It uses no random numbers and no clock of its own, so recordings, rewinding and tests stay exact. A scene without cars pays nothing.

## `cars/<name>.toml`

Everything is optional. What is missing comes from `preset`, and without one from the hatchback. `skald car list` shows all cars, `skald car test <name>` drives one over a test field and prints its [numbers](#measuring-a-car).

The origin of a car is on the ground, in the middle between the axles. Forward is −z.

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
| `model`, `paint` | Model of the body, materials to exchange as in [`[[entity]]`](scene-format.md#entity-a-thing) |
| `eyes` | Eyes of the driver for the cockpit camera, `[x, y, z]` |

### `[front]` and `[rear]`

| Key | Meaning |
|---|---|
| `track` | Distance between the two wheels, m |
| `radius`, `width`, `wheel_mass` | Of one wheel: m, m, kg |
| `wheel` | Model, its axle lies along x and its outside faces +x. It is turned for the other side |
| `caliper` | Model that steers and springs but does not turn |
| `tyre` | `road`, `sport`, `semi`, `slick`, `rain`, `gravel`, `offroad`, `kart`, `truck`, `bike`, or one of the game's [own](#tyres) |
| `spring` | N/mm at the wheel |
| `damping` | `[pressing in, letting out]`, 1 = critical. Fast bumps are damped less, as in a real damper |
| `bar` | Anti-roll bar, N/mm at the wheel. More at the front makes the car push, more at the rear makes it turn |
| `travel` | `[in, out]` in m from standing |
| `camber`, `toe` | Degrees. Negative camber leans the top inwards, positive toe points the front inwards |
| `gain` | How much of the roll of the body the suspension takes out of the camber, 0–1 |
| `roll_centre` | Height in m |
| `anti` | How much of the diving and squatting the links take up, 0–1 |

### `[lean]`

A motorcycle: `most` (48) degrees it leans at most, a little later the pegs touch down, and `quick` (150), how many degrees per second the rider throws it over. Start from `preset = "bike"`. In a jump the rider brings both wheels down together. With the steering help, and for drivers of the computer, they also turn the bars into a slide instead of being thrown off.

```toml
# cars/hornet.toml
preset = "bike"
model = "hornet"              # with the rider on it, or the rider as cabin.driver
[front]
wheel = "hornet_front"        # one wheel per axle, in the middle
[rear]
wheel = "hornet_rear"
```

It is computed with two half wheels per axle, close together, so `spring`, `wheel_mass` and the `spring` of the tyre are those of one half. `steer` is the lean the rider wants, the handlebar follows the lean the machine really has. The rider keeps the balance with a limited force: who leans farther than the tyres hold, or gets hit, falls and slides on. `car.fallen` tells it, `car:reset()` on a track or `car:place` picks it up; drivers do so by themselves. With `help` from 0.5 it leans only as far as the tyres hold, and the wheels stay on the ground when you brake or accelerate; with 1 it does not fall. No model comes with the engine, and the rider does not come off.

### `[steering]`

`lock` (degrees at the wheel), `ackermann` (0–1), `caster` (degrees), `scrub` (m between the steering axis and the middle of the tyre: with much caster it lifts the inner rear wheel, which is how a kart turns), `turns` (of the steering wheel, for the model of the cockpit).

### `[engine]`

| Key | Meaning |
|---|---|
| `torque` | `[[rpm, Nm], …]` at full throttle, with a turbo at full pressure |
| `idle`, `limit` | rpm |
| `inertia` | kg m² of everything that turns with the crank |
| `drag` | Nm of the engine brake at the limit |
| `turbo` | `{ share = 0.45, from = 2500, lag = 0.4 }`: this share of the torque needs pressure, which builds up from this speed within this many seconds |
| `electric` | true = no idle, no gears needed, torque from standstill |
| `sound` | `i3`, `i4`, `i5`, `i6`, `f4`, `f6`, `v6`, `v8`, `v8flat`, `v10`, `v12`, `diesel`, `kart`, `electric` |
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
holds = 5                   # speed of a crash in m/s that tears it off
mass = 6
```

Below that speed it hangs askew first. `car:repair()` puts everything back.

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
| `round` | 0 = flat like on a car, 1 = round like on a motorcycle: leaning costs no grip |

Tyres get warm where they slide and roll, wear down, and hold less when they are cold, too hot or worn. A road tyre lasts for an evening; `car.thirst` or `wear` of [`race.start`](racing.md#race) makes it matter in a short race. One that is worn through goes flat, and so does one that `car:puncture(wheel)` or, in a race with [pit stops](racing.md#pit-stops), a hard crash next to it slits open.

In standing water a tyre begins to float: the deeper the water and the faster the car, the less of it touches the road. Rain tyres hold on longer (`wet`), worn ones less long, and the rear wheels run where the front ones have pushed the water aside. `wheels[i].float` tells how far it has got.

## Help for the driver

`car.help` is one number from 0 to 1, and `assist` in the scene sets it as a word:

| | `help` | |
|---|---|---|
| `simulation` | 0 | Only what the car itself has. Gears by hand if `car.auto = false` |
| `sport` | 0.5 | Anti-lock brakes, traction control, the stick never turns the wheels past their best angle |
| `arcade` | 1 | Also stability control, counter-steering, a little more grip, and a slide that waits for you |

Single helpers can be set apart: `car.abs`, `car.traction`, `car.stability`, `car.steer_help`, each 0–1.

## `entity.car` in scripts

nil if the thing is not a car. Inputs stay until they are changed.

| Field | |
|---|---|
| `throttle`, `brake`, `handbrake`, `clutch` | 0–1. Holding the brake at a standstill engages reverse if `auto` is on |
| `steer` | −1 (left) to 1 |
| `gear`, `car:shift(n)` | −1, 0, 1 …; `shift(1)` = up |
| `auto` | Shifts by itself (true) |
| `help`, `abs`, `traction`, `stability`, `steer_help` | See above |
| `speed`, `kmh` | Forward, m/s and km/h |
| `rpm`, `limit`, `boost` | Engine speed, its limit, turbo pressure 0–1 |
| `g` | v3 in g: x to the right, y up, z back. Braking is negative z |
| `slip` | Largest sliding of a wheel: 1 = at its best, more = it slides |
| `angle` | Degrees between where it points and where it goes: drifting |
| `wheels` | Four tables, front left, front right, rear left, rear right: `load` (N), `slip`, `angle`, `heat`, `wear`, `surface`, `wet`, `touching`, `travel` (0–1), `spin` (rad/s), `float` (0–1, how much of it swims on water), `flat` (0–1, how much air is missing), `pos` |
| `fuel`, `tank` | Litres left, and how many fit in |
| `thirst` | 1. Tyres and fuel go this many times as fast |
| `tyres`, `make_tyres` | Names of the tyres front and rear, now and as built |
| `car:fit(name)` | New tyres: a name, `{ front = …, rear = … }`, or nothing for the same again |
| `car:puncture(wheel, seconds)` | Wheel 1–4 loses its air within this time (1) |
| `limiter` | m/s the engine does not go beyond, for pit lanes. nil = off |
| `car:mend(share)` | Takes away this share of the damage (1) |
| `airborne` | Seconds since the last wheel left the ground |
| `lean`, `fallen` | Degrees it leans to the right; does a [motorcycle](#lean) lie on its side? |
| `damage` | 0–1 |
| `scratches` | Front, rear, left, right, each 0–1: paint that crashes and walls have scraped off. Can be set |
| `dirt` | 0–1, comes from loose ground and wet roads. Can be set, `car.dirt = 0` washes it |
| `things` | Everything that belongs to it: wheels, calipers, parts, lamps |
| `lights` | 0–1, headlamps and tail lamps |
| `wipers` | 0–1, or nil = as the rain needs it, see [`[[wiper]]`](#wiper) |
| `inside`, `car:sit(n, on)` | true = the camera sits in the car, so the driver is not drawn. `n` is a picture of a [split screen](racing.md#several-people): the others still see somebody at the wheel. `drive.camera` sets it |
| `manned` | false = the model `cabin.driver` is not drawn, because somebody else sits there or nobody |
| `track`, `lap`, … | See [Racing](racing.md) |
| `car:place(pos, yaw, speed)` | Put it somewhere, standing or rolling |
| `car:course(points, o)` | A driver for a way of its own, see [Without a track](racing.md#without-a-track) |
| `car:repair()` | New tyres, all parts back |
| `car:state()`, `car:restore(t)` | Everything that moves, as a table, for ghosts and networks |

`on("crash", function(e) … end)` reports collisions: `e.who`, `e.with`, `e.speed`, `e.pos`, `e.normal`. `on("part", …)` reports a part that came off: `e.who`, `e.name`, `e.thing`.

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

## `skald/drive`

| Function | |
|---|---|
| `drive.input(car, dt)` | Reads the actions `throttle`, `brake`, `steer_left`, `steer_right`, `handbrake`, `shift_up`, `shift_down`, `camera` and `reset` if `input.toml` has them, otherwise the movement stick and `jump`. Keys are smoothed, sticks get a curve. |
| `drive.camera(car, dt)` | Moves the camera. `drive.view` is `chase`, `far`, `bonnet`, `cockpit`, `bumper` or `tv`; the action `camera` changes it. For [replays](racing.md#replays) and films there are also `heli`, `side`, `wheel`, `back` (from the roof to the rear) and `nose` (from the front onto the windscreen). |
| `drive.rumble(car)` | Motors of the gamepad: engine, kerbs, sliding, crashes. Part of `input`. |
| `drive.hud(car)` | Speed, gear, revs, tyres, in the font `race` of [`ui.toml`](texts.md#fonts) if there is one |

`drive.seat(e, { … })` gives each of several people a device, a camera and a part of the screen of their own, see [Several people](racing.md#several-people).

## Measuring a car

```sh
skald car test gt            # 0–100, 0–200, top speed, 100–0, cornering at 50 and 150 km/h, weight transfer
skald car test gt --chart cache/gt.png
skald car compare gt muscle
```

It runs without a graphics card in about a second. The built-in cars are checked against cars of their class in every test run.
