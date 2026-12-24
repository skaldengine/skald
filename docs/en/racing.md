# Racing

Tracks, opponents, lap times and races for [cars](cars.md). New here? [Your first car on your own track](cars.md#your-first-car-on-your-own-track) takes ten minutes. Parts and tuning, championships, liveries, weather in the race and drifting are in [A racing game](racing-game.md).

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
| `[pit]` | | A [pit lane](#pit-stops) beside the road |
| `[materials]` | | Materials for `road`, `line`, `kerb_a`, `kerb_b`, `verge`, `rail`, `concrete`, `tyres`, `tyres_b` (every other four stacks), `fence` and the surface of a `[[patch]]`. Without an entry the material is called `track_road`, `track_line` and so on. The one of the road has `special = "road"` and the rubber of the tyres as its second layer [`b`](materials.md). |

Metres run along the middle of the road from the first point. `skald track show ring` draws the map with metres, corners and the speed on it. On a lap a `[[wall]]`, `[[kerb]]` or `[[patch]]` that goes over the first point counts on: on a road of 900 m, `from = 850` and `to = 950` end 50 m behind it.

`skald track check ring` finds what makes a track bad to drive, and says for each where it is and how to fix it: kinks, corners tighter than the road is wide, steep places and crests, two parts of the road that meet, a grid without room, walls on the road or in the pit lane, a pit lane on grass, and places where the ground looks through. Both take the only car in `cars/`, or the `gt`; `--car` names another.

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
```

### For the terrain

`skald_drive::track::Road` is plain mathematics and knows nothing about the engine. `road.carve(x, z, ground)` returns the height the terrain should have at a place so that the road lies on it. `skald track heights ring` writes the same for generators.

## `race`

```lua
local race = require("skald/race")
race.start{ laps = 5, cars = { "player", "rival_1", "rival_2" } }
```

| | |
|---|---|
| `race.start{ … }` | See below. An option it does not know is reported in the log |
| `race.state` | `"none"` before the first race, `"grid"`, `"countdown"`, `"racing"`, `"finished"` |
| `race.clock` | Seconds since the start |
| `race.order()` | List of `{ car, place, lap, gap, behind, best, last, time, done }`. `time` is there after the finish |
| `race.place(e)` | Place of one car, 0 = it is not in the race |
| `race.results()` | The same after the finish |
| `race.hud{ player, pane, list, map, names, delta, strategy }` | Position, laps, times, map. `delta` = name of a [ghost](racing-game.md#the-best-lap) to compare with, `strategy = false` hides [fuel, tyres and forecast](racing-game.md#pit-strategy). `names = { player = "You" }` shows something else than the name of the entity. `pane` = picture of a split screen, there without the list of the cars unless `list = true`. Written in the font `race` of [`ui.toml`](texts.md#fonts) if there is one |
| `race.leave(e)`, `race.take()` | A person goes and a driver goes on for them, false = this car was nobody's in the race; a person comes and gets the best placed car that a driver still drives, or nil |
| `race.cup{ rounds, points, name }` | A [championship](#championship) over several races |

Keys of `race.start`:

| Key | Default | |
|---|---|---|
| `cars` | `{ "player" }` | Names or entities. They stand on the grid in this order |
| `player` | the first of `cars` | Whose finish ends the race. The car gets no driver, and loses the one it has |
| `players` | `{ player }` | The same for several people. The race ends when all of them are home. Whoever is there first is driven on by the computer until then |
| `rivals`, `makes`, `paints` | 0 | So many opponents are added, with these cars in turn (the player's without `makes`) and these tables of materials for [`paint`](scene-format.md#entity-a-thing) |
| `names` | `rival 1`, … | List of names for the opponents that are added |
| `last` | true | The players start behind the opponents that were added |
| `level` | 0.8 | Of the opponents, see below. Each gets a little more or less |
| `laps`, `grid`, `countdown` | 3, 1.5, 3 | Laps, seconds before the lights, seconds of the lights |
| `rolling` | false | The cars are free from the beginning |
| `watch` | false | The player's car drives itself too |
| `wear` | 1 | Tyres and fuel go this many times as fast, so that a short race has [stops](#pit-stops) too |
| `pits` | false | true or a table: stops at the [pit lane](#pit-stops) |
| `damage` | – | 0 to 1: how much of the [damage](racing-game.md#damage) all cars feel. Without it as each car has it |
| `weather` | false | true, a plan or a chance: [rain during the race](racing-game.md#weather-in-a-race) |
| `replay` | false | true or a number of seconds: record for a [replay](#replays) |
| `on_start`, `on_finish` | | Functions. `on_finish(results)` |

`race.start` during a race begins it again, also from the [pause menu](settings.md): `menu.pause({ restart = begin })` with the function that calls it. The cars that were added are replaced, everybody else is repaired and put on the grid with the tyres they began with, laps, stops and the recording start from nothing, and cameras of `drive` jump along. Drivers a script has given to a car stay, those `race` gave get the new `level`. The function behind an old `on_finish` is not called any more, but one that already runs and waits goes on: show results in `draw` while `race.state == "finished"` rather than after a `wait`.

A driver whose car lies on its roof or cannot get free is put back on the road. For the player that is `car:reset()`, on the action `reset` in `drive.input`.

Fields of a car on a track: `along` (m from the start), `across` (m from the middle, right is positive; nil out in the fields, more than about 30 m beside the road, where `along` stays what it was when the car left), `lap`, `sector`, `lap_time`, `best`, `last`, `total` (metres since the starting line, below 0 on the grid; without a grid since it was put there), `wrong_way`, `off_track`. `car:grid(n)` puts it on a slot of the grid, `car.held = true` keeps it there. `car:reset()` puts it back on the road.

`on("lap", …)`: `e.who`, `e.lap`, `e.time`, `e.best`. `on("sector", …)`: `e.who`, `e.sector`, `e.time`, `e.gap`. Laps count only if every sector was passed in order.

`on("race_finish", …)`: `e.who`, `e.place`, `e.time`, for everybody who crosses the line at the end, people and drivers.

Ghosts: `race.ghost.save("ring")` keeps the best lap, `race.ghost.show("ring")` lets it drive along, `race.ghost.time("ring")` is its time or nil. Call the first two once, in `start`. They follow the entity `player`, or the one given as the second value: for two people call both once for each, `race.ghost.save("ring", car_1)` and so on. The best lap is then the best of both, and both ghosts are seen in both pictures.

### Championship

`rounds` are the names of scenes, each with a race of its own. The points of everybody are kept in `store` under the name of their entity, so give opponents the same `names` in every race.

```lua
local cup = race.cup({ rounds = { "ring", "pass" }, points = { 10, 6, 4, 2, 1 } })
race.start({ rivals = 4, names = { "Ada", "Bruno", "Cleo", "Dario" }, on_finish = function(results)
    cup.add(results)
end })
```

| | |
|---|---|
| `cup.add(results)` | Gives the points of one race and goes one round further. Returns the standings |
| `cup.standings()` | List of `{ name, points }`, the best one first |
| `cup.round()`, `cup.done()` | Number of the round that comes next; are all of them over? |
| `cup.next()` | Changes to the scene of that round |
| `cup.reset()` | Starts again from nothing |

`points` are 25, 18, 15, 12, 10, 8, 6, 4, 2, 1 without an entry. With a `name` several championships exist side by side.

## Pit stops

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

```lua
race.start{ laps = 8, rivals = 7, wear = 12, pits = { must = 1 } }
on("pit_stop", function(e) print(e.who.name, e.time, e.tyres, e.stops) end)
```

| Key of `pits` | Default | |
|---|---|---|
| `must` | 0 | Drivers come in at least this often. What happens to somebody who does not is up to the game |
| `rain` | `"rain"` | Tyres for a wet road, a [tyre](cars.md#tyres) of the game or a preset |
| `worn` | 0.7 | `wear` of a tyre at which drivers come in |
| `change`, `flow`, `mend` | 2.6, 12, 9 | Seconds for four tyres, litres per second, seconds for a wreck |

Drivers come in with a flat or worn tyre, with fuel for less than the next lap and a bit, with the wrong tyres for the weather, or badly damaged. A person drives into the lane, where the limiter holds the speed, and stops anywhere in it: the car stands until the work is done. They get the tyres for the weather and fuel to the end. `race.pit.order(player)` is a table in which a menu changes that before the stop: `tyres` (a name, or false to keep them), `fuel` (litres) and `mend` (true or false). `race.pit.see(player)` tells `why` it is time for one, `inside`, the seconds `left` and the `stops` so far; `race.hud` shows it.

Without `race`: `car.in_pit`, `car:pit(stand)` sends a driver in, `car.stopping` is `"in"`, `"there"` or `"out"`, and `car:leave_pit()` lets it go. `world:track().pit` has `from`, `length`, `speed` and `stands`.

## Replays

```lua
race.start{ laps = 3, rivals = 5, replay = true, on_finish = function()
    race.replay.play{ on_end = show_results }
end }
```

With `replay = true` the last ten minutes are recorded, 30 times a second and for all cars: place, steering, suspension, wheels, pedals, engine. That is about 60 bytes per car and picture, or 9 MB for eight cars and ten minutes. In a replay nobody drives. Smoke, dust, brake lights and engines come back from the tape, and a cubic curve between the pictures keeps slow motion smooth.

| | |
|---|---|
| `race.replay.play{ … }` | Shows it. The race stands still, and the camera and the displays of the game step back |
| `race.replay.stop()` | Puts every car back where it was |
| `race.replay.next()`, `skip(seconds)` | Next shot; forward or back |
| `race.replay.input(input)` | In `tick`: left and right wind the tape, `use` pauses, `camera` changes the shot |
| `on`, `t`, `speed`, `paused` | Is it running, where, how fast. The last two can be set |
| `moments` | `{ t, kind, who, with }`: every `"crash"` above 8 m/s, `"overtake"` and the `"finish"` |

| Key of `play` | Default | |
|---|---|---|
| `who` | | A car, or its name. Without it, the car with the closest pursuer, chosen anew for every shot |
| `from`, `to` | all | Seconds of `time.now` during the race |
| `speed` | 1 | 0.5 = slow motion |
| `moments` | false | Only the `moments`, crashes slowed down |
| `views` | a mix | Shots in turn: those of [`drive.view`](cars.md#skalddrive) |
| `loop`, `hud`, `on_end` | false, true | Again from the start; name and time bar; a function for the end |

A replay fills the first picture. On a [split screen](#several-people) call `cam:split(1)` before `play`, and `cam:split(2)` in `on_end`.

What broke stays broken: the tape knows where cars were, not the damage to them or to a fence. It does not run while others play along over the network. `world:record_cars(seconds)`, `world:replay_cars(t)` (nil = end) and `world:recorded_cars()` (from, to) do the same without `race`, for instance for a game with its own cameras. Nothing is recorded while a replay runs. `world:replay_cars(t)` jumps over such a hole and returns the second it really shows.

## Several people

`drive.seat` is one person: a device, a camera, a part of the screen. It fits into [`skald/players`](building-blocks.md#skaldplayers), which lets people in by a key press and divides the screen. The scene needs `preload = ["kestrel"]`, because only the script creates the cars:

```lua
local drive, race = require("skald/drive"), require("skald/race")
local players, menu = require("skald/players"), require("skald/menu")
players.start({
    most = 4,
    split = true,
    make = function(p)
        local e = race.take()                          -- in the middle of a race: the car of a rival
        if not e then
            e = world:spawn({ name = "Player " .. p.n, car = "kestrel" })
            e.car:grid(p.n)
        end
        return drive.seat(e, { input = p.input, cam = p.cam })
    end,
    gone = function(p)                                 -- a driver goes on, without a race the car disappears
        if not race.leave(p.player.e) then p.player.e:remove() end
    end,
})
function begin()                                       -- when everybody is there, and to start again
    local all = {}
    for i, p in players.list do all[i] = p.player.e end
    race.start({ players = all, rivals = 4, laps = 3 })
end
function tick(dt)
    local who = players.pressed("pause")
    if who then menu.pause({ by = who, restart = begin }) end
    for _, p in players.list do
        p.player:drive(dt)
        p.player:look(dt)
    end
end
function draw()
    for i, p in players.list do
        race.hud({ player = p.player.e, pane = i })
        p.player:hud()
    end
end
```

| | |
|---|---|
| `drive.seat(e, { input, cam, pane, view, rumble, steer, mirror })` | `e` is an entity with a car. `view` as `drive.view`, each person changes their own. `rumble = false`: this gamepad does not shake. `steer = false`: something else sets the pedals |
| `s:drive(dt)` | `drive.input` for this device. While the car has a `driver` only the camera can be changed |
| `s:look(dt)`, `s:cut()`, `s:hud()`, `s:dash()` | `drive.camera`, `drive.cut`, `drive.hud`, [`drive.dash`](racing-game.md#cockpit) for its part of the screen |
| `s:place(n, cam)`, `s:remove()` | Another picture, or none. `skald/players` calls them |

- Start again with `race.start`, not with `world:load`: a new scene knows nobody, and everybody would have to press a button once more.
- Whoever comes when no rival is left to take over gets a car of their own. It has no place (`–`) until the next `race.start`.
- Whoever is home first is driven on by the computer until all are, and `begin` gives them the wheel back.
- Two people at one keyboard need keys of their own in [`input.toml`](settings.md#keys-inputtoml), also to get in and to accelerate:

```toml
[[action]]
name = "left"
keys2 = ["ArrowLeft"]
[[action]]
name = "right"
keys2 = ["ArrowRight"]
[[action]]
name = "use"                 # lets them in
keys2 = ["Enter"]
```

and the same line in `throttle` (`["ArrowUp"]`), `brake` (`["ArrowDown"]`), `handbrake`, `camera` and `reset`, if the game has these actions. A key in `keys2` no longer counts for the first person.

Every picture costs about what a whole one of its size costs. Physics, opponents, ruts and sounds are computed once.

## Over the network

With `model = "rollback"` in [`net.toml`](networking.md) every computer computes all cars and only the pedals travel. Your own car answers at once, wheel to wheel contact is the same for everybody, and opponents cost nothing on the line. That is the model for races of up to 8 people.

```toml
# net.toml
model = "rollback"
players = 8
[thing.car]
match = "tag:car"
```

```lua
-- scripts/ring.luau, for a scene with track = "ring" and preload = ["kestrel"]
require("skald/race/online").start({ car = "kestrel", cars = 8, laps = 3 })
```

That is the whole game: whoever connects gets a car on the grid, the race starts when everybody pressed `use` or after `wait` seconds, drivers fill the field up to `cars`. Whoever comes during a race takes over the best placed car of a driver, and for whoever leaves a driver goes on. If no driver is left, they watch until a car becomes free or the next race begins.

| Key | Default | |
|---|---|---|
| `car` | required | Name in `cars/`, or `function(player)` that returns one |
| `cars` | 8 | So many cars race, people and drivers. The [grid](#tracksnametoml) needs as many slots |
| `least`, `wait`, `again` | 1, 20, 12 | People needed, seconds before the first race and between two |
| `ready` | `"use"` | Action with which somebody says that they are ready |
| `laps`, `level`, `makes`, `paints`, `wear`, `pits` | 3, 0.8 | As in `race.start` |
| `view`, `hud` | `"chase"`, true | Camera at the beginning. `hud = false`: draw your own |
| `on_finish` | | `function(results)` |

`online.state` is `waiting`, `race` or `results`, `online.left` the seconds until the next race, `online.mine()` the [seat](#several-people) at this screen.

### With a server

With `model = "server"` your own car answers at once as well, if [`net.move`](networking.md#moving-the-own-figure) sets its pedals. The server drives the same way and is right in the end. That is the model for a world in which people drive, walk and shoot, and for more than eight of them.

```lua
local net = require("skald/net")
local drive = require("skald/drive")
local seat

net.on("join", function(p)
    p.figure = world:spawn({ car = "kestrel", pos = v3(p.id * 4, 0, 0), tags = { "car" } })
end)
net.move(function(e, input, dt) drive.pedals(e.car, input, dt) end)

function tick(dt)
    local e = net.me and net.me.figure
    if not e then return end
    if not seat or seat.e ~= e then seat = drive.seat(e, { input = net.me.input, steer = false }) end
    seat:drive(dt)
    seat:look(dt)
end
```

- `drive.pedals(car, input, dt)` turns keys, stick and triggers into pedals and shifts and resets the car. It remembers nothing outside of the car, so the same input always ends the same way.
- `steer = false`: the seat leaves the pedals alone and only cares for camera and rumble.
- `held`, `limiter`, `auto`, fuel, tyre wear, damage and the slipstream of your own car come from the server. Tyres, `help`, `frail` and a [rebuild](racing-game.md#without-the-workshop) do not: change them on both sides.
- Without `net.move` the client only shows the car, and the pedals take the way there and back.
- Clients see the other cars roll, steer, brake and sound as they do on the server, about a tenth of a second late. Their damage and dirt are not sent. The state of your own car costs about 5 kB per second.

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
