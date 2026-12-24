# Simulation

Cities, factories, colonies, armies, ecosystems, epidemics: tens of thousands of things that act on their own. They are not [entities](scripting.md#entities). They are rows in tables, and rules work on whole columns at once, on all cores, with the same result every time.

Three parts, each usable without the others:

| Layer | What it is | For |
|---|---|---|
| [Kinds and rules](#kinds) | Your own things with your own fields, rules written as formulas, cells of ground that grow, spread and burn | Ecosystems, armies, swarms, epidemics, anything |
| [Town](#town) | People with needs, homes, jobs and day plans, buildings that produce, goods, carts, prices, roads, zones | City builders, colonies, trade |
| [Factory](factories.md) | Belts, arms, machines, power, pipes, rails on a grid, every piece of goods a thing of its own | Factories, automation |

A scene without the line `sim = "name"` has none of this and pays nothing.

## Your first simulation

Ten minutes, from nothing to a meadow with rabbits that live by themselves.

**1. A game to put it into**, with nothing in it but ground, sky and a cube:

```sh
skald new meadow --kind empty
cd meadow
```

**2. The rules.** Make a folder `sims` and in it the file `meadow.toml`:

```toml
# sims/meadow.toml
[ground]
area = [-100, -100, 100, 100]

[layer.grass]        # a number for every 4 × 4 metres
start = 0.6
grow = 0.5           # grows back, up to 1

[kind.rabbit]
start = 400
speed = 3
fields = { energy = 10 }
look = "rabbit"

[[rule]]             # in every step: eat, get hungry, go where more grass is
for = "rabbit"
set = { energy = "energy + (grass - 0.5) * dt" }
add = { grass = "-0.5 * grass * dt" }
go = "slope(grass) + wander() * 0.5"

[[rule]]             # who has eaten enough becomes two
for = "rabbit"
when = "energy > 20"
set = { energy = "energy / 2" }
spawn = { kind = "rabbit", set = { energy = "energy / 2" } }

[[rule]]             # hunger, or old age after about 300 seconds
for = "rabbit"
when = "energy <= 0 or chance(dt / 300)"
remove = true

[look.rabbit]
model = "cube"
size = [0.4, 0.6]
```

**3. Numbers first.** This needs no graphics:

```sh
skald sim run --days 5                                     # a table of what happened
skald sim balance --try layer.grass.grow=0.25,0.5,1        # how many rabbits does the meadow feed?
```

**4. Look at them.** Write this line into `scenes/start.toml`, above the first line in square brackets:

```toml
sim = "meadow"
```

and replace `scripts/start.luau` with a view from above. The keys you walk with move it, the wheel brings it closer.

```lua
local view = require("skald/overview")
function start() view.start({ pos = v3(0, 0, 0), dist = 60 }) end
function tick(dt) view.tick(dt) end
function draw() view.draw() end
```

**5. Change something.** Start `skald dev`, change a number in `sims/meadow.toml` and save. The meadow goes on from where it is, with the new rules. What only counts at the beginning, such as `start`, needs `skald restart`.

`skald new mymeadow --kind wildlife` makes a small game out of this, with foxes, charts and models that hop, `--kind town` one with people, farms and streets. [More examples](#without-a-town): a flu, a flock that flees a hawk, a hall that empties. A whole village is [here](#town).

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
| `look` | | Only in a factory: the material that lies open on the ground wherever there is some of it, for example ore. Nothing grows there, and it vanishes when it is dug up. |

Rules with `for = "cells"` work on the ground itself. Every layer is a variable, `around(fire)` is the mean of the eight neighbours, `highest(fire)` the largest of them.

```toml
[layer.wood]
start = "noise(x, z, 30)"
[layer.fire]

[[rule]]             # jumps to neighbours that have wood
for = "cells"
every = 0.5
when = "fire == 0 and wood > 0.2 and rand() < highest(fire) * 0.3"
set = { fire = 1 }

[[rule]]             # eats it, and goes out
for = "cells"
every = 0.5
when = "fire > 0"
set = { wood = "wood - 0.1", fire = "if wood > 0.1 then 1 else 0" }
```

Something has to light it: `chance(0.00001)` in a third rule, or a script with `sim:paint("fire", pos, 3, 1)`.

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

A field can also be a choice of words: `state = { choice = ["idle", "flees"] }`. Formulas compare it with `state == flees`, also in another thing with `prey.state == flees`, and set it with `state = "flees"` or `state = "if exists(enemy) then flees else idle"`. The first word counts at the beginning.

Every thing also has `x`, `z`, `heading` (degrees) and `age` (seconds, for people years). `age` advances by itself.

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
| `go` | Wanted direction. Length 1 = full speed. It stays until a rule sets another, `vec(0, 0)` stops |
| `spawn` | `{ kind, count, set, around }` at the same place, or up to `around` metres beside it. `count` is 1 if it is missing, and of 0.3 one comes in three of ten times. The formulas in `set` read the fields of the parent |
| `remove` | `true` or `"claimed"`. In a town people taken away die like others (event `died`), and buildings are torn down with everything in them. Carts go with their building |
| `event` | Name. The script gets `on("sim", f)` with `name`, `id`, `kind`, `pos`, `count` |

Rules run in the order of the file. What a rule adds, gives, spawns and removes happens after it has seen all rows, in their order.

### Formulas

Numbers, `true` and `false` (1 and 0), `+ - * / % ^`, `< <= > >= == ~=`, `and`, `or`, `not`, `if a then b else c`, brackets.

| | |
|---|---|
| Own fields, layers, `[param]` | By name. If two have the same name, the field counts first, then the clock, then the layer |
| `dt`, `time`, `day`, `hour`, `year` | Clock. `time` in seconds |
| `home.warmth` | Field of the thing a reference leads to, 0 if it is gone |
| `exists(home)` | |
| `min max clamp abs sqrt floor ceil sin cos exp log sign mix(a, b, t) step(edge, x) smooth(a, b, x)` | |
| `rand()`, `rand(a, b)`, `chance(p)` | `chance(0.1 * dt)`: on average once in ten seconds |
| `near(kind, r)`, `near(kind, r, field)` | How many are within `r` metres, without itself. With a field: the sum of that field |
| `noise(x, z, size)` | Soft hills between 0 and 1, `size` metres wide, always the same for one seed |
| `nearest(kind, r)`, `nearest(kind, r, field)` | Reference to the closest, or none. With a field: only those where it is not 0 |
| `me`, `none` | References to itself and to nobody |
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
every = 60                # look again so often, in seconds. Without it only at the beginning

[goal.camp]
pos = [40, 0, -12]
```

`go = "way(water)"`. Scripts send things with [`sim:send`](#scripts). A field over 280 × 280 cells is one search over the whole area; it is made at the beginning and then as often as `every` says.

## Town

A whole village: two farms, a bakery, five houses along one street. Put it into `sims/` and run it with `skald sim run hamlet --days 10 --show people,mood,price.*,stock.*`.

```toml
# sims/hamlet.toml
[goods.grain]
price = 3
[goods.bread]
price = 6

[recipe.grain]
makes = { grain = 4 }     # per hour for all workers together, when everybody is there
[recipe.bread]
from = { grain = 5 }
makes = { bread = 5 }
hours = 1                 # this is also what counts without the line

[building.farm]
size = [14, 20]           # along the street, away from it
workers = 6
recipes = ["grain"]
store = 60
cost = { money = 160 }
[building.bakery]
size = [9, 9]
workers = 4
recipes = ["bread"]
sells = ["bread"]
store = 80
cost = { money = 220 }
[building.house]
size = [8, 9]
homes = 7
cost = { money = 100 }

[people]
start = 30
[need.food]
goods = ["bread"]
deadly = 5
[plan.adult]
age = [16, 64]
work = [7, 17]
[plan.others]             # children and the old: at home, asleep at night

[road.lane]

[start]
money = 2000
[[start.road]]
kind = "lane"
points = [[-70, 0], [70, 0]]
[[start.building]]
kind = "farm"
pos = [-50, -16]
[[start.building]]
kind = "farm"
pos = [-50, 16]
[[start.building]]
kind = "bakery"
pos = [-25, 10]
[[start.building]]
kind = "house"
pos = [-25, -10]
[[start.building]]
kind = "house"
pos = [-12, -10]
[[start.building]]
kind = "house"
pos = [1, -10]
[[start.building]]
kind = "house"
pos = [14, -10]
[[start.building]]
kind = "house"
pos = [27, -10]
```

In a scene it needs models to be seen: `looks` for buildings, a [`look`](#looks) for people and carts, a material as `look` of the street. `skald new mytown --kind town` has all of that and a longer chain: grain, flour, bread, and wood for the stove.

`[goods.<name>]` also takes `spoils` (share per day that rots in the stores) and `color`. Names that belong together are checked: a recipe with an unknown good is an error with both names.

### People

People are the kind `people`: rows with `age` (years), `home`, `job`, `place` (the building they are in or going to), `money`, `mood`, `sick`, one field per need, and fields of your own from `[people] fields`.

Rules, `sim:count` and `[series]` can read this:

| Kind | Fields |
|---|---|
| `people` | `age`, `home`, `job`, `place`, `money`, `mood`, the needs (1 = satisfied), `doing` (`home, work, sleep, visit, shop, ill, learn, stroll, fire`), `sick` (`healthy` or the name of the sickness) |
| `buildings` | `kind` (`kind == mill`), `residents`, `staff`, `present`, `visitors`, `cash`, `served`, `busy` (share of the possible work that gets done), `burning`, `damage`, `value`, `stock_<good>` |
| `carts` | `owner`, `seller`, `buyer`, `task` (`idle, fetch, load, bring, unload, back`), `amount` |

Rules and scripts can only change `mood`, the needs and your own fields. The rest belongs to the town.

| `[people]` | Default | |
|---|---|---|
| `start` | 0 | Number at the beginning. They move into free homes and look for work |
| `walk` | 1.7 | Metres per second at speed 1 |
| `lives` | 70 | Years, roughly |
| `births` | 0.12 | Children per adult couple and year if there is room and enough to eat |
| `arrive`, `leave` | 0.02, 0.02 | Share per day that moves in while homes and work are free, and that leaves when unhappy |
| `wage` | 12 | Money per working day, changed by supply and demand of labour |
| `tax` | 0.1 | Share of wages and profits that goes to the town. It pays [public](#buildingname) buildings and `help` |
| `help` | 0.35 | Share of the wage that people without one get from the town. Above 0 it is never less than the food for a day costs. With less than three days of public wages left, only the food is paid, and only to those who have nothing |
| `purse` | 60 | Money everybody brings along |
| `likes` | `[]` | Tags of buildings that attract people in their free time |
| `fields` | | Like in `[kind]` |
| `look` | | [What they look like](#looks), or several |
| `child` | | Looks of people under 14. Default: the adults, smaller |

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

The day of a group of people. The first plan whose age fits applies: first those with a `share` below 1, then all others, both in the alphabetical order of their names.

| Key | Default | |
|---|---|---|
| `age` | `[0, 200]` | |
| `sleep` | `[22, 6]` | |
| `work` | | Hours of work. Without it nobody of this plan looks for a job |
| `at` | | Work is a visit to a building with this tag, such as a school |
| `share` | 1 | So many of this age live like this, 0.3 = three of ten. The others take the next plan that fits |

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

People leave early enough to be there in time. Whoever has no plan for an hour satisfies the need that is most urgent, visits a place, or stays at home. People do not look at a clock in every step: each one has a time at which something changes, and costs nothing until then. This is why a large town is cheap.

### `[building.<name>]`

| Key | Default | |
|---|---|---|
| `size` | `[8, 8]` | Width along the street, depth, in metres |
| `homes` | 0 | People who can live here |
| `workers` | 0 | |
| `recipes` | `[]` | The most profitable one whose ingredients are there is made |
| `sells` | `[]` | Goods for people. The building orders them. |
| `keeps` | `[]` | Goods it [stores for others](#storehouses) |
| `store` | 40 | Units per good |
| `stores` | `{}` | Another number for single goods, for example `{ cloth = 20 }`. What lies in full stores for weeks gets cheap |
| `room` | 20 | Visitors at the same time |
| `tags` | `[]` | For `at` and `likes`, and for scripts through `sim:about`. The name of the building always counts as a tag as well |
| `open` | `[0, 24]` | |
| `cost` | `{}` | `money` and goods. Goods are taken from stores in the town. |
| `upkeep` | 0 | Money per day |
| `public` | false | The town pays wages and upkeep: schools, watches. With less than three days of such wages left it fills only half of the places, so that `help` can still be paid |
| `carts` | | Carriers that belong to it. Default: 1 if it has workers or sells goods, otherwise none |
| `uses`, `gives` | `{}` | [Supply networks](#supply-networks): `{ water = 2 }` |
| `spreads` | `{}` | Adds to layers around it: `{ smoke = 0.3 }` per second, or `{ noise = [0.5, 40] }` with a radius |
| `wants` | `{}` | Layers that make living and working here better or worse, `{ smoke = -1, green = 0.5 }` |
| `burns` | 0 | How easily it catches fire, 0 to 1 |
| `far` | false | May stand without a street |
| `on` | | Formula that has to be true in the middle of the building: `"ore > 0.2"` |
| `looks` | `[]` | Models, chosen at random |
| `solid` | `"box"` | What characters, the [navigation mesh](ai.md) and `world:ray` meet: `"box"` as large as the model but not larger than `size`, `"model"` its triangles, for halls and gates one can walk through, `"none"`. Only used in scenes with characters or `[nav]`. Models lower than 0.4 m, such as fields, never block. Decks of bridges are solid as well |
| `chimneys` | `[]` | `[x, y, z]` in the house, one per look in the same order, or one for all. Smoke rises there while somebody is awake inside or works |
| `spots` | `[]` | Where people stand while they are here and outside: `[x, z, yaw]`. Without spots nobody is seen. |
| `lights` | false | Glowing surfaces of the model, its windows, only glow when it is dark and somebody is at home and awake |
| `yard` | | [Material](materials.md) of the ground around it. Without one the ground stays as it is |
| `yard_width` | 1.4 | How far that ground reaches beyond the walls, in metres. Wide yards that touch make a square |
| `fields` | | Like in `[kind]`, but the first value has to be a number. All buildings have the fields of all kinds |

### Goods, prices, carts

Every workshop keeps `cash`, buys what it needs, pays wages and sells what it makes. A price rises while the stores hold less than two days of what is wanted (or less than half of what fits in), falls while they hold more, and is drawn back slowly to the `price` of the good. Workshops that cannot pay let people go, and people change to work that pays better. Money is neither created nor lost, except through [`[trade]`](#trade) and your script. `skald sim run --books` checks that.

If a stock runs low, a building orders from the seller with the lowest price including the way. A cart drives there on the streets, loads, drives back. Carts queue: a street takes only so many, and a jam reaches back into the streets before it.

| `[carts]` | Default | |
|---|---|---|
| `holds` | 20 | Units |
| `speed` | 3 | Metres per second |
| `length` | 6 | Room on the street |
| `look` | | |

### Storehouses

```toml
[building.granary]
size = [12, 16]
workers = 2
public = true             # the town pays the workers and the goods
keeps = ["grain", "flour"]
store = 600
carts = 3
```

Together with the village above, which has no `flour`, it would have `keeps = ["grain"]`. A storehouse takes what workshops have to spare (more than 35 % of their own store) while the good costs no more than a tenth above its `price`, and only with its own carts. Whoever needs the good fetches it from the nearest place that has it, so a granary between farms and mills turns many long trips into a few full ones and lasts through a bad week. What lies in it does not push the price down. With `public = true` the town pays for the goods, never below its reserve, and gets the income once a day. Without it the storehouse is a business that lives on a tenth of what passes through. Storehouses do not appear in zones by themselves, and none fetches from another.

### Trade

```toml
[trade]
at = "gate"               # tag of the buildings through which it runs. New people arrive there as well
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
look = "cobble"           # material, painted onto the terrain
```

| Further keys | Default | |
|---|---|---|
| `rut` | 0 | Wheel tracks so many metres from the middle |
| `bridge` | false | May cross water |
| `deck`, `pier` | | Models of a bridge: a piece along z with its surface at height 0, and a pier below it with its top at 0 |
| `piece`, `span` | 4, 3 | Length of a piece in metres, pieces from pier to pier |

Streets, the `yard` of buildings and the ore of a factory are painted onto the ground of a [landscape](land.md) and onto every mesh whose material has `special = "terrain"`. On anything else they work, but nobody sees them: `skald check` says so.

A street is a smooth curve through its points. Where it touches or crosses another, a crossing is made and both are divided. For every goal, the best way from every crossing is known (a tree of shortest ways), so a trip costs one look at a table per crossing. Busy streets count as longer, and the trees are renewed in turn, so carts spread over the town.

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

A burning building shows flames, sparks and dark smoke by itself. `sim:ignite(id)` sets one on fire.

### Zones and growth

```toml
[zone.homes]
build = ["house", "house_big"]
color = [0.3, 0.7, 0.3]
```

Where a zone lies along a street, the town divides it into plots by itself and builds what is needed: homes when people want to come, workshops when goods are short or people without work are many. Buildings that stay empty are given up. The zone `none` clears an area again: `[[start.zone]] kind = "none"` cuts a square out of a larger zone.

### `[[start.…]]`

What stands at the beginning. `skald sim plan FILE` writes these tables from a running town.

```toml
[start]
money = 5000              # of the town
[start.town]
fill = 1.0                # build in the zones until all people have a home
[[start.road]]
kind = "lane"
points = [[-80, 10], [-20, 4], [40, 12]]
[[start.building]]
kind = "mill"
pos = [12, -8]
yaw = 90                  # exactly here. Without yaw it moves to the edge of the next street and faces it
[[start.zone]]
kind = "homes"
area = [[-80, -40], [80, -40], [80, 60], [-80, 60]]
```

### Plants make room

Nothing grows on streets, yards and houses: `[[scatter]]`, and grass, bushes, trees and rocks of a [landscape](land.md), disappear where something is built and come back when it is torn down, with their colliders. At a wall without a `yard`, wide plants keep up to 2 m away. Beside a street and a yard everything may stand 0.4 m from the edge, so an avenue is possible.

## Without a town

Everything below is a whole file. Nothing in it is special to animals or people: a kind is a name, and what it does stands in the rules. Put one into `sims/`, name it in a scene, and give the kind a [look](#looks). `skald sim run flu --days 5` shows it as numbers at once.

**An epidemic.** Whoever is healthy counts the sick within two metres. The sum of a field, `near(person, 2, ill)`, is all it takes.

```toml
# sims/flu.toml
[time]
day = 60

[ground]
area = [-40, -40, 40, 40]

[param]
risk = 0.5           # per second and sick neighbour

[kind.person]
start = 400
speed = 1.2
fields = { state = { choice = ["healthy", "sick", "immune"] }, ill = 0, rest = 0 }

[[rule]]
for = "person"
go = "if state == sick then wander() * 0.3 else wander()"

[[rule]]
name = "the first ones"
for = "person"
when = "time < 1 and chance(0.01)"
set = { state = "sick", ill = 1, rest = "rand(20, 40)" }

[[rule]]
name = "catch it"
for = "person"
every = 0.5
when = "state == healthy and chance(near(person, 2, ill) * risk * dt)"
set = { state = "sick", ill = 1, rest = "rand(20, 40)" }

[[rule]]
name = "get well"
for = "person"
when = "state == sick"
set = { rest = "rest - dt" }

[[rule]]
for = "person"
when = "state == sick and rest <= 0"
set = { state = "immune", ill = 0 }

[series]
sick = "count(person, state == sick)"
immune = "count(person, state == immune)"
```

`skald sim balance flu --try param.risk=0.05,0.1,0.25,0.5` shows from where on it no longer dies down by itself. In a town, sickness is [built in](#fire-and-sickness).

**A flock.** Two thousand birds circle around the middle and part before a hawk. Directions are added like forces.

```toml
# sims/flock.toml
[ground]
area = [-200, -200, 200, 200]
cell = 10

[kind.hawk]
start = 2
speed = 14
turn = 90

[kind.starling]
start = 2000
where = "x * x + z * z < 6400"
speed = 11
turn = 220
radius = 0.6

[[rule]]
for = "hawk"
go = "toward(nearest(starling, 200))"

[[rule]]
for = "starling"
go = "vec(-x - z, x - z) * 0.012 + away(nearest(hawk, 25)) * 2 + wander() * 0.4"
```

For birds, `height` in the look lifts them off the ground.

**A crowd with one goal.** Fifteen hundred guests leave a hall through one door. All of them follow [one field of directions](#ways-for-masses), so ten times as many cost no more search.

```toml
# sims/hall.toml
[ground]
area = [-60, -40, 60, 40]
cell = 2

[goal.door]
pos = [58, 0, 0]

[kind.guest]
start = 1500
speed = 1.5

[[rule]]
for = "guest"
go = "way(door)"

[[rule]]
for = "guest"
when = "x > 52 and abs(z) < 7"
remove = true
event = "out"
```

What else fits: a fire that eats wood (the rule under [Ground](#ground)), soldiers that a script sends with [`sim:send`](#scripts), sheep that follow grass. Carts and queues at crossings belong to the [streets](#streets) of a town.

## Looks

Everything that acts is drawn as copies of a few models. Walking is baked: a figure and a recording or clip become a handful of still poses, and every person shows the one that fits the distance walked. So a crowd costs as much as a forest. Far away the engine's [levels of detail](architecture.md#clusters-and-levels-of-detail) reduce a person to a few triangles.

`skald set quality.crowd true` goes further: everything on foot beyond about 116 m is drawn as one field. The processor then writes where each of them goes once per step of the simulation, four times a second at normal speed, and the graphics card does the walking in between. They look the same and still can be clicked. They cast no shadow there with or without it. Carts, houses and people who stand at the `spots` of a building stay single things.

```toml
[look.townsman]
walk = "sim_man_walk_#"    # models sim_man_walk_0, _1 …, one step cycle
stride = 1.4               # metres for one cycle
idle = "sim_man_idle_#"
idle_time = 3              # seconds for one cycle
load = "sim_man_carry_#"   # while carrying goods
tints = [[0.7, 0.3, 0.2], [0.3, 0.4, 0.5]]
size = [0.92, 1.08]
far = 400                  # not drawn beyond, smaller just before
paints = [                 # clothes: swaps materials of the model, everybody wears one of these and keeps it
    { wool_red = "wool_blue", linen = "linen_grey" },
    { wool_red = "wool_green" },
]
```

`tints` multiply the colour of the whole figure, skin included. `paints` change single materials, so ten of them make ten differently dressed people out of one model, without another file. They cost next to nothing: one small table for each model and entry.

`model` is a single still model instead of poses, `height` lifts it above the ground (birds, fish), `turn` rotates it in degrees.

`skald sim bake FIGURE --walk 1.5` writes such models from a [character](scene-format.md#characters), one step cycle long, and prints the `[look]` for them. `--clip NAME` takes an animation of the figure instead, `--poses 8` their number. A figure made for close views has far more triangles than a crowd needs, so each model gets `--triangles 6000`, or all of them with `0`.

## Scripts

`sim` is always there. In a scene without a simulation `sim.on` is false, and everything else is an error that says so.

| | |
|---|---|
| `sim.speed`, `sim.paused` | |
| `sim.day`, `sim.hour`, `sim.year`, `sim.time`, `sim.steps`, `sim.behind` | Read only |
| `sim.money` | Of the town. Can be written |
| `sim.on`, `sim.speeds`, `sim.goods`, `sim.needs`, `sim.buildings`, `sim.roads`, `sim.zones`, `sim.overlay` | What there is |
| `sim.param.<name>` | |
| `sim.loaded`, `sim.lost` | How much of the simulation of the server has arrived, 0 to 1 and always 1 where it is not followed. What a [save](#saving) from an older version of the game lost |
| `sim:count(kind, when)`, `sim:sum(kind, formula, when)`, `sim:mean(…)`, `sim:most(…)`, `sim:least(…)` | `sim:mean("people", "mood", "age < 16")` |
| `sim:ask(text)` | The same as text: `"count(people, food < 0.2)"`, also `sum`, `mean`, `most`, `least`, `share` |
| `sim:find(kind, when, n)` | At most `n` ids (100) |
| `sim:get(id, name)`, `sim:set(id, name, value)` | One field, or a table of all if `name` is missing. A field that leads to another thing takes its id or `nil`, one with a choice takes the word: `sim:set(wolf, "prey", hare)` |
| `sim:column(kind, formula)` | The values of all rows as a [buffer](https://luau.org/library#buffer-library) of `f32`, and their number |
| `sim:write(kind, field, buffer)` | |
| `sim:spawn(kind, { pos, … })`, `sim:remove(id)` | |
| `sim:pos(id)`, `sim:kind(id)`, `sim:name(id)` | |
| `sim:pick(from, dir, kind)`, `sim:inside(x0, y0, x1, y1, kind)` | Under the mouse, inside a rectangle on the screen. `kind` may be missing. With it, everything else is looked through, and it is cheaper |
| `sim:send(ids, pos)`, `sim:halt(ids)` | Orders for kinds with `speed` |
| `sim:mark(ids)` | Draws these brighter until the next call, buildings also with an outline on the ground (the first 12) |
| `sim:layer(name, pos)`, `sim:paint(name, pos, radius, value)` | |
| `sim:price(good)`, `sim:stock(good)` | |
| `sim:flows()` | What the town took in (positive) and spent (negative) since midnight: `{ { "tax on wages", 412 }, { "help", -95 }, … }` |
| `sim:shortage(people)` | How many more buildings of each kind would be useful, by name: `sim:shortage(500).bakery`. Fractions are meant: 0.35 of a bakery |
| `sim:series(name, n)` | [Time series](#numbers-over-time) as a list, the hours between two values, and how many older ones were left out. With `n` only the last `n` |
| `sim:last(name)` | Its newest number, `nil` if there is none (yet). Costs nothing, good for every frame |
| `sim:stuck()` | What holds the simulation up most, why and what would help, in one sentence, `nil` if nothing does. Looks at everything, so ask once a second at most |
| `sim:explain(id)` | Why somebody does what they do, or why a building does not work, as text |
| `on("sim", f)` | `name` = `born, died, arrived, left, built, fire, saved, burnt, broke, sick, starved` or an event of a rule, and `id`, `kind`, `pos`, `count`. `starved` comes just before the `died` of the same person. Whoever died is gone by then: `sim:name(id)` is `nil` |

### Building

| | |
|---|---|
| `sim:fits(kind, pos, yaw)` | `{ ok, why, pos, yaw, cost }`. With a street nearby, the place moves to its edge and turns to it. Give `pos` to `sim:build`, there it stays |
| `sim:build(kind, pos, yaw)` | Id, or nil and the reason |
| `sim:road(kind, points, { try })` | `{ ok, why, cost, line, width, built }`. `line` is where the street runs. `try = true` only asks |
| `sim:zone(kind, points)`, `sim:zone(nil, points)` | Mark or clear an area |
| `sim:demolish(id)`, `sim:demolish_road(pos)` | |
| `sim:about(kind)` | `cost, homes, workers, size, tags, upkeep, recipes, sells, keeps, room` |
| `sim:nearest_road(pos, r)` | `{ pos, dir, dist, kind }` or nil |
| `sim:ignite(id)` | Sets a building on fire |
| `sim:ghost(kind, pos, yaw, ok)`, `sim:ghost()` | A see-through preview, green or red. Without values it disappears, also that of `sim:paste` |
| `sim:copy(points)` | Everything in this area: `{ buildings, roads, zones }`, see [below](#copying) |
| `sim:paste(copy, pos, yaw, { try, show })` | `{ ok, why, cost, goods, upkeep, fits, all, built }`. `try = true` only asks, `show = true` draws the preview |
| `sim:draw{ { line = {…}, width, color }, { pos, radius, color } }` | Lines and rings on the ground, until the next call |
| `sim:undo()`, `sim:redo()` | The last 200 building steps. Money comes back too. `false` if there is nothing left, `false` and the reason if something stands in the way |
| `sim:show(overlay)` | See below |

#### Copying

A quarter that works can be built a second time:

```lua
local quarter = sim:copy({ v3(-40, 0, -40), v3(40, 0, -40), v3(40, 0, 40), v3(-40, 0, 40) })
local t = sim:paste(quarter, v3(200, 0, 0), 90, { try = true, show = true })   -- turned by 90 degrees
if t.ok then sim:paste(quarter, v3(200, 0, 0), 90) end
```

- A copy holds the buildings whose middle is in the area, zones, and streets, which end at its edge. It is a plain table with the same keys as [`[[start.…]]`](#town), relative to the middle of the area. It can be changed, kept in `store`, written into a file and pasted into another town that knows the same names.
- What stands in the way or finds no street is left out, the rest is built. `fits` of `all` streets and buildings have a place, `cost`, `goods` and `upkeep` (money per day) are those of what fits. If the town cannot pay for this, nothing is built and `why` says what is missing.
- Pasting is one step for `sim:undo()`.
- At most 1,000 buildings, streets and zones at once. Turn by 90 degrees if there are zones in it, they lie on a grid.

### Camera, tools and charts

Three modules make a playable city builder out of this. `skald new mytown --kind town` is a small one to start from, the scene `simulation` of the lab game a large one.

```lua
local view, build = require("skald/overview"), require("skald/builder")
function start() view.start({ pos = v3(0, 0, 0), dist = 180 }) end
function tick(dt) view.tick(dt) build.tick(dt) end
function draw()
    if view.button(20, 1030, 90, 34, "House") then build.use("house") end
    build.draw() view.draw()
end
```

| `skald/overview` | A camera from above |
|---|---|
| `start{ pos, dist, yaw, range, area, edge, pitch, select, orders }` | Takes over the camera and shows the pointer. `range = { 16, 480 }`: nearest and farthest distance, `pitch = { 24, 66 }`: degrees downwards near and far, `area = { x0, z0, x1, z1 }`: where the view may go, `edge`: pushing at the edge of the screen, in pixels, `select = false`: a click chooses nothing, `orders = false`: the second button sends nobody |
| `tick(dt)`, `draw()`, `stop()` | |
| `go(pos, dist, yaw, seconds)` | Fly there |
| `follow = id` | Stay with somebody |
| `picked`, `pick(ids)` | What is selected, by click or box |
| `at`, `over`, `clicked` | Ground under the pointer, whether the pointer is over a button, click on the world in this frame |
| `button(x, y, w, h, text, { on, off, size, icon, tip, sub })` | True when pressed. In `draw()`. `sub`: a small line below the text, such as a price. Text that is too long gets smaller |
| `wide(text, { size, sub })` | How wide a button for this text should be |
| `cover(x, y, w, h)` | Clicks here do not reach the world |
| `keys` | Actions of [`input`](scripting.md#cam-input-time): `select, order, drag, fast, left, right`, without a change `attack, heavy, lock, sprint, menu_prev, menu_next`, and `near`, `far` to zoom without a wheel. Give your own names to actions that turn the view: `left` and `right` of the engine walk, and here that moves it |
| `pointer()` | Where the mouse points, or the pointer that the right stick of a gamepad moves. The left stick moves the view |

| `skald/builder` | Building with preview, price and reason |
|---|---|
| `use("house")`, `use("road:lane")`, `use("zone:homes")`, `use("zone:none")`, `use("demolish")`, `use(nil)` | Tool in the hand |
| `use("copy")`, `use("paste")`, `piece` | Draw a frame and paste what is in it, as often as you like. `paste` begins with what was copied last, which is in `piece` |
| `use("pick")` | A click on a building or street takes the same kind into the hand |
| `undo()`, `redo()`, `say(text)`, `tick(dt)`, `draw()` | |
| `curve`, `again` | Streets through a middle point (off); keep the tool after building (on) |
| `keys` | `turn` and `stop`: turn the building, put the tool away. Without a change `heal` and `heavy` |

| `skald/charts` | In `draw()` |
|---|---|
| `line(x, y, w, h, { "price.bread", … }, { title, days, min, max })` | Names of [series](#numbers-over-time), lists of numbers, or `{ name, values, color }` |
| `bars(x, y, w, h, { { name, value }, … }, { title, sort, max })` | |
| `flow(x, y, w, h, sim:flows(), { title })` | Income to the right, spending to the left |

`ui:ray(x, y)` gives the start and direction of the view ray through a point of the screen, for `sim:pick` and `world:ray`.

### Overlays

`sim:show("smoke")` lays the colours of a layer over the ground. `"mood"`, `"traffic"`, `"supply:water"`, `"work"`, `"zones"`, `"value"` colour buildings, streets and areas. `sim:show(nil)` ends it.

## Numbers over time

Every hour the simulation writes down: number of each kind, births, deaths, mood, needs, people without work, free homes, money, price and stock of every good, what is made and used, traffic. Your own go into the file:

```toml
[series]
hungry = "count(people, food < 0.2)"
smoke = "mean(cells, smoke)"
```

`sim:series("price.bread")` returns them. The names: each kind, `people`, `buildings`, `carts`, and in a town `money, mood, idle` (without work), `open` (free work), `beds` (free), `wage, purse` (money per person), `born, died, starved, arrived, left, sick, jam`, `need.<need>`, `price.<good>`, `stock.<good>`, `made.<good>`, `used.<good>`. `skald sim run --csv FILE` writes all of them. Old values are thinned out, so a century needs no more memory than a year.

## Saving

A [save](saving.md) contains the whole simulation. Columns are stored one after the other and compressed: 20,000 people with a town around them take two megabytes and about 16 milliseconds. What was built and can be taken back with `sim:undo` is part of it.

A save from an older version of the game is taken over as far as possible. Everything is found again by its name, so kinds, goods, zones, streets and fields may be added or change their order:

- New fields start with their first value, and fields that no longer exist are forgotten.
- Buildings, zones, goods and kinds that no longer exist are missing afterwards. Whoever lived or worked in such a building looks for another one. A street whose kind is gone becomes one of the first kind, and without any `[road.…]` the town goes on without streets.
- With another `area` or `cell` in `[ground]`, layers and zones are taken over where the old ground was.
- If something in the list of building steps no longer exists, the list starts empty.

`sim.lost` is a list of sentences about what was lost, empty if nothing was. The game can show them: `for _, what in sim.lost do print(what) end`. They are also in the log. To try it before players do, keep a state with `skald sim run --days 30 --save old.sim`, and after a change to the rules run `skald sim run --from old.sim`: it says what is lost and how the town goes on.

A save that cannot be read at all, because it is damaged or from a newer version of the game, does not stop the scene. The simulation starts anew, the log says why, and the old state stays in the save under `store._sim_kept`, by the name of the scene.

## Several players

In a game with a [`net.toml`](networking.md) the server computes the simulation, and all others watch it (or [calculate along](#everybody-calculates)). Whoever joins gets the town piece by piece, what is near first. From then on only changes are sent, near ones more often. Between two messages everybody walks on by themselves, so a street full of people costs little. If the host leaves and the game [goes on](networking.md#when-the-host-leaves), the town goes on with it. A town of their own that a player had saved in this scene stays in their save while they visit somebody else's. Only whoever plays on after the host has left saves the joint town in its place.

Scripts and the [builder](#camera-tools-and-charts) stay as they are. On a client these become requests to the server: `sim:build`, `sim:demolish`, `sim:road`, `sim:demolish_road`, `sim:zone`, `sim:paste`, `sim:undo`, `sim:redo`, `sim:send`, `sim:halt`, `sim.speed` and `sim.paused`. The result is seen a moment later:

- `sim:build` gives neither an id nor a reason if the request is on its way, `sim:road` and `sim:paste` say `built = true`, `sim:undo` says `true`.
- What the client itself can see is wrong, such as a place that is taken, is said at once. If the server says no, the client gets `on("refused", f)` with `what` (one of the words of `ask` below) and `why`.
- Requests leave ten times a second. Whoever drags a group along with the pointer and calls `sim:send` in every frame only asks for the last place. A group may have any size up to 65,000.
- A place that is not a number, because the script divided by zero, is not sent and ends in `on("refused", f)` as well.
- What a script asks for before it has seen the simulation of the server is not sent. So a `start()` that builds a first street or sets the speed does this once, on the server.
- `undo` takes back the last step of all, not that of the one who asks.

Everything else that changes something, such as `sim:set`, `sim:spawn`, `sim:paint`, `sim.money` or `sim.param`, does nothing on a client: do it on the server, where [`net.server`](networking.md) is true, and let clients ask with a message. `on("sim", f)` is called everywhere.

```toml
[share]
on = true        # false: every program runs a simulation of its own
budget = 48      # most kB per second to each client
near = 150       # metres. Twice as far away, changes come less often
ask = ["build", "demolish", "road", "zone", "paste", "undo", "speed", "send"]   # requests the server grants to clients
way = "changes"  # or "together": every program calculates, see below
```

`ask = []` lets clients only watch. To decide case by case, the script of the server sets a function. Without one, everything in `ask` is granted:

```lua
sim.allow = function(player, what, args)
    if what == "speed" then return false, "Only the host changes the speed" end
    return player.figure ~= nil
end
```

Names in a request are checked before the function is called: an `args.kind` is always a building, road or zone of this simulation, and only when a zone is taken away is it `nil`. `args` holds what was asked for: `kind`, `at = { x, z }` and `yaw` for `build`, `id` or `at` for `demolish`, `kind` and `points` for `road`, `kind` and `area` for `zone`, `piece`, `at` and `yaw` for `paste`, `ids` and `to` for `send`, a number or `true` / `false` for `speed`. Whoever only watches the game can change nothing.

`near` is measured from the figure of the player, or from the camera if they have none. A server sends all of this in addition to the `budget` in `net.toml`, but not more than half of what the line carries. Only until a new player has seen everything once, it may be up to four times as much.

### Everybody calculates

With `way = "together"` the server sends no changes but the commands: who built what after which step. Every program calculates all steps itself, and the same commands give the same town everywhere. On the line this costs almost nothing, however many people live there, and everybody sees every value exactly. In return every program needs the computing time of the server and its memory.

| | `"changes"` | `"together"` |
|---|---|---|
| Line | Grows with what happens near the player | About a kilobyte per second, plus the commands |
| Computing time of a client | Little | As much as the server |
| Joining | What is near is there first | The whole simulation has to arrive first, then the client catches up. `sim.loaded` goes from 0 to 1 |
| Suits | Clients that are slower than the server, short visits | Large towns and herds, slow lines, long games |

Scripts are the same for both. The server may change anything at any time, with `sim:set`, `sim:write`, `sim:paint`, `sim.param` and all others: these are commands as well and are sent along. `sim:write` costs four bytes per row each time, so on a large table do not call it in every frame. The wind of the world counts for the simulation only when it changes noticeably.

- **Is it still the same?** Every 64 steps the server sends a checksum of every column. If a client has something else, it writes to the log which column it was and loads the simulation again. After the third time in a short while it only watches from then on, as with `"changes"`.
- **Joining late.** A new client gets a save of the running simulation and all commands since. It calculates up to 8 ms per frame until it has caught up. If the server is at a high speed and the client falls further and further behind for 15 seconds, it only watches from then on.
- **Other files.** Client and server need the same version of the engine and the same file in `sims/`. Otherwise the client only watches.
- **Leaving.** If the host leaves, everybody already has the whole town. The next host goes on from there.

A script that only one client runs must not change the simulation, and it cannot: there the calls are requests or do nothing, as described above.

## Commands

Without a name they take the simulation of the start scene, or the only one. `--set param.rain=0.2` changes a value for the run, `--seed 5` the random numbers, `--years`, `--days` and `--ticks` the length.

| | |
|---|---|
| `skald sim run [NAME] --years 10` | Run without graphics and print a table. `--show people,price.*` picks the columns, `--rows 40`, `--csv FILE`, `--json`, `--books` checks money and goods, `--save FILE` keeps the state at the end and `--from FILE` goes on from there, `--plan FILE` writes the town at the end as `[[start.…]]` tables |
| `skald sim balance [NAME] --try KEY=a,b,c` | Runs every combination on all cores and says for each when the economy tips over and what went first. `--seeds 3`, `--goal "people > 500"`, `--show`, `--json` |
| `skald sim bench [NAME] --people 100000` | Time per step and system |
| `skald sim rules [NAME]` | Every rule with what it costs and how many rows it touched |
| `skald sim ask "mean(people, mood)"` | In the running dev mode. `skald sim ask people "food < 0.2"` lists some |
| `skald sim why` | What holds the running simulation up most, see [below](#what-is-stuck) |
| `skald sim why ID` | Why somebody does what they do |
| `skald sim bake FIGURE` | Turn a character into [still poses](#looks) |
| `skald sim plan FILE` | Write the streets, buildings and zones of the running town as `[[start.…]]` tables |

Over MCP, `sim` also takes `do = "state"` (time, counts, last numbers) and `do = "speed"`. `simulate` runs `run`, `balance` and `bench`. When a file in `sims/` changes while the dev mode runs, the simulation goes on from where it is with the new rules, looks and values. A `[param]` that a script has changed keeps the value of the script, and what only counts at the beginning (`start` of kinds, people and layers, `[[start.…]]`) needs `skald restart`.

### What is stuck

`skald sim run` ends with one sentence, `skald sim why` says it about the running dev mode, `sim:stuck()` to a script: the worst bottleneck, its cause, what would help.

```
People lack food (12 % on average) because the bakeries wait for flour, the mills wait for grain and all 3 farms work as much as they can: build 2 more farms
```

In a town it compares unmet needs, workshops that wait, beds, empty places of work, people without work, the money of the town and traffic, and follows a missing good back to the building where it really hangs. Without a town it names the kind that dies out, the rule that took most of them, and a `skald sim balance` to try.

## Speed

`skald sim bench --people 100000` measures the time per step and system on your own machine, `skald sim rules` what each rule costs.
