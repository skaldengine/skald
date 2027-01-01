# Racing

Tracks, lap times and opponents for [cars](cars.md). New here? [Your first car on your own track](cars.md#your-first-car-on-your-own-track) takes ten minutes. Tracks come with the package [`cars`](cars.md#the-package-cars); starts, places, pit stops, replays, championships and all else that makes a race are in the package [`racing`](#the-package-racing).

## `tracks/<name>.toml`

A track is a line of points. The engine lays a road of any width and banking along it, with kerbs, markings, walls and run-off, computes the fastest line, and knows where every car is. A scene uses it with `track = "ring"` above its first table. Saving the file rebuilds the road while the game runs.

```toml
title = "Ring"
width = 11                   # m
shoulder = 3                 # verge on both sides that rises and falls with the road
blend = 25                   # m over which the terrain comes up or down to it
start = 40                   # m along the line
columns = "x z y width bank"
points = """
0     0    12  11  0
180   20   13  11  0
260   110  18  12  6         # banked by 6°, the right side is lower
…
"""
[[kerb]]
from = 210                   # metres along the line, or "auto" for all corners
to = 290
side = "right"
[[wall]]
from = 0
to = 600
side = "left"
gap = 4                      # m from the edge of the road
kind = "rail"
```

| Key | Default | |
|---|---|---|
| `title` | the name of the file | What players read |
| `closed` | true | A lap, or a stage from A to B |
| `land`, `spline` | – | Follow a road of a landscape instead of laying one, [see below](#on-the-road-of-a-landscape). Then `width`, `points`, `[[kerb]]`, `[[wall]]` and `[[patch]]` are left out |
| `width` | 10 | |
| `points`, `columns` | required | As in [`[[place]]`](scene-format.md#place-many-things-one-line-each): one point per line. `y` = height, `~` = as high as the terrain. |
| `surface` | `"asphalt"` | [Surface](#surfaces) of the road |
| `verge` | `"grass"` | Surface beside it |
| `shoulder`, `blend` | 2.5, 20 | |
| `height` | that of the game | Height map the road lies on, the same as in the scene |
| `start` | 0 | Metres along the line: start and finish of a lap, the start of a stage. The cars stand behind it, so a stage needs room there: about half of `slots` times `gap` |
| `finish` | 0 | Stages only: the finish lies this many metres before the end of the road. The rest is for slowing down, 150 is enough for most cars. Drivers stop there |
| `reverse` | false | Drive it the other way round. On a stage `start` and `finish` then count from the other ends |
| `sectors` | 3 | Number, or a list of metres |
| `[grid]` | | `slots` 12, `gap` 8 (m between two rows), `lanes` 2 |
| `[lines]` | | `edge` 0.12 (width of the white line), `middle` `"none"` (`none`, `dashed`, `solid`), `rubber` 0.7 (dark line of tyres, 0 to 1) |
| `[[kerb]]` | | `from` 0 (metres along the line, or `"auto"` for all corners), `to` 0, `side` `"both"` (`left`, `right`, `both`), `width` 1.0, `height` 0.04, `kind` `"ridges"` (`flat`, `ridges`, `sausage`), `step` 1.5 (length of one colour in metres) |
| `[[wall]]` | | `from` 0, `to` 0, `side` `"both"` (`left`, `right`, `both`), `gap` 4.0 (metres from the edge of the road), `kind` `"rail"` (`rail`, `concrete`, `tyres`, `fence`), `height` (otherwise by its kind) |
| `[[patch]]` | | `from` 0, `to` 0, `side` `"both"` (`left`, `right`, `both`), `width` 8.0, `gap` 0.0 (metres from the edge of the road), `surface` `"gravel"` (gravel traps, tarmac run-off) |
| `[pit]` | | A [pit lane](#pit-lane) beside the road |
| `[materials]` | | Materials for `road`, `line`, `kerb_a`, `kerb_b`, `verge`, `rail`, `concrete`, `tyres`, `tyres_b` (every other four stacks), `fence` and the surface of a `[[patch]]`. Without an entry the material is called `track_road`, `track_line` and so on. The one of the road has `special = "road"` and the rubber of the tyres as its second layer [`b`](materials.md), or a [shader of its own](shaders.md#on-a-race-track) that draws the marks. `cracks = 0.4` in it makes the black lines of tar over the cracks quieter, `cracks = 0` leaves them out. |

Metres run along the middle of the road from the first point. `skald track show ring` draws the map with metres, corners and the speed on it. On a lap a `[[wall]]`, `[[kerb]]` or `[[patch]]` that goes over the first point counts on: on a road of 900 m, `from = 850` and `to = 950` end 50 m behind it.

`skald track check ring` finds what makes a track bad to drive, and says for each where it is and how to fix it: kinks, corners tighter than the road is wide, steep places and crests, two parts of the road that meet, a grid without room, walls on the road or in the pit lane, a pit lane on grass, and places where the ground looks through. Both take the only car in `cars/`, or the `gt`; `--car` names another.

On a [landscape](land.md) of the scene [nothing grows on a track](land.md#plants-and-houses): no `[[plant]]`, no `[[grass]]` and nothing of `[[scatter]]`. Branches of a tree beside it may reach over the road.

### On the road of a landscape

A [landscape](land.md) builds roads of its own. A track can follow one instead of laying another:

```toml
# tracks/pass.toml, for a scene with land = "valley" and track = "pass"
title = "Pass"
land = "valley"
spline = "main road"         # name of a [[spline]] in it that has a width
start = 60
```

Points, width, banking and whether it is closed come from the spline, `width`, `points`, `[[kerb]]`, `[[wall]]` and `[[patch]]` are not allowed. The land carries and shows the road, so nothing is drawn twice. Laps, sectors, the grid, opponents and the map work as on any other track.

The ground under the wheels is computed from the line itself, not from triangles, so it is smooth at any speed. Loose things and characters stand on the triangles.

### Surfaces

`asphalt`, `concrete`, `kerb`, `paint`, `gravel`, `dirt`, `grass`, `sand`, `snow`, `ice`, `cobbles`, `metal`, `wood`. Each has grip, softness, roughness, dust and sound. Away from a track the surface comes from the names of materials: one that contains the name of a surface (`old_gravel`) is that surface, otherwise what [sound](sound.md#surfaces) knows about it counts. On a [landscape](land.md#ground) it is the ground that lies at each place, by its `name` and then by its texture. Snow that [weather](weather.md) lets fall covers all of them from 2 cm on, and opponents slow down for it. Change or add some in `surfaces.toml`:

```toml
[gravel]
grip = 0.62
shake = [0.3, 0.4]           # for a steering wheel: how much, 0 to 1, and metres from one blow to the next
```

### For the terrain

`skald_drive::track::Road` is plain mathematics and knows nothing about the engine. `road.carve(x, z, ground)` returns the height the terrain should have at a place so that the road lies on it. `skald track heights ring` writes the same for generators.

## Pit lane

The lane is a strip beside the road. The track needs ground there: a `[[patch]]` of asphalt or concrete, and no wall in between.

```toml
# tracks/ring.toml
[pit]
from = 40            # metres along the road between which the speed limit holds
to = 220
side = "right"
speed = 22           # m/s
```

| Key | Default | |
|---|---|---|
| `from`, `to`, `side` | required, required, `"right"` | `to` lies behind `from`, also on a track that starts elsewhere |
| `lane`, `stand` | 5, 9 | Metres from the edge of the road to the middle of the lane and of the stands |
| `stands` | 12 | Spread evenly between `from` and `to` |
| `speed` | 22 | m/s |
| `blend` | 70 | Metres before and after it on which drivers change over, on a short circuit no more than fit into the rest of the lap |

`world:track().pit` has `from`, `length`, `speed` and `stands`. For a car there are `car.in_pit`, `car:pit(stand)`, which sends a driver in, `car.stopping` (`"in"`, `"there"` or `"out"`) and `car:leave_pit()`, which lets it go. [Stops during a race](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/race.md#pit-stops) come with the package.

## A car on the track

`entity.car` has more fields on a track: `along` (m from the start), `across` (m from the middle, right is positive; nil out in the fields, more than about 30 m beside the road, where `along` stays what it was when the car left), `lap`, `sector`, `lap_time`, `best`, `last`, `total` (metres since the starting line, below 0 on the grid; without a grid since it was put there), `wrong_way`, `off_track`. `car:grid(n)` puts it on a slot of the grid, `car.held = true` keeps it there. `car:reset()` puts it back on the road.

`on("lap", …)`: `e.who`, `e.lap`, `e.time`, `e.best`. `on("sector", …)`: `e.who`, `e.sector`, `e.time`, `e.gap`. Laps count only if every sector was passed in order.

## Opponents

```lua
rival.car.driver = { level = 0.8, brave = 0.6, mistakes = 0.2 }
```

A driver steers a real car with the same physics as the player. It follows the fastest line, brakes where the speed for the corner demands it, looks for a gap to overtake, and leaves room for whoever is beside it.

On a long straight it stays in the slipstream until it has to pull out. If somebody catches up before a corner it closes the inside, once, unless it is timid (`brave` below 0.35). Cars that lap it get the road on the next straight. Every driver has small habits of its own on the line and in the pace, the same in every lap, and more of them the lower the `level`. All of that comes from what a person on the track could see too, and from the seed of the game, so recordings and networks stay the same.

| Key | Default | |
|---|---|---|
| `level` | 0.8 | 1 = uses all the grip there is |
| `brave` | 0.5 | How close it goes and how late it brakes to overtake |
| `mistakes` | 0.1 | Brakes too late or stamps on the pedal, misses the line, lifts, takes too much throttle in a corner; more often with somebody behind |
| `pace` | – | m/s at most, for a formation lap or traffic |
| `line` | 0 | m beside the fastest line |

`car.driver = nil` gives the car back. `car.wanted` is the speed in m/s the driver aims at right now, `nil` without one.

A driver who is wedged backs off and tries again. After nine seconds without getting on it is put back on the road, and if that happens again at the same place a little further along it, so that something that lies across the road never stops a race. Its car passes through others until it stands free.

### Without a track

`car.driver` needs the track of the scene. `car:course(points, options)` gives the same driver a way of its own, for example one from [`nav:path`](ai.md#nav-in-scripts), and leaves the car as it is until a script calls `drive`:

```lua
local way = nav:path(van.pos, goal, { agent = "car" })
local course = van.car:course(way.points, { level = 0.4, pace = 14 })
-- every step
if course:drive(dt) < 3 and van.car.speed < 0.5 then arrived() end
```

It starts straight ahead, rounds every corner to a bend of about 5 m radius, stays about a metre from the corner and stops at the last point. Where the way begins more than 60° beside the bonnet, the driver turns the car first: round in one go where there is room, otherwise forwards and backwards at walking pace. A bumper feels the way for it, for walls, other cars and drops. With `agent` the mesh also tells about water and closed areas.

Other cars on the way are passed where there is room beside them, otherwise the driver keeps its distance and waits. People are nothing it cares about until `course:mind` names them.

| Option | Default | |
|---|---|---|
| `level`, `mistakes` | 0.5, 0 | As above |
| `pace` | 100 | m/s at most |
| `width` | car + 1.6 | m that the driver uses |
| `surface` | `"gravel"` | [Surface](#surfaces) it reckons with. Something slippery makes it careful |
| `agent` | | The `[[nav.agent]]` the way comes from. With it the driver knows how much room there is beside the way, up to 5 m to each side, and uses it to get past others. Without it `width` is all there is |

| Member | |
|---|---|
| `course:drive(dt)` | Sets the pedals for this step. Returns the metres that are left |
| `course.left`, `course.length`, `course.off` | Metres to the end, of the whole way, and beside its middle |
| `course.lost` | Seconds since it cannot get any further, also because somebody has been in the way for more than 5 s. 99 when turning did not work |
| `course.turning` | True while it still turns the car. Until then `left` and `length` are those of the straight lines |
| `course:mind({ entities })` | Whom it must not run over: drives round them or waits. Replaces the list before |
| `course.pace` | Can be set on the way, 0 = stop |
| `course:at(s)` | The place after `s` metres |

## The package `racing`

Starts, laps, places and results, pit stops, replays, championships, a workshop with parts and money, liveries, drifting and races over the network are in the package `racing`. Fetch it once, in the folder of the game; `skald new mygame --kind racing` has it already:

```sh
skald package add racing cars
```

```lua
local race = require("@racing")
race.start({ laps = 5, cars = { "player", "rival_1", "rival_2" } })
```

| Page of the package | |
|---|---|
| [Races](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/race.md) | `race.start`, laps and results, pit stops, replays, several people at one screen, over the network |
| [A racing game](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md) | Workshop, championships, liveries, damage, weather in a race, pit strategy, ghosts, drifting |

`skald docs race` and `skald docs racing_game` show them in a game that uses the package. The fields and events of [a car on the track](#a-car-on-the-track) and the [opponents](#opponents) are there without it.
