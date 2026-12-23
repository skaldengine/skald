# Models from other programs

`skald import` turns a model, a figure or a recorded motion into files of your game. This page says what arrives and as what. The options are listed under [`skald import`](cli.md#skald-import-file).

```sh
skald import chair.glb
skald import hero.glb --name knight
skald import village.glb --scene winter
```

## What it can read

| File | Content |
|---|---|
| `.glb`, `.gltf` | glTF 2.0: models, figures, materials, lamps, animations |
| `.vrm`, `.vrma` | Figures and motions as VRM, which say themselves which bone is which |
| `.bvh` | [Recorded motion](motion.md#import) |
| A folder | All motions in it, in one library |

Compressed glTF files are fine: `EXT_meshopt_compression` (gltfpack) and `KHR_draco_mesh_compression` are unpacked. The game stores its meshes compressed in its own way, so nothing is gained by it either.

Pictures may be PNG, JPEG, WebP, TGA, BMP, KTX2 (with or without Basis Universal) or DDS (BC1 to BC5, BC7 and uncompressed), inside the model or next to it. They all become PNG in `textures/`. Pictures packed for the graphics card have already lost detail, so take PNG if you can choose. Pictures with light values (BC6H, EXR), cube maps and Photoshop files are refused, and the message says what to save instead.

Metres stay metres. glTF looks along +z and Skald along −z, so everything is turned by 180°. For a human or animal skeleton the engine sees from left and right, or from the head, which way it faces.

## What becomes of it

| In the file | In the game |
|---|---|
| Meshes | One model, `models/<name>.skraw`, or one per object with `--split` |
| Copies of an object (`EXT_mesh_gpu_instancing`) | Part of the model. With `--split` the object comes once, place it with [`[[place]]`](scene-format.md#place-many-things-one-line-each) |
| Several scenes | One of them: the one the file opens with, or `--scene NAME`. The others are listed |
| Human skeleton | A [character](own-characters.md) that walks at once. Bones for hair, ribbons and pouches [swing](own-characters.md#hair-pouches-and-tails) |
| Four or more feet, or two and a tail | An [animal](beasts.md) |
| Any other skeleton | A [bone chain](scene-format.md#free-body-creatures) |
| Morph targets | Shapes of a [face](faces.md#the-model), with their names. A thing without a skeleton gets a character file too, and `e:face{ name = 0.5 }` moves its shapes |
| Animations of a figure | One motion each in [`motions/<name>.skmo`](motion.md), and with a walk or a run [a graph](motion.md#what-it-sets-up) that uses them. Names such as `mixamo.com` or `Take 001` say nothing, the file name takes their place |
| Animations of objects without a skeleton | Left out. A script moves things |
| Lamps | `prefabs/<name>.toml`: the model and its [lamps](lights.md). A sun is left out, the scene has its own |
| Vertex colours | Grey ones become occlusion. Coloured ones become up to 16 materials with a tint each. With `--masks` they count as [Skald masks](architecture.md#skraw-source-mesh) |
| Cameras, points and lines | Left out |

The import names everything it leaves out.

## Materials

Each material becomes a section in `materials.toml` and, if it has pictures, a set in `textures/`.

| glTF | Skald |
|---|---|
| Colour, normal, roughness, metalness, occlusion | Layer `a` |
| Emission | `emissive`. The entity needs `glow = 1` |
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
| `KHR_texture_transform` | Counted in. If the pictures of a material repeat at different rates, the finer one is drawn into the coarser one |
| A picture on other UVs than the colour | Left out |
| Iridescence, anisotropy and other extensions | Ignored |

Cut-out parts that are not metal count as leaves: light shines through them, and a model without a skeleton sways in the wind. For a paper sign or a lace curtain turn that off with `--calm`.

A `glass` body needs a closed mesh. If a bottle looks wrong, see [Which kind for what](transparency.md#which-kind-for-what).
