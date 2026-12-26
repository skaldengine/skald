# Models in stock

A crate, a coin, a fence, a hut, a tree: things every game needs, and nobody wants to look for a download, its licence and its colliders first. `skald model` builds 75 kinds of them from rules. They arrive ready to use, with rounded edges, a body to collide with, materials, and small irregularities, so that ten barrels in a row are ten different barrels.

Take them for a first version of a place, for background, and for good in a game whose look they fit. A figure, a weapon or a building with a shape of its own comes from [another program](importing.md), and a whole landscape from [`skald land`](land.md).

## The first model

In the folder of any game, for example one from `skald new yard`:

```sh
skald model new barrel --like barrel
```

The answer says what was made:

```json
{
  "model": "barrel",
  "like": "barrel",
  "about": "Barrel of bent staves with four hoops",
  "metres": [0.62, 0.88, 0.62],
  "parts": ["barrel"],
  "kg": null,
  "prefab": "prefabs/barrel.toml",
  "replaced": false,
  "materials_written": ["iron", "timber"],
  "materials_kept": [],
  "next": "[[object]] with prefab = \"barrel\" and pos = [0, 0, 0] puts it into a scene"
}
```

It also counts the `triangles`. `next` is the next step. Write it into the scene, save, and the barrel stands there, solid and with a shadow:

```toml
# scenes/start.toml, at the end
[[object]]
prefab = "barrel"
pos = [2, 0, 0]
ground = true                 # count the height from the ground, in a game with hills
```

Three barrels that are not the same barrel three times: one more seed, one more wear, and different angles.

```sh
skald model list                                  # names, what they are, usual size
skald model list roof                             # only those with this word
skald model new barrel --like barrel
skald model new barrel_old --like barrel --wear 0.9 --seed 4
skald model new long_table --like table --size 3.2,0.76,0.9
skald model new box --like crate --loose          # falls, rolls, can be pushed
```

Several of one kind stand in one block, one line each, `x y z` and the angle:

```toml
[[place]]
prefab = "barrel"
rows = """
2.0 0 -3.0  30
2.7 0 -3.1 110
2.3 0 -3.7 250
"""
```

In the editor it is *Object, New model from stock …*. The new model appears in the panel *Files*, drag it into the picture from there.

## What there is

| | Names |
|---|---|
| Containers | `crate`, `chest`, `barrel`, `sack`, `pallet`, `pail` |
| Furniture | `table`, `table_round`, `chair`, `stool`, `bench`, `bed`, `shelf`, `cupboard` |
| Things to collect | `coin`, `key`, `heart` |
| Switches | `lever`, `plate` |
| Fences and paths | `fence`, `picket_fence`, `palisade`, `balustrade`, `gate`, `signpost` |
| Timber | `ladder`, `stairs`, `bridge`, `jetty`, `scaffold`, `woodpile` |
| Stone | `wall`, `arch`, `column`, `pedestal`, `steps`, `spiral_stairs`, `stone_bridge`, `cairn` |
| Doors and windows | `door`, `door_panel`, `window` |
| Farm and market | `cart`, `well`, `trough`, `haystack`, `stall`, `tent`, `banner` |
| Fire and light | `campfire`, `lantern`, `lamp_post`, `street_lamp` |
| Buildings | `hut`, `tower`, `ruin` |
| Rock | `rock`, `rocks`, `cliff` |
| Plants | `tree`, `conifer`, `dead_tree`, `bush`, `reeds`, `stump`, `log` |
| Factory | `container`, `drum`, `pipe`, `pipe_bend`, `railing`, `girder` |
| Street | `barrier`, `bollard`, `dumpster` |

In detail, with the usual size and the mass that `--loose` gives at that size. Where there is a dash, the thing stands fast and `--loose` is refused:

