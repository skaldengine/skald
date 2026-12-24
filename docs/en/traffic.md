# Traffic

Cars that drive along the roads of an open world. They keep to their lanes and their distance, give way, wait at traffic lights, get out of the way of the player and crash when nothing else is left. One table in the scene is enough:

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

`skald recipe fahrzeug_verkehr` shows a whole scene: a landscape with three roads, traffic lights, vans, lorries, and a car that finds its way through all of it.

Every car is always on its way, also where nobody looks. Far away it is only a point on its lane, which costs next to nothing. In sight it is one model, and close to somebody it is a real [car](cars.md): it has wheels that turn, a sound, brake lamps, a body to run into. A scene without `[traffic]` pays nothing.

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
| "[traffic] has no road" | The scene has no `land`, or its roads are narrower than 4.6 m. Give points in `[[traffic.road]]` |
| Cars float or sink in | The lane lies on the points of the road. Near the camera the wheels look for the ground within 0.7 m above and below it, so `y` must not be further off |
| Nobody drives on a street | `density` counts metres of lane: a street of 200 m has three cars with the default. Use `count` |
| Everybody waits at a junction | A car stands on it. `traffic:clear(pos, 20)` helps, and `rule = "lights"` where a lot goes on |
| It costs too much | `near` first, then `density`. `skald perf` shows both |
