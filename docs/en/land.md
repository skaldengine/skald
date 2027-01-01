# Land

A land is a landscape described by a text file: its shape, its ground, its roads and rivers, what grows on it. It can be 16 × 16 km large and is still 25 cm fine where the camera stands. Nothing is modelled and nothing is baked by hand, a saved file is visible a moment later.

```toml
# scenes/valley.toml
land = "valley"                # lands/valley.toml instead of a height map
```

```toml
# lands/valley.toml
size = 4096                    # edge in metres, around the origin
seed = 7
base = 40                      # height before the first layer

[[layer]]
kind = "mountains"
height = 620
size = 1900                    # from one ridge to the next

[[layer]]
kind = "erosion"               # rain carves valleys and carries the soil down

[[layer]]
kind = "river"
name = "brook"
from = [-300, -1900]           # finds its own way downhill

[[spline]]
name = "road"
kind = "road"
width = 6
rows = """
-900 1200
-420  700
  60  380
"""

[[ground]]
name = "meadow"
material = { set = "grass", size = 2.2 }
[[ground]]
name = "rock"
material = { set = "rock", size = 6 }
where = { slope = [36, 90] }

[[biome]]
file = "firs"                  # biomes/firs.toml
where = { height = [30, 420], slope = [0, 34] }
```

