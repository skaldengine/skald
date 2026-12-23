# Simulation

Cities, factories, colonies, armies, ecosystems, epidemics: tens of thousands of things that act on their own. They are not [entities](scripting.md#entities). They are rows in tables, and rules work on whole columns at once, on all cores, with the same result every time.

Two layers, each usable without the other:

| Layer | What it is | For |
|---|---|---|
| [Kinds and rules](#kinds) | Your own things with your own fields, rules written as formulas, cells of ground that grow, spread and burn | Ecosystems, armies, swarms, epidemics, anything |
| [Town](#town) | People with needs, homes, jobs and day plans, buildings that produce, goods, carts, prices, roads, zones | City builders, factories, colonies, trade |

A scene without `sim` has none of this and pays nothing.

```toml
# scenes/meadow.toml
sim = "meadow"
```
```toml
# sims/meadow.toml
[ground]
area = [-100, -100, 100, 100]
cell = 2

[layer.grass]
start = 0.6
grow = 0.02
max = 1

[kind.rabbit]
start = 400
speed = 3
fields = { energy = 10, age = "rand(0, 200)" }

[[rule]]
for = "rabbit"
set = { energy = "energy + grass * 2 * dt - 0.3 * dt", age = "age + dt" }
add = { grass = "-0.2 * dt" }
go = "slope(grass) + wander() * 0.5"

[[rule]]
for = "rabbit"
when = "energy > 20"
set = { energy = "energy / 2" }
spawn = { kind = "rabbit", set = { energy = "energy / 2" } }

[[rule]]
for = "rabbit"
when = "energy <= 0 or age > 300"
remove = true
```

```sh
skald sim run meadow --days 5        # without graphics: a table of what happened
skald sim balance meadow --try layer.grass.grow=0.005,0.01,0.02,0.04
```

A simulation is one file `sims/<name>.toml` and, if it is long, more files in `sims/<name>/`. Every file may contain every table. Unknown keys are errors.

## Time

```toml
[time]
tick = 0.25          # seconds between two steps
day = 1200           # seconds of a day at speed 1
year = 12            # days of a year
hour = 6             # the first morning begins at six
speeds = [1, 3, 10, 30, 100]
```

The simulation runs in steps of fixed length, whatever the frame rate, and the picture blends between two steps. `sim.speed = 10` does ten times as many steps, never longer ones, so a town that is watched and a town that is fast-forwarded end up the same. At most `most = 64` steps are done per frame. If a speed needs more, the clock is slower than asked for, and `sim.behind` says so.

`every` in a rule, needs and rates are in seconds of game time unless the table says per day.

## Ground

| `[ground]` | Default | |
|---|---|---|
| `area` | `[-128, -128, 128, 128]` | `[x, z, x, z]` |
| `cell` | 4 | Edge of a cell in metres, for layers, ways and building |
| `slope` | 20 | Steeper ground in degrees cannot be built on |
| `steep` | 40 | Steeper ground cannot be walked on |
| `shore` | 0.1 | Ground that lies under water, or less than this above it, cannot be built on |

Terrain and water come from the scene. `skald sim` without a scene that uses the simulation has flat, dry ground.

### `[layer.<name>]`

A number for each cell: grass, moisture, noise, smoke, heat, fire.

| Key | Default | |
|---|---|---|
| `start` | 0 | Number or formula. `x`, `z`, `height`, `steepness`, `water` and `noise(x, z, size)` are known. |
| `max`, `min` | 1, 0 | Limits |
| `grow` | 0 | Share per second towards `max`, slow at the beginning and at the end (logistic) |
| `fade` | 0 | Share per second that vanishes |
| `spread` | 0 | How fast it spreads to neighbours, m² per second |
| `wind` | 0 | How far the wind carries it, metres per second at wind strength 1 |
| `every` | 1 | Seconds between two updates |
| `colors` | | For [overlays](#overlays): two to five colours |

Rules with `for = "cells"` work on the ground itself. Every layer is a variable, `around(fire)` is the mean of the eight neighbours, `highest(fire)` the largest of them.

```toml
[[rule]]
for = "cells"
every = 0.5
when = "fire == 0 and wood > 0.2 and rand() < highest(fire) * 0.3"
set = { fire = 1 }
```

## Kinds

| `[kind.<name>]` | Default | |
|---|---|---|
| `start` | 0 | How many exist at the beginning, scattered over the area |
| `where` | | Formula: only where this is true, `"grass > 0.3"` |
| `most` | 1000000 | Never more than this |
| `fields` | | `name = number`, a formula for the first value, or `{ to = "kind" }` for a reference to another thing |
| `speed` | 0 | Metres per second. 0 = never moves |
| `turn` | 360 | Degrees per second |
| `radius` | 0.4 | Room it needs |
| `apart` | true | Things with `speed` keep their distance |
| `ground` | true | Stays on ground that can be walked on |
| `look` | | [What it looks like](#looks) |

Every thing also has `x`, `z`, `age` (seconds) and `heading`.

### `[[rule]]`

| Key | |
|---|---|
| `for` | Kind, `"cells"`, `"people"`, `"buildings"`, `"carts"` |
| `name` | For messages and `skald sim rules` |
| `every` | Seconds. Default: every step. The rows take turns, so a slow rule costs little in every step. `dt` is the time since the row's last turn. |
| `when` | Condition |
| `claim` | A reference, `"nearest(rabbit, 1.2)"`. Each thing can be claimed once per step. Who does not get it, does not act. |
| `set` | `{ field = "formula" }`. All formulas see the values from before the rule. |
| `add` | Adds to the layers in the cell of the thing: `{ grass = "-0.2 * dt" }` |
| `give` | Adds to fields of the claimed thing, or of `to`: `{ health = -5 }` |
| `to` | Reference for `give`, if nothing is claimed |
| `go` | Wanted direction. Length 1 = full speed |
| `spawn` | `{ kind, count, set }` at the same place |
| `remove` | `true` or `"claimed"` |
| `event` | Name. The script gets `on("sim", f)` with `name`, `id`, `kind`, `pos`, `count` |

Rules run in the order of the file. What a rule adds, gives, spawns and removes happens after it has seen all rows, in their order.

### Formulas

Numbers, `+ - * / % ^`, `< <= > >= == ~=`, `and`, `or`, `not`, `if a then b else c`, brackets.

| | |
|---|---|
| Own fields, layers, `[param]` | By name |
| `dt`, `time`, `day`, `hour`, `year` | Clock. `time` in seconds |
| `home.warmth` | Field of the thing a reference leads to, 0 if it is gone |
| `exists(home)` | |
| `min max clamp abs sqrt floor ceil sin cos exp log sign mix(a, b, t) step(edge, x) smooth(a, b, x)` | |
| `rand()`, `rand(a, b)`, `chance(p)` | `chance(0.1 * dt)`: on average once in ten seconds |
| `near(kind, r)` | How many are within `r` metres |
| `nearest(kind, r)` | Reference to the closest, or none |
| `distance(ref)` | Metres |
| `total(kind)` | How many there are |
| `at(layer)`, `slope(layer)` | Value here (same as the name), direction in which it rises |
| `toward(ref)`, `away(ref)`, `wander()`, `ahead()`, `dir(degrees)`, `way(goal)`, `vec(x, z)`, `length(v)` | Directions, for `go`. They can be added and multiplied with numbers. |

`way(goal)` follows a [flow field](#ways-for-masses). A formula with an unknown name, or with a direction where a number belongs, is an error with file, rule and column.

The formulas are translated once and then work on blocks of 256 rows with the vector unit of the processor, on all cores.

### `[param]`

Numbers with a name for formulas. A script changes them with `sim.param.rain = 0.2`, and `skald sim balance` tries values.

### Ways for masses

A flow field holds the direction to one goal for every cell. A thousand or a hundred thousand things follow it for the same price.

```toml
[goal.water]
where = "water > 0"       # every cell for which this is true
every = 60                # look again so often

[goal.camp]
pos = [40, 0, -12]
```

`go = "way(water)"`. Scripts send things with [`sim:send`](#scripts). On large areas the way is first searched on blocks of 16 × 16 cells and then in detail only in the blocks it passes.

## Town

```toml
[goods.grain]
price = 2
[goods.flour]
price = 5
[goods.bread]
price = 9

[recipe.flour]
from = { grain = 2 }
makes = { flour = 2 }
hours = 1                 # for all workers together, at full staff

[building.mill]
size = [12, 10]           # along the street, away from it
workers = 3
recipes = ["flour"]
store = 60
cost = { money = 900 }
upkeep = 12
looks = ["mill_a"]

[building.house]
size = [8, 9]
homes = 7
looks = ["house_a", "house_b"]
```

### People

People are the kind `people`: rows with `age` (years), `home`, `job`, `place` (the building they are in or going to), `money`, `mood`, `sick`, one field per need, and fields of your own from `[people] fields`.

| `[people]` | Default | |
|---|---|---|
| `start` | 0 | Number at the beginning. They move into free homes and look for work |
| `walk` | 1.7 | Metres per second at speed 1 |
| `lives` | 70 | Years, roughly |
| `births` | 0.12 | Children per adult couple and year if there is room and enough to eat |
| `arrive`, `leave` | 0.02, 0.02 | Share per day that moves in while homes and work are free, and that leaves when unhappy |
| `wage` | 12 | Money per working day, changed by supply and demand of labour |
| `fields` | | Like in `[kind]` |
| `look` | | [What they look like](#looks), or several |

### `[need.<name>]`

| Key | Default | |
|---|---|---|
| `lasts` | 1 | Days until a satisfied need is empty |
| `goods` | `[]` | Eaten or used at home. Any of them satisfies it, people buy what is cheap |
| `amount` | 1 | Units per day |
| `at` | | Tag of buildings where it is satisfied by going there, such as `"tavern"` |
| `hours` | 1 | Length of the visit |
| `price` | 0 | What a visit costs |
| `weight` | 1 | How much it counts for `mood` |
| `deadly` | 0 | Dies after so many days without, 0 = never |
| `from`, `until` | 0, 200 | Age that has this need |

### `[plan.<name>]`

The day of a group of people. The first plan whose age fits applies.

```toml
[plan.child]
age = [5, 15]
work = [8, 13]
at = "school"
[plan.adult]
age = [16, 64]
sleep = [22, 6]
work = [7, 17]
```

People leave early enough to be there in time. Whoever has no plan for an hour satisfies the need that is most urgent, visits a place, or stays at home. People do not look at a clock in every step: each one has a time at which something changes, and costs nothing until then. This is why a town of 100,000 fits into a millisecond.

### `[building.<name>]`

| Key | Default | |
|---|---|---|
| `size` | `[8, 8]` | Width along the street, depth, in metres |
| `homes` | 0 | People who can live here |
| `workers` | 0 | |
| `recipes` | `[]` | The most profitable one whose ingredients are there is made |
| `sells` | `[]` | Goods for people. The building orders them. |
| `store` | 40 | Units per good |
| `room` | 20 | Visitors at the same time |
| `tags` | `[]` | For `at`, for rules and for scripts |
| `open` | `[0, 24]` | |
| `cost` | `{}` | `money` and goods. Goods are taken from stores in the town. |
| `upkeep` | 0 | Money per day |
| `carts` | 0 | Carriers that belong to it |
| `uses`, `gives` | `{}` | [Supply networks](#supply-networks): `{ water = 2 }` |
| `spreads` | `{}` | Adds to layers around it: `{ smoke = 0.3 }` per second, or `{ noise = [0.5, 40] }` with a radius |
| `wants` | `{}` | Layers that make it more or less desirable, `{ smoke = -1, green = 0.5 }` |
| `burns` | 0 | How easily it catches fire, 0 to 1 |
| `far` | false | May stand without a street |
| `on` | | Formula for cells it has to stand on: `"ore > 0.2"` |
| `looks` | `[]` | Models, chosen at random |
| `spots` | `[]` | Where people stand while they are here and outside: `[x, z, yaw]`. Without spots nobody is seen. |
| `fields` | | Like in `[kind]` |

### Goods, prices, carts

Every workshop keeps `cash`, buys what it needs, pays wages and sells what it makes. A price rises where more is wanted than there is, and falls where stores are full. Workshops that cannot pay let people go, and people change to work that pays better. Money is neither created nor lost, except through [`[trade]`](#trade) and your script. `skald sim run --books` checks that.

If a stock runs low, a building orders from the seller with the lowest price including the way. A cart drives there on the streets, loads, drives back. Carts queue: a street takes only so many, and a jam reaches back into the streets before it.

| `[carts]` | Default | |
|---|---|---|
| `holds` | 20 | Units |
| `speed` | 3 | Metres per second |
| `length` | 6 | Room on the street |
| `look` | | |

### Trade

```toml
[trade]
at = "gate"               # tag of the buildings through which it runs
buys = { cloth = 14 }     # the outside pays this
sells = { salt = 6 }      # and asks this
most = 200                # units per good and day
```

### Streets

```toml
[road.lane]
width = 5
speed = 1                 # factor for everybody on it
lanes = 1                 # carts per direction
cost = 4                  # money per metre
look = "cobble"
```

A street is a smooth curve through its points. Where it touches or crosses another, a crossing is made and both are divided. For every goal, the best way from every crossing is known (a tree of shortest ways), so a trip costs one look at a table per crossing. From about 4,000 crossings on, the town is divided into districts: the way leads to the right district first. Busy streets count as longer, and the trees are renewed in turn, so carts spread over the town.

### Supply networks

```toml
[supply.water]
along = "road"            # connected through streets. "reach" = through the radius of the source
reach = 60
```

Buildings with `gives = { water = 80 }` feed everything they are connected to. If more is used than given, everybody gets a smaller share, and `served` of a building falls below 1: it works more slowly and people like living there less.

### Fire and sickness

```toml
[fire]
per_year = 4              # how often one breaks out by itself
spread = 1                # how easily it jumps to neighbours, the wind counts
at = "fire"               # tag of buildings whose workers put it out

[sickness.fever]
per_year = 1              # how often somebody brings it into the town
catch = 0.06              # chance per hour in one room with a sick person
days = 5
deadly = 0.04
immune = 30               # days
at = "healer"             # tag of buildings that shorten it
```

### Zones and growth

```toml
[zone.homes]
build = ["house", "house_big"]
wants = "homes"           # or "work", "goods"
color = [0.3, 0.7, 0.3]
```

Where a zone lies along a street, the town divides it into plots by itself and builds what is needed: homes when people want to come, workshops when goods are short or people without work are many. Buildings that stay empty are given up.

### `[[start.…]]`

What stands at the beginning. `skald sim plan` writes these tables from a running town.

```toml
[[start.road]]
kind = "lane"
points = [[-80, 10], [-20, 4], [40, 12]]
[[start.building]]
kind = "mill"
pos = [12, -8]
yaw = 90
[[start.zone]]
kind = "homes"
area = [[-80, -40], [80, -40], [80, 60], [-80, 60]]
[start.town]
fill = 1.0                # build in the zones until all people have a home
```

## Looks

Everything that acts is drawn as copies of a few models. Walking is baked: a figure and a recording or clip become a handful of still poses, and every person shows the one that fits the distance walked. So a crowd costs as much as a forest. Far away the engine's [levels of detail](architecture.md#clusters-and-levels-of-detail) reduce a person to a few triangles.

```toml
[look.townsman]
walk = "sim_man_walk_#"    # models sim_man_walk_0, _1 …, one step cycle
stride = 1.4               # metres for one cycle
idle = "sim_man_idle_#"
idle_time = 3              # seconds for one cycle
load = "sim_man_carry_#"   # while carrying goods
tints = [[0.7, 0.3, 0.2], [0.3, 0.4, 0.5]]
size = [0.92, 1.08]
far = 400                  # not drawn beyond
```

`skald sim bake FIGURE --walk clip` writes such models from a [character](scene-format.md#character-files).

## Scripts

`sim` is nil-safe: in a scene without a simulation `sim.on` is false and calls are errors with an explanation.

| | |
|---|---|
| `sim.speed`, `sim.paused` | |
| `sim.day`, `sim.hour`, `sim.year`, `sim.time`, `sim.steps`, `sim.behind` | Read only |
| `sim.money` | Of the town. Can be written |
| `sim.param.<name>` | |
| `sim:count(kind, when)`, `sim:sum(kind, formula, when)`, `sim:mean(…)`, `sim:most(…)`, `sim:least(…)` | `sim:mean("people", "mood", "age < 16")` |
| `sim:find(kind, when, n)` | At most `n` ids (100) |
| `sim:get(id, name)`, `sim:set(id, name, value)` | One field, or a table of all if `name` is missing |
| `sim:column(kind, formula)` | The values of all rows as a [buffer](https://luau.org/library#buffer-library) of `f32`, and their number |
| `sim:write(kind, field, buffer)` | |
| `sim:spawn(kind, { pos, … })`, `sim:remove(id)` | |
| `sim:pos(id)`, `sim:kind(id)`, `sim:name(id)` | |
| `sim:pick(from, dir)`, `sim:inside(x0, y0, x1, y1, kind)` | Under the mouse, inside a rectangle on the screen |
| `sim:send(ids, pos)`, `sim:halt(ids)` | Orders for kinds with `speed` |
| `sim:layer(name, pos)`, `sim:paint(name, pos, radius, value)` | |
| `sim:price(good)`, `sim:stock(good)` | |
| `sim:series(name)` | [Time series](#numbers-over-time) as a list |
| `sim:explain(id)` | Why somebody does what they do, or why a building does not work, as text |
| `on("sim", f)` | `name` = `born, died, arrived, left, built, burnt, broke, sick, starved, day, year` or an event of a rule, and `id`, `kind`, `pos`, `count` |

### Building

| | |
|---|---|
| `sim:fits(kind, pos, yaw)` | `{ ok, why, pos, yaw, cost }`. With a street nearby, the place moves to its edge and turns to it |
| `sim:build(kind, pos, yaw)` | Id, or nil and the reason |
| `sim:road(kind, points, { try })` | The same for streets. `try = true` only asks |
| `sim:zone(kind, points)`, `sim:zone(nil, points)` | Mark or clear an area |
| `sim:demolish(id)` | Building or street |
| `sim:undo()`, `sim:redo()` | The last 200 building steps. Money comes back too |
| `sim:show(overlay)` | See below |

`require("skald/overview")` is a camera from above: move, turn, zoom to the mouse, stay above the ground, follow somebody. It also selects with a box and gives orders. `require("skald/builder")` lets the player place, draw streets and zones, demolish and undo, with a preview, prices and reasons. `require("skald/charts")` draws lines, bars and flows with [`skald/ui`](ui.md).

### Overlays

`sim:show("smoke")` lays the colours of a layer over the ground. `"mood"`, `"traffic"`, `"supply:water"`, `"work"`, `"zones"`, `"value"` colour buildings, streets and areas. `sim:show(nil)` ends it.

## Numbers over time

Every hour the simulation writes down: number of each kind, births, deaths, mood, needs, people without work or home, money, price and stock of every good, what is made and used, traffic. Your own go into the file:

```toml
[series]
hungry = "count(people, food < 0.2)"
smoke = "mean(cells, smoke)"
```

`sim:series("price.bread")` returns them. Old values are thinned out, so a century needs no more memory than a year.

## Saving

A [save](saving.md) contains the whole simulation. Columns are stored one after the other and compressed: 20,000 people with a town around them take less than a megabyte and a few milliseconds. New fields in a newer version of the game start with their first value, and fields that no longer exist are forgotten.

## Commands

| | |
|---|---|
| `skald sim run [NAME] --years 10` | Run without graphics. Also `--days`, `--ticks`. `--show population,price.bread` picks the columns, `--csv FILE`, `--json`, `--set param.rain=0.2`, `--seed 5`, `--books` checks money and goods, `--save FILE` |
| `skald sim balance [NAME] --try KEY=a,b,c` | Runs every combination, all cores, and says for each when the economy tips over and what went first. `--seeds 3`, `--goal "people > 500"` |
| `skald sim bench [NAME] --people 100000` | Time per step and system |
| `skald sim rules [NAME]` | Every rule with what it costs and how many rows it touched |
| `skald sim ask "mean(people, mood)"` | In the running dev mode. Also `skald sim ask people "food < 0.2"` for a list, `skald sim why ID` |
| `skald sim plan FILE` | Write the streets, buildings and zones of the running town as `[[start.…]]` tables |

## Speed

Measured numbers are in [Performance](performance.md#simulation).