| Name | What it is | Width × height × depth, m | `--loose`, kg |
|---|---|---|---|
| **Containers and furniture** | | | |
| `crate` | Crate of boards with a frame on every side | 0.9 × 0.9 × 0.9 | 45 |
| `chest` | Chest with a rounded lid and iron bands | 0.95 × 0.62 × 0.52 | 40 |
| `barrel` | Barrel of bent staves with four hoops | 0.62 × 0.88 × 0.62 | 35 |
| `sack` | Sack of coarse cloth, tied at the top | 0.52 × 0.72 × 0.44 | 40 |
| `pallet` | Wooden pallet | 1.2 × 0.145 × 0.8 | 22 |
| `pail` | Wooden bucket with a handle | 0.3 × 0.42 × 0.3 | 3 |
| `table` | Table of boards with an apron and stretchers | 1.7 × 0.76 × 0.85 | 45 |
| `table_round` | Round table on one turned foot | 1 × 0.75 × 1 | 28 |
| `chair` | Chair with a curved back, faces −z | 0.44 × 0.94 × 0.46 | 6 |
| `stool` | Stool with three legs | 0.36 × 0.46 × 0.36 | 4 |
| `bench` | Bench of one thick plank | 1.6 × 0.46 × 0.32 | 18 |
| `bed` | Bed with mattress, pillow and blanket, head at +z | 1.05 × 0.98 × 2.1 | 60 |
| `shelf` | Open shelves with a back | 1.1 × 1.9 × 0.34 | 38 |
| `cupboard` | Cupboard with two doors and a cornice | 1.15 × 1.95 × 0.55 | 75 |
| **To collect, to switch** | | | |
| `coin` | Gold coin with a star, collected by touching it | 0.34 × 0.34 × 0.05 | – |
| `key` | Brass key, whoever touches it carries it | 0.18 × 0.46 × 0.036 | – |
| `heart` | Red heart that gives health back | 0.36 × 0.34 × 0.2 | – |
| `lever` | Switch to pull: a lever in a block of stone | 0.36 × 0.62 × 0.52 | – |
| `plate` | Switch in the floor, on while somebody stands on it | 1.1 × 0.08 × 1.1 | – |
| **Fences, timber, doors** | | | |
| `fence` | Pasture fence: posts and split rails | 4 × 1.15 × 0.18 | – |
| `picket_fence` | Garden fence of painted pickets | 3 × 1 × 0.12 | – |
| `palisade` | Wall of sharpened logs | 3 × 2.8 × 0.26 | – |
| `balustrade` | Wooden railing with turned balusters | 2.4 × 1 × 0.11 | – |
| `gate` | Yard gate, its leaf swings | 2.4 × 1.3 × 0.2 | – |
| `signpost` | Signpost with three pointed boards | 1.1 × 2.3 × 1.1 | – |
| `ladder` | Ladder that characters can climb | 0.52 × 3.2 × 0.06 | – |
| `stairs` | Wooden stairs with a handrail, up towards −z | 1.1 × 2.2 × 2.8 | – |
| `bridge` | Wooden bridge along z on three logs, with railings | 2.2 × 1.5 × 7 | – |
| `jetty` | Landing stage on piles, deck at its height | 1.8 × 0.9 × 6 | – |
| `scaffold` | Builders' scaffold with plank floors | 2.4 × 4.6 × 1.3 | – |
| `woodpile` | Split firewood stacked between two posts | 2 × 1.1 × 0.5 | – |
| `door` | Plank door with iron straps in its frame, the leaf swings | 1 × 2.1 × 0.2 | – |
| `door_panel` | Painted panel door with a brass handle | 1 × 2.1 × 0.12 | – |
| `window` | Window with glazing bars and sill, open shutters beside it | 1.1 × 1.3 × 0.16 | – |
| **Stone and buildings** | | | |
| `wall` | Piece of a stone wall with cap stones, broken when old | 3.2 × 1.3 × 0.45 | – |
| `arch` | Round arch in a wall | 3.4 × 3.6 × 0.6 | – |
| `column` | Fluted column with base and capital | 0.9 × 3.8 × 0.9 | – |
| `pedestal` | Stone pedestal for statues and finds | 0.9 × 1.1 × 0.9 | – |
| `steps` | Stone steps, up towards −z | 2.2 × 1.02 × 1.8 | – |
| `spiral_stairs` | Stone spiral stairs around a pillar | 2.4 × 3.8 × 2.4 | – |
| `stone_bridge` | Stone bridge along z: one arch, paving, parapets | 3 × 3.2 × 9 | – |
| `cairn` | Pile of flat stones, a waymark | 0.8 × 1.1 × 0.8 | – |
| `hut` | Log cabin with a thatched roof, hollow, fits a door | 6.2 × 4.6 × 5.6 | – |
| `tower` | Round stone tower with stairs inside and battlements | 6.4 × 11 × 6.4 | – |
| `ruin` | Broken walls of a stone house with a window | 6.5 × 3.6 × 5.5 | – |
| **Farm, market, light** | | | |
| `cart` | Two-wheeled cart, shafts towards −z | 1.7 × 1.35 × 3.4 | – |
| `well` | Draw well with winch, rope, bucket and roof | 1.7 × 2.7 × 1.7 | – |
| `trough` | Water trough of thick boards | 1.7 × 0.6 × 0.55 | – |
| `haystack` | Haystack around a pole | 2.6 × 2.6 × 2.6 | – |
| `stall` | Market stall with a striped awning, buyers stand at −z | 2.6 × 2.5 × 2 | – |
| `tent` | Ridge tent, open at the front | 2.4 × 1.9 × 3 | – |
| `banner` | Banner on a pole | 1.3 × 3.6 × 0.3 | – |
| `campfire` | Ring of stones with logs and a burning fire | 1.3 × 0.5 × 1.3 | – |
| `lantern` | Iron lantern with a burning candle | 0.2 × 0.42 × 0.2 | 1.5 |
| `lamp_post` | Wooden post with a hanging lantern | 1.1 × 2.9 × 0.64 | – |
| `street_lamp` | Street lamp, its arm reaches towards −z | 0.26 × 5.4 × 1.9 | – |
| **Nature** | | | |
| `rock` | Rock of any size, sunk into the ground a little | 1.6 × 1.1 × 1.3 | – |
| `rocks` | Two large rocks and rubble around them | 3 × 1.6 × 2.4 | – |
| `cliff` | Rock face for the foot of a slope | 9 × 5 × 4 | – |
| `stump` | Tree stump with roots and rings | 1.1 × 0.5 × 1.1 | – |
| `log` | Fallen trunk along x | 3.6 × 0.5 × 0.5 | – |
| `tree` | Broadleaf tree | 6 × 8 × 6 | – |
| `conifer` | Conifer | 4.4 × 9.5 × 4.4 | – |
| `dead_tree` | Tree without leaves | 5 × 7 × 5 | – |
| `bush` | Leafy bush | 1.6 × 1.2 × 1.6 | – |
| `reeds` | Clump of reeds or tall grass | 0.9 × 1.5 × 0.9 | – |
| **Factory and street** | | | |
| `container` | Freight container, doors at −z | 2.44 × 2.59 × 6.06 | – |
| `drum` | Steel drum with two ribs, dented when old | 0.58 × 0.88 × 0.58 | 22 |
| `pipe` | Straight pipe along x with flanges | 3 × 0.4 × 0.4 | – |
| `pipe_bend` | Pipe that turns from x upwards | 1 × 1 × 0.4 | – |
| `railing` | Steel railing with a toe board | 3 × 1.1 × 0.1 | – |
| `girder` | Steel beam with end plates | 4 × 0.36 × 0.2 | – |
| `barrier` | Concrete road barrier | 2 × 0.82 × 0.6 | – |
| `bollard` | Cast iron bollard | 0.24 × 0.95 × 0.24 | – |
| `dumpster` | Waste container on wheels | 1.9 × 1.35 × 1.1 | – |

