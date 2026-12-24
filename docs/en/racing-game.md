# A racing game

[Cars](cars.md) drive and [races](racing.md) are run. This page is about what makes people come back: parts and tuning, classes and championships, a car that looks like nobody else's, damage that hurts, rain in the middle of a race, points for drifting, and opponents who are as good as you are.

It comes after the other two pages: first a car that is fun to drive, then a course with a start and a finish, then this. For cars that only fill the streets see [Traffic](traffic.md), for a race against people on other computers [Racing over the network](racing.md#over-the-network).

All of it is TOML and a few lines of Luau. What a game does not load costs nothing. The names of the modules:

| | |
|---|---|
| [`skald/race/workshop`](#workshop) | Parts and sliders, what somebody owns, money, points and classes |
| [`skald/race/series`](#championships) | Championships over several scenes, with a class and prize money |
| [`skald/race/livery`](#liveries) | Paint, stickers, start numbers |
| [`skald/race/drift`](#drifting) | Points for drifting |
| [`skald/race/adapt`](#opponents-as-good-as-the-player) | Opponents that follow the pace of the player |
| [`race.strategy`](#pit-strategy), [`race.sky`](#weather-in-a-race) | Fuel, tyres and weather in a race, part of `skald/race` |
| [`drive.aids`](#driving-aids), [`drive.dash`](#cockpit), `drive.mirror` | Part of `skald/drive` |

`skald recipe fahrzeug_werkstatt` shows most of it in one scene.

## Money, parts and opponents in one evening

`skald new mygame --kind racing` is a race of three laps against four karts. Two files and a few lines make a game with a reason to drive the next race.

**1. Something to buy.** A new file:

```toml
# workshop.toml
[[part]]
name = "map"
slot = "Engine"
title = "Engine map"
about = "8 % more torque everywhere"
price = 400
scale = { "engine.torque" = 1.08 }
[[part]]
name = "short"
slot = "Gearing"
title = "Short gear"
about = "Faster out of the corners, slower on the straight"
price = 250
scale = { "gearbox.final" = 1.1 }
[[part]]
name = "light"
slot = "Frame"
title = "Light frame"
price = 700
add = { mass = -12 }

[[slider]]
name = "bar"
title = "Front anti-roll bar"
path = "front.bar"
from = 0.6
to = 1.4
step = 0.2
```

**2. Prize money.** In `scripts/start.luau` of that game, below the other `require` lines:

```lua
local shop = require("skald/race/workshop")
local adapt = require("skald/race/adapt")
local PRIZE = { 300, 200, 120, 80, 50 }
shop.start({ money = 150 })
shop.apply(player.car)          -- below local player = …
```

In `race.start`, at the beginning of `on_finish`, which gets the results:

```lua
on_finish = function(results)
    shop.earn(PRIZE[race.place(player)] or 0)
    adapt.learn(results, player)
```

**3. A way in.** One more line in the pause menu:

```lua
local parts = { "Workshop", function() shop.menu(player.car, { back = pause }) end }
menu.pause({ restart = again, more = { parts, aids }, note = CREDIT })
```

**4. Opponents that keep up.** The game sets four fixed levels. Replace the line `driver.level, driver.pace = skill.level, skill.pace` by one that puts them around the level of the player:

```lua
driver.level, driver.pace = clamp(adapt.level() + (2.5 - i) * 0.12, 0, 1.05), nil
```

Drive a race, open the pause menu, buy the engine map, and the row says how many points it brings. Money and parts lie in [`store`](scripting.md#store), so they are there again tomorrow. After two or three races the second kart is about as fast as you are.

## Workshop

`workshop.toml` lies beside `game.toml`:

```toml
[[part]]
name = "chip"
slot = "Engine"                          # one part per slot
title = "Engine map"
price = 900
scale = { "engine.torque" = 1.08 }       # this many times as much
[[part]]
name = "slicks"
slot = "Tyres"
price = 1800
set = { "axles.tyre" = "slick" }         # this value. axles. means front. and rear.
[[part]]
name = "springs"
slot = "Chassis"
price = 1200
add = { "axles.spring" = 20 }            # this much more

[[slider]]
name = "rear_bar"
title = "Rear anti-roll bar"
path = "rear.bar"
from = 0.6
to = 1.6
step = 0.2
needs = "springs"                        # only with this part fitted
```

```lua
local shop = require("skald/race/workshop")
shop.start({ money = 5000 })
shop.apply(player.car)                             -- everything that is fitted, at the start of a scene
if input:pressed("use") then shop.menu(player.car) end
```

A part changes values of [`cars/<name>.toml`](cars.md#carsnametoml), named by their way through the file. The physics computes with the result, so heavier springs, a longer gear or a wing do what they do in the file. Only the shape stays: `size`, `clearance`, `wheelbase`, `model`, `[lean]`, `[belts]`, `[cabin]`, `[lamps]`, `[[part]]` and `[[wiper]]` belong to the car.

| Key of `[[part]]` | Default | |
|---|---|---|
| `name`, `slot` | required | Two parts of one slot replace each other |
| `title`, `about` | the name | What players read |
| `price` | 0 | 0 = everybody has it |
| `cars` | all | List of the cars it fits |
| `set`, `scale`, `add` | – | Tables from a way to a value. In a curve such as `engine.torque` only the second column changes, in a list every number |
| `model`, `at`, `rot` | – | A model that is hung onto the car, metres and degrees from its origin |

| Key of `[[slider]]` | Default | |
|---|---|---|
| `name`, `from`, `to` | required | |
| `path` | the name | A way, or a list of them |
| `how` | `"scale"` | `scale`, `add` or `set` |
| `step` | a tenth of the range | |
| `title`, `unit`, `cars`, `needs` | – | `needs` = name of a part |

`[[class]]` with `name` and `points` replaces the classes E 400, D 500, C 575, B 650, A 725, S 825 and X 999.

| | |
|---|---|
| `shop.start{ money, file, name, free }` | Reads the file and the save. `money` 0 at the beginning, `file` `"workshop"`, `name` of the save `"workshop"`, `free` = everything belongs to everybody |
| `shop.menu(car, { back, changed })` | The workshop as a menu. Each row says how many points it brings |
| `shop.apply(car)` | Everything that is fitted and set, onto a car in the world |
| `shop.money()`, `shop.earn(n)`, `shop.reset()` | |
| `shop.list(make)` | List of `{ part, owned, fitted, missing }`, `missing` = why it cannot be had |
| `shop.buy(make, name)`, `shop.fit(make, name)`, `shop.remove(make, slot)` | true, or false and why. `fit` buys as well |
| `shop.dials(make)`, `shop.tune(make, name, value)` | Sliders and their values, nil = as built |
| `shop.build(make)` | The changes as a list, for `car:rebuild` |
| `shop.rate(make, with)` | [Rating](#how-fast-is-a-car) and `class`, also with one part more |
| `shop.rival(make, limit, taste)` | Changes that bring a car just below so many points or into this class, and its points. The same `taste` (0 to 1) always gives the same car |
| `shop.class(points)`, `shop.limit(class)` | Name of the class for so many points, and the most points of a class |
| `shop.parts`, `shop.sliders`, `shop.classes` | What the file says, to read. For a workshop with a screen of your own |
| `shop.locked` | Set it to `function(part, make)` that returns a reason, or nil |

### How fast is a car?

`world:rate_car("kestrel")` computes a lap of an imagined course and tells `points` (100 to 999), `lap` in seconds, `top` in m/s, `sprint` to 100 km/h in seconds, `stop` from 100 km/h in metres, `side` in g, `kw`, `nm` and `kg`. A list of changes as the second value rates the car with them, `car:rating()` the one that stands there. The car has to be loaded: it stands in the scene, or its name is in `preload` of the scene or of `game.toml`. Otherwise the error is `car 'kestrel' is not loaded. Add it to preload of the scene or of game.toml`. The function takes far less than `skald car test`, but knows less: it does not drive.

### Without the workshop

```lua
car:rebuild({ { scale = { ["engine.torque"] = 1.2 } }, { set = { ["axles.tyre"] = "slick" } } })
car:rebuild()                       -- as built
print(car:spec("rear.bar"), car:spec("rear.bar", true))   -- now, and as built
```

A mistake in a way is an error that says what there is. Over the network a rebuild is not sent: every computer has to do the same.

## Championships

`championships/<name>.toml`:

```toml
title = "Autumn Cup"
class = "C"                              # nobody is faster than that
points = [10, 6, 4, 2, 1]
prize = [3000, 2000, 1000]               # money for each race
bonus = [10000, 5000]                    # money at the end
after = "spring"                         # only for whoever was among the first three there
laps = 4
[[rounds]]
scene = "ring"
weather = { chance = 0.4 }
[[rounds]]
scene = "pass"
laps = 1
[[drivers]]
name = "Ada"
car = "kestrel"
level = 0.8
livery = "stripes"
```

```lua
local series = require("skald/race/series")
series.begin("autumn")                   -- in the menu: goes to the scene of the first round
series.race({ player = player })         -- in every scene, instead of race.start
if series.next() == false then world:load("menu") end   -- after the results
```

`laps`, `pits`, `wear`, `damage`, `level` and `weather` mean the same as in [`race.start`](racing.md#race) and can stand in the file, in one of the `[[rounds]]`, and in `series.race`, which counts most. A `[[drivers]]` has `name`, `car` (the player's without it), `level`, `paint` (a table of materials) and `livery`. With a `class` every opponent gets parts from the [workshop](#workshop) until it only just fits, so call `shop.start` first; the same goes for `prize` and `bonus`.

| | |
|---|---|
| `series.list()` | All of them: `name`, `title`, `about`, `class`, `rounds` (how many), `round` (the next one), `won` (best place at the end), `locked` (title of the one that has to come before) |
| `series.allows(name, make)` | May this car take part? false and why |
| `series.begin(name, again)`, `series.enter(name, again)` | Goes on where it stopped, with `again` from the start. `enter` stays in this scene |
| `series.race(o)` | A race of the round. Without a championship simply `race.start(o)` |
| `series.result` | After a race: `place`, `points`, `money`, `over`, `final` (place at the end). `on_finish` gets it as its second value |
| `series.standings()`, `series.now()`, `series.leave()`, `series.won(name)` | |

`on("series", …)` reports `e.name`, `e.place`, `e.over` and `e.final`. A single row of races without a file is [`race.cup`](racing.md#championship).

## Liveries

`liveries/<name>.toml`:

```toml
title = "Stripes"
paint = { body_paint = "paint_white" }   # this material instead of that one
[[sticker]]
material = "sticker_flame"               # a material with decal
at = [0.95, 0.6, 0.2]                    # metres to the right, up and back from the origin of the car
from = "right"                           # left, right, top, front or rear
size = [0.9, 0.5]
both = true                              # on the other side too, still readable
[[number]]
material = "sticker_digits"              # a decal with 10 cells: 0 to 9
at = [0.95, 0.65, -0.3]
from = "right"
size = [0.22, 0.36]                      # of one digit
both = true
```

```lua
local livery = require("skald/race/livery")
livery.apply(player, "stripes", { number = 7 })
```

Stickers are [decals](transparency.md#decal): they go around every bend of the panels and stay on the car. A car carries 24, and each digit is one. More keys: `deep` (0.5, how far the sticker reaches into the car), `spin`, `tint`, `alpha`, `cell`, and `gap` between digits. The picture for numbers is up to the game, the engine brings none.

`livery.menu(player, { number, back, changed })` lets people choose, `livery.list()` names all. `keep = true` in `apply` leaves the old stickers on.

## Damage

Crashes always show: panels come off, paint is scraped. `car.frail` from 0 to 1 decides how much of it is felt while driving, 0 without an entry. In `race.start` it is `damage = 0.5` for everybody.

| Hit | |
|---|---|
| Front | The radiator leaks: less power and steam, less downforce in front, more drag |
| Rear | Less downforce at the back, more drag |
| Side | More drag |
| At a front wheel | A bent track rod: the car pulls to one side |

`car.wounds` tells how bad it is: `front`, `rear`, `left`, `right` from 0 to 1, `bent` from −1 to 1, and what is left of it for the driver: `power`, `drag` and `pull` in degrees. `car:mend(0.5)` takes half of it away, `car:repair()` all, a [pit stop](racing.md#pit-stops) does it as well.

## Weather in a race

```lua
race.start({ laps = 8, weather = { { at = 3.5, state = "rain", fade = 40 }, { at = 6, state = "fair" } } })
race.start({ laps = 8, weather = { chance = 0.5 } })
```

The scene needs a `[weather]` table. `at` counts laps of the leader, `state` is one of the [weather](weather.md), `fade` the seconds it takes (45). With a `chance` the engine rolls the dice: `wet` (`"rain"`), `dry` (`"fair"`), `back` 0.6 = how likely it clears up again. `sight` 2 is how many laps ahead the forecast sees. `race.sky.next()` returns `{ state, laps }` or nil, and `race.hud` shows it. `on("race_weather", …)` reports `e.state` and `e.seconds`.

After the rain the line everybody drives on dries first. There it has more grip and less spray, and it shows on the road. Drivers reckon with it. `world:track_wet()` returns two numbers: how wet the line is, and how wet the road is beside it. This is not saved, and it does not happen on the road of a [landscape](racing.md#on-the-road-of-a-landscape) nor in games over the network, where the whole road dries evenly.

## Pit strategy

`race.strategy.see(player)` measures what the car really uses, lap by lap:

| | |
|---|---|
| `left` | Laps to the finish |
| `fuel`, `tyres` | Laps they last, nil while that is unknown or without end |
| `within` | The next stop has to be within so many laps, nil = none needed |
| `stops` | Stops still needed |
| `need` | Litres to the finish |

`race.hud` shows the shorter of the two and the forecast, `strategy = false` hides both. `race.strategy.menu(player, { tyres = { "road", "rain" }, back })` lets people choose tyres, fuel and repairs for the next stop. More under [Pit stops](racing.md#pit-stops). Fuel has no weight in the physics.

## The best lap

`race.ghost.save("ring")` and `race.ghost.show("ring")` keep the best lap and let it [drive along](racing.md#race). `race.hud({ delta = "ring" })` adds how many seconds you are ahead (green, below 0) or behind (red) at this very place, `race.ghost.delta("ring", who)` returns the number.

## Drifting

```lua
local drift = require("skald/race/drift")
drift.watch(player, { zones = { { from = 200, to = 420, title = "Hairpin", stars = { 2000, 4000, 7000 } } } })
function draw() drift.hud(player) end
```

Angle times speed counts, and changing from one side to the other without a pause makes the chain grow, up to 5 times. Points are safe once the car has driven straight for a moment. Whoever leaves the road or hits something loses those that are not.

| Option | Default | |
|---|---|---|
| `from`, `best` | 12, 48 | Degrees from which it counts, and from which more brings nothing |
| `slow` | 9 | m/s below which nothing counts |
| `hold` | 1.3 | Seconds in which the next slide continues the chain |
| `worth` | 300 | Points a second at 30 m/s and the best angle |
| `zones` | everywhere | Only there: metres along the road, `title`, and points for each star |

`drift.see(player)` returns `total`, `now` (not safe yet), `chain`, `best`, `angle` and `zones`. `drift.reset(e)` and `drift.stop(e)` end it. `on("drift", …)`: `e.who`, `e.points`, `e.chain`, `e.seconds`, `e.kept`. `on("drift_zone", …)`: `e.who`, `e.title`, `e.points`, `e.stars`. A car with much power at the rear and `car.stability = 0` drifts best.

## Opponents as good as the player

```lua
local adapt = require("skald/race/adapt")
race.start({ rivals = 5, level = adapt.level(), on_finish = function(results)
    adapt.learn(results, player)
end })
```

After each race the best laps are compared, not the places, so one spin makes nobody a beginner. The level is kept in the save.

`adapt.start{ … }` changes how: `start` 0.6, `least` 0.15 and `most` 1.05 are the levels, `place` 2 is where somebody should finish who drives as well as usual, `rate` 0.03 is the change per percent of lap time and `step` 0.12 the most per race. `name` keeps several apart, for instance one per class. `band` above 0 also works during the race, if `tick` calls `adapt.watch(race, dt)`: whoever is far ahead of the player gets up to that much less level, whoever is far behind more.

## Driving aids

```lua
drive.aids.default("normal", { frail = 0 })        -- for whoever has not chosen yet
drive.aids.apply(player.car)
drive.aids.menu({ car = player.car })
```

`"easy"`, `"normal"` and `"expert"` set everything at once, and each aid can be set apart: `abs`, `traction`, `stability`, `steer_help`, `auto`, `guide` and `frail`. The choice is saved for all cars. `drive.aids.get(name)`, `set(name, value)` and `use(level)` do the same without the menu. In a pause menu they are one line: `menu.pause({ more = { { "Driving aids", function() drive.aids.menu({ car = player.car }) end } } })`.

`car:guide("full")` draws the ideal line on the road in front of the car: green where there is time, yellow at the right speed, red where the car is too fast for what comes. `"brake"` shows only the places to brake, `"off"` nothing. It is computed for this car, its tyres and the weather. On a split screen the second value is the picture it appears in.

## Cockpit

```lua
drive.mirror = true                                -- a mirror in the cockpit
function draw() drive.dash(player.car) end         -- instruments on the dashboard, in the cockpit only
```

`drive.dash(car, { at, tilt, size, view, always })` finds its place from `cabin.at` and `eyes` of the car; `at` in metres and `tilt` in degrees correct it. It shows revs, speed, gear, lap, times and damage. A [seat](racing.md#several-people) has `s:dash()`.

`drive.mirror = { views = { "cockpit", "bonnet" }, x = 0.34, y = 0.02, w = 0.32, h = 0.12 }` chooses the cameras and the place, as shares of the screen; seats have the same option. The mirror is a real second picture and costs as much as one of its size. There is none on a split screen, in replays and in 2D. [`cam:mirror`](scripting.md) hangs one up without a car.

## A garage that opens step by step

A game gets longer when not everything is for sale on the first day. `shop.locked` is asked for every part and answers with the reason that the menu shows:

```lua
local shop = require("skald/race/workshop")
local series = require("skald/race/series")
local WHEN = { slicks = "autumn", turbo = "winter" }        -- part → championship to win first

shop.start({ money = 5000 })
function shop.locked(part, make)
    local cup = WHEN[part.name]
    if cup and (series.won(cup) or 99) > 3 then return "after a podium in the " .. cup .. " cup" end
end
```

And a list of championships for a menu of your own, with what stands in the way of each:

```lua
for _, c in series.list() do
    local ok, why = series.allows(c.name, player.car.make)
    local state = if c.locked then `first win {c.locked}` elseif not ok then why else `round {c.round} of {c.rounds}`
    print(c.title, state)
end
```

## Checking it

```sh
skald car test kart                                       # sprint, braking, grip: measured by driving
skald eval "return world:rate_car('kart')"                # points, lap, top, sprint … computed
skald eval "return world:rate_car('kart', { { scale = { ['engine.torque'] = 1.08 } } }).points"
skald eval "require('skald/race/workshop').earn(5000)"    # money for trying out
skald eval "local c = world:find('player').car c.frail = 1 return c.wounds"
skald test                                                # the bot of the game drives a race
```

`car:spec("engine.torque")` tells what the physics computes with right now, `car:spec("engine.torque", true)` how the car was built. If both are the same after buying a part, `shop.apply` is missing at the start of the scene.

## When something is wrong

| Message or sight | What to do |
|---|---|
| `call shop.start{} before anything else of skald/race/workshop` | Also in a scene that has only races: `series.race` with a `class` and `prize` need the workshop |
| `workshop.toml: [[part]] 3 has no key 'cost'. There are: …` | The message lists the keys. Here it is `price` |
| `workshop.toml: [[part]] 2 needs name and slot`, `there are two parts called 'map'` | Names are what the save remembers. Do not change them later |
| `workshop.toml: [[slider]] 1 needs name, from and to, and to is the larger one` | |
| `workshop.toml: slider 'bar': how is scale, add or set` | |
| `workshop.toml: part 'map': …` | The way through the car file is wrong. The rest of the message says what there is at this place |
| `race.start: weather needs a [weather] table in the scene, for example with state = 'fair'` | Without the table a scene has no weather that could change |
| `race.start: weather 1 needs at (laps) and state` | A list of changes, or one table with `chance`, not both |
| `championships/autumn.toml needs [[rounds]], each with a scene` | |
| `liveries/stripes.toml: from is 'side', use left, right, top, front or rear` | |
| `drift.watch: zone 1 needs from and to, metres along the road` | `skald track show NAME` prints where the corners are |
| `aids: there is no help called 'tc'` | They are called `abs`, `traction`, `stability`, `steer_help`, `auto`, `guide`, `frail` |
| A sticker is not there | Nothing of the car lies within `deep` metres of `at`, or the material has no `decal`. Or it is the 25th |
| The opponents stay slow although `level` is high | `driver.pace` holds them back: the speed they never exceed. Set it to nil |

## What it costs

A module costs when it is loaded and used. Money, parts, championships and levels are a few tables that are only touched in menus and after a race. Rating a car computes a lap and is meant for menus, not for `tick`. Stickers are decals: each is drawn where it lies on the car, so ten cars with 24 of them are 240 decals in the picture. The mirror is the expensive one: a second picture of the scene in its size, in every frame.

## Further

- [Cars](cars.md): what the values mean that a part changes
- [Racing](racing.md): tracks, starts, pit stops, replays, split screen
- [Matches](matches.md): ranks and lobbies for races against people
- [Making sounds](making-sounds.md): engines, tyres and a horn without a download
