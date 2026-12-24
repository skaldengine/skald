# Models in stock

A crate, a fence, a hut, a tree: things every game needs, and nobody wants to look for a download, its licence and its colliders first. `skald model` builds 70 kinds of them from rules. They arrive ready to use, with rounded edges, a body to collide with, materials, and small irregularities, so that ten barrels in a row are ten different barrels.

```sh
skald model list                                  # names, what they are, usual size
skald model list roof                             # only those with this word
skald model new barrel --like barrel
skald model new barrel_old --like barrel --wear 0.9 --seed 4
skald model new long_table --like table --size 3.2,0.76,0.9
skald model new box --like crate --loose          # falls, rolls, can be pushed
```

Then put it into a scene:

```toml
[[prefab]]
prefab = "barrel"
pos = [2, 0, -3]
rot = [30, 0, 0]
```

In the editor it is *Create, New model from stock …*. The new model appears in the library, drag it into the picture from there.

## What there is

| | Names |
|---|---|
| Containers | `crate`, `chest`, `barrel`, `sack`, `pallet`, `pail` |
| Furniture | `table`, `table_round`, `chair`, `stool`, `bench`, `bed`, `shelf`, `cupboard` |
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

Everything stands on y = 0 with its front towards −z, x is the width. What is meant to do something does it:

- `door`, `door_panel` and `gate` [open](building-blocks.md#door) with E. Their leaf is an entity of its own.
- Characters climb the [`ladder`](traversal.md#ladders) and walk up `stairs`, `steps`, `spiral_stairs` and the inside of the `tower`.
- `campfire`, `lantern`, `lamp_post` and `street_lamp` bring their light.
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
| `--px` | 1024 | Edge of the pictures of new materials |

`--size` does not stretch anything. A longer fence gets more posts, a higher wall more courses, a wider table more boards. Most kinds can be made from 0.4 to 4 times their usual size. Those people walk through or climb stop earlier, and the command says where. Slender parts that stick out, such as handles, may reach a little beyond the size.

The same values give the same model on every computer. Repeat the command with other values and the model is replaced, everywhere it stands. A running dev mode shows it at once.

## What is written

| File | |
|---|---|
| `models/<name>.skraw` | The model. A door or gate has a second one, `<name>_leaf.skraw` |
| `prefabs/<name>.toml` | The [prefab](scene-format.md#prefab-a-group-of-things-as-one): model, colliders, light, what moves |
| `materials/<material>.toml` | One for each material the game does not have yet |
| `textures/<material>_*.png` | Its pictures, painted by the same rules as the [surfaces in stock](materials.md#surfaces-in-stock) |

The prefab is a text file like any other. Delete its first lines, and `skald model new` leaves it alone from then on.

A prefab carries its colliders along. If you place the model alone, with `model = "barrel"` in an `[[entity]]`, copy the `collider` line from there.

## Materials

All models share their materials: every beam is `timber`, every stone `stone`, every hoop `iron`. Change `[timber]` in `materials/timber.toml` once, and all wood in the game changes. If the game has a material of this name already, it is used as it is.

For one thing that should look different, `paint` in the scene swaps a material:

```toml
[[prefab]]
prefab = "barrel"
pos = [4, 0, -3]
set.barrel.paint = { timber = "charred_wood" }
```

For a whole family, `--group` gives materials of its own. `skald model new pier --like jetty --group harbour --wear 0.9` writes `harbour_timber` and `harbour_iron`, and the next model with `--group harbour` uses them again. The first model decides how worn new pictures are, `skald material new harbour_timber --like timber --wear 0.2` paints them anew.

The vertex colours of every model say where it is sheltered from the sky, where snow settles, where edges are rubbed and where moss grows. Layer `b` of a material shows there: bare wood, bare metal, moss on stone. [Snow, rain and contact with the ground](materials.md#contact-with-the-ground) work without further steps.

## A hut with a door

The `hut` is made for the `door`. Both in their usual size:

```toml
[[prefab]]
prefab = "hut"
pos = [0, 0, 0]
[[prefab]]
prefab = "door"
pos = [-0.93, 0.14, -2.25]
```

To move them together, write both into a prefab of your own, `prefabs/home.toml`.

## Example

`skald recipe modelle` is a yard with a hut, a well and a market stall, old masonry next to new, and a corner of a factory, all of it from stock. `art/labor/modelle/vorrat.py` in the repository holds the commands.

For a model with a shape of its own, see [Models from other programs](importing.md).
