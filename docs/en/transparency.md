# Glass, veils and decals

Three keys of a [material](scene-format.md#materials) change what a surface is:

| Key | For | How light passes |
|---|---|---|
| `glass` | Windows, bottles and what is in them, lenses, ice, crystals, cut stones, amber, jade | It is bent, coloured by the way through the material, reflected inside |
| `veil` | Ghosts, energy shields, smoke, thin cloth, heat haze | Straight. The veil lies over what is behind it or adds light |
| `decal` | Blood, moss, cracks, soot, puddles, runes | Not at all. The material is laid onto whatever is there |

```toml
[bottle_green]
glass = { color = [0.10, 0.34, 0.12], depth = 0.006, dirt = 0.4 }

[wine]
glass = { color = [0.45, 0.012, 0.018], depth = 0.02, ior = 1.34 }

[church_window]
a = { set = "window_saints", uv = true }
glass = { thin = 0.005, haze = 0.16 }

[shield]
veil = { rim = 0.75, add = true, edge = 1.6, pattern = "cells", scale = 0.4 }
emissive = [0.35, 1.5, 3.2]

[blood]
a = { set = "blood_drops" }
decal = { cells = [2, 2], ragged = 0.3 }
```

Transparent things are not drawn, rays find them. That has consequences worth knowing:

- Any number of layers behind each other appears in the right order: a bottle with wine behind a window, seen in a mirror.
- Sunlight and lamps pass through and take on the colour. A church window throws its picture onto the floor, and the fog behind it shows coloured shafts. Up to 16 solid bodies near the camera also bundle light into bright patterns (caustics).
- A scene without them pays nothing. With them, the cost follows the pixels they cover and the layers behind each other, see [Cost](#cost).

A mesh may mix both: a bottle with a cork uses `glass` for one material and an ordinary one for the other. `paint` exchanges materials as always, so one bottle model serves for every colour.

## `glass`

| Key | Default | Meaning |
|---|---|---|
| `color` | `[1, 1, 1]` | What is left of white light after `depth` metres, linear |
| `depth` | 0.1 | See above. Thick parts become darker and more saturated by themselves |
| `ior` | 1.5 | Refractive index, 1 to 4: ice 1.31, water 1.33, glass 1.5, quartz 1.55, ruby 1.76, diamond 2.4 |
| `thin` | 0 | Thickness of a pane in metres. The mesh is then a single sheet, and nothing behind it is shifted. 0 = the mesh is a closed body |
| `rough` | 0 | 0 = clear, 0.3 = frosted, 0.6 = milk glass |
| `dispersion` | 0 | Splits white light into colours: 0.02 for lead crystal, 0.05 for diamond |
| `haze` | 0 | Share of light that is scattered after `depth` metres. High values make jade, amber, milk and glowing potions |
| `haze_color` | `[1, 1, 1]` | Colour of the scattered light |
| `dirt` | 0 | Dust and fingerprints, 0 to 1 |
| `scratches` | 0 | Fine scratches, visible close up |
| `flaws` | 0 | Cracks and bubbles inside, 0 to 1 |
| `flaw_size` | 0.2 | Size of the cracks in metres |
| `wavy` | 0 | Unevenness of the surface: old window glass 0.05, melted ice 0.15 |
| `wave_size` | 0.3 | Size of the waves in metres |
| `bounces` | 8 | How many surfaces a look follows at most, 1 to 16. Cut stones need 10 to 12 |

Without a layer `a` the surface is smooth and needs no texture. With one, its colour multiplies the colour of the light, its normal map bends it, and where it is metal the glass is closed. That is how the lead of a church window works. `emissive` makes the glass glow: panes and veils on their surface, bodies from inside, more where they are thick.

**Bodies** need closed meshes with outward normals. **Liquids** are bodies of their own, slightly larger than the hollow they fill, so that they reach into the wall of the vessel: where two bodies overlap, the one with the higher `ior` counts.

### Rain on glass

Where rain reaches a pane or a bottle, drops hang on it, grow, run down in jerks and leave a trail of beads. That needs no key: it follows [`[weather]`](weather.md#weather) and `ent.wet`, and what lies under a roof stays dry. A pane keeps rain off what is below it, a veil does not. On something that moves faster than about 4 m/s the airstream drives the drops backwards, so a windscreen looks right at every speed. Seen from far away the drops only blur the glass.

A wiper is an entity that a script turns, like any other. `blade:wiper(windscreen, { reach = {0.1, 0.56}, swing = {0, 105} })` makes it clear the drops where it passes, and they come back behind it within about five seconds. The position in which the blade stands at this call is angle 0. Its +x axis points along the blade and its origin is the pivot. `reach` is the part of the blade that touches the glass, in metres from the pivot, and `swing` the two angles in degrees between which the script will turn it, positive towards the blade's +y axis. Blade and windscreen are usually both attached to the car, the blade gets a new rotation with `blade:attach(car, nil, offset, rot)` in every `tick`. On a dry pane it costs nothing.

### Breaking glass

Panes and bottles whose model is listed in [`breakables.toml`](physics.md#panes) fall into real pieces of the same glass: `kind = "glass"`, for single sheets with `sheet = 0.004`.

### Which kind for what

| Thing | Mesh | Keys |
|---|---|---|
| Window, greenhouse, shop front | One sheet per pane, normals outwards. Tilt each by a fraction of a degree, then every pane reflects something of its own | `thin = 0.004, dirt = 0.3, wavy = 0.03` |
| Windscreen, side window | One curved sheet | `color = [0.80, 0.90, 0.84], thin = 0.005, dirt = 0.12` |
| Tinted rear window | The same sheet | `color = [0.15, 0.17, 0.16], thin = 0.005` |
| Lamp glass | Closed body with the ribs in the mesh, reflector and bulb are ordinary materials behind it, the light stands in front of the glass or shines through it | `depth = 0.02, ior = 1.5` |
| Tail light | The same with colour | `color = [0.75, 0.02, 0.02], depth = 0.008` |
| Bottle, tumbler | Closed body with an inner and an outer wall | `color`, `depth` about twice the wall |
| Ice, crystal, cut stone | Closed body | `flaws`, `haze`, for stones `dispersion` and `bounces = 12` |

`scenes/glas.toml` and `scenes/glas_regen.toml` of the game `labor` show all of these.

## `veil`

| Key | Default | Meaning |
|---|---|---|
| `opacity` | 0.5 | Seen straight on |
| `rim`, `rim_power` | 0, 3 | Added at the edges, and how narrow they are |
| `add` | false | Only adds `emissive`, hides nothing |
| `soft` | 0.1 | Fades out this many metres before it touches something solid |
| `edge` | 0 | Glows along that line |
| `distort` | 0 | Bends the picture behind it: 0.03 for heat haze |
| `ragged` | 0 | 0 = even, 1 = torn |
| `fade` | 0 | Fades out towards a circle in the UV square of the mesh, as a share of its radius. For smoke on a flat sheet |
| `scale` | 0.5 | Size of the pattern in metres |
| `flow` | `[0, 0.2, 0]` | How fast the pattern drifts, in m/s |
| `pattern` | `"smoke"` | `smoke`, `cells` (honeycomb), `bands` |

A [shader of your own](shaders.md#shields-ghosts-and-light) can draw the pattern, for a shield that is hit or ice that grows.

A layer `a` colours the veil. Smoke and cloth are lit by the scene. `dissolve` and `glow` of the entity work on veils and glass too. Painted onto a character, a veil makes a ghost:

```lua
hero:paint { skin = "ghost", tunic = "ghost" }  -- names of the materials in its model
```

## `decal`

A decal is a box. What lies inside it receives the layer `a` of the material, seen from the side the decal was thrown from. The shape comes from `<set>_alpha.png`, the glow from `<set>_mask.png` and `emissive`.

| Key | Default | Meaning |
|---|---|---|
| `color`, `normal`, `rough`, `metal` | 1 | How far each replaces that of the surface. `color = 0` with `wet = 1` is water |
| `wet` | 0 | Darkens and smooths |
| `edge` | 0 | Fades out towards a circle, as a share of its radius. For sets without a shape of their own |
| `ragged` | 0 | Noise eats into the border and into fading |
| `angle` | 70 | Surfaces steeper than this, seen from where it was thrown, stay free. In degrees |
| `cells` | `[1, 1]` | The texture holds this many different shapes: columns, rows |

A [shader of your own](shaders.md#decals) can draw it: a rune that is written stroke by stroke, a hole with a glowing rim that cools down.

Place them in the scene:

```toml
[[decal]]
material = "blood"
pos = [2.0, 0.0, -3.0]
size = [1.2, 1.2, 0.4]
```

| Key of `[[decal]]` and `fx:decal` | Default | Meaning |
|---|---|---|
| `material` | required | A material with `decal` |
| `pos` | `[0, 0, 0]` | Middle of the box |
| `dir` | `[0, -1, 0]` | Direction it is thrown in |
| `spin` | 0 | Turns it around that direction, in degrees |
| `size` | `[1, 1, 0.5]` | Width, height and depth of the box in metres |
| `cell` | 0 | Which shape |
| `alpha`, `tint` | 1, white | How opaque it is, and its colour |
| `glow` | 1 | Multiplies `emissive` |
| `life` | 0 | Seconds until it fades, 0 = stays |
| `fade`, `fade_in` | 2, 0 | How long it takes to disappear and to appear |

From a script:

```lua
local hit = world:ray(cam.pos, dir, 20)
if hit then
    fx:decal { material = "blood", pos = hit.pos, dir = dir, spin = rand(0, 360), cell = 2, life = 60 }
end
fx:decal { on = enemy, material = "blood", pos = wound, dir = dir, size = v3(0.3, 0.3, 0.3) }
```

`fx:decal` returns a number. `fx:fade_decal(id, seconds)` lets this one go, `fx:clear_decals(seconds)` all that scripts have thrown onto the world, and `fx:clear_decals(seconds, enemy)` all that stick to this thing.

With `on` the decal sticks to a thing or a character and moves with it, on characters even with the skin. Characters take only what is thrown `on` them, decals of the world do not slide over them. Later decals lie on top of earlier ones.

8,192 decals exist at once in the world and 24 on each thing. When there are more, the oldest go. At one point at most eight are visible on top of each other. Materials that only a script uses must be named in the scene's `preload` if the game loads scene by scene.

## Particles

Particles, ribbons, rain, snow, spray, burning volumes and hot air behind glass or veils appear behind them, those in front in front: a pane covers and tints what flies outside, and only the view through it shimmers above a fire, not its reflection. Smoke, dust and spray take their light from the fog, so a cloud is dark in the shade of a wall and coloured in the light of a church window.

## Cost

A picture without glass, veils or decals pays nothing: none of the passes run, and their images are not created. Only small tables are always there. Otherwise it depends on how much of the picture is glass, and on what the glass is.

| View | Glass in ms |
|---|---|
| Table with bottles and liquids | 6.6 |
| Cut stones, close | 6.6 |
| Stained window filling the picture | 4.3 |
| Greenhouse, seen from inside | 6.6 |
| Windscreen in the rain, seen from the seat | 6.4 |
| Wall of murky ice filling the picture | 15.7 |
| Room with stained windows behind the camera, only their beams | 0.3 |

Measured in the scenes `glas`, `glas_regen` and `glas_fahrt` of the lab on an Intel Arc A750 at 1600 × 900, upscaled from 1072 × 604, before the shortcuts below existed. The three passes are called `glass find`, `glass` and `glass beams` in `skald perf`.

- Thin windows, glass with `thin`, are the cheapest, they need no path through a body.
- `haze` is the dearest key: light inside murky glass takes further rays, fewer once it has calmed down. A large wall of ice should fill the picture only for a moment.
- `dispersion` splits red and blue where a look leaves the stone, so it costs little more than clear glass. With `cinematic` quality each colour is traced on its own, which takes three times as long.

### Shortcuts

Glass takes a few shortcuts that are meant to stay invisible. `cinematic` quality and reference pictures do without them. `skald perf savings` measures what each is worth in the running scene, and `skald look --without glass_half` shows the picture without one:

| Name | What it does |
|---|---|
| `glass_half` | Every second pixel is traced, in a chequered pattern that swaps with every frame. The others take the mean of their neighbours where those agree. Edges, scratches and sparkle are still traced everywhere, and what is seen straight through a pane always comes from the sharp picture |
| `glass_pack` | Within each tile the pixels to be traced move together, so the card works on full groups |
| `glass_grid` | The processor marks on a grid of 64 × 64 fields where glass can be. Elsewhere no ray looks for it |
| `glass_first` | The first surface is known from the search and is found again on a short stretch |
| `glass_screen` | A look that has left the last body follows the depth image to where it ends. Only if that fails does a ray go through the whole scene |
| `glass_rough` | Looks blurred by `rough` end in the blurred picture without any ray. The far wall of a hollow frosted vessel is then missing |
| `glass_weight` | A look ends where less than about 2 to 8 percent of the light is left, and takes the rest from the blurred picture. Cracks get coarser deep inside |
| `glass_detail` | Scratches, fingerprints and decals of the world only on the frontmost surface and through panes |
| `glass_colours` | Colours split at the exit instead of three separate looks |
| `glass_rest` | Light in murky glass is asked every fourth frame instead of every second once it is calm |
| `glass_mirror` | Weak mirror images leave out glass between the surface and what is close by |