Everything stands on y = 0 with its front towards −z, x is the width. What is meant to do something does it:

- `door`, `door_panel` and `gate` [open](building-blocks.md#door) with E. Their leaf is an entity of its own.
- `coin`, `key` and `heart` are [collected](building-blocks.md#pickup) by touching them: the coin counts in the score `coins`, the key is the item `key`, the heart gives 25 health back. They have no collider, so nobody bumps into them. A copy in the scene can say something else: `pickup = { score = "gems", worth = 5 }`.
- `lever` and `plate` are [switches](building-blocks.md#switch). What moves is an object of its own, and its name is what a door waits for: `needs = ["lever_handle"]` for a model called `lever`, `needs = ["plate_pad"]` for one called `plate`.
- Characters climb the [`ladder`](traversal.md#ladders) and walk up `stairs`, `steps`, `spiral_stairs` and the inside of the `tower`.
- `campfire`, `lantern`, `lamp_post` and `street_lamp` bring their light: a [`fire`](scene-format.md#fire), two candles of `power` 3 and 6 at 1950 K that flicker, and a [spot](lights.md#kinds) of `power` 60 at 3000 K with a range of 24 m.
- `hut`, `tower`, `ruin`, `tent` and `arch` are hollow. You can walk in.
- `tree`, `conifer`, `bush` and `reeds` move in the wind.

## Options

| Option | Default | Meaning |
|---|---|---|
| `--like` | required | One of the names above |
| `--seed` | 1 | Another number gives another piece of the same kind |
| `--wear` | 0.4 | 0 = new, 1 = old: crooked boards, broken edges, missing stones, moss, dents, rust |
| `--size x,y,z` | the usual one | Width, height and depth in metres |
| `--loose` | – | A body with a mass. For what somebody could lift or tip over: containers, furniture, `lantern`, `drum` |
| `--group NAME` | – | Materials of its own, see [below](#materials) |
| `--px` | 1024 | Edge of the pictures of new materials: 256, 512, 1024 or 2048 |

`skald model list` takes a word and searches names and descriptions: `skald model list stone`, `skald model list roof`.

`--size` does not stretch anything. A longer fence gets more posts, a higher wall more courses, a wider table more boards. Most kinds can be made from 0.4 to 4 times their usual size. Those people walk through or climb stop earlier, and the command says where. Slender parts that stick out, such as handles, may reach a little beyond the size.

The smallest sizes, as a share of the usual one: `hut` 0.75, `door` and `door_panel` 0.6, `window`, `bed`, `cart`, `well`, `spiral_stairs`, `tower` and `ruin` 0.5, everything else 0.4. Each of the three sides counts for itself. For a toy barrel, make a normal one and give the entity a `scale`.

What `--wear` does depends on the kind. Under 0.2 things look as if they were delivered this morning. 0.3 to 0.6 is used and cared for. From 0.55 on a `wall` loses stones at the top, more and more, and its collider then follows the broken shape instead of being a box.

`--loose` gives the thing one collider, a box, a cylinder or the hull around it, and a `mass` that grows with the size. It falls when it stands above the ground, can be pushed by characters and breaks if [`breakables.toml`](physics.md#things-that-break) says so.

The same values give the same model on every computer. Repeat the command with other values and the model is replaced, everywhere it stands. A running dev mode shows it at once.

## What is written

| File | |
|---|---|
| `models/<name>.skraw` | The model. A door or gate has a second one, `<name>_leaf.skraw` |
| `prefabs/<name>.toml` | The [prefab](scene-format.md#prefab-a-group-of-things-as-one): model, colliders, light, what moves |
| `materials/<material>.toml` | One for each material the game does not have yet |
| `textures/<material>_*.png` | Its pictures, painted by the same rules as the [surfaces in stock](materials.md#surfaces-in-stock) |

The prefab is a text file like any other. This is the one of a lantern:

```toml
# Written by 'skald model new', which replaces this file when you repeat it.
# Delete these lines to make it yours. Command: skald model new lantern --like lantern --seed 1 --wear 0.4
# Iron lantern with a burning candle
[root]
model = "lantern"
collider = { shape = "box", size = [0.1, 0.147, 0.1], offset = [0, 0.147, 0], material = "metal" }
glow = 1
light = { pos = [0.000, 0.123, 0.000], kelvin = 1950, power = 3.0, radius = 0.02, gap = 0.04, curve = "candle" }
```

Delete its first lines, and `skald model new` leaves it alone from then on. The second one keeps the command that made it, so that you can repeat it months later with one value changed.

The names inside follow the name of the model. A door called `front` is `[root]`, the prefab itself, with an object `front_leaf`, and further colliders without a model are called `front_solid1`, `front_solid2` and so on. With a `name` at the copy in the scene they become `east/front_leaf`: `world:find("east/front_leaf")` in a script. `material` in the collider decides [how a step or a blow on it sounds](sound.md#surfaces).

A prefab carries its colliders along. If you place the model alone, with `model = "barrel"` in an `[[object]]`, copy the `collider` line from there. A game without `format = 2` in its `game.toml` gets its prefabs in [the older form](objects.md#beside-the-old-form), with `[[entity]]` in place of `[root]`.

## Materials

All models share their materials: every beam is `timber`, every stone `stone`, every hoop `iron`. Change `[timber]` in `materials/timber.toml` once, and all wood in the game changes. If the game has a material of this name already, it is used as it is.

For one thing that should look different, `paint` in the scene swaps a material:

```toml
[[object]]
prefab = "barrel"
pos = [4, 0, -3]
paint = { timber = "charred_wood" }
```

For a whole family, `--group` gives materials of its own. `skald model new pier --like jetty --group harbour --wear 0.9` writes `harbour_timber` and `harbour_iron`, and the next model with `--group harbour` uses them again. The first model decides how worn new pictures are, `skald material new harbour_timber --like timber --wear 0.2` paints them anew.

All materials there are, and the [surface in stock](materials.md#surfaces-in-stock) each of them is painted from:

| Material | From | Found on |
|---|---|---|
| `timber`, `painted`, `charred` | `timber`, `wood_painted`, `wood_charred` | Beams and boards, fences and doors with paint, logs of a fire |
| `bark`, `log_end`, `leaf`, `needles`, `reed` | `bark`, `log_end`, the others from the moss that every game has | Trees, bushes, stumps |
| `stone`, `rock`, `mortar`, `plaster`, `concrete` | `stone_hewn`, `rock_face`, `plaster`, `plaster`, `concrete` | Masonry, rock, huts, barriers |
| `iron`, `rust`, `steel_paint`, `galvanized`, `brass`, `gold` | `cast_iron`, `steel_rusty`, `metal_painted`, `galvanized`, `brass`, `gold_hammered` | Hoops, drums, containers, lamp posts, handles, coins |
| `linen`, `wool`, `burlap`, `rope`, `canvas`, `awning` | `linen`, `wool`, `burlap`, `burlap`, `canvas`, `canvas` | Beds, sacks, tents, stalls |
| `hay`, `reed_roof` | `straw`, `thatch` | Haystack, roof of the hut |
| `pane`, `wax`, `flame`, `lamp_glow`, `ash`, `water`, `rubber`, `plastic`, `ruby` | `plastic` from `plastic`, the others need no pictures | Lanterns, windows, fire, well, wheels, the heart |

So the look of a whole village is five files. Paint `stone` anew with `skald material new stone --like sandstone`, and every wall, arch and well is sandstone; the table in `materials/stone.toml` stays as you left it.

The vertex colours of every model say where it is sheltered from the sky, where snow settles, where edges are rubbed and where moss grows. Layer `b` of a material shows there: bare wood, bare metal, moss on stone. [Snow, rain and contact with the ground](materials.md#contact-with-the-ground) work without further steps.

## A hut with a door

The `hut` is made for the `door`. Both in their usual size:

```toml
[[object]]
prefab = "hut"
pos = [0, 0, 0]
[[object]]
prefab = "door"
pos = [-0.93, 0.14, -2.25]
```

The numbers are the middle of the opening, the height of the floor and the front wall. A hut of another size has its opening elsewhere: 35 % of half its inner width to the left of the middle.

To move them together, write both into a prefab of your own, `prefabs/home.toml`:

```toml
# prefabs/home.toml
[[object]]
name = "hut"
prefab = "hut"
[[object]]
name = "door"
prefab = "door"
pos = [-0.93, 0.14, -2.25]
[[object]]
prefab = "bench"
name = "bench"                # named, so that a scene can leave it out
pos = [1.2, 0, -2.75]
[[object]]
prefab = "lantern"
name = "lantern"
pos = [1.7, 0.46, -2.75]      # on the bench
```

```toml
# scenes/start.toml
[[object]]
prefab = "home"
name = "west"
pos = [-6, 0, 4]
rot = [40, 0, 0]
[[object]]
prefab = "home"
name = "east"
pos = [7, 0, 5]
rot = [-30, 0, 0]
```

The door opens with E as soon as a character walks there with [`skald/player`](building-blocks.md#skaldplayer) and `input.toml` has the action `use`. A hut is a [thing with an inside](scene-format.md#indoor-houses-and-caves): put an `[[indoor]]` box into it, and the light of the sky stays outside.

## Example

`skald recipe models` is a yard with a hut, a well and a market stall, old masonry next to new, and a corner of a factory, all of it from stock. `art/lab/models/stock.py` in the repository holds the commands.

For a model with a shape of its own, see [Models from other programs](importing.md).

## Check and tidy up

```sh
skald look --at barrel          # the picture, once from near
skald inspect                   # floats? stuck in the ground? inside something else?
skald check                     # every file can be read, every scene starts
```

| Message or picture | Why | What to do |
|---|---|---|
| `There is no model 'bareel' in stock. Available: …` | A typing mistake | The list has all names |
| `The game already has a model 'barrel', choose another name` | A model of that name came from elsewhere | Another name |
| `prefabs/barrel.toml was not written by this command or is yours by now, choose another name` | Its first lines are gone | As wanted: your changes stay. Otherwise delete the file |
| `'door' can be 1.26 to 8.40 m high, not 1. Take a size in between, or give the entity a scale` | Too small or too large for this kind | See [Options](#options) |
| `'fence' stands fast and cannot be --loose. …` | Only light things have a mass | `mass` and a simple `collider` in the prefab, after making it yours |
| `'my box' cannot be used as a name. Allowed: letters a–z, digits, _ and -` | A space or an umlaut | `my_box` |
| The model is there, but one walks through it | It stands in an `[[object]]` with only `model` | Write `prefab` in place of `model`, or copy its `collider` line |
| It floats or is sunk in a game with hills | `pos` counts from the zero of the world | `ground = true` |
| The wood does not look like the wood of `skald model` | The game had a material `timber` of its own already, and it is used as it is | `--group` for things that should be of their own |

What it cannot do: every kind is one design with variations. There is no curved fence, no hut with two rooms and no chair with arms. Trees are for a wood in which one walks, not for a portrait of a single leaf. And the same `seed` always gives the same piece, so use a few seeds and turn the copies before anybody notices.
