# Surfaces with history

A stone that was put on the ground looks like a stone that was put on the ground. A stone that has been lying there for a hundred years has earth and leaves against its foot, a damp edge, moss on the side the sun does not reach, and dust or needles on top. This page describes the means Skald has for that, then [cloth](#fabric) and [fields](#fields-and-soil), and at the end the [paint of cars](#car-paint), which wants the opposite. The keys of a plain material are in the [scene format](scene-format.md#materials).

A material is a table in `materials.toml` or in a file of the folder `materials/`, and models ask for it by name. If a surface only needs a texture and a size, the first section is all you need. If it should do something no key can, such as run, pulse or show a picture that changes, write a [shader](shaders.md). For things that let light through see [Glass, veils and decals](transparency.md).

The way from nothing to a worn wall takes three steps, and each of them shows at once in dev mode:

1. A texture and a table from stock, and a model that wears it:

```sh
skald --game mygame material new old_brick --like brick --wear 0.6
skald --game mygame model new garden_wall --like wall
```

```toml
# scenes/<your scene>.toml
[[object]]
name = "garden_wall"
model = "garden_wall"
pos = [0, 0, -4]
paint = { stone = "old_brick" }        # the model asks for stone, this one gets bricks
```

2. The wall joins the ground it stands on. One line in the same scene, above the first `[[object]]`:

```toml
# scenes/<your scene>.toml
[env.contact]
```

The foot of the wall gets dark and damp, and earth climbs up its joints, with an uneven edge.

3. Something that happened to it. In `materials/old_brick.toml`, below what the command has written:

```toml
# materials/old_brick.toml
moss = 0.4                              # belongs to [old_brick], so it stands above the layer

[[old_brick.layers]]                    # a whitewash that is gone except for some patches
a = { set = "", tint = [0.72, 0.70, 0.65], rough = 0.9, metal = 0 }
where = [{ by = "noise", from = 0.52, to = 0.58, size = 0.8 }, { by = "relief", from = 0.3, to = 0.6 }]
lip = 0.3
```

Whitewash lies on the bricks in patches and leaves the joints free, moss sits in the joints and on the top. The rest of this page is these three ideas in full.

## Surfaces in stock

A new game rarely has the textures it needs. `skald material` makes them from rules: no downloads, no licences, the same picture on every computer.

```sh
skald material sheet                                  # all of them side by side: cache/materials.png
skald material list metal                             # names and what they are
skald material new shed_wall --like corrugated --wear 0.7
skald material new shed_wall --like corrugated --wear 0.9 --seed 4   # try again
```

`new` writes `textures/shed_wall_*.png` and, the first time, the table `[shed_wall]` in `materials/shed_wall.toml`. Repeated, it only changes the pictures, and a running dev mode shows them at once. Pictures of this name that are your own, or that you have painted over, stay unless you add `--replace`. The table says `metres = true`: on a wall that is made longer with `scale` the bricks stay as large as they are, there are only more of them.

| Option | Default | Meaning |
|---|---|---|
| `--like` | required | One of the names from the list |
| `--color r,g,b` | the usual one | Main colour, linear: the paint, the brick, the thread |
| `--wear` | 0.4 | 0 = new, 1 = worn out. Depends on the material: rust, missing mortar, cracks, faded cloth, chipped paint |
| `--seed` | 1 | Another number gives another piece of the same material |
| `--px` | 1024 | Edge of the pictures in pixels, 256 to 4096 |
| `--replace` | off | Write over your own pictures too |

`--px` takes 256, 512, 1024, 2048 or 4096. `list` looks for its word in the names and in the descriptions, so `skald material list rust` also finds what is not called rust. `sheet` takes names, `--color`, `--wear` and `--seed` like `new`, and `-o` for the file, which makes it the fastest way to decide, without a graphics card and without a scene:

```sh
skald material sheet brick clinker rubble ashlar --wear 0.8 -o cache/walls.png
```

`new` answers with what it made:

```json
{
  "material": "old_brick", "like": "brick", "about": "Fired clay bricks in running bond, lime mortar",
  "tile_metres": 1.5, "relief_metres": 0.018,
  "table": "…/materials/old_brick.toml", "table_written": true,
  "textures": "…/textures/old_brick_*.png",
  "next": "paint = { old = \"old_brick\" } at a thing in the scene puts it on its model"
}
```

`tile_metres` is the real size of one picture, and it stands in the table as `size`. `relief_metres` is the height between joint and top, a good value for `depth`. `table_written` is false when a table of that name existed already, in `materials.toml` or in any file of `materials/`: then only the pictures are new and your keys stay. That also holds when you start from another surface: `--like slate` for a wall that was `brick` keeps the `size` of the bricks, so set it to the new `tile_metres`.

`old` in `next` stands for the material the model asks for. `skald model new` names the materials of a model, and [the page about models](models.md#materials) lists them. `paint` of an entity replaces them for this one thing, a table with the name the model asks for replaces them everywhere.

| Kind | Names |
|---|---|
| Masonry | `brick`, `brick_painted`, `clinker`, `ashlar`, `rubble`, `cinder_block` |
| Concrete and plaster | `concrete`, `concrete_boards`, `concrete_panels`, `concrete_stained`, `plaster`, `plaster_old`, `plaster_cracked`, `roughcast`, `adobe`, `clapboard` |
| Natural stone | `sandstone`, `basalt`, `granite`, `marble`, `travertine` |
| Roofs | `roof_tiles`, `roof_plain`, `slate`, `shakes`, `thatch`, `roof_felt` |
| Roads and floors | `asphalt`, `asphalt_cracked`, `paving`, `cobbles`, `flagstones`, `terrazzo` |
| Tiles | `tiles`, `tiles_hex`, `tiles_metro`, `tiles_checker`, `tiles_pattern`, `terracotta`, `mosaic` |
| Wood | `parquet`, `floorboards`, `planks`, `plywood`, `osb`, `veneer`, `wood_painted`, `wood_charred`, `bark` |
| Metal | `steel_brushed`, `steel_rusty`, `rust_flaking`, `metal_painted`, `metal_worn`, `enamel`, `corrugated`, `tread_plate`, `galvanized`, `copper`, `brass`, `silver_tarnished`, `gold_hammered`, `cast_iron` |
| [Cloth](#fabric) and leather | `linen`, `canvas`, `denim`, `corduroy`, `knit`, `wool`, `tweed`, `tartan`, `burlap`, `felt`, `velvet`, `silk`, `brocade`, `carpet`, `leather`, `leather_old` |
| For [models](models.md) with a shape of their own | `timber`, `stone_hewn`, `rock_face`, `log_end`: no joints, no boards |
| Ground | `sand`, `gravel`, `pebbles`, `mud`, `mud_cracked`, `salt`, `earth`, `lawn`, `moss`, `forest_floor`, `leaves` |
| [Fields](#fields-and-soil) | `furrows`, `grain`, `sprouts`, `stubble`, `straw` |
| Cold and hot | `snow`, `ice`, `glacier`, `lava`, `magma` |
| Made in factories | `carbon`, `rubber`, `plastic`, `scifi_panels`, `circuit`, `hazard`, `foam` |

Some of them bring more than pictures. `new` writes these keys into the table, and they are the first to change when something is too strong:

| Surfaces | Keys that come along |
|---|---|
| `concrete`, `plaster`, `roughcast`, `adobe`, `sand`, `timber`, `wood_charred`, `snow`, `glacier` | `hex = 0`: shifted, never turned |
| `basalt`, `granite`, `rust_flaking`, `leather_old`, `stone_hewn`, `rock_face`, `gravel`, `mud`, `mud_cracked`, `salt`, `magma` | `hex = 1`: turned and shifted |
| `pebbles`, `lawn`, `moss`, `forest_floor`, `earth`, `leaves`, `straw` | `depth` and `relief` of 0.04 or 0.05 m, `wear = 0` |
| `furrows`, `stubble`, `grain`, `sprouts` | `hex = 0`, `depth` and `relief` of 0.14, 0.08, 0.16 and 0.09 m, `wear = 0` |
| All cloth | `fabric` with fitting values, `detail = 0` |
| `snow` | `sparkle = 0.4` |
| `lava`, `magma`, `circuit` | `emissive` and `glow_mask = 1`: only the cracks or traces glow |
| `log_end` | `uv = true`: one picture for the round end of a trunk |

Boards, bark, reed and ribbed sheets run up the wall, on floors along z, and along v where the material uses the UVs. The top of a roof surface is the ridge.

Nothing in stock is evenly clean. On top of its own rule every surface gets what it has been through, always in three sizes: patches about as wide as a door, blotches as wide as a hand, and grain. `--wear` decides how much:

- **Colour** drifts between warm and cool, light and dark, and the gloss with it, also on new things.
- **Dirt** settles where the relief is deep, makes it matt and fills it up a little. Walls and roofs get streaks from top to bottom.
- **Edges** that stand out are rubbed: lighter and smoother.

`--wear 0` leaves only the drift of colour. Broad patches are mostly evened out over the tile, so that no dark corner comes back every two metres and gives the repetition away. On long walls three things help further: `hex` for surfaces without joints ([below](#patterns-that-do-not-repeat)), a second `--seed` of the same surface, on every other wall or as a further [layer](#layers) where `noise` asks for it, and the keys `moss` and `wear` of the material, which follow the place and not the tile.

24 of them side by side and two walls of twelve metres to look for the tile: `skald recipe surfaces_store`.

## Contact with the ground

`[env.contact]` in the scene file joins everything solid to the terrain it stands on. No model and no material has to be prepared.

```toml
[env.contact]
reach = 0.7
creep = 0.22
dirt = 0.65
damp = 0.6
litter = 0.45
```

| Key | Default | Meaning |
|---|---|---|
| `reach` | 0.5 | How high damp and dirt climb, in metres. The edge is uneven, single patches reach about twice as far. |
| `creep` | 0.14 | How high the ground itself climbs on steep sides, in metres. On sides that lean back it climbs up to five times as far. |
| `dirt` | 0.6 | 0–1: earth on the foot, in the colour of the ground below |
| `damp` | 0.5 | 0–1: moisture in the foot, and in the ground close to it |
| `litter` | 0 | 0–1: what lies on the ground also lies on top of things: leaves, gravel, ash. Hollows first. |
| `dust` | 0 | 0–1: dust on everything that faces up, for rooms nobody enters |
| `dust_color` | `[0.30, 0.27, 0.23]` | |

An empty table `[env.contact]` switches it on with the defaults. Without the table nothing is computed.

`reach` is held between 0 and 8 m, `creep` between 0 and 4 m, the others between 0 and 1. With the table in the file the values can be tried in the running game:

```sh
skald variants env.contact.dirt 0,0.3,0.6,1 --at garden_wall
skald set env.contact.dust 0.7
```

| Place | Values to start from |
|---|---|
| A tended yard | `reach = 0.3`, `dirt = 0.35`, `damp = 0.3` |
| A wood | `reach = 0.7`, `creep = 0.25`, `dirt = 0.6`, `damp = 0.6`, `litter = 0.5` |
| A desert | `reach = 0.4`, `creep = 0.3`, `dirt = 0.7`, `damp = 0`, `dust = 0.3`, `dust_color = [0.45, 0.33, 0.20]` |
| An attic, a tomb | `reach = 0.2`, `damp = 0`, `dust = 0.8` |

These numbers are places to begin at, not measurements: the ground of your scene decides what climbs up.

The ground on a stone is the same ground as beside it: same texture, same place in the pattern, same layers, folded up along the surface so that no seam and no streaks appear. Relief decides about the edge: leaves fill the joints first. In the other direction the ground close to a thing gathers leaves and moss, stays damp and lies in its shadow.

What takes part:

- **Ground** is every mesh whose material is `special = "terrain"`, also in caves. If several lie on top of each other, the one at the height of the camera counts.
- **Things** are all models that are not characters, plants, cloth, or made of a material that glows, has `sss`, `cutout`, `fur`, `groom`, `paint`, a `special` other than `mountain`, or `snow = 0`. The material key `contact` overrides that: 0 = never, 1 = fully, also in between.

The ground is measured with rays into two maps around the camera, 64 m wide with 12.5 cm per cell and 256 m wide with 50 cm. A thing that moves takes about a second to leave its mark in them. Reflections show things without contact.

## Patterns that do not repeat

A texture of two metres repeats fifty times on a hundred metres, and the eye finds that at once. With `hex` a layer is cut into hexagons, each of which reads another part of the texture and turns it. The relief decides where one ends and the next begins.

| Layer key | Default | Meaning |
|---|---|---|
| `hex` | 1 on terrain and on the grounds of a [land](land.md#ground), otherwise −1 | 1 = turned and shifted, 0 = only shifted, for patterns with a direction such as sand ripples, −1 = off. For masonry and tiles always −1: a hexagon would cut through the stones. |

It works on terrain and on every layer without `uv`. Away from terrain it is off until you ask for it, because a layer there is projected from two sides and broken up by `detail` anyway. Long rock faces, plaster and concrete are worth it, and `skald material new` writes it for stock without joints, rows or long cracks, such as `concrete`, `plaster`, `sand`, `gravel` and `basalt`. It needs no further texture reads there. `relief` follows the same pattern.

Things made from the same model differ through the material key `vary`, 0–1, default 0.2: some lighter, some darker, above 0.2 also warmer and cooler. The random number belongs to the entity and stays the same in every run.

## Layers

Up to eight further layers lie on top of `a` and `b`. Each is a full layer with textures, and conditions say where it lies.

```toml
[wall]
a = { set = "limestone", size = 2.6 }

[[wall.layers]]                     # plaster that has fallen off in large pieces
a = { set = "plaster", size = 1.8 }
where = [
    { by = "noise", from = 0.47, to = 0.53, size = 1.5 },
    { by = "ground", from = 0.5, to = 1.0 },
]
blend = 7
lip = 0.8

[[wall.layers]]                     # moss from the foot up, joints first
a = { set = "moss", size = 0.7 }
where = [{ by = "ground", from = 0.9, to = 0.1 }, { by = "relief", from = 0.9, to = 0.3 }]
```

| Key | Default | Meaning |
|---|---|---|
| `a` | rock | The layer, with the keys of every [layer](scene-format.md#layers) |
| `where` | `[]` | Up to four conditions. They are multiplied. Empty = everywhere |
| `amount` | 1 | 0–1: how much of what is below it hides |
| `blend` | 4 | Sharpness of the edge. It follows the relief of both layers. |
| `coat` | 0 | 0–1: clear film on top, smooth and shiny: ice, varnish, slime |
| `lip` | 0 | 0–1: how thick the layer looks at its edge, by a shadow on what lies below: plaster 0.8, peeling paint 0.4. Reaches as far as the ramp of the conditions |
| `cloth` | false | Soft sheen at grazing angles: felt, down, dry moss |
| `far` | 0 | Metres from the camera at which the layer ends, 0 = never. See [Layers that end](#layers-that-end-at-a-distance) |

A condition is `{ by, from, to, size }`. Where the value is `from` the layer is absent, where it is `to` it is complete, with a ramp in between. `from` may be the larger of the two, but not equal to `to`. `size` is 1 if it is not set, the other three are required.

| `by` | Value |
|---|---|
| `ground` | Metres above the ground. Without `[env.contact]`, and for characters: above the origin of the model |
| `slope` | Where the surface faces: 1 = up, 0 = wall, −1 = ceiling |
| `cavity` | Corners and joints: 1 = deep inside |
| `edge` | Edges, wherever the model has rounded ones: 1 = the edge has a radius of 2 cm or less, 0 = flat or hollow. `size = 5` counts edges five times as round |
| `noise` | Patches, `size` metres large. Values lie around 0.5, `from = 0.45, to = 0.55` gives clear patches on half of the surface |
| `relief` | Height of the texture below: 0 = joint, 1 = top |
| `picture` | The mask of the texture set of `a` (`<set>_mask.png`) |
| `red`, `green`, `blue`, `alpha` | Vertex colours |
| `wet`, `snow` | [Weather](weather.md): how wet the scene or the character is, how much snow lies |
| `seed` | Random number of the entity, 0–1: `from = 0.6, to = 0.7` gives the layer to every third thing |

All materials without a [shader of their own](shaders.md) run through the same shader. Changing, adding or removing a layer compiles nothing and shows at once in dev mode. A layer costs time only on the pixels it covers. As long as something in the scene wears a material with paint, `fabric`, layers, or `depth` without `uv`, a larger version of the shader runs as well, but only for the pixels that show such a material; the smaller one draws the rest. One character in `fabric` in front of a wide landscape therefore no longer makes the landscape dearer: 1.9 ms less than when the larger version drew everything (1920×1080, Arc A750). Scenes without such materials run the smaller one alone, whatever else the game contains. Reflections and bounced light see `a` and `b` only.

### Layers that end at a distance

Cracks in bark or grit in joints are smaller than a pixel from some way off, but still cost their time on every pixel. `far` ends a layer there:

```toml
[bark]
a = { set = "oak_bark", size = 1.2 }

[[bark.layers]]                     # lichen in the cracks, nobody sees it from 25 m
a = { set = "lichen", size = 0.4 }
where = [{ by = "relief", from = 0.5, to = 0.2 }]
far = 25
```

- **It fades out.** Over the last fifth of the way the layer gets thinner, here from 20 to 25 m, so nothing jumps while the camera moves.
- **A long lens sees it further away.** The metres hold for a `fov` of 50 and everything wider. With a narrower one the distance grows as much as things get larger in the picture: at a `fov` of 25 the layer ends at 53 m instead of 25.
- **It saves the most when all layers of a material have it.** Beyond the largest `far` such a pixel is drawn like one without layers, by the smaller shader. One layer without `far` keeps the whole material in the larger one, then only the time for the layer itself is saved. The same goes for `paint`, `fabric`, `groom`, `depth` without `uv`: they need the larger shader at any distance.
- **What gives a surface its colour should not end.** Moss over half a roof, snow or plaster would be missing from afar, and the surface changes its colour on the way there. Leave out `far` for such a layer, or put its colour into `tint` of `a`.

Reflections and bounced light show no layers at any distance, so nothing changes there. `skald perf savings --of materials_slim` says what the smaller shader is worth in your view.

`skald set` and `skald variants` reach every key of the material itself, such as `material.wall.a.size` or `material.wall.moss`, but not those of a layer in the list. Edit the file for that, it takes effect as fast.

What the conditions are good for, one line each, to put into `where`:

| You want | `where` |
|---|---|
| Snow or ash on ledges only | `{ by = "slope", from = 0.5, to = 0.8 }` |
| Soot under a ceiling or a lintel | `{ by = "slope", from = -0.2, to = -0.8 }` |
| A water mark up to knee height | `{ by = "ground", from = 0.55, to = 0.45 }` |
| Ice on everything when it snows | `{ by = "snow", from = 0.1, to = 0.6 }` with `coat = 0.8` |
| A second colour on every third crate | `{ by = "seed", from = 0.65, to = 0.66 }` |
| Grime in the joints | `{ by = "relief", from = 0.5, to = 0.2 }` |
| A place you paint in your modelling program | `{ by = "blue", from = 0.4, to = 0.6 }` |

`from` and `to` close to each other give a hard edge, far apart a soft one, and `blend` then decides how much the relief of the textures may tear it. Two conditions with `noise` of different `size` in one list give patches in patches.

### Worn paint

Everything in this example comes out of [stock](#surfaces-in-stock), and nobody paints a mask:

```sh
skald --game mygame material new paint --like metal_painted --wear 0 --color 0.5,0.5,0.5
skald --game mygame material new rust --like steel_rusty --wear 0.9
skald --game mygame material new steel --like steel_brushed
```

```toml
[crate]
a = { set = "paint", size = 1.5, tint = [1.15, 0.62, 0.07] }

[[crate.layers]]                    # rust along the edges, a little wider than the steel
a = { set = "rust", size = 0.9 }
where = [{ by = "edge", from = 0.05, to = 0.9 }, { by = "noise", from = 0.34, to = 0.66, size = 0.13 }]
blend = 6

[[crate.layers]]                    # edges rubbed down to the bare steel
a = { set = "steel", size = 0.5 }
where = [{ by = "edge", from = 0.2, to = 1.0 }, { by = "noise", from = 0.42, to = 0.72, size = 0.09 }]
blend = 6

[[crate.layers]]                    # rust in the corners where water stays
a = { set = "rust", size = 1.1 }
where = [{ by = "cavity", from = 0.25, to = 0.75 }, { by = "noise", from = 0.42, to = 0.58, size = 0.35 }]
```

- `edge` reaches exactly as far as the rounding of the model. Edges with a radius of 1 to 2 cm wear best, a sharp edge without a bevel stays painted.
- Wide ramps of `noise` give ragged chips, because the relief of both layers then decides. Narrow ramps give clean, straight ones.
- `cavity` reads the red vertex colour, which is the occlusion of the model, and the occlusion in the textures.

The whole scene: `skald recipe surfaces_abrasion`.

## Dirt

Everything that moves collects dirt while the game runs, or none, if the game says so. `dirt` of an [entity](scene-format.md#entity-a-thing) says how much: a car after a rally stage, a wanderer up to the knees in mud, a horse.

```lua
car.dirt = math.min(car.dirt + slip * dt * 0.02, 0.8)
car.dirt_color = v3(0.32, 0.24, 0.15)       -- the ground it drives on
```

Glass gets dirty like everything else and lets less light through.

| `dirt` | Looks like |
|---|---|
| 0.1 | A veil of dust on top, a grey edge at the bottom |
| 0.4 | Splashes up to half a metre above the origin of the model |
| 0.7 | Mud everywhere below one metre, streaks above, dull all over |
| 1 | Caked |

It covers every material including [paint](#car-paint), skin and cloth, takes away their shine and gets wet in the rain. Whatever is attached to a dirty entity is as dirty as its carrier, unless it has its own value. Rain does not wash it off by itself. Entities with `dirt = 0` cost nothing.

The key works in the scene file too, `dirt = 0.4` in an `[[object]]`, and both can be tried from the command line with `skald set car.dirt 0.6`. A place to wash is a trigger and three lines:

```lua
-- scripts/<your scene>.luau
local car = world:find("car")
function tick(dt)
    if dist(car.pos, v3(12, 0, -4)) < 3 then car.dirt = math.max(car.dirt - dt * 0.25, 0) end
end
```

## Fabric

`cloth = true` gives a surface the soft sheen of cloth. A table `fabric` goes further: threads close up, long folds that hang down, fuzz that catches the light at the edge, and light that spreads softly instead of shining. Without a layer `a` it needs no texture at all:

```toml
[coat]                              # a heavy woollen coat, only threads and folds
fabric = { color = [0.09, 0.075, 0.06], fuzz = 0.7, soft = 0.8, weave = "twill" }

[shirt]
fabric = { color = [0.55, 0.50, 0.42], fuzz = 0.3, soft = 0.5, thread = 0.0008 }

[ball_gown]
fabric = { color = [0.10, 0.16, 0.34], fuzz = 0.15, soft = 0.1, drape = 0.8, weave = "satin", thread = 0.0004 }

[pullover]                          # texture from stock, light from here
a = { set = "pullover", size = 0.24, detail = 0 }
fabric = { fuzz = 0.7, soft = 0.8 }
```

| Key of `fabric` | Default | Meaning |
|---|---|---|
| `color` | `[1, 1, 1]` | Colour of the cloth, linear. Multiplies the colour of `a`, if the material has one |
| `fuzz` | 0.5 | 0–1: fine hairs that stand off and light up at the edge. Silk 0.1, linen 0.3, wool 0.6, velvet 1 |
| `sheen` | automatic | Colour of the fuzz. Automatic: the colour of the cloth, a little paler |
| `soft` | 0.6 | 0–1: how evenly it spreads light. 0 = shines like silk, 0.5 = a trace of gloss, from 0.8 none at all, like wool and felt |
| `drape` | 0.4 | 0–1: long folds from top to bottom, on everything that hangs. Shoulders and table tops stay smooth. For clothes whose folds are modelled 0 to 0.2 |
| `weave` | automatic | Threads close up: `none`, `plain`, `twill` as in jeans, `satin` with long threads whose gloss lies in bands across them, `knit`. Automatic: `plain` without a layer `a`, otherwise `none`, because the texture brings its own |
| `thread` | 0.0015 | Thickness of a thread in metres. Where threads get smaller than about two pixels they turn into a fine grain of uneven yarn, so cloth never looks smooth from afar |
| `neutral` | false | Coloured light makes it brighter, but does not colour it. Black cloth stays black beside a fire instead of turning rust brown, and grey under a blue sky. Not together with `satin` |

`fabric` includes `cloth`: it never wears, gets moss and dirt from the ground only if the material asks for it with `moss` and `contact`, and `folds`, the crumpled wrinkles of worn clothes, is off unless you set it. Threads and folds stick to the model at rest and move along with a figure. Rain lays the fuzz flat, and layers, snow, blood and mud on top hide it. It does not go together with `paint` or a `special`. Folds are shading and do not change the outline.

In stock there are `linen`, `canvas`, `denim`, `corduroy`, `knit`, `wool`, `tweed`, `tartan`, `burlap`, `felt`, `velvet`, `silk`, `brocade` and `carpet`, each with a fitting table. `--color` of `tartan` dyes the ground between the stripes, that of `brocade` the cloth, and its ornament then takes a lighter tone of the same colour instead of gold.

## Fire

A material with a table `burns` catches fire, and whatever is made of it passes the fire on. An empty table is enough for wood:

```toml
[planks]
a = { set = "planks", size = 1.2 }
burns = {}

[hay]
a = { set = "straw", size = 0.8 }
burns = { after = 0.6, seconds = 14, spread = 0.7, heat = 1.4, away = true }

[curtain]
fabric = { color = [0.3, 0.05, 0.05] }
burns = { after = 0.8, seconds = 9, spread = 0.5, heat = 0.7, away = true }
```

```lua
world:find("barrel"):ignite()                       -- a torch, a match, a spell
on("burnt", function(ev) print(ev.who.name, "has burnt down") end)
```

The fire starts at one place and runs over the thing from there, faster upwards and with the wind. Its flames heat what stands close by: above them far, beside them less, below them hardly, and nothing behind a wall. What was hot long enough burns too. So a row of crates burns down one after the other, and a gap or a stone wall stops it. In the end the flames get small and go out. What is left is black, falls apart if it can [break](physics.md#things-that-break), or is gone with `away`.

| Key of `burns` | Default | Meaning |
|---|---|---|
| `after` | 4 | Seconds beside a flame until it catches fire. No two things take exactly the same time |
| `seconds` | 60 | How long one spot burns. A long beam lit at one end burns longer, because the fire first has to get to the other |
| `spread` | 0.12 | How fast the fire runs over it, m/s |
| `heat` | 1 | Height of the flames and how much they heat, 1 = wood |
| `char` | 0.9 | How black it gets, 0 to 1 |
| `away` | false | Burns away completely, like paper, hay and curtains: it dissolves, becomes invisible and loses its collider |
| `effect` | `"burning"` | [Effect](effects.md) on it. With `shape = "surface"` its particles come only from where it burns |

### A fire to try

Four crates in a row, wood from stock, and a script that lights the first. Every name in it belongs to this example:

```sh
skald --game mygame material new dry_wood --like planks --wear 0.7
skald --game mygame model new crate --like crate
```

```toml
# materials/dry_wood.toml, one more line below what is there
burns = { after = 2, seconds = 25, spread = 0.25 }
```

```toml
# scenes/<your scene>.toml
[[place]]
model = "crate"
paint = { timber = "dry_wood" }
tags = ["fuel"]
collider = { shape = "mesh" }
rows = """
-2   0 -4
-1   0 -4
 0   0 -4
 2.5 0 -4
"""
```

```lua
-- scripts/<your scene>.luau
local lit = 0
on("ignite", function(ev) lit += 1; print("burning:", lit) end)
on("burnt", function(ev) print("gone at", ev.pos) end)
function start()                        -- if the script has one already, only the lines inside
    go(function()
        wait(1)
        world:all("fuel")[1]:ignite()
    end)
end
```

The first crate burns from its foot upwards, and the second catches fire after a few seconds, a little sooner when the wind blows that way. The last one stands farther away than the flames reach and survives. `skald eval "return world:heat_at(v3(2.5, 0.5, -4))"` says how hot it gets there: 0 = never.

How long the flames of a wooden thing are depends on how large the fire on it is: from 0.5 m on a small thing to 2.3 m on a large one with `heat = 1`. Upwards they reach a bit more than twice as far, downwards little more than half, and wind stretches them on one side. For a fire that must not jump, leave more space than that or lower `heat`.

The whole scene: `skald recipe burning`.

If several materials of a model burn, the one with the smallest `after` counts for the whole thing.

Fires start with `e:ignite()`, `world:heat()`, an effect with [`ignites`](effects.md#write-one) such as an explosion or burning oil, and where [lightning](weather.md) strikes the ground. The `fire` of an entity, a torch on the wall for example, never lights anything by itself, or no tavern would last the evening. Where one should, call `world:heat(torch.pos, 0.4, dt)` while it is held against something.

Rain puts out what stands in the open, a drizzle does not. What the rain has soaked takes up to five times as long to catch fire. Whatever sinks goes out.

| In scripts | |
|---|---|
| `e:ignite(pos)` | Sets a thing on fire at the place nearest to `pos`, without it at its foot. Works with any model, also with a character and with a material without `burns`, which then burns like wood. Returns false if it cannot burn: burnt already, or under water |
| `e:extinguish()` | Puts it out |
| `e.burning`, `e.burnt` | Height of its flames and how much of it is burnt, 0 to 1. `e.burnt = 0` makes it new again |
| `world:heat(pos, radius, seconds)` | Heats everything around like so many seconds in a flame, less towards the edge. Default 4 |
| `world:heat_at(pos)` | How hot it is there, 1 = in the flames of wood. For damage: `if world:heat_at(hero.pos + v3(0, 1, 0)) > 0.5 then …` |
| `world:quench(pos, radius, amount)` | A bucket of water: takes this much of the flames, 1 = all of them in the middle. Returns how many things went out |
| `on("ignite", f)`, `on("doused", f)`, `on("burnt", f)` | `who`, `by`, `pos`, `value`, see [events](scripting.md#events) |

- Only entities burn, those of `[[place]]` too. Grass and trees from `[[scatter]]` and landscapes do not, and neither do 2D scenes. Characters and what they carry never catch fire by themselves.
- A thing burns as one box. Build a house that should burn bit by bit out of parts. Of a thing larger than 15 m only the part around its origin catches fire from others.
- At most 256 things burn at once, the next ones wait until one goes out.
- The colour of the thing changes through its `tint`. While it burns, a script cannot set that.
- A saved game knows what burns and what is burnt, and what a seamless change of scene carries along burns on. With [several players](networking.md) every program computes its own fire: tell the others what was lit. With `rollback` all see the same one.
- Without anything hot it costs nothing, however many materials have `burns`.

## Fields and soil

`earth`, `furrows`, `grain`, `sprouts`, `stubble`, `straw` and `leaves` from stock bring their depth with them: a picture of the height, and `depth` and `relief` in the layer.

```sh
skald --game mygame material new field --like furrows
skald --game mygame material new wheat --like grain --color 0.60,0.42,0.16
```

- On a model `relief` lifts the clods and ears out of the surface near the camera, with real outlines. The model may be a flat plate, but its top needs smooth normals and an edge that stays down. Where the relief ends `depth` takes over.
- On terrain use the layer as ground. `depth` then shows within 14 m, `relief` farther.
- Rows run along z. `hex = 0` shifts the pattern so that it does not repeat, but never turns the rows. For a field that runs the other way turn the model by 90°.
- `size` is the real size: furrows are 37 cm apart, rows of ripe grain 12 cm. Doubling it makes a toy landscape.

Cloth and fields side by side: `skald recipe surfaces_fabric`.

## Light through leaves

A leaf in front of the sun glows, because part of the light goes through it. For materials with `cutout`, `sss` says how much.

```toml
[beech_leaves]
a = { set = "beech_leaves", uv = true }
cutout = true
sss = 0.6
```

| `sss` | Light through it | For |
|---|---|---|
| 0 | None | Wire mesh, signs, dead bark |
| 0.1–0.2 | A quarter to two fifths of an ordinary leaf | Needles of spruce, fir and pine, thick evergreen leaves |
| 0.3–0.4 | Three fifths to three quarters | Dry leaves, reed, moss |
| 0.6 | An ordinary leaf. `skald import` writes this | Beech, maple, grass, ferns |
| 1 | A quarter more than that | Young leaves in spring, petals |

The colour comes from the leaf itself, a little stronger than on its front: green stays green and an autumn leaf stays orange. If a tree looks yellow against the sun, its texture or its `tint` is yellow. The sun and lamps follow the same value, and so do the pictures that stand for distant trees. What goes through is missing on the front, so a thin leaf is up to a quarter darker there. In rain a leaf with `sss` takes up less water than cloth or earth.

### Cards whose normals point up

Grass is often made of cards that stand upright while their normals point up, so that a lawn is lit like the ground below it. By itself the engine turns the normal of a card seen from behind. That is right for leaves, cloth and paper, but an upward normal then points into the ground, and half of the blades are dark in full sun. `keep_normals` leaves them as they are:

```toml
[lawn]
a = { set = "lawn", uv = true }
cutout = true
keep_normals = true
sss = 0.6
```

Both sides then get the same light, near and far, in mirrors too. With `sss` a blade still glows when a low sun or a lamp stands behind it. **Use it only when the normals were made by hand**: on leaves whose normals stand on the card it takes away the difference between the two sides. It needs `cutout` or `two_sided`.

## Car paint

Paint is two surfaces on top of each other: a base coat with colour and metal flakes that shines softly, and above it a clear coat that mirrors sharply. An ordinary material has one roughness and cannot do both.

```toml
[car_red]
paint = { color = [0.42, 0.012, 0.016] }

[car_white]
paint = { color = [0.80, 0.80, 0.78], metal = 0, flakes = 0 }

[car_white_polished]                # reads stronger in the sun
paint = { color = [0.80, 0.80, 0.78], metal = 0, flakes = 0, coat = 0.07, sun_rough = 0 }

[car_beetle]                        # green, violet at the edges
paint = { color = [0.02, 0.22, 0.10], flip = [0.16, 0.03, 0.30], flakes = 0.8 }

[car_wrap]                          # matte film
paint = { color = [0.05, 0.05, 0.055], metal = 0.3, coat_rough = 0.38 }

[race_car]                          # the livery is a picture on the UVs
a = { set = "livery_07", uv = true }
paint = { color = [1, 1, 1], metal = 0.2 }
```

| Key of `paint` | Default | Meaning |
|---|---|---|
| `color` | `[0.5, 0.5, 0.5]` | Colour of the base coat, linear. Multiplies the colour of `a`, if the material has one |
| `metal` | 0.75 | Share of the base coat that shines like metal: 0 = solid colour, 1 = only metal |
| `rough` | 0.42 | Roughness of the base coat, how wide its soft shine spreads |
| `flakes` | 0.5 | 0–1: how clearly single flakes stand out. They glitter in the sun and brighten one by one in the shade |
| `flake_size` | 0.0012 | Metres. Real flakes are smaller than a pixel, farther away they are gathered into larger ones |
| `flip` | darker | Colour at grazing angles. Without it metallic paint gets darker there and solid paint stays the same |
| `coat_rough` | 0.03 | Roughness of the clear coat: 0.03 = polished, 0.1 = tired, 0.4 = matte film |
| `peel` | 0.3 | 0–1: orange peel, the fine waves of sprayed paint. Visible in the reflection of straight edges |
| `coat` | 0.04 | Share of the light that the clear coat mirrors when you look straight at it, 0.04–0.09 in steps of 0.01. 0.04 is ordinary lacquer. 0.06–0.08 reads like a polished car on film, above all on white, whose bright base drowns the reflection |
| `sun_rough` | 0.1 | The spot of the sun on the clear coat is never narrower than on a surface with this roughness, however small `coat_rough` is. 0 gives polished paint a small hard spot, rounded to 0.1, 0.07, 0.05 or 0 |

`special = "paint"` is short for `paint = {}`. Without a layer `a` no texture is needed. With one, its colour multiplies `color` and its relief (`bump`) bends both coats; its roughness and metal are ignored.

One material serves for cars of every colour: `tint = [r, g, b, 1]` of the [entity](scene-format.md#entity-a-thing) multiplies `color` and `flip`. `vary`, `wear` and the contact with the ground are off for paint, unless the material names `contact`. Snow settles on it and rain makes it wet like everything else.

[Layers](#layers), [dirt](#dirt), scratches, snow and puddles cover paint gradually. Up to half, both coats shine through. From there to the whole, more and more of the surface is only what lies on top, and the metal of the base coat never lies bare. If a layer is to show bare metal, as a scratch does, it has to say so with `metal`. A layer with `set = ""` is metal unless it says `metal = 0`: a film of water or a sticker needs that.

The clear coat takes the reflection ray every pixel has anyway, the base coat takes the one for bounced light. Paint therefore costs no additional rays. In a view filled by one painted car, all materials together take 0.9 ms (1920×1080, Arc A750).

## Parts close above a surface

Badges, trim strips, number plates, lines along a door: parts of a model that lie a few millimetres above a larger surface. From a distance the engine draws both with fewer triangles, and then the larger surface may rise above the small part and swallow it. `sticker = true` in the material of the small part prevents that:

```toml
[badge]
sticker = true
a = { set = "", tint = [0.9, 0.9, 0.9, 1], rough = 0.2, metal = 1 }
```

- **It stays in front.** The part counts as nearer to the camera than it is, by 2 mm up close, by about one and a half pixels further away and by 10 cm at most. Its place in the picture, its size and its light stay the same.
- **It does not get lost.** A strip or a letter loses triangles far away like everything else, but goes only when it is smaller than a pixel. Loose letters are not taken for leaves.

Give the part a material of its own, because the key counts for everything that wears the material. If a thing swaps the material with [`paint`](scene-format.md#entity-a-thing), the other one needs the key as well. Leave out the faces on the inner side of a part: on a sheet thinner than 10 cm, those of a sticker on the other side could show through far away. In mirrors and other reflections only the second half holds, there a part can still sink in. `sticker` does not go together with `relief`, `glass` or `veil`.

The model is prepared again once when the key is added or removed. Models without it stay as they are. A part with the key is moved for each corner that is drawn. Models without it pay one comparison per corner.

## Mirrors that see far

Reflections end after 40, 60, 80 or 160 m, as the quality says (`low`, `medium`, `high`, `ultra`), because a longer ray costs more and most surfaces are too rough to show what lies further away. Behind that they show the sky, also where there is land. In a mirror you look into on purpose, such as the one inside a car, that is not enough. `mirror_reach` gives a material a ray of its own:

```toml
[inside_mirror]
mirror_reach = 1000                                           # metres
a = { set = "", tint = [0.8, 0.82, 0.84], rough = 0.02, metal = 1 }
```

- **It sees that far**, whatever the quality says.
- **It is as sharp as the picture.** The ray is as thin as a pixel, so the pictures of all materials keep their detail and get coarser only with distance. Its edges are smoothed over a few pictures that follow the mirrored thing, not the mirror, therefore it does not smear while you drive.
- **Land looks as it does outside of the mirror**: its three strongest grounds with their pictures, the uneven colour, painted meadows, woods and water far away.

It takes effect where `rough` is below 0.15. Smoother is better, 0 to 0.03 for a mirror. Everything rougher keeps the ordinary reflection. It does not go together with `glass`, `veil`, `groom` or `relief`.

What a mirror cannot show:

| What | Why |
|---|---|
| Blades of grass that a [land](land.md) sows | They are in no ray. The ground below them takes their colour instead |
| Plants and scattered things far away | A plant is in the rays until its radius is less than 1/250 of the distance: a tree with a radius of 3 m up to about 750 m, a bush of 0.5 m up to about 130 m. With `far` it ends there, and with `rt = false` it is never in them |
| The shader of a ground with `#pragma rays plain` | The mirror shows the pictures of the material without it |

A picture without such a material pays nothing: the ray has a program of its own, which runs only while a thing with the material is in the scene, and for its pixels only. Use the key for real mirrors, not for every piece of chrome. Cards without ray tracing ignore it.

## Check it

| Question | |
|---|---|
| Is every table right, does every texture exist? | `skald check` |
| How does it look from two metres and from twenty? | `skald look --at garden_wall --dist 2`, then `--dist 20` |
| Which value is best? | `skald variants material.old_brick.a.size 1,1.5,2 --at garden_wall` |
| Does the pattern repeat? | A picture along the wall, not in front of it. `skald look --at garden_wall --side left` |
| Does it flicker when the camera moves? | `skald calm`, see [Calm pictures](calm.md) |
| What do the materials of the scene cost? | `materials` in [`skald perf`](performance.md#reading-skald-perf) |
| How warm is it there, does it burn? | `skald eval "return world:find('barrel').burning"` |

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `Material 'x': texture set 'y' does not exist` or `… is missing. Available: …` | `textures/y_base.png` is neither in the game nor in `cache/art` | `skald material new y --like …`, or correct `set` |
| `Material 'x': layer 2 has 5 conditions in 'where', at most 4 are possible` | Conditions are limited to four per layer | Split it into two layers |
| `Material 'x': 9 layers, at most 8 are possible` | | Put what never shows together into another material |
| `Material 'x': layer 1: 'from' and 'to' of a condition must differ` | An edge without a ramp | 0.01 apart is enough |
| `Material 'x': layer 1: 'size' of a condition must be above 0` | | |
| `Material 'x': layer 1: 'far' is the distance in metres at which the layer ends. …` | A negative number | `far = 25`, or leave it out |
| A thing changes its colour while the camera moves away | A layer with [`far`](#layers-that-end-at-a-distance) covers much of it | Leave out `far` for that layer |
| `Material 'x': relief does not work together with grain. Remove one of the two` | | `depth` instead of `relief` |
| `Material 'x': paint does not go together with special = "…"`, `Material 'x': fabric goes together neither with paint nor with special = "…"` | Each of them replaces the whole surface | Two materials |
| `Material 'x': fabric.thread is in metres and must be between 0.0001 and 0.1, it is 1.5` | Millimetres were meant | `0.0015` |
| `Material 'x': paint.flake_size is in metres and must be between 0.0001 and 0.1, it is …` | The same | |
| `Material 'x': paint.coat is the share of light that the clear coat mirrors from the front. It must be between 0.04 and 0.09, it is …` | 0 to 1 was meant as an amount | 0.07 for a strong coat |
| `Material 'x': paint.sun_rough must be between 0 (as narrow as coat_rough) and 0.1, it is …` | It is a limit for the spot of the sun, not the roughness of the coat | `coat_rough` for a matte coat |
| `Material 'x': burns.after has to be above 0, it is 0` | | `after = 0.1` for something that goes up at once |
| `Material 'x': burns.effect` and the name of an effect | The effect is not in `effects/` and not in the library | `skald effect list fire` |
| `… already exists and holds other materials, choose another name` | `materials/<name>.toml` is there, but has no table of that name | Another name, or write the table yourself |
| `Material 'x': sticker keeps a thin part in front of the surface behind it. …` | `sticker` stands beside `relief`, `glass` or `veil` | A material of its own for the thin part |
| `Material 'x': cracks = 2 does not work, it goes from 0 (no tar over the cracks of a road) to 1 (black lines)` | It is a share, not a number of cracks | `cracks = 1` for all of it |
| A road has too many black lines, or should look new | They are tar over cracks | `cracks = 0.4` in the material with `special = "road"`, 0 for none. The seams between lanes and around patches stay |
| Dark spots of a model turn black in the evening, colour view shows nothing | Red of its vertex colours is [occlusion](architecture.md#skraw-source-mesh), and a low sun does not reach what lies deep | Set red to 1 there, darken with blue or with the colour of the material |
| A badge or a strip flickers or disappears further away | The surface behind it gets coarser and rises above it | [`sticker = true`](#parts-close-above-a-surface) in the material of the part |
| The stone is a mirror, or black like metal | A layer with `set = ""` has `metal = 1` by default | `metal = 0` |
| A layer does not appear | One condition is never true: they are multiplied. `edge` needs rounded edges, `picture` a `_mask.png`, colours need vertex colours, `wet` and `snow` weather | Remove one after the other until it shows |
| It appears where it should not | `from` and `to` are the wrong way round: at `from` it is absent | Exchange them |
| `ground` counts from the wrong height | Without `[env.contact]` it counts from the origin of the model | Add the empty table |
| The key `moss` or `wear` seems to belong to a layer | It stands below `[[x.layers]]`, so TOML puts it there | Keys of the material above the first `[[x.layers]]` |
| Nothing climbs up on a thing | The ground is not `special = "terrain"`, or the thing is one of the exceptions above | `contact = 1` in its material |
| Leaves glow against the sun, or do not | `sss` of the material with `cutout`: 0.1 to 0.2 for needles, 0.6 for leaves | [Light through leaves](#light-through-leaves) |
| Half of the blades of grass are nearly black in the sun | Their normals point up, and those seen from behind are turned into the ground | [`keep_normals = true`](#cards-whose-normals-point-up) |
| `Material 'x': keep_normals is for cards whose normals were made by hand, such as grass. …` | It stands without `cutout` or `two_sided`, or beside something that replaces the surface | Only on plain cards |
| `Material 'x': with shader_paints = true the shader paints the whole surface, so 'b' would never be seen. …` | [`shader_paints`](shaders.md#a-shader-that-paints-the-whole-surface) leaves the whole surface to the shader | Remove the key it names, or `shader_paints` |
| `wear` does nothing | Cloth, paint, `cutout`, `fur` and every `special` never wear | Layers |
| Bricks run upwards | The layer uses UVs that lie that way | Without `uv` the engine lays them level |
| A thing with `relief` stays flat at its edges | Its normals are hard there, and at such places the surface stays where it is | Smooth normals, or `depth` |
| Nothing burns | The model wears another material than the one with `burns`, or `paint` replaces it | `e:ignite()` works on any model: if that does, it is the material |
| A crate burns and the next one does not | Too far, something solid between them, or soaked by rain | `world:heat_at` at its place |

## What it costs, what it cannot do

- Layers are computed once for each pixel they cover. `skald perf` shows them in `materials`. The first material in a scene with layers, `fabric` or `paint` brings the larger shader, the next ones cost only their pixels. A layer that only shows close up ends with [`far`](#layers-that-end-at-a-distance).
- Textures cost memory once per set, however many materials use it. `--px 2048` has four times the pixels of 1024. Give that to what the camera comes close to, see [Memory](performance.md#memory).
- `relief` makes geometry near the camera and shows up in `geometry`. A floor seen from standing height rarely needs it, a kerb seen from the side does.
- Contact with the ground needs a ground of `special = "terrain"`. On a floor of planks nothing climbs up, and in reflections it is missing.
- Layers are shading. They do not change the outline, and reflections and bounced light see only `a` and `b`.
- Fire does not spread over grass, terrain or scattered things, and it does not eat holes into a thing: that needs [parts that break](physics.md#things-that-break).

## See also

- [Your first place](first-place.md) uses stock surfaces, `paint` and a painted door step by step
- [Models from stock](models.md) say which materials they ask for
- [Weather](weather.md) makes things wet and covers them with snow
- [Glass, veils and decals](transparency.md) for panes, ghosts and stains
- [Shaders](shaders.md) for a surface of your own
- [The keys of a material](scene-format.md#materials) and of [its layers](scene-format.md#layers)
