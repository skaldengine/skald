# Traffic

Cars that drive along the roads of an open world. They keep to their lanes and their distance, give way, wait at traffic lights, get out of the way of the player and crash when nothing else is left. Use it for a city, a motorway or a country road that shall not look empty while the player drives or walks there.

It is not for opponents in a race: they follow a track and want to win, see [Racing](racing.md#opponents). It is not for a single car with a goal either, a taxi or a van that brings something: give that one a [course](racing.md#without-a-track). People on foot are [residents](residents.md) or a [simulation](simulation.md).

One table in the scene is enough:

```toml
# scenes/valley.toml
land = "valley"               # its roads are the streets

[traffic]
density = 6                   # cars per kilometre of lane
[[traffic.car]]
car = "van"                   # cars/van.toml
[[traffic.car]]
car = "coupe"
share = 3                     # three times as many
paint = { body = ["coupe_red", "coupe_blue", "coupe_white"] }
```

`skald recipe vehicle_traffic` shows a whole scene: a landscape with three roads, traffic lights, vans, lorries, and a car that finds its way through all of it.

Every car is always on its way, also where nobody looks. Far away it is only a point on its lane, which costs next to nothing. In sight it is one model, and close to somebody it is a real [car](cars.md): it has wheels that turn, a sound, brake lamps, a body to run into. A scene without `[traffic]` pays nothing.

## The first street

Traffic comes with the package [`cars`](cars.md#the-package-cars). The kind `racing` of `skald new` brings a car, a flat plain and the keys. Two streets on it need no landscape and no model:

```sh
skald new mygame --kind racing
```

Two new files make a second scene beside the race:

```toml
# scenes/streets.toml
[camera]
pos = [6, 3, 100]
target = [0, 1, 80]

[[entity]]
name = "plain"
model = "plain"                 # 240 × 240 m of grass at height 0
[[entity]]
name = "player"
car = "kart"
pos = [1.75, 0.05, 90]          # the right lane of the street that runs from south to north

[traffic]
count = 14
speed = 40                      # km/h
[[traffic.car]]
car = "kart"
paint = { paint = ["paint_blue", "paint_yellow", "paint_green", "paint_violet"] }

[[traffic.road]]
name = "north street"
points = [[0, 0, 100], [0, 0, -100]]
[[traffic.road]]
name = "east street"
points = [[-100, 0, 0], [100, 0, 0]]
[[traffic.junction]]
at = [0, 0]
name = "crossing"
rule = "lights"
green = 8
```

```lua
-- scripts/streets.luau
local drive = require("@cars")
local player = world:find("player")

function tick(dt)
    drive.input(player.car, dt)
    drive.camera(player.car, dt)
end
function draw()
    drive.hud(player.car)
    local color, metres = world:traffic():light(player.pos, player.car.forward)
    if color then ui:text(40, 60, `{color}, {math.round(metres)} m`, { size = 28, shadow = 0.8 }) end
end
```

```sh
cd mygame
skald dev --scene streets
```

Fourteen karts in four colours drive along the two streets, turn round at the ends and wait where the streets cross. You drive with W, A, S and D, and the corner of the picture says which colour the traffic light has for you. The street itself is not to be seen, because nothing was modelled: the lanes lie on the grass. Stop in the middle of the crossing, and the others brake, wait and look for a way past you.

What comes next is usually the picture of the road: a model of your own under the lanes, or a [landscape](land.md) whose roads are the streets and which draws them itself.

## `[traffic]`

| Key | Default | |
|---|---|---|
| `density` | 8 | Cars on each kilometre of lane. A road with one lane each way has two kilometres of lane per kilometre |
| `count` | – | So many cars in the whole scene instead, at most 5000 |
| `side` | `"right"` | `"right"` or `"left"`: the side they drive on |
| `speed` | 60 | km/h on roads that say nothing else. In bends they slow down by themselves |
| `seed` | 1 | Another number, other cars in other places |
| `near` | 90 | m. Closer than this they are real cars. Each of them costs as much as a car of your own that nobody steers, so choose it as small as the picture allows |
| `far` | 450 | m. This far they are visible. Nobody appears or disappears closer than that |
| `roads` | all | Names of roads of the land: only these have traffic |
| `horn` | none | Sound they honk with. Without it there is only the [event](#in-scripts) |
| `car` | required | `[[traffic.car]]`, the kinds of cars, see [below](#trafficcar) |
| `road` | none | `[[traffic.road]]`, see [below](#trafficroad) |
| `junction` | none | `[[traffic.junction]]`, see [below](#trafficjunction) |

### `[[traffic.car]]`

| Key | Default | |
|---|---|---|
| `car` | required | A file in `cars/`, or one of the presets. It needs a `model`, otherwise nobody sees it |
| `share` | 1 | How often it comes, compared with the others |
| `far` | the body | Model for the distance, the whole car in one piece. The body alone has no wheels: with `near = 90` that is hard to see for a car, but not for a lorry |
| `paint` | none | Materials to choose from: `{ material in the model = ["one", "or another"] }`, as `paint` of an [entity](scene-format.md). Every car keeps its own |

### `[[traffic.road]]`

Changes a road of the land, or lays one of its own where a scene has no land. The engine does not draw it then: the lanes lie on whatever is there, a street that you modelled or a flat floor.

```toml
[[traffic.road]]              # the farm track gets no traffic
name = "farm track"
off = true
[[traffic.road]]              # a street of your own
name = "high street"
points = [[-120, 0, 0], [120, 0, 0]]
width = 7
speed = 50
```

| Key | Default | |
|---|---|---|
| `name` | required | That of a road of the land, or a new one if it has `points` |
| `points` | – | The middle of the road, `[x, y, z]`. `y` counts from the ground. Corners become bends |
| `closed` | false | The last point leads back to the first. Only with `points` |
| `width` | that of the land, 7 | m, both directions together |
| `speed` | that of the land, then that of `[traffic]` | km/h |
| `lanes` | as many as fit | In each direction, 1 to 4 |
| `one_way` | false | From the first point to the last |
| `priority` | 0 | Whoever comes on the road with the higher number goes first |
| `off` | false | Nobody drives here |

Roads of a land that are narrower than 4.6 m stay empty, because two cars could not pass each other there. Name them here with `one_way = true`, or give them a `width`, if they shall have traffic. At a dead end the cars turn round.

### `[[traffic.junction]]`

Where two roads cross or one ends at another there is a junction. You do not have to list them. An entry changes the one nearest to `at`:

```toml
[[traffic.junction]]
at = [0, 0]
name = "market"
rule = "lights"
```

| Key | Default | |
|---|---|---|
| `at` | `[0, 0]` | `[x, z]`, at most 40 m from it |
| `name` | its number | For scripts |
| `rule` | `"priority"` | `"priority"`: the wider road, the one that goes on, or the higher `priority` first, otherwise whoever comes from the right (from the left where they drive on the left). `"right"`: always the latter. `"stop"`: everybody stops, then one after the other. `"lights"`: traffic lights |
| `green`, `yellow` | 14, 3 | Seconds |

Two roads that pass each other at different heights, on a bridge, do not meet. Whoever turns across the oncoming lane waits for it, also on green. Nobody drives onto a junction that is blocked behind.

### `[traffic.lamps]`

The models of the traffic lights. One post stands at every arm of a junction with `rule = "lights"`, beside the line where the cars wait. The front of the models (−z) looks towards the cars that come. No model comes with the engine. Without any the cars obey all the same, but nobody sees why.

| Key | Default | |
|---|---|---|
| `post` | none | Model of the post with its case. It stops cars |
| `red`, `yellow`, `green` | none | Model of one lens with the origin of the post. Its material needs `emissive`, see [materials](scene-format.md#materials): the engine turns it on and off with `glow` |

## What they do

- They follow the car in front at a distance that grows with their speed, brake before bends, and drive a little faster or slower than allowed, each in its own way.
- What stands on their lane, a parked car, a person, the player, they see at some distance. They brake, move aside within their lane if that is enough, and pass on the other side when nobody comes towards them. If it takes too long, they honk.
- Just before something hits them they become free: physics takes over, with the speed they had and the brake pressed. After a crash the driver needs a few seconds, then drives on if the car still can. A wreck stays until everybody is far away, and another car sets out elsewhere for it.
- In the dark they drive with their lights on.
- A character that [gets into](cars.md#getting-in) one of them has it for good.

They do not change lanes between two junctions, and they do not see crates, fallen trees or walls on the road, only cars and characters. A saved game does not remember them: after loading other cars are there. In the [editor](editor.md) no cars drive as long as the world stands still.

## In scripts

`world:traffic()` is nil in a scene without traffic.

```lua
local traffic = world:traffic()
local way = traffic:route(player.pos, market, player.car.forward)   -- a line for the map, or for a driver
local course = taxi.car:course(way, { level = 0.4, pace = 14, surface = "asphalt" })

on("honk", function(e) notice(e.who, e.pos) end)
```

| Member | |
|---|---|
| `count`, `length` | Cars, and metres of lane |
| `roads` | Names of the roads |
| `cars` | Those near somebody, as entities with `car`. They have the tag `traffic` |
| `junctions` | A list of `{ name, pos, radius, rule }` |
| `running` | false = all stand still. Can be set, for a cutscene |
| `clock` | Seconds that the traffic lights go by. Can be set |
| `traffic:route(from, to, dir)` | The fastest way on the lanes as a list of points for [`car:course`](racing.md#without-a-track), nil if no road leads there. `dir`: start on a lane that goes about this way |
| `traffic:lane(pos, dir)` | The nearest lane: `{ pos, dir, yaw, road, speed, away }`. `speed` is m/s in this place, `away` the metres to its middle. nil without one |
| `traffic:light(pos, dir)` | `"green"`, `"yellow"` or `"red"` and the metres to the line, for somebody who drives here in this direction. nil where no light counts |
| `traffic:clear(pos, radius)` | Takes away the cars around a place, for a race or a scene that is about to begin. They go on elsewhere. Returns how many there were |
| `traffic:take(e)` | This car belongs to the script from now on, and its pedals too. true if it was one of them |

A police car that notices who runs a red light:

```lua
local traffic, last = world:traffic(), nil
function tick()
    local car = player.car
    local color, metres = traffic:light(car.pos, car.forward)
    if last == "red" and color == nil and car.speed > 3 then store.wanted = true end
    last = if color and metres < 4 then color else nil
end
```

To put a car on the road, ask for a lane: `local l = traffic:lane(player.pos)`, then `player.car:place(l.pos, l.yaw)`.

## A taxi

This replaces `scripts/streets.luau` from [above](#the-first-street). Somebody waits at the end of each street, the display counts the metres on the lanes, and a red light costs money:

```lua
-- scripts/streets.luau
local drive, board = require("@cars"), require("skald/board")
local player = world:find("player")
local traffic = world:traffic()
local STOPS = { v3(90, 0, 0), v3(0, 0, -90), v3(-90, 0, 0), v3(0, 0, 90) }
local stop, money, left, wait, last = 1, 0, nil, 0, nil

-- Metres on the lanes to the next stop, nil where no road leads there
local function metres()
    local way = traffic:route(player.pos, STOPS[stop], player.car.forward)
    if not way then return nil end
    local sum = 0
    for i = 2, #way do
        sum += vector.magnitude(way[i] - way[i - 1])
    end
    return sum
end

function tick(dt)
    local car = player.car
    drive.input(car, dt)
    drive.camera(car, dt)
    wait -= dt
    if wait <= 0 then           -- twice a second is enough for a display
        left, wait = metres(), 0.5
    end
    if dist(player.pos, STOPS[stop]) < 9 and math.abs(car.speed) < 1 then
        stop = stop % #STOPS + 1
        money += 12
        board.banner("+12", 1.5, { small = "Next one, please" })
    end
    local color, far = traffic:light(car.pos, car.forward)
    if last == "red" and color == nil and car.speed > 3 then
        money -= 5
        board.banner("-5", 1.5, { small = "That was red" })
    end
    last = if color and far < 4 then color else nil
end
function draw()
    drive.hud(player.car)
    local text = `{money} coins` .. (if left then `   {math.round(left)} m to go` else "")
    ui:text(40, 60, text, { size = 28, shadow = 0.8 })
end
```

`traffic:route` starts on the lane that goes the way the car looks, so its length is that of a legal way, also when the shortest one would be to turn round on the spot.

## Checking it

```sh
skald check                                             # reads the scene and lets it run for 3 s, without graphics
skald eval "local t = world:traffic() return { t.count, t.length, #t.cars }"
skald eval "return world:traffic().junctions"           # name, pos, radius and rule of every junction
skald step --seconds 20                                 # let them drive on, then look again
skald look --at player --side back
```

The first number is all cars, the second the metres of lane, the third those near somebody. With the streets above that is 14 cars on 800 m of lane: 200 m of street, twice, in both directions. If a junction is missing in the list, the two roads do not meet: their middle lines have to cross, or one has to end at the other.

## Several players

With [`model = "server"`](networking.md) the server drives all cars. Share them like anything else:

```toml
# net.toml
[thing.traffic]
match = "tag:traffic"
range = 300
```

They are real cars around every player then, and the clients see what the server sends. Traffic lights run on every program by themselves. For the same colours everywhere put `clock` into a shared value now and then. With `model = "rollback"` everybody computes the same traffic, measured from the characters and not from the camera.

## When something looks wrong

| | |
|---|---|
| `[traffic] needs at least one [[traffic.car]] with car = "…"` | A `[traffic]` alone says nothing about who drives |
| `[traffic] has no road. Give points in [[traffic.road]], or a land with a road at least 4.6 m wide` | The scene has no `land`, or its roads are narrower than 4.6 m |
| `[[traffic.road]] '…' has no points, and the scene has no land with a road of this name. Available: …` | The name is not that of a road of the land. The message lists those there are. With `points` it is a new road |
| `the road '…' is 4.0 m wide, too narrow for two cars to pass. In [[traffic.road]] set width, one_way = true or off = true` | You named a narrow road. Say which of the three it shall be |
| `the road '…' is 7.0 m wide, too narrow for 2 lanes in each direction` | A lane is at least 2.2 m wide. `lanes` smaller, or `width` larger |
| `[[traffic.junction]] at = [60, 10]: no junction is within 40 m of it` | The point is `[x, z]`, not `[x, y]`. `world:traffic().junctions` says where they are |
| `this scene has no [traffic]` | A script kept `world:traffic()` from a scene before. Ask for it again in the new one |
| Cars float or sink in | The lane lies on the points of the road. Near the camera the wheels look for the ground within 0.7 m above and below it, so `y` must not be further off |
| Nobody drives on a street | `density` counts metres of lane: a street of 200 m has three cars with the default. Use `count` |
| Everybody waits at a junction | A car stands on it. `traffic:clear(pos, 20)` helps, and `rule = "lights"` where a lot goes on |
| It costs too much | `near` first, then `density`. `skald perf` shows both |

## What it costs

A car that nobody sees is a point on a lane. A car in sight is one model without wheels of its own, or the one in `far`. A car closer than `near` costs as much as one of your own that nobody steers: physics, four wheels, a sound. So the number that counts is how many are near at the same time, not `count`. `#world:traffic().cars` says how many that are. With `near = 60` instead of 90, on a street that runs straight past the player, it is a third less.

Limits: 5000 cars in one scene, 100 cars on a kilometre of lane, 4 lanes in each direction. `near` is at least 30 m.

## Further

- [Cars](cars.md): the file in `cars/`, sound, lamps, getting in
- [A racing game](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/racing_game.md) and [Racing](racing.md): tracks and opponents
- [Landscapes](land.md): where the roads come from
- [Playing together](networking.md): sharing the cars
