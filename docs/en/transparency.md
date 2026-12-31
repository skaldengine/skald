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

For a pane that only lets daylight in and that nobody looks through, such as oiled paper or a frosted skylight, the ordinary key [`pane`](scene-format.md#materials) is cheaper than glass. Leaves and grass are [`cutout`](scene-format.md#materials), water has its own table [`[[water]]`](scene-format.md#water-rivers-lakes-waterfalls), and smoke that rises and spreads is an [effect](effects.md).

## Try all three

In a game made with `skald new`, with the models that are there. First three materials:

```toml
# materials.toml, add at the end
[ruby]                      # glass: a closed body that light goes through
glass = { color = [0.72, 0.015, 0.05], depth = 0.12, ior = 1.76, dispersion = 0.018, bounces = 10 }

[ghost]                     # veil: a smoky skin that glows at its edges
veil = { opacity = 0.10, rim = 0.85, rim_power = 2.0, ragged = 0.35, scale = 0.22, flow = [0, 0.18, 0] }
emissive = [0.10, 0.42, 0.62]

[moss_patch]                # decal: laid onto what is there
a = { set = "moss" }
decal = { edge = 0.7, ragged = 0.6 }
```

Then three things that use them:

```toml
# scenes/start.toml, add at the end
[[object]]
name = "gem"
model = "crystal"
pos = [-1.2, 1.2, 18]
ground = true
paint = { crystal = "ruby" }                                  # another surface for this copy only

[[object]]
name = "spirit"
character = "wanderer"
pos = [2.8, 0, 17]
ground = true
paint = { wood = "ghost", joint = "ghost", cloak = "ghost" }  # all three materials of the figure

[[decal]]
material = "moss_patch"
pos = [0, 0, 19]
size = [1.6, 1.6, 0.6]                                        # the box also reaches 30 cm above and below the ground
```

The stone lets the sun through and throws a red spot. One sees the meadow through the figure, except at its edges. And the path has a patch of moss that follows every bump. In dev mode the numbers can be tried without a file: `skald set material.ruby.glass.depth 0.03` makes the stone darker, `skald variants material.ghost.veil.opacity 0.05,0.3,0.7` shows three ghosts in one picture.

## `glass`

| Key | Default | Meaning |
|---|---|---|
| `color` | `[1, 1, 1]` | What is left of white light after `depth` metres, linear |
| `depth` | 0.1 | See above, in metres, more than 0. Thick parts become darker and more saturated by themselves. With `thin` it does not count: `color` and `haze` are then what one pane does |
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
| `wavy` | 0 | 0 to about 0.2. Unevenness of the surface: old window glass 0.05, melted ice 0.15 |
| `wave_size` | 0.3 | Size of the waves in metres |
| `bounces` | 8 | How many surfaces a look follows at most, 1 to 16. Cut stones need 10 to 12 |

Without a layer `a` the surface is smooth and needs no texture. With one, its colour multiplies the colour of the light, its normal map bends it, and where it is metal the glass is closed. That is how the lead of a church window works. `emissive` makes the glass glow: panes and veils on their surface, bodies from inside, more where they are thick.

**Bodies** need closed meshes with outward normals. **Liquids** are bodies of their own, slightly larger than the hollow they fill, so that they reach into the wall of the vessel: where two bodies overlap, the one with the higher `ior` counts.

To find a colour, begin with `color` and leave `depth` at the thickness of the thing: a wall of 3 mm with `depth = 0.003` has exactly the colour you wrote. If the thing is meant to be paler where it is thin, make `depth` larger. No channel should be 0: that light is then gone after the first millimetre, and the thing looks black instead of red. 0.01 to 0.05 is a deep colour.

### Values to begin with

From the scenes of the game `lab`:

| | |
|---|---|
| Hand-blown glass | `color = [0.72, 0.86, 0.80], depth = 0.02, wavy = 0.05, wave_size = 0.03, dirt = 0.32, scratches = 0.35` |
| Lead crystal | `color = [0.97, 0.99, 0.98], depth = 0.10, ior = 1.56, dispersion = 0.018, dirt = 0.1` |
| Old window | `color = [0.86, 0.94, 0.88], thin = 0.004, wavy = 0.05, wave_size = 0.22, dirt = 0.3, scratches = 0.2` |
| Frosted pane | `color = [0.90, 0.95, 0.95], thin = 0.004, rough = 0.55, haze = 0.25` |
| Diamond | `color = [0.99, 0.995, 1.0], depth = 0.05, ior = 2.2, dispersion = 0.055, bounces = 12` |
| Emerald | `color = [0.04, 0.62, 0.24], depth = 0.03, ior = 1.58, dispersion = 0.014, flaws = 0.25, flaw_size = 0.02, bounces = 10` |
| Quartz | `color = [0.90, 0.94, 0.97], depth = 0.2, ior = 1.55, flaws = 0.45, flaw_size = 0.09, haze = 0.08` |
| Amber | `color = [0.88, 0.36, 0.03], depth = 0.03, ior = 1.54, flaws = 0.35, flaw_size = 0.018, haze = 0.3, haze_color = [1.0, 0.62, 0.18]` |
| Jade | `color = [0.22, 0.62, 0.34], depth = 0.016, ior = 1.62, haze = 0.95, haze_color = [0.62, 0.95, 0.72], rough = 0.22` |
| Ice | `color = [0.36, 0.74, 0.88], depth = 1.5, ior = 1.31, flaws = 0.62, flaw_size = 0.55, haze = 0.34, wavy = 0.16, wave_size = 0.34, rough = 0.06` |
| Lamp oil | `color = [0.95, 0.55, 0.06], depth = 0.04, ior = 1.47` |
| Potion that glows | `color = [0.75, 0.15, 0.85], depth = 0.05, ior = 1.35, haze = 0.55, haze_color = [0.8, 0.35, 1.0]` and `emissive = [0.10, 0.015, 0.16]` |

### Rain on glass

Where rain reaches a pane or a bottle, drops hang on it, grow, run down in jerks and leave a trail of beads. That needs no key: it follows [`[weather]`](weather.md#weather) and `ent.wet`, and what lies under a roof stays dry. A pane keeps rain off what is below it, a veil does not. On something that moves faster than about 4 m/s the airstream drives the drops backwards, so a windscreen looks right at every speed. Seen from far away the drops only blur the glass.

A wiper is an entity that a script turns, like any other. `blade:wiper(windscreen, { reach = {0.1, 0.56}, swing = {0, 105} })` makes it clear the drops where it passes, and they come back behind it within about five seconds. `blade:wiper()` without a pane ends it. The position in which the blade stands at this call is angle 0. Its +x axis points along the blade and its origin is the pivot. `reach` is the part of the blade that touches the glass, in metres from the pivot, and `swing` the two angles in degrees between which the script will turn it, positive towards the blade's +y axis. Blade and windscreen are usually both attached to the car, the blade gets a new rotation with `blade:attach(car, nil, offset, rot)` in every `tick`. On a dry pane it costs nothing.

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

`scenes/glass.toml` and `scenes/glass_rain.toml` of the game `lab` show all of these.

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

Values to begin with, again from `lab`:

| | |
|---|---|
| Energy shield, a sphere around a thing | `opacity = 0.03, rim = 0.75, rim_power = 2.4, add = true, soft = 0.12, edge = 1.6, distort = 0.05, pattern = "cells", scale = 0.42`, `emissive = [0.35, 1.5, 3.2]` |
| Ghost | `opacity = 0.10, rim = 0.85, rim_power = 2.0, ragged = 0.35, scale = 0.22, flow = [0, 0.18, 0], distort = 0.05`, `emissive = [0.10, 0.42, 0.62]` |
| Smoke on a flat sheet | `opacity = 0.75, ragged = 0.85, scale = 0.38, flow = [0.02, 0.16, 0], soft = 0.35, fade = 0.9` |
| Heat above a road or a chimney, on a flat sheet | `opacity = 0.9, add = true, ragged = 0.3, scale = 0.07, flow = [0, 0.35, 0], distort = 0.035, fade = 0.9` |

Flat veils that lie in exactly the same plane are all drawn, so two glows with `add = true` add up where they overlap, and a veil may lie on a pane. Where they cover each other the engine moves them apart by about half a millimetre, more from far away, and the one that was made later comes to lie nearer to the camera. This goes for things of their own with a flat model. Two flat pieces inside one model, the sides of boxes and plants of a biome still need a few millimetres between them.

A veil with a [shader of your own](shaders.md#shields-ghosts-and-light) costs every ray of the game, even where nobody sees it. `#pragma rays plain` in that file ends this: the picture stays the same, mirrors and bounced light only know the `opacity` and `emissive` of the material. A glow with `add = true` and no `emissive` is then missing in mirrors.

With `add = true` and no `emissive` a veil only bends what is behind it. `rim` is what makes a ghost readable: seen straight on it is nearly gone, at the outline it is there.

A figure that turns into a ghost and back:

```lua
-- scripts/start.luau
local spirit = world:find("spirit")
local function haunt(on)
    go(function()
        tween(0.6, function(k) spirit.dissolve = k end)
        if on then
            spirit:paint({ wood = "ghost", joint = "ghost", cloak = "ghost" })
        else
            spirit:paint({ wood = "wood", joint = "joint", cloak = "cloak" })
        end
        tween(0.6, function(k) spirit.dissolve = 1 - k end)
    end)
end
```

## `decal`

A decal is a box. What lies inside it receives the layer `a` of the material, seen from the side the decal was thrown from. The shape comes from `<set>_alpha.png`, the glow from `<set>_mask.png` and `emissive`.

| Key | Default | Meaning |
|---|---|---|
| `color`, `normal`, `rough`, `metal` | 1 | How far each replaces that of the surface. `color = 0` with `wet = 1` is water |
| `wet` | 0 | Darkens and smooths |
| `edge` | 0 | Fades out towards a circle, as a share of its radius. For sets without a shape of their own |
| `ragged` | 0 | 0 to 1. Noise eats into the border and into fading |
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

`fx:decal` returns a number. `fx:fade_decal(id, seconds)` lets this one go, `fx:clear_decals(seconds)` all that scripts have thrown onto the world, and `fx:clear_decals(seconds, enemy)` all that stick to this thing. Without `seconds` the first takes one second, the other two are immediate. `fx:decal_count()` says how many there are, those of the scene and those on things included. Decals of the scene file stay: a script cannot remove them. Those that stick to a thing go with `clear_decals`, not with `fade_decal`.

With `on` the decal sticks to a thing or a character and moves with it, on characters even with the skin. Characters take only what is thrown `on` them, decals of the world do not slide over them. Later decals lie on top of earlier ones.

The box decides what gets the decal. Its depth, the third number of `size`, is measured along `dir`, half to each side of `pos`. Too shallow, and it misses the hollows of rough ground. Too deep, and a stain on the floor also lies on the lowest shelf. Half a metre suits the ground outdoors, 0.2 a floor or a wall. What hits a wall needs `dir` into the wall:

```lua
-- Soot where a torch hangs. hit.normal points out of the wall
fx:decal({ material = "soot", pos = hit.pos, dir = -hit.normal, size = v3(0.8, 1.4, 0.2), fade_in = 3 })
```

### A trail of blood, worked through

A figure loses drops for as long as it is hurt, and every trail dries up after two minutes. The material holds four shapes in one picture:

```toml
# materials.toml
[blood]
a = { set = "blood_drops", bump = 1.0 }    # textures/blood_drops_base.png, …_normal.png, …_alpha.png
decal = { cells = [2, 2], ragged = 0.15, angle = 80 }
snow = 0
```

```lua
-- scripts/start.luau
local health = require("skald/health")
local last = v3()
local function bleed(who)
    if health.of(who).k > 0.5 or dist(who.pos, last) < rand(0.5, 1.1) then return end
    last = who.pos
    local size = rand(0.10, 0.28)
    fx:decal({
        material = "blood",
        pos = who.pos + v3(rand(-0.15, 0.15), 0, rand(-0.15, 0.15)),
        size = v3(size, size, 0.3),
        spin = rand(0, 360),               -- or everybody sees that there are only four
        cell = math.floor(rand(0, 4)),
        life = 120,
        fade = 20,
    })
end
function tick(dt)
    bleed(world:find("hero"))
end
```

8,192 decals exist at once in the world and 24 on each thing. When there are more, the oldest go. At one point at most eight are visible on top of each other. Materials that only a script uses must be named in the scene's `preload` if the game loads scene by scene.

## Particles

Particles, ribbons, rain, snow, spray, burning volumes and hot air behind glass or veils appear behind them, those in front in front: a pane covers and tints what flies outside, and only the view through it shimmers above a fire, not its reflection. Smoke, dust and spray take their light from the fog, so a cloud is dark in the shade of a wall and coloured in the light of a church window.

## Check it

```sh
skald look --at gem --side left             # from two sides: glass lives from what is behind it
skald inspect                               # does it float, is it stuck in something?
skald perf                                  # the passes `glass find`, `glass` and `glass beams`
skald eval "return fx:decal_count()"
skald check                                 # every file can be read, every scene starts
```

Look at glass in front of something: a clear bottle before an empty sky is hardly there, before a window it has edges, a bright line and an upside-down picture. A lamp behind it or beside it does more than any key.

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `Material 'x': glass.ior must be between 1 and 4, it is 0.5` | A wrong number | 1.5 for glass |
| `Material 'x': glass.depth must be greater than 0` | The same | The thickness of the thing in metres |
| `Material 'x': unknown veil.pattern 'dots'. Allowed: smoke, cells, bands` | There are three | One of them, or a [shader of your own](shaders.md#shields-ghosts-and-light) |
| `Material 'x': texture set 'y' is missing. Available: …` | The pictures of layer `a` are not there | `textures/y_base.png`, see [where files are found](scene-format.md#where-files-are-found) |
| `decal: material 'x' is missing in materials.toml` | The name has no table | Write one |
| `decal: material 'x' has no decal = { … }, add it in materials.toml` | An ordinary material was thrown | `decal = {}` is enough |
| `A decal needs a material` | `material` was forgotten in `[[decal]]` or `fx:decal` | Name one |
| Glass is black | One channel of `color` is 0, `depth` is too small for the size of the thing, or the normals of the mesh point inwards | Raise both, check the mesh |
| A bottle looks like solid glass | It has only an outer wall | An inner wall with normals into the hollow |
| A pane looks thick and shifts the picture | The mesh is a sheet, but `thin` is missing: a body without a back | `thin = 0.004` |
| A pane is much darker than its `color` | Panes with two sides are two panes behind each other | One sheet per pane |
| Every pane of a wall reflects the same | They all lie in one plane | Turn each by a fraction of a degree |
| Liquid shows a gap to the glass | It ends in front of the wall | Make it slightly larger than the hollow |
| The decal is not there | The box does not reach the surface, `dir` points away, the surface is steeper than `angle`, or the thing is a character | Larger third number in `size`, `dir`, `angle = 85`, `on = figure` |
| The decal is stretched on the side of a stone | It is thrown from above onto something steep | A smaller `angle`, or a second one from the side |
| The decal is a hard square | The set has no `_alpha.png` | `edge = 0.7` |
| It disappears after a while without `life` | More than 8,192 in the world or 24 on one thing, the oldest go | Fewer, with `life` |

What it cannot do: light in a glass does not go round many corners, caustics come from the 16 bodies nearest to the camera, and a decal does not change the shape of what it lies on. For a real hole see [Physics](physics.md#panes), for a thing that catches fire and turns black [Surfaces with history](materials.md#fire).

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

Measured in the scenes `glass`, `glass_rain` and `glass_drive` of the lab on an Intel Arc A750 at 1600 × 900, upscaled from 1072 × 604, before the shortcuts below existed. The three passes are called `glass find`, `glass` and `glass beams` in `skald perf`.

- Thin windows, glass with `thin`, are the cheapest. They need no path through a body, and what lies behind them comes from the finished picture. Where only such panes lie behind each other, small programs of their own draw them. A game makes these beside the picture as soon as a thin pane comes into view, until then the large program draws. They need up to 63 MB of graphics memory, 45 MB at 1288 × 724. A body or a veil that reaches into a tile of 8 × 8 pixels sends that tile to the large program, so a veil across the whole windscreen takes the gain away.
- A veil costs nothing in `glass` where it is not there: where its pattern, `fade`, `dissolve` or the `s.opacity` of a [shader of your own](shaders.md#shields-ghosts-and-light) is 0, the search asks for that first and passes over it. So one large sheet with a small glow on it is fine. With `edge` this ends where the veil comes closer than `soft` to something solid.
- `haze` is the dearest key: light inside murky glass takes further rays, fewer once it has calmed down. A large wall of ice should fill the picture only for a moment.
- `dispersion` splits red and blue where a look leaves the stone, so it costs little more than clear glass. With `cinematic` quality each colour is traced on its own, which takes three times as long.

### Shortcuts

Glass takes a few shortcuts that are meant to stay invisible. `cinematic` quality and reference pictures do without them. `skald perf savings` measures what each is worth in the running scene, and `skald look --without glass_half` shows the picture without one:

| Name | What it does |
|---|---|
| `glass_half` | Only with much glass in the picture, see `glass_few`. Every second pixel is traced, in a chequered pattern that swaps with every frame. The others take the mean of their neighbours where those agree. Edges, scratches and sparkle are still traced everywhere, and what is seen straight through a pane always comes from the sharp picture |
| `glass_few` | `glass_half` waits until glass covers 2048 tiles of 8 × 8 pixels, about a seventh of a picture of 1288 × 724. Below that every pixel is traced, which is faster and sharper: so it is with the windows of a few cars. Thin panes and all other glass are counted apart. Without `glass_few`, `glass_half` works on any amount |
| `glass_pack` | Within each tile the pixels to be traced move together, so the card works on full groups |
| `glass_grid` | The processor marks on a grid of 64 × 64 fields where glass can be. Elsewhere no ray looks for it |
| `glass_unseen` | The search passes over a veil where less than one part in 2048 of it would be seen, up to three behind each other |
| `glass_plain` | Where nothing but thin panes lies behind each other, two small programs draw them that know neither bodies nor veils: one for the way through, one for mirror images, dirt and highlights. Where a bend, a body or a veil turns up nevertheless, the large program draws that tile again. Between two traced pixels only the mirror image is traced where the neighbours disagree about it alone |
| `glass_first` | The first surface is known from the search and is found again on a short stretch |
| `glass_screen` | A look that has left the last body follows the depth image to where it ends. Only if that fails does a ray go through the whole scene |
| `glass_rough` | Looks blurred by `rough` end in the blurred picture without any ray. The far wall of a hollow frosted vessel is then missing |
| `glass_weight` | A look ends where less than about 2 to 8 percent of the light is left, and takes the rest from the blurred picture. Cracks get coarser deep inside |
| `glass_detail` | Scratches, fingerprints and decals of the world only on the frontmost surface and through panes |
| `glass_colours` | Colours split at the exit instead of three separate looks |
| `glass_rest` | Light in murky glass is asked every fourth frame instead of every second once it is calm |
| `glass_mirror` | Weak mirror images leave out glass between the surface and what is close by |
