# Factories

Belts, arms, machines, stores, power, pipes, rails and wagons on a grid. A factory is a kind of [simulation](simulation.md): a text file in `sims/` says which parts there are, the engine moves every single piece of goods, and nothing gets lost on the way. Tens of thousands of belts are no problem, because an empty one costs almost nothing and a far one is drawn by the graphics card alone.

A simulation has either `[building]` tables and is a [town](simulation.md#town), or `[part]` tables and is a factory. Time, ground, layers, your own [kinds and rules](simulation.md#kinds), saving and playing together are the same for both.

`skald new mygame --kind factory` makes a small finished game of it, with models, tools and a goal. This page builds one from nothing.

## The first factory

Ore and coal come out of the ground, a furnace makes iron, a press makes gears, a shop sells them. Write this into `sims/works.toml`:

```toml
[time]
tick = 0.125                    # short enough for the speed of the belts
[ground]
area = [-20, -20, 20, 20]

[layer.ore]                     # what lies in the ground, pieces per cell of 4 × 4 metres
start = "if x < -12 and z < 0 then 800 else 0"
max = 800
[layer.coal]
start = "if x < -12 and z > 0 then 800 else 0"
max = 800

[goods.ore]
[goods.coal]
[goods.iron]
[goods.gear]

[recipe.ore]                    # one run: whole numbers, and how long it takes
makes = { ore = 1 }
seconds = 1
[recipe.coal]
makes = { coal = 1 }
seconds = 1
[recipe.iron]
from = { ore = 2 }
makes = { iron = 1 }
seconds = 2
[recipe.gear]
from = { iron = 2 }
makes = { gear = 1 }
seconds = 4
[recipe.steam]                  # makes nothing but the power of the boiler
from = { coal = 1 }
seconds = 4

[part.belt]
is = "belt"
speed = 2                       # metres per second
[part.drill]
size = [2, 2]
digs = { ore = "ore", coal = "coal" }   # goods, and the layer they come from
recipes = ["ore", "coal"]
power = 10
open = true                     # belts run in and out without arms
[part.furnace]
size = [2, 2]
recipes = ["iron"]
power = 15
open = true
[part.press]
size = [2, 2]
recipes = ["gear"]
power = 15
open = true
[part.windmill]                 # gives power without fuel, so that everything can start
gives = 25
[part.boiler]
size = [2, 2]
recipes = ["steam"]
gives = 100
open = true
[part.pole]
is = "pole"
reach = 7                       # to the next pole
around = 4                      # cells it supplies
[part.shop]
is = "store"
size = [2, 2]
sells = { gear = 12 }
open = true

[start]
money = 200
part = [
    { kind = "drill", pos = [-15, -4], recipe = "ore" },
    { kind = "furnace", pos = [-7, -4] },
    { kind = "press", pos = [1, -4] },
    { kind = "shop", pos = [8, -4] },
    { kind = "drill", pos = [-15, 4], recipe = "coal" },
    { kind = "boiler", pos = [-7, 4] },
    { kind = "windmill", pos = [-9.5, 0.5] },
]
run = [                         # lines run from the first point to the last
    { kind = "belt", points = [[-13.5, -3.5], [-8.5, -3.5]] },
    { kind = "belt", points = [[-5.5, -3.5], [-0.5, -3.5]] },
    { kind = "belt", points = [[2.5, -3.5], [6.5, -3.5]] },
    { kind = "belt", points = [[-13.5, 3.5], [-8.5, 3.5]] },
    { kind = "pole", points = [[-12.5, 0.5], [8.5, 0.5]] },
]
```

```sh
skald sim run works --ticks 2400 --books     # five minutes without graphics, and nothing may be missing
```

It prints how busy the machines are, the money, and what is made per minute, and ends with [the worst bottleneck](#what-is-stuck). To see it, write `sim = "works"` above the first table of a scene and give the parts [models](#looks).

## `[factory]`

| Key | Default | |
|---|---|---|
| `cell` | 1 | Edge of a cell in metres. Every part stands on whole cells |
| `refund` | 1 | Share of the price that comes back when something is torn down |

How steep the ground may be is `slope` in [`[ground]`](simulation.md#ground), as for buildings.

## `[part.<name>]`

`is` says what a part does:

| `is` | |
|---|---|
| `belt` | Carries goods the way it points, four pieces on each cell. Belts join from behind and from both sides, and take turns |
| `splitter` | A belt that gives ahead, to the left and to the right in turn. Tuned to one good, this one goes straight on and everything else to the sides |
| `tunnel` | Two of them, one behind the other and pointing the same way: goods go in at one and come out at the other, under everything in between |
| `arm` | Takes a piece from what is behind it and puts it down in front, from and to belts, machines, stores and stops. It only takes what is wanted there |
| `machine` | The default. Works on a recipe, digs, or makes power |
| `store` | Keeps goods, [sells or buys](#money) them |
| `load`, `unload` | A stop for wagons. The rail runs past its front |
| `pole` | Carries [power](#power) |
| `pipe` | Holds what [flows](#pipes) |
| `rail`, `switch`, `wagon` | See [Rails](#rails-and-wagons) |

| Key | Default | |
|---|---|---|
| `size` | `[1, 1]` | Cells to the right and to the back. Only machines, stores, stops, poles and pipes can be larger than one |
| `cost` | 0 | Money |
| `speed` | 1 | Belts and wagons: metres per second. Machines: so many times as fast as the recipe says |
| `seconds` | 1 | Arms: there and back. Stops: time to load |
| `reach` | 1, 5, 7 | Cells: how far an arm reaches, how far the ends of a tunnel are apart, how far it is from pole to pole |
| `around` | 3 | Poles: cells on each side that get power |
| `power` | 0 | What it needs while it works |
| `gives` | 0 | What it makes. With recipes only while it burns something, without any it always does |
| `sun` | `false` | Gives power only by day, most at noon |
| `recipes` | `[]` | Names of `[recipe.…]`. With a single one there is nothing to choose |
| `digs` | `{}` | Good → [layer](simulation.md#layername) it comes from. The part only fits where some of it is, and stops when it is used up |
| `wet` | `false` | Has to stand at the water |
| `holds` | 100 | Pieces in a store, stop or wagon, amount in one cell of pipe |
| `sells`, `buys` | `{}` | Stores: good → price |
| `open` | `false` | Belts run in and out without arms. A belt that points at the part gives to it, one that leads away from it takes |
| `model`, `curve`, `arm`, `wire` | `""` | See [Looks](#looks) |
| `height` | 0.4 | Of the goods on belts and wagons, and of the wire at a pole |
| `color` | grey | For menus and maps |

`[goods.<name>]` takes `model` (how a piece looks on a belt), `color` and `flows` (it runs through pipes and never lies on a belt). `[recipe.<name>]` takes `from`, `makes` and `seconds`. In a factory all amounts are whole numbers, and there are at most 250 goods.

A machine keeps its ingredients for about two runs and stops when two finished runs lie there and nobody takes them. So a line fills up from the end, and nothing overflows.

Nothing moves further than one place in one step. If a belt is too fast for `[time] tick`, `skald check` says which `tick` it needs. The default of 0.25 is enough for belts of 1 m per second on cells of a metre.

## Power

Poles that are at most `reach` cells apart form a net. Everything within `around` cells of one of them belongs to it. If a net makes less than is wanted, all of its machines and arms run slower by the same share. Generators with a recipe burn only as much as is needed.

Without a single `pole` in the file there is one net that reaches everywhere.

A drill for coal that needs power from a boiler that needs coal never starts. Put a part with `gives` and no recipe beside it, as above, or let the first drill work without power.

## Pipes

Pipes that touch form a net with a single content. What a machine makes with `flows = true` goes into it, and every machine that touches the net takes what it needs. Everywhere in the net there is the same amount, so the length of a pipe costs no time, it only holds more. Two nets with different contents cannot be joined: `sim:fits` says what would be mixed.

## Rails and wagons

A rail leads one way. A `switch` leads ahead, to the left and to the right. Lay them in a circle, or a wagon that has arrived cannot go back.

Wagons look for work by themselves: to the nearest `load` stop that has at least half a load of something some `unload` stop still takes, there they fill up, and then they bring it. Only one wagon stands on each rail, so they queue. A stop or a wagon can be [tuned](#scripts) to a single good.

## Money

`[start] money` gives the factory money, without it everything is free. A store with `sells` takes only these goods and turns them into money, one with `buys` offers its goods as long as there is money.

## What stands at the beginning

`[[start.part]]` with `kind`, `pos`, `yaw`, `recipe` and `only` (a single good), and `[[start.run]]` with `kind` and `points` for belts, pipes, rails and poles. As everywhere, `yaw = 0` looks towards −z, 90 towards −x, 180 towards +z and 270 towards +x. The front of an arm is where it puts things down.

Build with the mouse first and write it down afterwards: `skald sim plan FILE` writes the running factory as `[[start.part]]` tables.

## Scripts

Everything of [`sim`](simulation.md#scripts) that has nothing to do with people works here too: `sim.money`, `sim.goods`, `sim:get`, `sim:pick`, `sim:mark`, `sim:explain`, `sim:stuck`, `sim:series`. The tables are called `belts`, `arms`, `machines`, `links` (poles, pipes, rails) and `wagons`: `sim:count("machines", "state == waits")`.

| | |
|---|---|
| `sim.factory`, `sim.parts`, `sim.cell` | Whether it is one, the names of all parts, the edge of a cell |
| `sim:fits(part, pos, yaw)`, `sim:build(part, pos, yaw)` | As with [buildings](simulation.md#building). A better part may replace one of the same kind and size and keeps its settings and contents: a fast belt over a slow one |
| `sim:run(part, points, { try, show })` | A line of belts, pipes, rails or poles through these points: `{ ok, why, cost, fits, all, built }`. `try = true` only asks, `show = true` draws the preview |
| `sim:at(pos)` | Id of what stands on this cell, first the wagon |
| `sim:tune(id, { recipe, only })` | Choose the recipe of a machine, the only good of a splitter, store, stop or wagon. `""` takes it away. `true`, or `false` and the reason |
| `sim:demolish(id)`, `sim:clear(points)` | One part, or everything in this area. `clear` returns how many it were |
| `sim:rates()` | For each good, in pieces per minute: `made`, `used`, `could` (what the machines could make at most) and `needs` (what others could use at most), and since the beginning `all` and `sold` |
| `sim:about(part)` | `is`, `cost`, `size`, `line`, `reach`, `around`, `speed`, `seconds`, `holds`, `power`, `gives`, `recipes`, `sells`, `buys`, `color` |
| `sim:copy(points)`, `sim:paste(copy, pos, yaw, { try, show })` | A whole line of production a second time, see [Copying](simulation.md#copying) |
| `sim:undo()`, `sim:redo()` | |

`skald/overview` and `skald/builder` make a playable game out of it, just as with a [town](simulation.md#camera-tools-and-charts):

```lua
local view, build = require("skald/overview"), require("skald/builder")
function start() view.start({ pos = v3(0, 0, 0), dist = 40 }) end
function tick(dt) view.tick(dt) build.tick(dt) end
function draw()
    for k, name in sim.parts do
        if view.button(20 + k * 100, 1030, 90, 34, name) then build.use(name) end
    end
    build.draw() view.draw()
end
```

Belts, pipes, rails and poles are drawn from point to point, everything else is put down and turned by quarters.

## Looks

A part without a `model` works and cannot be seen. All models look towards −z, their middle is at the origin.

| Key | |
|---|---|
| `model` | The part. A material that glows does so only while the machine works. The model of a tunnel is its entrance, the exit is the same turned around |
| `curve` | Belts and rails: the bend that comes from the left and leads ahead. The other bend is the same model, turned |
| `arm` | Arms: what turns, from the middle to the hand, and `model` is its foot. Pipes: the piece towards each neighbour |
| `wire` | Poles: one metre of wire, stretched to the next pole |

`look` of a layer is the material that lies open on the ground where there is some of it, so ore can be seen. Plants make room for parts as they do for [houses](simulation.md#plants-make-room).

`sim:show("work")` colours machines by how much they do, `"power"` everything that needs power by how much it gets, `"flow"` belts by how full they are.

## What is stuck

`skald sim why`, `sim:stuck()` and the last line of `skald sim run` name the worst bottleneck. They follow a missing good back to the machine where it hangs:

```
1 of 6 machines stand still because they wait for ore and 1 drill cannot make more ore: 2 more drills would do
```

`skald sim why ID` and `sim:explain(id)` do it for a single part: `arm 0 from maker to box. waits: box is full.`

Numbers over time are `busy` (mean share of work), `power` (share of what is wanted), `money` and `rate.<good>` per minute. `skald sim balance works --try recipe.iron.seconds=1,2,3` tries values without graphics.