`skald land describe valley` says what came out of it in words and numbers, `skald land map valley` draws it with contour lines, and `skald land sketch` writes such a file from a sentence. See [Tools](#tools).

## A first landscape

From a sentence to a place you can walk through, in a new game:

```sh
skald new valley --kind thirdperson
cd valley
skald land sketch "river from the north, village on the plateau, forest in the west" --land valley --scene
skald play --scene valley
```

`--scene` writes `scenes/valley.toml` and `scripts/valley.luau` beside the land: sky, weather, and a character of the game, who stands in the village and looks down into the valley. Where a sentence has no village, the best flat place is taken. If the game has models of houses (`cottage`, `house`, `hut`, `cabin` or `farm` in the name), they stand around the village green, otherwise it is only even ground with a name. The answer says what was written and what the game lacks.

Then change it. Keep `skald dev --scene valley` open, every saved file is visible in a moment:

1. Look at the whole: `skald land map valley` draws it, `skald land describe valley` says where rivers fall, how steep the road is and what looks wrong.
2. Another land of the same kind: write another `seed` into `lands/valley.toml`. More height: `height` of its layers. Every layer has a comment that names the word it came from.
3. A road to the village: append this to the file. It [finds its own way](#roads-that-find-their-way), and gets a bridge where it crosses water. The places are those on the map, the second is the village.

   ```toml
   [[spline]]
   name = "road"
   kind = "road"
   paint = "earth"
   find = true
   rows = """
   1000 185
   -14 307
   """
   ```
4. What grows is in `biomes/forest.toml` and `biomes/meadow.toml`, see [Biomes](#biomes).
5. Things you put into the scene stand on the ground with `ground = true`. `skald land flat 20 20` names places where a house fits. Plants make room for [everything large that has a `collider`](#plants-and-houses).
6. `start = "valley"` in `game.toml` lets the game begin here.

The words it knows: mountains, hills, plain, peak, plateau, valley, canyon, cliff, terraces, island, sea, lake, river, road, path, village, forest, meadow, swamp, snow, desert, cave and rocks, with `large` or `small`, a direction (`in the north`, `from the east`, `to the southwest`) or another thing (`on the plateau`, `into the lake`). For what it does not understand it says so.

## The land file

`lands/<name>.toml`, and next to it a folder `lands/<name>/` with any number of further files, which count as one file with it, exactly as with [scenes](scene-format.md#a-scene-in-several-files). Everything is in metres and degrees, `x` to the east, `z` to the south, `y` up.

| Key | Default | Meaning |
|---|---|---|
| `size` | 2048 | Edge of the land, up to 16384. It lies around the origin. Beyond it the same layers, rain and woods go on in coarse form up to the horizon. |
| `seed` | 1 | Another number, another land |
| `base` | 0 | Height before the first layer |
| `grid` | automatic | Distance of the points on which erosion, rivers and lakes are computed: `size` / 2048, at least 1. Smaller is finer and slower, down to 0.5 and `size` / 4096. |
| `cell` | 0.25 | Finest distance of two points of the ground, next to the camera, 0.1 to 4 |
| `sea` | – | Water surface at this height, up to the horizon |
| `sea_water` | – | [Water keys](scene-format.md#water-rivers-lakes-waterfalls) of the sea, such as `{ waves = 1, clear = 6 }`. `{ sea = {} }` lets the wind [make its waves](scene-format.md#a-sea-made-by-the-wind) |
| `horizon` | 12000 | How far the ground is drawn, from the camera |
| `[[layer]]` | | Shape, one after the other |
| `[[spline]]` | | Roads, paths, fences, walls, cables |
| `[[volume]]` | | Caves, arches, overhangs |
| `[[ground]]` | | What the ground is made of, up to 8 |
| `[[biome]]` | | What grows and lies there |
| `[[region]]` | | Named places with weather, sound and mood of their own |

### Layers

Layers are like those of a picture: each changes what the ones before it made, none is ever destroyed, and `off = true` takes one out. The land is computed again from the text whenever it changes. That happens when a scene that names it is loaded, never for the other scenes of the game, and the result is kept in `cache/cooked`.

| Key | Default | Meaning |
|---|---|---|
| `kind` | required | What it makes, see below |
| `name` | `""` | For the editor, for `skald set` and for other parts of the file |
| `off` | false | |
| `strength` | 1.0 | 0 = none of it, 1 = all, more is possible |
| `blend` | `"add"` | `"add"`, `"set"`, `"max"`, `"min"` |
| `where` | everywhere | [Where](#where) it counts |
| `seed` | – | Its own randomness, otherwise from `seed` of the land and its number |

| `kind` | Makes | Its keys |
|---|---|---|
| `tilt` | The whole land falls to one side, so that rivers flow | `height` 50 (from one edge to the other), `angle` 180 (compass direction it falls to, 0 = north) |
| `hills` | Soft rolling ground | `height` 40, `size` 400, `octaves` 5, `rough` 0.5 |
| `mountains` | Ridges and valleys | `height` 500, `size` 1800, `octaves` 7, `sharp` 1.0, `warp` 0.35 (how far ridges bend) |
| `rough` | Bumps and stones, the detail for near | `height` 0.35, `size` 6, `octaves` 4, `rough` 0.5 |
| `crags` | Rock faces break up into ribs and runnels that follow the fall of the slope, fine ones running into large ones. Only where it is steep | `height` 4 (from runnel to rib), `size` 16 (from rib to rib), `octaves` 3, `sharp` 0.6 (broad ribs, narrow runnels), `angle` 34 (from this slope on) |
| `peak` | One mountain | `at` required, `radius` 600, `height` 400, `sharp` 1.0 |
| `plateau` | A flat top or a clearing with an even floor | `at`, `radius` 120 or `area`, `height` (otherwise what is there), `soft` 40 |
| `valley` | A trough along a line | `rows` required (x and z of a point per line), `width` 200, `depth` 60, `soft` 1.0 (0 = canyon, 1 = round) |
| `terraces` | Steps: bands of cliff on a mountain side, or fields | `step` 12, `sharp` 0.7, `broken` 0.5 (how uneven and interrupted they are, 0 for fields) |
| `cliff` | A step along a line. The ground to its left stays, the ground to its right sinks by `height` and comes back over about 14 times that | `rows` required (x and z of a point per line), `height` 30, `soft` 4, `broken` 0.5 (ledges and corners, 0 for a plain wall) |
| `sea_floor` | Lets the edge sink into the sea: an island | `width` 500, `depth` 40 |
| `image` | Real heights, see [Real heights](#real-heights) | `file` required, `height` `[0, 100]`, `at`, `span`, `beyond` `"hold"` |
| `erosion` | Rain: gullies, valleys, fans of gravel | `amount` 1.0, `rock` 0.4 (how hard), `size` 70 (metres between two gullies), `fine` 1.0 (narrow runnels) |
| `slump` | Slopes steeper than the angle slide down and pile up | `angle` 38, `amount` 1.0 |
| `smooth` | Takes away bumps | `radius` 12 |
| `river` | See [Rivers and lakes](#rivers-and-lakes) | `from` required (its spring, x and z), `to` (its mouth, may be missing), `via` (places it has to pass), `width` `[3, 12]` (at the spring and at the end), `depth` 1.2, `valley` 20 (width of the flat ground beside it), `wind` 0.6 (0 = straight, 1 = many bends), `steps` 0.6 (how much it breaks up into pools and small falls where it is steep), `water` (keys of its water), `sound` |
| `lake` | See [Rivers and lakes](#rivers-and-lakes) | `at` required, `level` (height of its surface, otherwise its lowest edge), `depth` (digs a hollow where there is none), `radius` 60 (of that hollow), `water` (keys of its water) |
| `strokes` | What was drawn by hand, see [Strokes](#strokes) | `mode` `"raise"` (`raise`, `flatten`, `smooth`, `paint`, `plants`), `rows` required (x, z, radius, amount and level of a dab per line), `ground` (what `paint` puts there), `kinds` (plants that `plants` changes, none = all) |

`erosion`, `slump`, `smooth`, `river` and `lake` need to know the whole land. They work on the points of `grid`, and all layers before them do too. Layers after the last of them are computed for every point of the ground, down to `cell`. So put `crags`, `rough`, `strokes` and small forms at the end.

### Where

`where` says where a layer, a ground, a biome, a plant or a region counts. All conditions have to be met, each fades out softly.

| Key | Meaning |
|---|---|
| `at`, `radius` | A circle: `at = [x, z]`, `radius = 80` |
| `area` | A polygon: `[[x, z], …]` |
| `soft` | Width of its edge in metres, 20 |
| `height` | `[from, to]` in metres |
| `slope` | `[from, to]` in degrees |
| `faces` | `[direction, width]`: slopes that face this compass direction, 0 = north. `[180, 90]` is the sunny side |
| `moist` | `[from, to]`, 0 = dry ridge, 1 = wet hollow, next to water 1 |
| `light` | `[from, to]`, 0 = in the shade of the mountains all day, 1 = open sky |
| `curve` | `[from, to]`, −1 = hollow, 1 = edge or ridge |
| `cover` | `[from, to]`, 0 to 1, how closely tall plants stand (`far` of at least 600). For grounds, regions, grass and small plants: leaves under trees, sound of a wood |
| `near`, `away` | `{ river = 12, road = 4 }`: closer to, or further away than this many metres from a [spline](#splines), a river, a lake (all of a kind, or one by name), `"water"`, or something the land [knows by itself](#banks-cliffs-and-caves). With several, `near` wants one of them close, `away` all of them far |
| `noise` | `[size, share]`: patches of this size, covering this share of the area |
| `fade` | How soft `height`, `slope` and the others are, as a share of their range, 0.15 |
| `ragged` | Grounds, plants and grass: how much their edge frays into tongues and islands, 0.6. 0 = an even edge. The area stays the same |

#### Banks, cliffs and caves

`near` and `away` also know places that come about by themselves:

| Name | Where |
|---|---|
| `cut_bank` | The outer bank of a river bend, where the water gnaws at the slope |
| `bar` | The inner bank of a bend, where the river leaves its gravel |
| `rapid` | Where a river goes down steeply |
| `cliff` | The foot of a rock face steeper than 45°. Its upper edge does not count |
| `cave` | The mouth of a cave, up to 24 m away. The `name` of a cave means that one |

```toml
[[ground]]
name = "gravel"
material = { set = "gravel" }
where = { near = { cliff = 6, cave = 7, bar = 10 }, slope = [0, 41] }
```

Grounds, plants, grass, biomes and regions may ask for `cliff` and `cave`. Layers may not, because they are what makes them. If a spline or lake has one of these names, the name means that.

### Rivers and lakes

```toml
[[layer]]
kind = "river"
name = "brook"
from = [-300, -1900]           # spring
via = [[120, -200]]            # must pass here, may be missing
to = [900, 2048]               # may be missing: then it runs to the edge, to the sea or into a lake
width = [3, 14]                # at the spring and at the end
depth = 1.4
valley = 40                    # width of the flat ground beside it
wind = 0.6                     # 0 = straight, 1 = many bends
steps = 0.6                    # 0 = ramps, 1 = pools and falls where it is steep
```

A river finds its way by itself: downhill where it can, and where a ridge is in its way it cuts through at the cheapest place. Its bed never climbs. A [`[[water]]`](scene-format.md#water-rivers-lakes-waterfalls) of the same name is put into it, steps in the bed become rapids and waterfalls. It ends in the first river it meets, so list the main river first and its tributaries after it. `sound = "synth:brook"` lets all of it be heard. Water keys go into the table `water = { clear = 3, waves = 0.5 }`.

In a bend the bed is deep at the outer bank, which is steep and stands close to the slope. At the inner bank it is shallow and runs out into a flat bar. Where the river falls more than about 4 m in 100 m, it goes down in `steps`: level pools with a short drop between them. Its bed is higher and uneven there. Put stones on `bar` and `rapid`, see [Banks, cliffs and caves](#banks-cliffs-and-caves).

`kind = "lake"` with `at = [x, z]` fills the hollow at this place up to its lowest edge. `level` sets the height of the surface, or `depth` digs one where there is none, with `radius`. Rivers end in lakes and leave them again.

### Strokes

```toml
[[layer]]
kind = "strokes"
mode = "raise"                 # raise, flatten, smooth, or paint and plants, see below
rows = """
120 -40 30  2.5                # x z radius amount
126 -44 30  2.5
"""
```

This is what the brush of the editor writes, and it can be written by hand. `raise` adds metres (negative digs), `flatten` pulls to the height in the fifth column, `smooth` takes away bumps. `mode = "paint"` with `ground = "mud"` puts a ground there, `mode = "plants"` with an `amount` from 0 to 2 multiplies what grows there, `kinds = ["fir"]` only that. These two never change the height. Grass is not a plant: paint another ground where it should end. A dab is strongest in its middle and fades to nothing at its `radius`. Without a fourth column `amount` is 1.

### Real heights

```toml
[[layer]]
kind = "image"
file = "dolomites.png"         # in the folder of the game: lands/dolomites.png
height = [1200, 2900]          # what black and white mean
span = 8000                    # edge in metres
```

PNG with 8 or 16 bits, `.r16` and `.r32` (raw, square), SRTM tiles `.hgt` and ESRI `.asc`. The last two carry their own heights and distances, `height = [0, 1]` then only scales them.

Where the land or its horizon is larger than the image, `beyond` says what stands there. `"hold"`, the default, drags the height at the edge on, which shows as stripes on uneven ground. `beyond = "mirror"` turns the image over at each edge, so that mountains and valleys go on as far as you can see.

## Splines

A spline is a line through points that shapes the ground, paints it, gets a surface of its own and places things along itself.

```toml
[[spline]]
name = "pass"
kind = "road"
width = 7
grade = 8                      # climbs at most 8 %
camber = 4                     # leans into bends, up to 4 degrees
paint = "gravel"               # ground of its shoulders
surface = "asphalt"            # material of its surface
columns = "x z width bank"
rows = """
-900 1200
-420  700  8
  60  380  8  6
"""
[[spline.place]]
model = "post"
every = 25
side = 4.2                     # to the right of the middle, negative = left
```

| Key | Default | Meaning |
|---|---|---|
| `name` | required | |
| `kind` | `"line"` | `"road"`, `"path"`, `"fence"`, `"wall"`, `"cable"`, `"line"`: only a set of defaults for the keys below |
| `rows` | required | Points, one per line, in the order of `columns`. `-` = not given |
| `columns` | `"x z width bank y"` | A missing width comes from `width`, a missing `y` from the ground, a missing `bank` from `camber`. |
| `closed` | false | The end meets the start: a circuit |
| `find` | false | It finds its own way from point to point, see [below](#roads-that-find-their-way) |
| `width` | 6 / 1.6 / 0 | Of the surface |
| `shoulder` | 1.5 / 0.4 / 0 | Flat ground beside it |
| `blend` | 12 | Over this distance the ground returns to its own shape. Where the line cuts deep into a slope or stands high above it, a bank of about 45 degrees, steeper the higher it is, takes over: it ends where it meets the slope, `blend` × 2.5 away at most |
| `shape` | road, path: 1 | How much the ground follows the line, 0 = not at all |
| `grade` | 10 / 25 | Steepest climb of a road or path in percent. The line cuts through and fills up for it. Other kinds follow the ground as steep as it is, unless `grade` is given |
| `camber` | 0 | Most lean in bends, in degrees. The tighter the bend, the more. |
| `speed` | 0 | Above 0, `camber` is what a car of this speed in km/h needs there |
| `crown` | 2 % for roads | The middle is higher than the edges |
| `lift` | 0 | Height above the ground, for walls and cables |
| `paint` | `""` | Name of a `[[ground]]` on the shoulders, or all of it if there is no `surface` |
| `surface` | `""` | Material of a strip that lies on the ground. Where the line does not shape the ground (`shape = 0` and no `grade`, as with `line`), it follows it from edge to edge, unless a row gives `y` or `bank`. `u` runs across from 0 to 1, `v` along in metres divided by `tile`. |
| `tile` | 6 | Length of one repetition of the surface |
| `kerb` | – | Kerbs in tight bends, see below |
| `bridge` | like `surface` | Material of its bridges. Wherever a road or path crosses a river or a lake it gets one by itself. |
| `profile` | – | Cross section pulled along the line: `[[x, y], …]`. Walls, rails, ditches, ropes. Walls and cables have one of their own if nothing is given. |
| `material` | `""` | Material of the `profile` and of `stones` |
| `stones` | 0 | A wall of single stones about this long in metres instead of a smooth body: courses with staggered joints, stones on edge along the top, no two alike, and it leans a little here and there. 0.3 for a dry stone wall. People and cars still meet the smooth `profile`. It has about 2,000 triangles per metre, which become fewer with distance. A material with `uv` shows another part of its picture on every stone. |
| `sag` | 0 | A cable hangs through between two points, in metres |
| `off` | false | |
| `clear` | 1 | Plants keep at least this distance from its edge, wide ones more (see `crown`). A `line` with no surface, paint, shape, profile or things along it is only a guide for layers and rules: nothing keeps away from it |
| `place` | – | Things along it, see [below](#things-along-a-line) |

`[spline.kerb]`: `width` 0.8, `height` 0.05, `material` `"kerb"` (repeats every 2 m), `radius` 200 (only in bends that are tighter), `inside` true, `outside` false.

Where a road or path crosses an earlier one of the file or ends at it, it meets it at its height, leans with its slope and climbs up to 3 percentage points more than its `grade` for that. The earlier one goes on as if nothing were there: the ground keeps to it, and the later one loses its surface and its strokes below it. So put the main road first. A `y` of your own in `rows` switches this off for the line, and so does an earlier line of less than half its width.

#### Things along a line

| Key of `[[spline.place]]` | Default | Meaning |
|---|---|---|
| `model` | `""` | |
| `every` | 10 | Metres from one to the next |
| `side` | 0 | Metres to the right of the middle, negative = left |
| `turn` | 0 | Turned against the direction of the line, in degrees |
| `pitch` | true | Follows the climb of the line. False = upright |
| `from`, `to` | 0, 0 | From where to where, in metres along the line. `to = 0` is its end, a negative number counts back from there |
| `scale` | 1 | |
| `sink` | 0 | Metres into the ground |
| `jitter` | 0 | How much their places and turns differ, 0 to 1 |
| `collider` | `""` | `"mesh"` or `"box"`. Without one, people walk through |
| `far` | 0 | Not drawn beyond, in metres. 0 = no limit |
| `wires` | – | `at` (where they hang), `material`, `sag` 1.0, `width` 0.02 |

Poles carry their wires themselves. `at` says where on the model they hang, one entry of x, y, z per wire:

```toml
[[spline.place]]
model = "pole"
every = 42
wires = { at = [[-0.8, 7.2, 0], [0.8, 7.2, 0]], sag = 1.1, width = 0.02, material = "steel" }
```

### Roads that find their way

```toml
[[spline]]
name = "pass"
kind = "road"
find = true
rows = """
-900 1200                      # the village
 640 -780                      # the pass
"""
```

With `find = true` two points are enough. The road follows the slope where it can, climbs in hairpin bends where the slope is steeper than its `grade`, goes around lakes and crosses rivers where the bridge is short. Give it more points to lead it past something. It takes up to a second for each stretch, once: the way is kept in `cache/cooked` until a layer, an earlier spline or the road itself changes. Later splines see the earlier ones, so list the main road first. A layer may ask for the distance to such a road (`near`, `away`): the road is then found on the ground without that layer, and the layer follows it. This makes the land once more as long to compute, also only once.

### Splines in scripts

```lua
local road = world:spline("pass")
local s, side = road:nearest(car.pos)      -- metres from the start, metres to the right of the middle
local p = road:at(s + 30)                  -- p.pos, p.dir, p.right, p.up, p.width, p.bank, p.curve, p.grade
print(road.length, road.closed)
```

`p.curve` is 1 / radius of the bend, positive to the right. `side` beyond ± `p.width / 2` is off the road. A search costs under a microsecond. `road:nearest(pos, s)` with the last `s` stays on the same stretch where a road crosses itself. Its third value is the distance to the middle, which past the ends is more than `side`.

In Rust the same is `skald_land::Way`: `at(s) -> Spot`, `nearest(p) -> Near`, `points()`, one point per half metre. The crate knows nothing about the engine, so `skald-drive` and others can use it in their tests. `Way::new(&SplineDesc, |x, z| height)` makes one from points alone.

## Ground

Up to eight kinds. The first lies everywhere, each later one covers those before it where its `where` holds. One without `where` lies only where a spline or a stroke paints it.

| Key | Default | Meaning |
|---|---|---|
| `name` | required | Also what [`world:ground_kind`](scripting.md) returns, for steps, tyres and sounds |
| `material` | required | A layer as in [`materials.toml`](scene-format.md#materials): `set`, `size`, `tint`, `rough`, `bump`, `depth`. [`hex`](materials.md#patterns-that-do-not-repeat) is on: 1, with `sides` 0.12. `shader` and `values` put a [shader of your own](shaders.md#on-the-ground) on it. `snow` says how readily [snow](weather.md#what-gets-wet-and-white) stays, from 1, the default, down to 0 for never. `rain` is refused: this ground always [gets wet](weather.md#what-gets-wet-and-white) |
| `where` | everywhere | |
| `sides` | false | Seen from all sides, for rock on steep faces. The others are laid on from above and get the same on slopes of more than about 30 degrees, so that nothing is drawn out to streaks there |
| `blend` | 0.35 | Share of the edge in which the higher stones of one break through the other |
| `soft` | 0 | How deep tracks go, in metres: snow 0.25, mud 0.08, sand 0.05 |
| `heal` | 0 | How fast they close again, in metres per minute. Falling snow does it as well. |
| `wet` | 0 | Shine of standing water in hollows |
| `grip` | 1 | For [cars](cars.md): factor on the grip of the surface that belongs to the `name` |
| `dig` | 30 | How deep one can [dig](#digging) here, in metres. 0: not at all, for rock |
| `under` | itself | `name` of the ground that comes to light where somebody digs: `"earth"` under a meadow |

Feet, wheels and everything that lies loose on the ground press tracks into what is `soft`. They stay: whoever comes back an hour later finds the path that was walked, filled as far as `heal` and the snow since then have filled it, and a [saved game](saving.md) keeps them. The engine remembers about 65,000 prints and forgets first where nobody has been for the longest time. Loose things sink in by their weight per area, a crate less than a block of stone, and roll and slide badly there, see [Physics](physics.md#mud-and-snow). Cars roll on the ground, the roads and the bridges as they are, and trees and rocks with `collide` stop them. For races on a road of the land see [Racing](racing.md#on-the-road-of-a-landscape), for cars that drive on all of them [Traffic](traffic.md).

## Digging

A script changes the ground while the game runs: it digs, piles up, levels and leaves craters.

```lua
world:dig(pos, 1.2, 0.5)                              -- a hollow, 1.2 m around pos, 0.5 m deep in the middle
world:dig(pos, 1.2, -0.5)                             -- the same as a heap
world:dig(pos, 3, 2, { flat = 0.8 })                  -- a pit with steep walls and a flat bottom
world:dig(pos, 4, 1.5, { rim = 0.3 })                 -- a crater with a wall around it
world:dig(pos, 5, 3, { flat = 0.8, level = pos.y })   -- a flat place at this height, at most 3 m up or down
world:blast({ pos = pos, power = 1500, crater = 1.2 }) -- an explosion that leaves one
local up = world:dug(pos)                             -- metres the ground lies higher than it was, below 0: lower
```

`world:dig` returns how many cubic metres are missing now, less than 0 for a heap. That is what a player can carry away and pile up elsewhere. Only x and z of `pos` count.

| Option | Default | Meaning |
|---|---|---|
| `flat` | 0 | Share of the radius that is equally deep. 0 is a bowl, 0.8 a pit with walls |
| `rim` | 0 | Height of the wall around it as a share of the depth. It reaches 1.75 times as far as `radius` |
| `level` | – | Height that is dug and filled up to. `depth` is then the most that changes |

Everything follows at once: feet, wheels, loose things and rays, the picture a moment later. Ways of the [navigation mesh](ai.md) lead around a pit and over a heap. Grass goes, plants without a hold as well, and up to eight trees at the edge fall away from the hole. Steps, tyres and `world:ground_kind` meet the ground named in `under`. A [saved game](saving.md) keeps it all, and with [several players](networking.md) the server decides: a client that calls `world:dig` changes nothing and only learns how much it would be.

In a large landscape give the scene a navigation mesh that [travels](ai.md#a-mesh-that-travels), then ways exist wherever somebody is.

What stays as it is: roads, paths and fences with a strip beside them, the mouths of caves and the metre of rock above them, rocks and arches of a [volume](#volumes), and the height maps of [zones](scene-format.md#zone-parts-of-a-large-world). A river or lake does not run into a hole beside it. A hole that reaches below its level inside its bed is under water at once. The ground is changed in steps of 25 cm, so nothing smaller than half a metre comes out well, up to 30 m up or down, and about a square kilometre of a land in all. A hole costs memory of 3 kB per 8 × 8 m and nothing per frame. `skald recipe trench` is a scene to try it in.

## Volumes

The height map has one height per place. A volume adds or takes away rock where that is not enough.

```toml
[[volume]]
kind = "cave"
name = "den"
rows = """
40 12 -80  5                   # x y z radius
52 10 -96  6
70  8 -110 9
"""
rough = 0.6                    # how uneven the walls are
ground = "rock"
```

| Key | Default | Meaning |
|---|---|---|
| `kind` | required | `"cave"`: a tube along the points, open where it leaves the ground. `"arch"`: rock along the points. `"overhang"`: a ledge that sticks out of a slope. `"rock"`: a lump around each point |
| `name` | `""` | |
| `off` | false | |
| `rows` | required | x, y, z and radius of a point per line |
| `above` | false | `y` counts from the ground at that place |
| `rough` | 0.5 | How uneven it is, 0 to 1 |
| `soft` | 1.5 | Melts into the ground over so many metres |
| `tall` | 1.0 | Height in relation to the width |
| `floor` | 0.6 | Cave: how far below its middle the flat floor lies, as a share of the radius. 1 = round |
| `ground` | `""` | Name of a `[[ground]]` it is made of, otherwise the one that lies there |
| `cell` | 0.5 | Fineness in metres |

A cave has a flat floor `floor` × radius below its middle (default 0.6, 1 = a round tube), so a row with `y` at the ground plus 0.6 × radius begins level with the ground. `skald land at` tells floor and ceiling of a cave under a place, which is where to put a lamp.

With `above = true` the `y` of a row counts from the ground at that place instead of from zero. Volumes melt into the ground over `soft` metres. Their surface uses the same ground at the same place, so there is no seam. Characters walk in and on them.

Caves that touch are one space: where two cross or one ends in the other, no wall is left between them, for the picture and for whoever walks there. So a tunnel, its side passages and a ramp can be volumes of their own, each with its own `radius`, `ground`, `rough` and `cell`. A coarse cave gets the finer `cell` only near the fine one it touches. For that its cells are the finest `cell` of all caves that hang together, times 1, 2, 4 and so on, so 2.5 beside 1 becomes 2. Where the floors lie at different heights there is a step.

At the mouth of a cave the ground from outside reaches some metres inside and gets thinner, and daylight fades with the distance to the opening. The ground around it is moist up to 9 m from the opening, on a wall also measured upwards, so plants with `moist` find it. For scree and ferns use `near = { cave = 6 }`, and `inside = true` for what also lies on the floor of the cave:

```toml
[[plant]]
name = "scree"
models = ["stone0", "stone1"]
spacing = 1.3
where = { near = { cliff = 6, cave = 5 } }
inside = true
```

## Biomes

`biomes/<name>.toml` says what grows and lies on the ground. The rules give the same plants every time, and a change in one place does not move the rest.

```toml
[[plant]]
name = "fir"
models = ["fir0", "fir1", "fir2"]
spacing = 5.5                  # metres between two of them
share = 0.7                    # of the places that are possible
where = { slope = [0, 34], moist = [0.15, 1], away = { road = 3, water = 2 } }
scale = [0.6, 1.4]
collide = 0.35
far = 2500

[[plant]]
name = "fern"
models = ["fern0", "fern1"]
of = "fir"                     # grows around firs
within = [0.8, 3.5]
share = 0.5
far = 90

[[grass]]                      # drawn by the graphics card, never stored
models = ["grass0", "grass1"]
per_m2 = 9
ground = ["meadow"]
far = 70
```

| Key of `[[plant]]` | Default | Meaning |
|---|---|---|
| `name`, `models` | required | |
| `spacing` | 4 | |
| `share` | 1 | |
| `clump` | 0 | 0 = even, 1 = only in groups: thickets of different size, in which they stand closer than `spacing`, and clearings between them |
| `where` | everywhere | |
| `ground` | all | Only on these grounds |
| `of` | – | Only around plants of this name, which has to stand above it in the file |
| `within` | `[0.5, 3]` | With `of`: smallest and largest distance from them. Close to them they stand densely and are large, further away few and small |
| `shy` | – | `{ fir = 2 }`: keeps this distance from plants of this name |
| `scale` | `[0.8, 1.2]` | Smaller towards the edge of where it can grow. Neighbours are of a similar age |
| `young` | 0 | How much small ones outnumber large ones, 0 to 1. With a wide `scale` this gives a few tall ones among many small |
| `wade` | 0 | May stand in water this deep. 0.35 if its `near` names water |
| `inside` | false | Also lies on the floor of caves |
| `sink`, `align`, `tilt` | 0, 0.2, 4 | As in [`[[scatter]]`](scene-format.md#scatter-many-copies) |
| `collide` | 0 | Radius of its trunk at scale 1 |
| `crown` | from `spacing` and `collide` | Radius of its crown at scale 1. Crowns do not reach into roads, and only a little into paths, fences and walls. Nothing grows through [a house or another large thing](#plants-and-houses) of the scene or of a zone that has a `collider` |
| `mesh` | false | Collides with its triangles, for rocks |
| `wind`, `rt` | true | |
| `rt_detail` | 1 | How fine the mesh is that its shadows, bounced light and reflections are made with, as for [entities](scene-format.md#entity-a-thing). 0.05 to 0.1 is enough for trees |
| `far` | 200 | Not drawn beyond |
| `detail` | 1 | 2 = twice as fine from afar, 0.5 = coarser and cheaper. `[[grass]]` has it too |
| `tint` | `[1, 1, 1]` | |
| `tint_to` | – | A second colour. Every plant lies somewhere between both, and neighbours are mostly alike |
| `vary` | 0.3 | How much brightness and hue differ from plant to plant, 0 = not at all |
| `girth` | `[0.9, 1.1]` | Width compared with its height |
| `spread` | 0.2 | Trees (`far` from 600) grow wider by this part where they stand free or at the edge of a wood |

A wood looks like one when its edge is soft: give it a second row with the same models, `scale = [0.3, 1.5]`, `young = 0.6`, `clump = 1`, `far = 450` and `where = { cover = [0.1, 0.55] }`, which puts young trees where the wood begins. Kinds with `far` from 1000 thin out over the last 60 % of their range, and the trees that are left get a little wider. From 700 m on, crowns are also painted on the ground in the mean colour of the trees, so that a wood stays closed when its trees thin out.

### Plants and houses

Plants make room for everything of a scene or zone that does not move, has a `collider`, stands on the ground and is at least 1.4 m wide, long and high. No crown reaches into the box around its model. You do not have to do anything for it, and many houses cost next to nothing.

- When such a thing is moved, removed or put there while the game runs, the plants follow a third of a second after it has come to rest. Where a house has broken, they come back when its rubble has gone.
- Something longer than 80 m clears the ground below its `collider`, not the whole box, because a race track or a wall of that size often stands around a wood. Where there are 12 m of air or more below it, as under a high bridge, plants stay, and nothing below the ground clears anything.
- Things longer than 500 m clear nothing.
- Plants no longer grow on a [race track](racing.md) that is laid over the land, and neither does grass: road, kerbs, run-off and verge stay free, by the same rule as for [`[[scatter]]`](scene-format.md#scatter-many-copies). What counts is the foot of a plant, so branches may reach over the road. A track that changes while the game runs takes its strip along.
- The height of the track does not count: plants and grass under a bridge of it are gone too.
- Grass does not make room for houses.
- A thing with `tags = ["land"]` counts as part of the landscape, and plants stay where they are.

| Key of `[[grass]]` | Default | Meaning |
|---|---|---|
| `models` | required | |
| `per_m2` | 6 | How many on a square metre |
| `ground` | all | Only on these grounds |
| `patches` | – | `[size, share]`: only in patches of this size in metres, covering this share of the area |
| `slope` | 42 | Not where it is steeper, in degrees |
| `scale` | `[0.8, 1.2]` | |
| `far` | 70 | Not drawn beyond |
| `detail` | 1 | As for plants |
| `tint` | `[1, 1, 1]` | |
| `paints` | 1 | How much the ground takes on the colour of this grass where its blades end, 0 to 1 |

If half of the blades are dark in the sun, their normals point up: write [`keep_normals = true`](materials.md#cards-whose-normals-point-up) in their material.

Grass ends 75 m from the camera at the latest and gets thinner towards that. Where it is missing, the ground takes on its colour, so a meadow goes on to the horizon. How much of the ground it hides follows from the leaves of the `models`, `per_m2`, `scale` and `patches`: upright blades hide more the flatter you look, leaves that lie on the ground hide the same from everywhere, and a few of either leave most of the ground as it is. Light and dark spots of the ground stay visible through thin grass and vanish under thick grass, which is uneven by itself, as much as `vary` of its material says. The colour comes from the parts of the texture that the leaves really show, without the holes of a `cutout`, each material by the area of its leaves, times `tint`. So one `set` can hold the pictures of many plants. This needs `uv = true` in the material and a model of at most 4 m; everything else takes the mean of the whole texture. What a [shader of the game](shaders.md) does to a blade is not in it.

A thick meadow also hides what a [shader of the game draws on the ground](shaders.md), such as worn paths and patches: near the camera you see them between the blades, from about 40 m on they vanish under the colour of the grass. `paints = 0.5` lets half of the ground through there, `paints = 0` leaves it as the shader makes it. Lower it only if the ground has about the colour of the grass by itself. Otherwise the meadow gets another colour where its blades end, slowly and without an edge, but all around the camera.

Do not plant single blades: a model that is a patch of about a metre with more than 200 loose blades keeps its shape from afar, because blades then join into wider ones instead of disappearing. `per_m2` between 1 and 2 is dense with such patches.

### How many leaves a tree may have

Shadows and light come from a second, simpler mesh of each model, the one that rays hit. The engine makes it by itself, and its limits tell how detailed a tree of your own should be. Count triangles, not cards: a flat card has two, a bent one more.

| Whole tree, trunk and leaves | What rays hit |
|---|---|
| Up to 24,000 triangles, for example 10,000 flat cards and 4,000 triangles of wood | Every leaf as you built it |
| More | Neighbouring leaves join until the tree fits into a quarter of its triangles, but never into less than 24,000 and never into more than 160,000. Together they keep their area: 13,000 cards of 27 cm become 6,500 of 39 cm. Up close, shadows are then a little coarser than the leaves that cast them |

- **Wood has no limit.** However many triangles a trunk has, the one that rays hit stays within 2 mm of it. A tree with 10,900 triangles of wood kept 3,900 of them for rays. So spend triangles on bark that one stands in front of, and do not save on it because of the leaves.
- **Leaves have to be loose cards** in a material of their own, more than 200 of them, none with more than 60 triangles. Otherwise they are [simplified like a wall](importing.md#when-something-is-wrong).
- **The picture has no such limit.** It takes coarser levels with distance, and far away a [picture of the tree](#distant-trees).
- **The mesh is in memory once for each model**, not for each tree that stands in the wood.

Up to 0.3.2 the limit was 2,000 triangles, and the trunk had to share it: from about 850 cards on, black stripes stood on it. In 0.3.3 and 0.3.4 the trunk is exact, but leaves join from 2,000 triangles on, and a flat square card is twice as large for rays as in the picture.

### Distant trees

A wood reaches to the horizon because a distant tree is no longer a mesh. While the game runs, the engine photographs every kind of tree once from 64 directions above the ground: colour, shape, depth and how much light passes its leaves. As soon as a tree is about 72 pixels tall it stands there as one of these pictures. It is still lit by the sun and the sky of the moment, it has depth, so trees reach into each other and into the ground, and it takes on the colour, snow and wind of the tree it stands for. Nothing has to be prepared, and there is nothing to set:

- **Which ones.** Plants with `wind = true`, with a radius of at least 1.5 m, without glass and without a [shader of the game](shaders.md): if only one material of the tree has one, for the needles or the bark, the whole tree stays a mesh as far as its `far`, because its picture would show the needles without what the shader does. In a wood that makes `geometry` slower, and `skald perf` names the tree and the material under `trees_without_picture`. In a biome `collide` makes no difference. In a [`[[scatter]]`](scene-format.md#scatter-many-copies) it does: with `collide` each copy is an entity of its own and stays a mesh, so put trees that shall stop somebody into a biome.
- **How many kinds.** Each model counts as a kind, also when one `[[plant]]` names several. Up to 48 have pictures at the same time on a card with 8 GB, fewer on a smaller one, but never fewer than 16. Only kinds that stand around the camera count, not those of a wood at the other end of the land. If there are still too many, the ones that cover most come first, and the others stay meshes as far as `far`. Each kind takes 6.5 MB, on cards without rays 9 MB.
- **The change.** Between about 85 and 72 pixels both stand there, scattered into each other, and the temporal filter makes a soft change of it. Between two directions it is the same.
- **At first.** Four pictures are taken per frame, one kind after the other, so the first is ready after 16 frames and a wood of 40 kinds after 640. Until then its meshes stay.
- **Shadows.** Rays hit the coarse meshes they use for all plants. Beyond the distance where these end, a tree darkens its own lower part, so a wood is not suddenly bright inside. Without rays, trees cast [shadows from pictures of themselves](architecture.md#shadows-of-a-wood), and the same happens beyond the last shadow map.
- **The limit.** If all plants together take longer than [`quality.masses_ms`](performance.md), the engine tries three ways one after the other: trees become pictures earlier, up to 200 pixels tall, near trees get coarser, down to about half their detail, and fewer plants stand at once, down to 40 percent. It measures what each step brings and keeps only what makes the picture faster. In a wood where thinner grass saves nothing, the grass comes back after a second or two. `eased` in `skald perf` shows [what it found out](performance.md#reading-skald-perf).

`skald perf` counts them under `tree_pictures`. `skald calm --without pictures` shows what they do to the calm of the picture.

### Where it grows

`[[biome]]` in the land file says where it grows:

| Key | Default | Meaning |
|---|---|---|
| `file` | required | `biomes/<file>.toml` |
| `where` | everywhere | |
| `share` | 1.0 | How much of it, 0.5 = half as dense |
| `off` | false | |

Plants are not entities. Nobody finds them with `world:find`, and a million of them cost a few megabytes. Scripts ask with `world:plants(pos, radius)` and take one away with `world:cut_plant(id)`. `world:fell_plant(id, push)` lets it fall over in the direction of `push` (m/s) instead, as [cars](cars.md) do with thin trunks; it lies there for 40 seconds. A [saved game](saving.md) remembers it. In [physics](physics.md) a trunk is `wood` and a rock with `mesh` is `stone`.

## Regions

```toml
[[region]]
name = "moor"
where = { area = [[-900, 200], [-200, 260], [-340, 900]], soft = 120 }
mood = "moor"                  # moods/moor.toml
weather = { fog = 0.03, rain = 0.4 }
sound = "moor_wind"
```

| Key | Default | Meaning |
|---|---|---|
| `name` | required | |
| `where` | required | |
| `mood` | `""` | `moods/<mood>.toml` |
| `weather` | – | Weather of its own |
| `sound` | `""` | Heard everywhere in it |
| `volume` | 1.0 | Of that sound |

`weather` takes the keys of a [weather state](weather.md), and `base = "rain"` starts from one that exists. A region blends in with the camera, as [moods](picture.md#moods) do. Entering and leaving is the event `region` with `name`, `here` and `view`.

On a [split screen](building-blocks.md#skaldplayers) every picture has the weather, the wet ground and the mood of the region its own camera is in, and `view` says which one entered. `world.weather`, the wind that moves cloth and the grip of roads follow the first camera, `world.weather:set` changes all of them. Whoever leaves a region gets back the weather that was set last, or the `state` of the scene.

## In scripts

| | |
|---|---|
| `world:ground(x, z)` | Height, as everywhere |
| `world:ground_kind(x, z)` | Name of the ground, `"road"` and the like on the surface of a spline |
| `world:spline(name)` | See [above](#splines-in-scripts) |
| `world:region(pos)` | Names of the regions there |
| `world:plants(pos, radius)` | `{ { id, name, pos, scale }, … }` |
| `world:cut_plant(id)`, `world:fell_plant(id, push)` | Take away, or let fall over |
| `world:dig(pos, radius, depth, { flat, rim, level })`, `world:dug(pos)` | Change the ground, and by how much it was changed, see [Digging](#digging) |

## Tools

| | |
|---|---|
| `skald land describe [name]` | Heights, slopes, rivers with their falls, lakes, roads with climbs and tightest bends, ground and plants by share, flat places for a village, views, the seconds of its slowest layers, and everything that looks wrong |
| `skald land map [name]` | Picture with contour lines, water, roads, woods, names and scale: `cache/land/<name>.png`. `--at 200,-400 --size 500` a part of it, `--show slope`, `moist`, `light`, `ground`, `plants`, `--pixels 1200` the edge of the picture |
| `skald land at 120 -40` | Everything the engine knows about one place, and why the ground and the plants there are what they are |
| `skald land section -400,0 600,120` | A cut through the land as a picture and as numbers |
| `skald land sketch "river from the north, village on the plateau"` | Writes a land file. Every part of the sentence becomes a layer, a spline or a region with a comment, ready to be changed. Grounds use the texture sets of the game, the meadow its grass (`biomes/meadow.toml`) and a forest its trees and rocks (`biomes/forest.toml`). `--land valley` is the name of the file, otherwise `sketch`. `--size 2048`, `--seed 1`. `--scene` also writes a scene [to walk in](#a-first-landscape), `--replace` overwrites a land that exists, never a scene. |
| `skald land add river -200,40 0,10 200,-30 width=8` | One more `river`, `lake`, `peak`, `plateau`, `valley`, `cliff`, `road` or `path` in a land that is there, with the places it goes through. Behind them any key of its table. `--name pass` gives it a name, `--dry` only says what would change |
| `skald land flat 60 40` | Where a place of this size fits, best first. `--limit 6` |

`describe` and `map` take the name of the land behind them, all of them with `--land valley`. Without a name it is the land of the start scene, or the only one.

## What it costs

The ground around the camera is a tree of tiles with 56 × 56 fields each. Far tiles are larger. A tile takes the shape of the coarser one, and its grounds, light and moisture, before that one replaces it, so nothing jumps. Tiles are computed on other threads, in the direction of travel first when the camera is fast. The numbers are in [Performance](performance.md#land).
