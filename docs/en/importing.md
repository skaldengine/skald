# Models from other programs

`skald import` turns a model, a figure or a recorded motion into files of your game. In the [editor](editor.md), drop the file into the window. Take it whenever a thing was made in another program or bought in a shop. This page says what arrives and as what. The options are listed under [`skald import`](cli.md#skald-import-file).

For crates, fences, trees and other everyday things you may not need a file at all: [Models in stock](models.md) and [free models from Poly Haven](free-assets.md).

```sh
skald import chair.glb
skald import hero.fbx --name knight
skald import village.glb --scene winter     # all of it as a scene
skald import downloads/furniture
skald import chair
```

## The first model

You need a game, for example from `skald new mygame --kind empty`, and a file with one thing that does not move, here `chair.glb`. Stand in the folder of the game and name the file, wherever it lies:

```sh
skald import ../downloads/chair.glb
```

The answer has one line for everything that was written. The names and numbers are those of your file:

```console
  Textures   textures/chair_wood_*.png  2048×2048
  Materials  chair_wood
  Model      models/chair.skraw  4210 triangles, 0.52 × 0.94 × 0.55 m (width, height, depth)
  Prefab     prefabs/chair.toml
  Prepared   has a box to collide with and gets its levels of detail from Skald.
Done, the files are in mygame. Add this to a scene:
[[object]]
name = "chair"
prefab = "chair"
pos = [0, 0, 0]
```

Read the size first. A chair of 94 m or of 9 mm has the wrong unit, and `--scale` puts that right. Then copy the last lines to the end of the scene and move the thing to where it belongs:

```toml
# scenes/start.toml
[[object]]
name = "chair"
prefab = "chair"
pos = [1.6, 0, 0.4]
rot = [0, 30, 0]        # degrees, turned a little
```

Look at it from the front and from the side:

```sh
skald dev --headless &                  # once, keep it running
skald look --at chair --side front
skald look --at chair --side left
```

A figure ends with other lines: `character = "…"` instead of `prefab`, because it moves by itself. [Your first character](first-character.md) goes on from there.

### Which option for what

| You have | Command |
|---|---|
| One thing | `skald import chair.glb` |
| One thing in the wrong size | `skald import chair.glb --scale 0.01` |
| One thing that lies on its side, or looks backwards | `--up z`, or `--turn 0` |
| Ten rocks in one file, side by side | `skald import rocks.glb --split`: ten models, each at its own origin |
| A whole village, built in Blender | `skald import village.glb --scene winter`: [a scene](#a-whole-scene) |
| A pack from a shop, hundreds of files | `skald import downloads/pack --name pack`: [a folder](#a-whole-folder) |
| A figure with its animations | `skald import hero.fbx`, see [Characters of your own](own-characters.md) |
| Only the animations of a file | `skald import run.fbx --motions --library hero`, see [Recorded motion](motion.md#import) |
| A figure that is only a statue | `skald import knight.glb --static` |
| A model you are still working on | `skald import chair.glb --watch`: [on every save](#on-every-save) |

## What it can read

| File | Content |
|---|---|
| `.glb`, `.gltf` | glTF 2.0: models, figures, materials, lamps, animations. The best choice if you have one |
| `.fbx` | The same from Mixamo, Maya, 3ds Max, Blender and shops, any version since FBX 6, see [FBX](#fbx) |
| `.usdz`, `.usd`, `.usdc`, `.usda` | The same from Blender, Maya, Houdini, Omniverse and scanning apps on a phone, see [USD](#usd) |
| `.obj` | Meshes and materials (`.mtl`), nothing that moves, see [OBJ](#obj) |
| `.vrm`, `.vrma` | Figures and motions as VRM. A figure brings its [expressions, blinking and swinging hair](own-characters.md#vrm-figures) |
| `.tscn` | A scene of [Godot](#from-a-godot-project) with everything it points to |
| `.unity`, `.prefab` | A scene or prefab of [Unity](#from-a-unity-project), the same way |
| `.bvh` | [Recorded motion](motion.md#import) |
| A folder | [Everything in it](#a-whole-folder) at once |

In Blender, an [add-on](#from-blender) does all of this on every save.

Compressed glTF files are fine: `EXT_meshopt_compression` (gltfpack) and `KHR_draco_mesh_compression` are unpacked. The game stores its meshes compressed in its own way, so nothing is gained by it either.

Pictures may be PNG, JPEG, WebP, TGA, BMP, KTX2 (with or without Basis Universal) or DDS (BC1 to BC5, BC7 and uncompressed), inside the model or next to it. They all become PNG in `textures/`. Pictures packed for the graphics card have already lost detail, so take PNG if you can choose. Pictures with light values (BC6H, EXR), cube maps and Photoshop files are refused, and the message says what to save instead.

`.blend`, `.max` and `.ma` files belong to their programs. Export a `.glb` there, and let [`--watch`](#on-every-save) bring it into the game.

Metres stay metres. glTF looks along +z and Skald along −z, so everything is turned by 180°. For a human or animal skeleton the engine sees from left and right, or from the head, which way it faces.

## Ready to be placed

An import does not only bring the triangles. A model that does not move also gets `prefabs/<name>.toml`, and that is what you place. Everything it writes has the form of your game: in one without `format = 2` in its `game.toml`, or in a scene that already has `[[entity]]`, you get [the older form](objects.md#beside-the-old-form).

```toml
[[object]]
prefab = "chair"
pos = [2, 0, 1]
```

| | |
|---|---|
| Collider | Skald looks at the model from six sides. If it is close to a box, a sphere or an upright cylinder, it gets that. Everything else collides with its own triangles, and so does every house, which has to stay hollow. Of a tree only the trunk is hard, grass and bushes are not. For something that is thrown around, change `shape` to `"hull"` and add `body = { mass = 5 }`, see [colliders](scene-format.md#entity-a-thing) |
| Bodies in the file | Objects named `UCX_…`, `UBX_…`, `USP_…`, `UCP_…`, `…_collision`, `…_collider` or `…-colonly` are not drawn. They become `models/<name>_solid.skraw`, and the prefab collides with that. `…-col` is drawn and collides |
| Levels of detail | Skald makes them itself for every model. Objects named `…_LOD1` and further are left out if the file has a finer one, so are those of `MSFT_lod` |
| Emission, leaves | The prefab has `glow = 1` and `wind = true` |
| Lamps | They stand in the prefab, each as an object with a `light` |
| Size | A human who would be 180 m tall was made in centimetres, one of 70 m in inches, and is scaled. An OBJ file knows no unit: what would be larger than 50 m counts as centimetres. `--scale 1` keeps the size of the file |
| Orientation | A human who lies along z is stood up. For other things say `--up z` if they arrive on their side |
| Origin | It stays where the file has it, and the lines to copy say how high the model has to stand. With `--split` it is the middle of the foot of each object |

The line *Prepared* says what was done. The prefab follows the file: when you import a changed model again, its collider and lamps change with it. As soon as you change something in the prefab, it is yours and stays as it is. Delete it if you want a new one.

## A whole scene

A level built in Blender, Maya or 3ds Max arrives as it stands there:

```sh
skald import village.glb --scene winter
skald play --scene winter
```

| In the file | In the game |
|---|---|
| Things | A model for each different one, placed where it stands. What is there more than once shares one model and stands in the rows of a [`[[place]]`](scene-format.md#place-many-things-one-line-each), whether the program wrote copies, instances or the same mesh several times. Single things are an `[[object]]` with the name of the file in front: `village_well` |
| Size and orientation | A model has the size of the first thing that uses it and stands upright, even if its mesh lies on its side in the file |
| Mirrored and sheared things | Models of their own, because a scene can turn and stretch things but not mirror them |
| Colliders | As for [single models](#ready-to-be-placed). A thing with a body in the file, `UCX_Well_01` for `Well`, collides with that one |
| Lamps | An `[[object]]` with a `light` each, at its place |
| Sun | `sun_angle`, `sun_height` and `sun_color` in `[env]`. Its strength is that of a clear day, since programs disagree about the unit |
| Cameras | The first is the `[camera]` of the scene. Each of them also marks a place, an object with the tag `camera` and its field of view in a comment, for [cutscenes](cutscenes.md) and scripts. Cameras without perspective are left out |
| Humans and animals with a skeleton | [Characters](own-characters.md) as without `--scene`, each at its place and looking where it looks in the file. What hangs on a bone comes with them. Copies of a figure share one character. Humans bring their motions: with a walk or a run they stand and go by themselves, otherwise they play the first one. Animals [play their own](beasts.md#an-animal-from-an-asset-pack) as well. At most 64 different figures |
| Other things with a skeleton | Stand still in their pose |
| Animations of things, lamps and cameras | Play in the game, see [Things that move](#things-that-move). `--no-motions` leaves them out |

Two files come out of it. `scenes/winter.toml` has the light and the view and is yours from the start. If the scene exists already, it stays as it is, so several files can be brought into one scene. `scenes/winter/village.toml` has the things. Every import writes it again, until you or the editor change something in it. From then on it is left alone, and only the models follow the file. To build on it without losing that, put your own things into another file of the [same folder](scene-format.md#a-scene-in-several-files).

The ground is one of the things (`height = "none"`), and only what has a collider carries. At most 200 000 things and 5000 different models fit into one import.

### Things that move

What an animation of the file moves without a skeleton moves in the game too: wheels, lifts, doors with their handles, lamps on a chain. Every such thing is an object of its own with the component [`clip`](building-blocks.md#clip). How it moves is in `clips/<name>.toml`.

- An animation that ends as it began runs round and round, also if only its last picture is missing.
- One that ends somewhere else runs once, as soon as the scene begins.
- If the thing or the animation is called `door`, `gate`, `open`, `lid` or the like, it waits, and the player opens and closes it (`use = "Open"`). What hangs on it goes along. Change that in the scene: `near = 2.5` opens by itself, `needs = ["lever"]` with a switch.
- If several animations move the same thing, the first that runs round plays. The others are there for a script: `parts.of(e, "clip"):play("name")`.
- A camera that moves becomes a flight in [`cutscenes/`](cutscenes.md#flights-through-many-points). If the import writes the script of the scene, the flight plays when the scene begins. Otherwise the import says how to play it.

Things can change their size only evenly while they move. Shapes, colours and the strength of lamps do not change along. The sun stands still.

### From a Godot project

A `.tscn` file is text, so the import reads it without Godot. Leave it where it is, in its project, since the models, pictures and other scenes it names are looked up there:

```sh
skald import ~/godot/mygame/levels/town.tscn --scene town --turn 0
```

`--turn 0` keeps the coordinates of Godot, where forward is −z as well. Without `--scene` the file becomes one model, which is right for a small scene such as a crate or a lamp post. Godot 3 and 4 both work.

| In Godot | In the game |
|---|---|
| Scenes inside scenes, inherited scenes, changed values inside them | Put together as Godot does it |
| `.glb`, `.gltf`, `.fbx`, `.obj` | Read from the project, with their animations |
| Box, sphere, cylinder, capsule, plane, quad, prism, torus, also as CSG | Models of the same size. CSG shapes that cut something out are left out |
| MultiMesh | One model in many places |
| `StandardMaterial3D`, `ORMMaterial3D` | [Materials](#materials): colour, roughness, metal, occlusion, normal, emission, transparency, how often the pictures repeat |
| Lamps, sun, cameras | As in any [scene](#a-whole-scene). A `light_energy` of 1 becomes 80 candela |
| `CollisionShape3D` under a body | What belongs to the body collides with this shape. Shapes of areas and of characters are left out, so are convex ones: there the thing gets a collider of its own |

Scripts, shaders, sounds, particles, `AnimationPlayer`, `GridMap`, user interface and `WorldEnvironment` do not come along, nor do meshes that Godot has saved in its own files (`.res`, `.mesh`). The import lists what it left out and says what to use instead.

### From a Unity project

`.unity`, `.prefab` and `.mat` files are text if the project says so: *Edit > Project Settings > Editor > Asset Serialization: Force Text*, which is what new projects have. The import then reads them without Unity. Leave the file in its project, with the `.meta` files, since Unity writes down only a number for each thing and the `.meta` files say which file that is:

```sh
skald import ~/unity/mygame/Assets/Levels/Town.unity --scene town
```

A prefab without `--scene` becomes one model.

| In Unity | In the game |
|---|---|
| Prefabs, prefabs inside prefabs, variants, everything a scene changes in them | Put together as Unity does it. What is switched off stays invisible |
| Models (`.fbx`, `.obj`, `.glb`, `.gltf`) | Read from the project, with their animations |
| Cube, sphere, capsule, cylinder, plane, quad | Models of the same size |
| Materials with the shaders Standard, URP Lit, HDRP Lit | [Materials](#materials): colour, smoothness as roughness, metal, occlusion, normal, emission, transparency, tiling. Those of other shaders may arrive wrong, the import names them |
| Lamps, sun, cameras | As in any [scene](#a-whole-scene). An intensity of 1 becomes 80 candela, HDRP says it in candela itself |
| Box, sphere and capsule colliders | The thing collides with this shape. Triggers and the capsule of a `CharacterController` are left out. What has another collider or none gets one of its own |
| LOD groups | The finest version, Skald makes the others |

Unity counts x the other way round: a place `(3, 0, 5)` there is `[3, 0, -5]` here.

Scripts, Animator Controllers, animations made in Unity, particles, terrains, sounds, user interface and lamps with an area do not come along, nor do meshes that Unity has saved itself (`.asset`, ProBuilder) and figures that were unpacked. The import lists what it left out and says what to use instead.

## What becomes of it

| In the file | In the game |
|---|---|
| Meshes | One model, `models/<name>.skraw`, or one per object with `--split` |
| Copies of an object (`EXT_mesh_gpu_instancing`) | Part of the model. With `--split` the object comes once, place it with [`[[place]]`](scene-format.md#place-many-things-one-line-each). With `--scene` that is done already |
| Several scenes | One of them: the one the file opens with, or `--file-scene NAME`. The others are listed |
| Human skeleton | A [character](own-characters.md) that walks at once. Bones for hair, ribbons and pouches [swing](own-characters.md#hair-pouches-and-tails) |
| Four or more feet, or two and a tail | An [animal](beasts.md). If human and animal are mixed up, say `--beast` or `--human` |
| Any other skeleton | A [bone chain](scene-format.md#free-body-creatures) |
| Morph targets | Shapes of a [face](faces.md#the-model), with their names. A thing without a skeleton gets a character file too, and `e:face{ name = 0.5 }` moves its shapes |
| Animations of a figure | One motion each in [`motions/<name>.skmo`](motion.md), and with a walk or a run [a graph](motion.md#what-it-sets-up) that uses them. Those of an [animal](beasts.md#an-animal-from-an-asset-pack) become clips. Names such as `mixamo.com` or `Take 001` say nothing, the file name takes their place |
| Animations of objects without a skeleton | Left out, except with [`--scene`](#things-that-move) |
| Lamps | [Lamps](lights.md) in `prefabs/<name>.toml`, next to the model. A sun is left out, the scene has its own, unless you import the [whole scene](#a-whole-scene) |
| Vertex colours | Grey ones become occlusion. Coloured ones become up to 16 materials with a tint each. With `--masks` they count as [Skald masks](architecture.md#skraw-source-mesh) |
| Cameras | Left out, except with [`--scene`](#a-whole-scene) |
| Points and lines | Left out |

The import names everything it leaves out.

## FBX

An FBX file says which unit and which axes it uses. The import follows it: everything arrives in metres, y up, facing the same way as a glTF file. If a model still comes out a hundred times too large, the file states the wrong unit, and `--scale 0.01` puts it right.

| In the file | What happens |
|---|---|
| Polygons with more than three corners | Cut into triangles |
| Mirrored and stretched objects, pivots, offsets | Counted into the mesh and the skeleton |
| Up to eight weights per corner | The pose is computed with all of them, the game keeps the strongest four |
| Blend shapes | Shapes, called as the slider is called. Steps in between are left out |
| Animation layers | Mixed, as they are when the file is played |
| Several takes | One motion each. Empty takes, which some programs add, are skipped |
| LOD groups | The finest version. Skald makes its own coarser ones |
| Hidden objects | Left out |
| NURBS, subdivision, movements from a cache file | Left out, or taken as the coarse mesh |

Pictures inside the file are used. Others are looked for where the file says, as long as that is below its folder, then by name next to the file and in `textures/`, `<file>.fbm/`, `../` and `../textures/`, also with another ending. A picture that is missing is named, and the material comes without it. Full paths such as `C:\work\wood.png` point to somebody else's computer, only their last part counts.

Most FBX files know nothing of metalness and roughness. Shininess becomes roughness, metal stays 0 unless the file says otherwise, and transparency is worked out from colour and factor. Materials of Blender, of 3ds Max (Physical, PBR) and of Arnold carry the real values, and those are taken. A bump picture becomes a normal map. Look at the materials after an import from an old file, and set `metal` and `rough` in `materials.toml` where they are wrong.

FBX does not say how bright a lamp is in a unit anybody shares. Lamps from Blender arrive as in Blender, others need a look at `power` in the prefab.

For **Mixamo**, download the figure once with skin and the other animations without. `skald import hero.fbx` makes the character, `skald import walk.fbx --library hero` adds each further motion.

## USD

USD comes as text (`.usda`), binary (`.usdc`), either of them (`.usd`) and as an archive with its pictures (`.usdz`). All of them are read, without any other program. The file says its unit and which axis is up, and the import follows it. If it does not say the unit, USD means centimetres. The import tells you, and `--scale 100` makes metres of them.

| In the file | What happens |
|---|---|
| References, payloads, layers, inherits | Put together into one scene, as long as the files lie next to the first one or below it |
| Variants | The chosen one. Choose another in the program the file is from |
| Polygons, holes, `GeomSubset` | Cut into triangles, one part per material |
| `PointInstancer` | Every copy stands where it belongs. Best imported with `--scene` |
| `Cube`, `Sphere`, `Cylinder`, `Cone`, `Capsule`, `Plane` | Meshes of this size |
| `UsdPreviewSurface` | Colour, roughness, metalness, normals, occlusion, opacity, emission, clear coat, with the place of the picture on the surface |
| MaterialX, MDL and other materials | Left out. Most programs write a preview surface as well, which is taken. If there is none, the material arrives grey |
| Skeletons, weights, blend shapes | A figure with bones and shapes, as from any other file |
| Movements of bones and objects | One motion, a USD file has only one timeline. Movements of shapes are left out |
| Lamps and cameras | As with other files. The sky (`DomeLight`) is left out |
| Curves, points, volumes, subdivision | Left out, or taken as the coarse mesh |
| Invisible things, `guide` and `proxy` | Left out |

Pictures are looked for as with [FBX](#fbx). Of a picture in tiles (`<UDIM>`) only the first tile is taken. How bright a lamp is differs from program to program: lamps from Blender arrive as in Blender, others need a look at `power` in the prefab.

## OBJ

The materials come from the `.mtl` file the model names, or from one with the same name as the model. If it is missing, everything arrives in grey and the import says so. Roughness, metalness, clear coat, sheen, opacity, emission and bump pictures of newer files (`Pr`, `Pm`, `Pc`, `Ps`, `d`, `Ke`, `map_Bump`, `norm`) are taken. Colours behind the vertices (`v x y z r g b`) are vertex colours.

OBJ knows no unit and no axes. The import assumes metres, or centimetres if the model would be larger than 50 m, and y up. If that is wrong, use `--scale` and `--up z`, and `--turn` for a model that looks the wrong way. Every `o` and `g` is an object of its own, so `--split` works.

## A whole folder

`skald import FOLDER` takes every model and every motion in the folder and the folders below it.

- Each file becomes a model with the name of the file. If two are called the same, the one further up keeps the name and the other gets its folder in front: `b_chair`. A name that something from another folder has already is not taken from it. When you import the folder again, every file keeps the name it has. `--name pack` puts `pack_` in front of all.
- If the same thing lies there in several formats, the best one is taken: `.glb`, `.gltf`, `.vrm`, `.fbx`, `.usdz`, `.usd`, `.usdc`, `.usda`, `.obj`, in this order. A USD scene of many files is imported by its main file, not as a folder: every part would become a model of its own.
- Files that only contain animations go into one library, named after the folder or with `--library`. A library belongs to one skeleton, so the motions of another animal get one of their own, such as `pack_wolf`, and the import says so. To give an animal its clips, import its files with `--library` and the name of its character. With `--motions` no file brings its model, only its motions, and files without any are skipped.
- All other options apply to every file. With `--split` each object of each file is a model.
- Scenes of Godot and Unity in the folder are only mentioned. Import each [by itself](#from-a-godot-project), it brings its models along.
- A damaged file does not stop the others. At the end the import says how many arrived, which failed and why, and which files only their own program can read (`.blend`, `.max` and others). If any failed, it exits with 1.

## Importing again

Changed the model? Import it again, with the same command or by its name: `skald import chair` repeats the import from the same file with the same options. Options you add count too: `skald import chair --scale 2` changes the size and keeps the rest.

| | |
|---|---|
| Models, motions, pictures in `textures/` | Replaced by what the file has now |
| Materials | Only what changed in the file changes in `materials.toml`. A value you have set yourself stays, together with your comments and the keys you added. The import names what it kept |
| `prefabs/` | Written again as long as nobody has changed them |
| `characters/`, `anims/` | Stay as they are. Delete a file to get a new one |
| With `--scene`: the things in `scenes/<scene>/`, `clips/`, `cutscenes/` | Written again as long as nobody has changed them. The light in `scenes/<scene>.toml` and the script stay |

Only the file a model came from replaces it. If another file would get the same name, the import stops before it writes that model and says whose it is: a second `chair.glb` from another folder, or a `chair_leg.glb` when `skald import chair.glb --split` has made a `chair_leg` already. Give it a name of its own with `--name`, or let it take the place with `--replace`. The same model in another format next to the old file counts as the same, and so does a file that has moved and is no longer where it was.

To forget your changes to a material, delete its section and import again. Sections the import did not write stay untouched, so do materials from games made before Skald remembered its imports.

Where everything came from is written in `imports.toml` in the folder of the game. Keep it in your version control, it is not part of the finished game. Do not edit pictures in `textures/` that come from a model. Give your own version another name and put that into the material.

## On every save

```sh
skald import chair.glb --watch     # this file, a folder works as well
skald import --watch               # everything that is in imports.toml
```

The command stays, and what you save is imported again with the options of the last time. A running `skald dev` or `skald edit` shows the new model at once: the form, its materials, its pictures and the collider of its prefab. In a folder, files that are added come along too. If a file is damaged or only half written, the message says so, and the next save tries again. Ctrl+C ends it.

For a `.gltf` its `.bin` is watched too, for an `.obj` its `.mtl`. Pictures next to the model are not: save the model after you have painted. Without a file name, sources on another drive and motions without a model are left out, name those.

### From Blender

`skald blender` writes an add-on for Blender 4.2 and later. Drag `skald-blender.zip` into the window of Blender, press N in the 3D view and open the tab *Skald*. *Bring into the game* does it once, *On every save* whenever you press Ctrl+S. Blender goes on working meanwhile, and the panel says what the import had to remark.

| In the panel | |
|---|---|
| Game | The folder with `game.toml`. If the `.blend` file lies anywhere in the game, for example in `art/`, it is found by itself |
| Bring: one model | Everything visible becomes one model, the world origin of Blender is its origin |
| Each collection | Every collection at the top becomes a model with its name. Good for a kit of walls and floors in one file |
| Each object | As `--split`: every object is a model that stands on its own origin |
| A scene | As `--scene`: everything at its place, with lamps, sun, cameras and [what moves](#things-that-move) |
| Options | Anything else [`skald import`](cli.md#skald-import-file) knows, such as `--calm` |

The add-on exports a `.glb` into `art/blender/` of the game and calls `skald import` with it. The folder `art` is not part of the finished game. Keep the files in your version control, then everybody can import again without Blender.

- Forward is −y in Blender, as for its own figures. It becomes −z in the game.
- Modifiers are applied, except on files with shape keys, where Blender cannot do that. The panel says when it matters.
- Hidden objects stay at home. Name a simple body `UCX_…` if the thing should [collide](#ready-to-be-placed) with it, and leave it visible.
- Only materials that glTF knows arrive: the *Principled BSDF* with values or pictures. Bake what comes out of other nodes.
- With the add-on you do not need `--watch` for the same files.

## Damaged and very large files

A file from the internet cannot be trusted, so every length, number and reference in it is checked before it is used. A damaged file ends with one sentence that says what is wrong. The limits are far above what a game needs:

| | At most |
|---|---|
| A file, or all data of a model unpacked | 4 GB |
| Objects in a file, below each other | 200 000, 1000 |
| Triangles of one model | 20 million |
| Objects with `--split`, different ones with `--scene` | 5000 |
| Bones, shapes of a mesh | 256, 1024 |
| Edge of a picture | 16384 pixels, stored with 4096 |
| Distance from the origin | 1000 km. Beyond it the unit is wrong, use `--scale` |
| Length of a motion | One hour |

Paths in a file are not trusted either. Pictures, buffers and `.mtl` files are only read below the folder of the model. If a path leads elsewhere, like `../../wood.png` or `C:\work\wood.png`, only its last part counts, and a file of this name next to the model is taken. The one exception is pictures of [FBX](#fbx), [USD](#usd) and OBJ files, which are also looked for by name one folder up. Scenes of Godot and Unity read nothing outside their project. A model with a picture that is missing or damaged arrives without it, and the import says which one it is. With `--scene` and `--split` the same goes for a single object that cannot be read.

## Materials

Each material becomes a section in `materials.toml` and, if it has pictures, a set in `textures/`. If your game already uses the name for something that did not come from this file, the new material gets a number, such as `wood_2`, and yours stays as it is.

The names are those of glTF. Values from FBX, USD and OBJ files take the same way.

| glTF | Skald |
|---|---|
| Colour, normal, roughness, metalness, occlusion | Layer `a` |
| Emission | `emissive`. It shows on objects with `glow = 1`, the prefab has that |
| `doubleSided` | `two_sided` |
| `alphaMode: MASK` | `cutout`, with the edge where the file has it. If no part of the picture is transparent, an ordinary surface |
| `alphaMode: BLEND`, the picture is either there or not | `cutout`: leaves and hair are often exported like this |
| `alphaMode: BLEND`, evenly transparent and smooth | [`glass`](transparency.md#glass) as a thin pane |
| `alphaMode: BLEND`, everything else | [`veil`](transparency.md#veil) with the average opacity |
| `KHR_materials_transmission`, `volume`, `ior`, `dispersion` | `glass`: a body if the file gives it a thickness, otherwise a pane |
| `KHR_materials_clearcoat` | [`paint`](materials.md#car-paint) without flakes |
| `KHR_materials_sheen` | `cloth` |
| `KHR_materials_emissive_strength`, `pbrSpecularGlossiness` | Counted in |
| `KHR_materials_unlit` | Matt, and lit like everything else |
| `KHR_texture_transform` | Counted in. If the pictures of a material repeat at different rates, the finer one is drawn into the coarser one. Turned and mirrored normal maps keep their direction |
| Occlusion on UVs of its own, as from a light map | Kept at the corners of the mesh: the large shadows stay, the fine ones go. More corners keep more |
| Any other picture on other UVs than the colour | Left out |
| Iridescence, anisotropy and other extensions | Ignored |

Cut-out parts that are not metal count as leaves: light shines through them, and a model without a skeleton sways in the wind if its object has `wind = true`, as the prefab has. For a paper sign or a lace curtain turn that off with `--calm`.

A `glass` body needs a closed mesh. If a bottle looks wrong, see [Which kind for what](transparency.md#which-kind-for-what).

## How to check it

| Question | Command |
|---|---|
| Does it look right? | `skald look --at chair --side front`, also with `left`, `back` and `top` |
| Is it at the right place? | `skald inspect` finds what [floats or overlaps](seeing.md#skald-inspect) |
| Does it collide where it should? | `skald eval "world.show_physics = true"`, then `skald look --at chair`. Fixed colliders are blue |
| Do the materials arrive? | `skald look --at chair --debug 1` shows only the colour, `--debug 2` the normals, `--debug 3` roughness and metal |
| Does everything still load? | `skald check`, without a graphics card |

`imports.toml` in the game remembers for every import the file, the options and the models it made. Keep it in your version control, `skald import chair` and `--watch` live on it.

## When something is wrong

An import that fails says why in one sentence and exits with 1. A line that begins with `Note:` is no failure: the model has arrived, and something about it was left out or put right.

| Message | Why | What to do |
|---|---|---|
| `Which file? For example: skald import chair.glb` | There is no file on the command line | Name one. Only `--watch` works without |
| `Game '…' does not exist. Create it with: skald new …` | You do not stand in the folder of a game | Go there, or `skald --game mygame import …` |
| `There is no file 'chair' and nothing was imported under this name. Known: …` | Without an ending `chair` is the name of an earlier import | Add the ending, or take one of the names |
| `'chair' came from …, which is not there any more. Name its new place: skald import FILE --name chair` | The source has moved | As it says. The options of the last time are lost with this, add them |
| `'chair' is already there and came from another file, …` | Two sources with the same name | `--name` for a name of its own, or `--replace` |
| `'…' cannot be used as a name. Choose one with --name (a–z, digits, _ and -)` | The file name has no letters a game file may have | `--name` |
| `.blend files cannot be read. Export the model as .glb from the program it was made in.` | The format belongs to its program. The same goes for every other foreign ending | Export `.glb`, or use the [add-on](#from-blender) for Blender |
| `… is only a placeholder. Fetch the file itself with: git lfs pull` | The repository keeps large files elsewhere | `git lfs pull` |
| `the FBX file cannot be read. Export it again as binary FBX 2014 or newer` | An old or damaged FBX | Export again |
| `… is a web address. Save the file next to the model` | The glTF points to a buffer on the web | Download it, or export as `.glb`, which has everything inside |
| `it contains no triangles`, `None of its objects can be read: …` | Only curves, points, lamps or empty objects | Convert curves to meshes before you export |
| `a point lies at …, more than 1000 km away. If the unit is wrong, import with --scale` | A wrong unit, or a damaged file | `--scale` |
| `… bones are too many, the limit is 256. --static imports the model without its skeleton` | Often the bones of a control rig are in the file as well | Export only the bones that deform |
| `The materials of the game have an error, fix that first` | `materials.toml` cannot be read, so nothing can be added | `skald check` says where |
| `reading it broke off, the file is probably damaged` | | Export or download it again |
| `Waiting for another import to end …` | Two imports at once, for example from Blender and from here | Nothing, it goes on by itself |

These notes ask for a look at the result:

| Note | What to do |
|---|---|
| `The model is 0.004 m large. If the unit is wrong, import again with --scale` | Anything below 2 cm or above 200 m gets it |
| `If it lies on its side, z is up in the file: import again with --up z` | Look at it from the side, then decide |
| `Material 'wood' is already in materials.toml and stays as it is. …` | The section is yours. Delete it and import again for a new one |
| `Material 'wood' keeps your own rough, the file has something else now` | Nothing, if you changed that value on purpose |
| `The picture 'wood.png' is missing. Put it next to the model and import again` | As it says |
| `The animations move objects without a skeleton and are left out. With --scene NAME they come along` | [Import it as a scene](#things-that-move), or move the thing with a script |
| `Scene 'A' was taken. Choose another one with --file-scene: B, C` | `--file-scene B` if it was the wrong one |
| ``It only glows if it has `glow = 1` in the scene`` | Add the key to the `[[object]]`. A prefab has it already |

What the import cannot know shows in the picture:

| What you see | Why | What to do |
|---|---|---|
| The model looks away from you | The file does not look along +z | `--turn 0`, or another angle in degrees |
| Parts are invisible from one side | Faces point the wrong way, or it is a single sheet | Recalculate the normals in the program it came from, or `two_sided = true` in its section of `materials.toml` |
| It is grey | The material has nodes that glTF does not know | Bake them into pictures, see [From Blender](#from-blender) |
| The hero cannot go through the door | The collider is a box around everything | Delete `size` and `offset` in the prefab and write `shape = "mesh"` |
| The hero floats above a flat thing | The box is larger than what one sees | The same, or your own object `UCX_…` in the file |
| A sign sways in the wind | Its cut-out parts count as leaves | `--calm` |
| A plant with modelled leaves or needles gets bare from afar | Leaves only count as such if they are loose parts: more than 200 in one material, none of them with more than 60 triangles. Leaves that share a corner are one part, and everything else is simplified like a wall | Take them apart in the program they were made in, and give the trunk a material of its own |

## What it costs

A finished game contains nothing of the import: it loads the model, the pictures and the materials like any others. What a model costs in the picture follows from its triangles and the number of its materials, and the [levels of detail](performance.md#what-the-engine-does-by-itself) take care of the distance. Memory goes to the pictures first. They are stored with at most 4096 pixels along an edge. For a small thing half or a quarter of that is enough, so shrink the pictures before you import a pack of hundreds.

## See also

- [Models in stock](models.md): everyday things without a file
- [Your first place](first-place.md): a room built from models, step by step
- [Characters of your own](own-characters.md) and [Animals](beasts.md): skeletons, faces, hair
- [Recorded motion](motion.md#import): cutting, looping and naming motions
- [Materials](materials.md): what to change afterwards
- [`skald import`](cli.md#skald-import-file) and [`skald blender`](cli.md#skald-blender): all options
