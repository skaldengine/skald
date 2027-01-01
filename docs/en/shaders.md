# Shaders of your own

A game can bring its own shaders. They are small text files in [Slang](https://shader-slang.org), a language close to HLSL, in `shaders/` of the game or of one of its [packages](packages.md). [Your first shader](first-shader.md) takes five minutes, has a table for those who come from Unity, Unreal or Godot, and explains the messages. A file only holds the functions you need. There is nothing to include, no vertex layout and no pipeline to describe: the engine calls the functions wherever the surface shows up.

| To draw | Write | Named in |
|---|---|---|
| [A surface](#a-material), moved points, holes | `surface`, `move`, `hole` | `materials.toml` |
| [Something you can see through](#shields-ghosts-and-light) | `surface` | `materials.toml`, with `veil` |
| [What is stuck onto things](#decals): runes, wounds, burning holes | `decal` | `materials.toml`, with `decal` |
| [Water](#water): lava, slime, waves of your own | `water` | `[[water]]` of a scene |
| [Particles](#particles) | `particle` | `effects/*.toml` |
| [Trails, bolts, rings, tracers](#ribbons) | `ribbon` | `fx:trail{…}` and its siblings |
| [A piece of the interface](#the-interface): a dial, a seal, a life bar, the light behind a title | `ui` | `ui:shader(…)` |
| [Something that remembers](#memory): waves, heat, tracks, growth | `cell` | `[[compute]]` of a scene |
| [Swarms that the graphics card moves](#particles-that-a-step-moves): fireflies, sparks, snow | `cell` and `speck` | `[[compute]]` with `specks` |
| [The whole picture](#the-whole-picture): ink lines, night vision, a wound | `screen` | `[[screen]]` of a scene |
| [Something in several steps](#several-steps): glow, blur, afterimages, a line around a thing | `draw` and `screen` | `[[screen]]` with `picture` |
| [The light itself](#light-of-your-own): a drawn film, a pen drawing | `light` | `[[screen]]` with `at = "light"` |

One file may hold several of them. [Values](#values), `Image` and the helpers are the same everywhere. `skald recipe shader` prints a scene with all of them: ice that melts, a rock that breathes, a pool with waves, a column of light, a stone that burns away, a circle of light on the ground, and the picture as ink. `skald recipe` also lists [small shaders ready to take along](first-shader.md#ready-to-take-along): hologram, shield, portal, dissolving, comic, toon and others.

This page is about 3D. For sprites see [2D effects](2d.md#effects).

## A material

`shaders/frost.slang`:

```c
struct Values {
    float melt = 0; // 0 is frozen, 1 is wet stone
    float3 rim = float3(.25, .6, 1); // light at the edge
    float scale = 3; // cracks per metre
}

void surface(inout Surface s, Point p, Values v) {
    float2 c = cells(p.local * v.scale);
    float crack = smoothstep(.12, 0, c.y - c.x) * (1 - v.melt);
    s.color = lerp(s.color, float3(.75, .88, .95), (1 - v.melt) * .8);
    s.color *= 1 - crack * .5;
    s.rough = lerp(.25, .08, v.melt);
    s.glow = v.rim * edge(p, 4) * (1 - v.melt) * 2;
}
```

`materials.toml`:

```toml
[ice]
a = { set = "stone", size = 1.0 }
shader = "frost"
values = { melt = 0.2, rim = [0.3, 0.7, 1.0] }
```

`s` arrives with what the layers of the material give, so a shader can add to a texture or replace everything. Without `a` it starts white and smooth. Tint, dirt, wetness, snow, stickers and light come afterwards, as with every other material.

| Key | Meaning |
|---|---|
| `shader` | Name of a file in `shaders/`, without its ending |
| `values` | Values for `struct Values`. What is missing keeps the default from the shader. A wrong name or kind is an error that lists the right ones |
| `reach` | Only with `move`, and then required: how far a point moves at most, in metres, up to 20. Everything beyond is cut off. Keep it small, things are drawn from this much further outside the picture |
| `shader_paints` | `true`: the shader [paints the whole surface](#a-shader-that-paints-the-whole-surface), `a` only gives its edge and relief. For shaders that read their pictures themselves |

`wear` is 0 for such a material unless you set it.

### A shader that paints the whole surface

Usually the engine reads the texture of `a` before your shader begins. If the shader reads its pictures itself, that work is for nothing. `shader_paints = true` says so:

```toml
[fern]
a = { set = "fern", uv = true, tint = [0.8, 1.0, 0.7] }
cutout = true
sss = 0.5
shader = "fern"
shader_paints = true
values = { look = "fern" }
```

```c
#pragma rays plain

struct Values {
    Image look;
}

void surface(inout Surface s, Point p, Values v) {
    s.color *= v.look.color(p).rgb;
    s.normal = v.look.normal(p);
    float4 orm = v.look.orm(p);
    s.ao = orm.r;
    s.rough *= orm.g;
    s.metal *= orm.b;
}
```

- `a` still cuts out the shape with `cutout` and stands out with `relief`. Nothing else of it is in the picture. `s` begins with `tint`, `rough` and `metal` of `a` and the smooth normal of the model, so multiply your pictures onto them. `rough` and `metal` are 1 if `a` does not say otherwise: write `metal = 0` there, or set `s.metal`, or the leaf looks like tin.
- Mirrors, bounced light and shadows see what they saw without the key: the texture of `a` times its `tint`. You need not work out a mean colour. A shader without `#pragma rays plain` also runs in mirrors and bounced light, and begins there with the `tint` as well.
- It saves two things: colour, normal and roughness of `a` are not read before your shader begins, and the [smallest program](#how-it-works-and-its-limits) draws the surface, also with `cutout`, with `relief` and in the wind. Parts of a relief near the camera take the usual program, where your shader still paints everything.
- It is worth it for materials that need a shader anyway, and no reason to write one. In a wood with 59 materials that already had a shader, trunks among them, `materials` went from 4.98 and 4.88 to 4.19 and 4.28 ms with the key. On a race track 29 materials without a shader got one only to use the key: 4.65 became 4.80 ms (Arc A750, 1080p, scale 0.67). Look at `materials` in [`skald perf`](performance.md#reading-skald-perf) from the same place with and without it.
- **A tree with a shader stays a mesh.** One material with a shader is enough, with or without this key, and the whole tree never becomes a [picture in the distance](land.md#distant-trees). In a wood that can cost more than the key saves: after the needles of a game got a small shader, 101 instead of 1,766 trees were pictures, and `geometry` rose from 2.36 to 3.28 ms. `skald perf` names such trees under `trees_without_picture`.
- `depth` has no effect, and `glow_mask` finds no mask: write `s.glow` instead.
- `b`, `c`, `layers`, `paint`, `fabric`, `cloth`, `fur`, `groom`, `glass`, `veil`, `decal`, `wear`, `folds`, `moss`, `pane` and every `special` but `road` are mistakes beside it. The ground of a [landscape](land.md#ground) does not know the key.
- If the shader has a mistake or is missing, the texture of `a` is drawn.

### The functions

Write at least one of them. Names and order of the parameters are fixed.

| Function | |
|---|---|
| `void surface(inout Surface s, Point p, Values v)` | What the surface looks like |
| `float3 move(Point p, Values v)` | How far this point moves, in metres in the world. Shadows, reflections and motion blur follow, and the normal is computed anew |
| `bool hole(Point p, Values v)` | `true` where there is nothing. Light falls through |

### Values

Every line of `struct Values` is one value: `float`, `float2`, `float3`, `float4`, `int`, `bool`, `Image`, [`Grid`](#memory) or [`Picture`](#several-steps), at most 32, each counting as one whatever its kind, with a default in plain numbers. The comment behind it is shown in the editor. Limits in it, as in `// how wet it is, 0 to 1`, become those of the slider, and a `float3` whose name or comment says *colour* gets a colour field. Scripts and files may go beyond. An `Image` is the name of a [texture set](scene-format.md#materials):

```c
struct Values {
    Image cracks; // values = { cracks = "stone" }
}
void surface(inout Surface s, Point p, Values v) {
    s.color *= v.cracks.wrap(p, 2).rgb;       // two metres wide, laid on from three sides
    s.normal = v.cracks.wrap_normal(p, 2);
}
```

| Call | |
|---|---|
| `image.color(p, scale, shift)`, `image.orm(…)`, `image.normal(p, scale, strength, shift)` | Along the UVs of the model. `color` holds the height in `a`, `orm` is occlusion, roughness, metal, mask |
| `image.wrap(p, metres, shift)`, `image.wrap_orm(…)`, `image.wrap_normal(p, metres, strength, shift)` | Without UVs, laid on from three sides |
| `image.at(uv, width)` | The colour anywhere. `width`: how much of the picture one pixel covers |

All but the first parameter can be left out. An image that is not set is white and flat. [`skald check`](testing.md) gives a hint for each one that `values` does not name, with the file and the material, the `[[ground]]` or water of a [landscape](land.md#ground), the `[[emitter]]`, `[[water]]`, `[[compute]]` or `[[screen]]`. `cracks = ""` says that it is meant to be white, or that `shade` or a script sets it later.

**How fine an image is loaded.** The engine keeps only as much of a texture set in graphics memory as the screen can show, and for that it has to know how large the picture lies in the world. Only your shader knows that. A name alone counts as one metre, which fits patterns such as cracks or grain. An image that covers more, a panorama around a whole landscape for example, would stay blurred. So say how many metres its longer edge covers:

```toml
values = { view = { set = "panorama", size = 3000 } }
```

`size` changes nothing in what the shader draws, only how fine the picture is loaded. The distance that counts is the one to the nearest part of the thing. On a ground of a [landscape](land.md#ground) that is the height of the camera above the ground, not the distance to the mountains, so with a large `size` the picture is there as a whole. That takes graphics memory for as long as the scene needs the set: about 64 MB for 8192 × 2048 or 4096 × 4096 pixels, 16 MB for half the width and height. When [memory is short](performance.md#when-graphics-memory-is-short), such a set gets coarser like all others. `skald perf memory --of panorama` shows how fine it is loaded now. A finished game contains no more than [`textures`](shipping.md#a-smaller-game) in `[build]` allows.

The size belongs into the `values` of a material or of a ground. In `shade`, in scripts, effects, water, `[[compute]]` and `[[screen]]` only the name can stand, and an image that no material uses is loaded with up to 1024 pixels.

### Variants of one shader

A wall that is clean here, mossy there and shot through elsewhere can be one file. A line for each variant names it and the words that it switches on. `shaders/walls.slang`:

```c
#pragma variant mossy MOSS
#pragma variant ruined MOSS HOLES STEPS=4

struct Values {
    float3 clay = float3(.45, .16, .09);
#if MOSS
    float grown = .5;
#endif
}

void surface(inout Surface s, Point p, Values v) {
    s.color = v.clay;
#if MOSS
    s.color = lerp(s.color, float3(.09, .14, .03), smoothstep(1 - v.grown, 1.1 - v.grown, noise(p.world * 2)));
#endif
}

#if HOLES
bool hole(Point p, Values v) { return noise(p.local * STEPS) < .3; }
#endif
```

`materials.toml`:

```toml
[wall]
shader = "walls"

[old_wall]
shader = "walls:mossy"
values = { grown = 0.7 }
```

`walls:mossy` can stand wherever the name of a shader can: in materials, scenes, effects and scripts. A word without a number is 1, `STEPS=4` can be used like any number. `#if WORD`, `#if !WORD`, `#ifdef WORD` and `#ifndef WORD` with `#else` decide what belongs to which variant. A value may exist in one of them only, and so may a whole function: here only `walls:ruined` has a `hole`, and the other walls stay closed and as cheap as any wall. A file can have up to 16 variants.

**Nothing stutters at the first use.** All shaders of a game and all their variants are compiled before its first picture, and `skald build` packs them ready to run. A script may therefore switch at any moment, with `e:paint{ wall = "old_wall" }` for one thing, and only a number changes. The price is paid once: each variant takes its time to compile while you develop. So take a `bool` or a number in `struct Values` for what is only a little more or less, and a variant for what brings functions, textures or a lot of computing that the others should not carry.

`skald recipe bricks --save` is such a wall, clean, mossy and with bricks missing.

### What a point knows

| Field of `p` | Meaning |
|---|---|
| `world`, `local` | Place in the world and in the model at rest, metres |
| `normal`, `view` | Normal of the mesh, and the direction to the eye. For a ray: to where it came from |
| `uv`, `color` | From the model |
| `distance`, `eye` | To the camera, metres, and where the camera is, also when a ray looks |
| `time`, `seed` | Seconds, and a number from 0 to 1 that differs from thing to thing |
| `age` | 0, except on a [decal](#decals) |
| `at`, `size` | Where the thing stands, and its scale |
| `ray` | `true` in reflections and bounced light |
| `rubber`, `dry` | Only on [a race track](#on-a-race-track), 0 elsewhere |
| `back` | `true` on the back of a surface with `two_sided`: the lining of a coat, the underside of a leaf. In reflections and bounced light always `false`, and with [`keep_normals`](materials.md#cards-whose-normals-point-up) too |
| `p.pixel()` | Width of a pixel here in metres. Fade out patterns that are finer, they flicker |

| Field of `s` | Meaning |
|---|---|
| `color` | Linear, 0 to 1 |
| `normal` | In the world, it need not be normalised |
| `rough`, `metal`, `ao` | 0 to 1 |
| `glow` | Light it gives off, like `emissive` of a material |
| `opacity` | Only with [`veil`](#shields-ghosts-and-light): 0 is not there, 1 hides what is behind |

Helpers: `noise(p)` and `fbm(p, octaves)` 0 to 1, `random(p)` fixed for a place, `cells(p)` distances to the nearest and second nearest core, `edge(p, power)` 1 at the rim and 0 in the middle, `rotate(p, degrees)` for `float2`, and everything Slang brings, `lerp`, `smoothstep`, `saturate`, `sin` and so on. Shared functions go into a file without any of the functions above, and are used with `#include "tools.slang"`. What is included has to be a file of the game or of the engine, see [Names of files](scripting.md#names-of-files).

### From a script

```lua
local block = world:find("block")
block:shade{ melt = 0.5 }                 -- this one thing, other values stay
block:shade{}                             -- back to materials.toml
print(block:shade())                      -- what scripts have set here, or nil

world:shade("ice", { rim = v3(1, 0, 0) }) -- the material everywhere
```

In a scene, `shade = { melt = 0.5 }` in an `[[object]]` or `[[place]]` does the same for one thing or one group.

Values may change in every frame, that compiles nothing. Those of a thing go before those of a material, those before `materials.toml`. Both are part of a saved game. An `Image` can be exchanged as well, but the texture set has to be used by some material of the scene, otherwise it is not loaded and shows white.

On the command line: `skald set material.ice.values.melt 0.5`, `skald set block.shade.melt 0.5`.

### On the ground

A mesh with `special = "terrain"` takes a shader like any other material, and so does a ground of a [landscape](land.md#ground). There it stands in the `material` of the ground, and the engine blends it into the grounds beside it:

```toml
# lands/alps.toml
[[ground]]
name = "meadow"
material = { set = "grass", size = 2.2, shader = "clover", values = { amount = 0.4 } }
```

Without `set` the shader begins with the plain `tint` and `rough`. `p.uv` and `p.local` are metres across the world there, and `p.normal` is the slope. Tracks, wetness and snow come on top. The ground takes only `surface`: feet, wheels and plants stand on its shape. From afar thick grass hides it, unless its [`paints`](land.md#plants-and-houses) is lower. From a script its material is called `land_<land>_<ground>`: `world:shade("land_alps_meadow", { amount = 1 })`.

### On a race track

The road of a [track](racing.md) takes a shader too. Keep `special = "road"`, then the shader knows what the cars have done to it:

```toml
[track_road]
special = "road"
shader = "asphalt"
```

```c
void surface(inout Surface s, Point p, Values v) {
    s.color = lerp(s.color, float3(.012), p.rubber * .85);
    s.rough = lerp(s.rough, .6, p.rubber);
}
```

| Field of `p` | Meaning |
|---|---|
| `rubber` | 0 to 1: how much rubber lies here, the dark line of `[lines] rubber` and the marks of tyres that lock, spin and slide. A locked wheel leaves 0.5 to 0.6 in one pass, at most about 0.8 after many. Light slip leaves less than 0.02 and never more than about 0.35 |
| `dry` | 0 to 1: how dry the cars have driven this place on a wet road. 0 while the road is dry anyway |
| `uv` | Metres: x across the road from its middle, y along it |

The wetness of the [weather](weather.md) already keeps off the dry line, so `p.dry` is only for what the shader draws itself, such as its own film of water. Without a layer `b` the engine draws no marks, patches and seams, the shader does all of it. With one, `s` arrives with them, and the shader comes on top. In reflections and bounced light both values are 0, and so they are on every surface without `special = "road"`. On a road there is only `surface`, no `move` and no `hole`. A track that follows the road of a landscape has no marks.

A game pays for the marks only if a shader reads `p.rubber` or `p.dry`, and without `a` and `b` such a road is drawn with the [smallest program](#how-it-works-and-its-limits). `skald recipe asphalt --save` is a road to start from.

## Shields, ghosts and light

A material with [`veil`](transparency.md#veil) is seen through and glows: a shield, a chain of light, ice that grows. `surface` draws it as well, and `s.opacity` says how much of it is there.

```c
struct Values {
    float grown = 1; // 0 is nothing, 1 is all of it
    float3 light = float3(1, 3, 6); // colour of the front
}

void surface(inout Surface s, Point p, Values v) {
    float2 c = cells(p.local * 4);
    float there = v.grown * 1.2 - p.uv.y - c.x * .2;
    s.opacity *= smoothstep(0, .05, there);
    s.glow += v.light * smoothstep(.15, 0, abs(there));
}
```

```toml
[ice_wall]
a = { tint = [0.7, 0.85, 0.95] }
veil = { opacity = 0.6, rim = 0.4 }
emissive = [0.1, 0.3, 0.5]
shader = "grow"
```

`s` arrives with what `veil` gives: its pattern in `opacity`, the colour of the layer and `emissive`. Colour and glow count as much as `opacity` says, so where it is 0 there is nothing, and it costs next to nothing there. `add`, `soft`, `edge` and `distort` keep working. `normal`, `rough`, `metal` and `ao` have no effect. `move` and `hole` are not possible here: put `move` into the mesh or the animation, and set `opacity` to 0 for a hole. The shadow of a veil is as dense as its `veil.opacity`, whatever the shader draws.

## Decals

A material with [`decal`](transparency.md#decal) is laid onto whatever is there. Its shader has a function of its own, `decal`, so one file can draw a surface and what sticks to it.

`shaders/rune.slang`:

```c
struct Values {
    float3 light = float3(1, 6, 9); // colour of the lines
    float speed = 1.5; // how fast it is drawn, in seconds
}

void decal(inout Surface s, Point p, Values v) {
    float2 q = p.uv * 2 - 1;
    float r = length(q), turn = atan2(q.y, q.x) / 6.283 + .5;
    float ring = smoothstep(.04, .02, abs(r - .8)) + smoothstep(.03, .01, abs(r - .6 - .1 * sin(turn * 44)));
    float drawn = step(turn, p.age / v.speed);
    s.opacity *= saturate(ring) * drawn;
    s.glow = v.light * (.7 + .3 * sin(p.time * 3));
}
```

```toml
[rune]
decal = { angle = 60 }
shader = "rune"
```

```lua
fx:decal { material = "rune", pos = hero.pos, size = v3(3, 3, 0.6), life = 8 }
```

`s` arrives with the layer `a` and `emissive`, `s.opacity` with the shape from the texture, `edge`, `ragged` and fading. Where it is 0, nothing is stuck. `alpha` and `color`, `normal`, `rough`, `metal` and `wet` of the decal count afterwards. Without `a` it is a white square.

| Field of `p` | Meaning here |
|---|---|
| `uv` | 0 to 1 across the decal, from the upper left |
| `local` | Metres from its middle: right, up, and towards where it was thrown from. On a thing with a scale, in the size of its model |
| `at` | Its middle in the world |
| `age` | Seconds since it is there. Those of the scene count from its start |
| `seed` | Differs from decal to decal |
| `color` | `tint` and `alpha` |
| `world`, `normal`, `view`, `distance`, `time`, `ray` | As for a surface: those of the thing it lies on |

Reflections and landscapes show it too. While such a decal exists, everything in the picture is drawn with a larger shader, because any thing might carry it: about as if a material had `fabric` or more layers. Only surfaces with a shader of the game are spared where no decal of the world lies on them. `world:shade("rune", { … })` changes all decals of the material, there are no values for a single one.

## Water

Rivers, lakes, waterfalls and the sea take a shader too. The engine computes waves, current, foam, depth and light, and your function `water` changes what it likes of it.

`shaders/slime.slang`:

```c
struct Values {
    float3 color = float3(.1, .5, .02);
    float height = .3; // of the waves that run out from the middle
}

void water(inout Water w, Point p, Values v) {
    // A wave of your own, on top of all others: tilt the normal against the slope
    float r = length(p.uv);
    float slope = v.height * cos(r * 5 - p.time * 3) * exp(-r * .1);
    w.normal = normalize(w.normal - float3(p.uv.x, 0, p.uv.y) / max(r, .01) * slope);
    w.color = v.color;
    w.clear = .3;
    w.foam = max(w.foam, smoothstep(.15, .05, w.depth)); // a line of foam at the shore
    w.foam_color = float3(.7, 1, .4);
    w.glow = v.color * .2;
}
```

```toml
[[water]]
name = "swamp"
pos = [0, 0.4, 0]
size = [40, 40]
shader = "slime"
values = { height = 0.2 }
```

```lua
world:pool("swamp"):shade{ height = 0.6 }   -- pool:shade{} returns to the scene
```

| Field of `w` | |
|---|---|
| `color` | Colour of deep water, from the scene |
| `clear` | How far one can see into it, in metres. 0.05 hides the ground |
| `normal` | In the world, with all waves, rings and drops |
| `foam` | How much lies here, 0 to 1. 0 removes it |
| `foam_color` | Multiplies the white of foam and of falling water, 1 at first |
| `mirror` | 1 mirrors like water, 0 not at all. Without a mirror image water is also cheaper |
| `glow` | Light it gives off, 0 at first |
| `depth` | Metres of water between here and the ground you see through it. For reading |
| `flow` | The current in m/s, x and z. For reading |
| `fall` | 0 flat, 1 falls down as a waterfall. For reading |

`p.uv` and `p.local` are metres across the world, `p.normal` is the surface without waves. In a [landscape](land.md#rivers-and-lakes) the two keys go into the table `water` of a lake or river, or into `sea_water`. `skald recipe lava` and `skald recipe toon_water` are ready to take along.

Your waves bend light, reflections and the view of the ground, but they do not lift the surface: boats, swimmers and the light at the bottom follow `waves`, `swell`, `sea` and `sim` of the scene. When the camera dives, the water around it has `color` and `clear` of the scene, so write similar ones there. `glow` does not light what is beside it, put a [light](lights.md) there. Other waters pay nothing for it, and a game without such a shader has no trace of it.

## Particles

`shaders/ember.slang`:

```c
struct Values {
    float3 hot = float3(9, 4, 1); // colour in the middle
    float heat = 1; // 0 is cold ash
}

float4 particle(Particle p, Values v) {
    float r = length(p.uv);
    float body = smoothstep(1, 0, r + noise(float3(p.uv * 3, p.random * 50 + p.age * 2)) * .6);
    float3 ash = p.color.rgb * p.light;
    float glow = v.heat * (1 - p.age);
    return float4((ash + v.hot * glow) * body, body * (1 - glow)) * p.color.a * p.soft;
}
```

`effects/forge_ember.toml`:

```toml
[[emitter]]
name = "ember"
shader = "ember"
values = { heat = 1.5 }
rate = 20
life = [0.8, 2]
size = [0.02, 0.05]
```

`particle` is called for every pixel on the square of a particle. It returns the light that is added in `rgb`, and in `a` how much of the picture behind it is hidden. So a colour has to be multiplied with its opacity, and `a = 0` only glows. Fog, glass and the order from far to near are added by the engine, and what is behind something solid is not drawn.

`look` of the [emitter](effects.md#write-one) still decides how the square stands: `leaf`, `shard`, `paper` and `coin` turn over in space, `ring`, `arc`, `rune` and `vortex` lie in the plane of their source, `flame` stands upright, and with `stretch` it lies along the way it flies. All others face the camera. It does not go together with `haze`, `shock` and `model`. The trail behind a particle keeps the look of the engine.

| Field of `p` | Meaning |
|---|---|
| `uv` | −1 to 1, y is up, or forward with `stretch` |
| `age`, `random` | 0 to 1 over its life, and a number from 0 to 1 that differs from particle to particle |
| `color` | From the effect, with its course, `palette` and fading. Multiply with `color.a` to keep the fading |
| `light` | What shines on it. 1 with `lit = 0`, which is the default of looks that glow |
| `size` | Half its width in metres |
| `world`, `view`, `distance`, `time` | As for a surface |
| `room`, `soft` | Metres to what is behind it, and the same as 0 right in front of it to 1 at the distance `soft` of the emitter |
| `pixel` | Width of a pixel in `uv` |

Other values while it runs: `effect = { name = "forge_ember", values = { heat = 2 } }` at an entity, `fx:play("forge_ember", { values = { heat = 2 } })`, or

```lua
fx:shade(id, { heat = 0.2 })   -- an effect, everything on an entity, or a trail
fx:shade(id, {})               -- back to the file
```

An effect that got values this way keeps its own set, so its particles change even while they fly. Those that started before the first call keep what they had.

## Ribbons

`fx:trail`, `fx:bolt`, `fx:ring` and `fx:tracer` take `shader` and `values` as well:

```c
float4 ribbon(Ribbon r, Values v) {
    float along = r.way * 4 - r.time * 6;
    float wave = smoothstep(.3, 0, abs(r.uv.y - .5 - sin(along) * .3));
    return float4(r.color.rgb * wave, 0) * (1 - r.uv.x) * r.color.a;
}
```

```lua
local id = fx:trail{ who = hero, color = { 2, 4, 9, 1 }, life = 0.4, shader = "wave" }
```

It returns the same as `particle`. What `uv` means depends on the ribbon:

| `part` | From | `uv.x` | `uv.y` | `way` |
|---|---|---|---|---|
| 0 | `fx:trail` | Age, 0 to 1 | Along the blade, 1 at the tip | Metres it has moved |
| 1 | `fx:bolt`, `fx:tracer` | Along it, 0 to 1 | Across, −1 to 1, 0 in the middle | A bolt: as `uv.x` |
| 2 | `fx:ring` | Its life, 0 to 1 | 0 inside, 1 outside | Metres around |
| 3 | `fx:ring` with `from == to` | Its life, 0 to 1 | 0 in the middle, 1 at the rim | Angle in radians |
| 4 | The upright edge of `fx:ring` | Its life, 0 to 1 | 0 at the ground, 1 at the top | Metres around |

`color`, `world`, `distance`, `time`, `room` and `pixel` are as for a particle. The lights that these effects cast stay as they are.

## The interface

`ui:shader(name, x, y, w, h, values, o)` lets a shader draw a rectangle of the [interface](ui.md): bars with a shape of their own, wheels, seals, light behind a title.

```c
struct Values {
    float fill = 1;                        // 0 to 1
};
float4 ui(Ui u, Values v) {
    float2 p = u.at - u.size * .5;
    float ring = abs(length(p) - 40) - 3;  // a distance in the units of `ui`, negative inside
    float turn = atan2(p.x, -p.y) / 6.2832;
    bool full = (turn < 0 ? turn + 1 : turn) < v.fill;
    float a = u.cover(ring) * u.color.a * (full ? 1 : .25);
    return float4(u.color.rgb * a, a);
}
```

```lua
function draw()
    ui:shader("dial", 60, 900, 100, 100, { fill = hp / 100 }, { color = { 0.9, 0.8, 0.6, 1 } })
end
```

| `Ui` | |
|---|---|
| `uv` | 0 to 1 from the top left corner |
| `at`, `size` | The place in the rectangle and its size, in the units of `ui`: 1080 are the height of the screen |
| `pixel` | How wide a pixel of the screen is in these units |
| `cover(d)` | 1 inside, 0 outside, with an edge one pixel wide. `d` is a distance, negative inside |
| `color` | From the call, white without it |
| `image(uv)`, `image(uv, level)` | The picture named in the call: `{ image = "seal" }` is `ui/seal.png`. White without one. With `level` a fixed step: 0 is the whole picture, each one after it half as large and softer |
| `time` | Seconds of the game. It stands still in a pause: for a menu give the shader a time of your own as a value |

It returns the same as `particle`: a colour that is already multiplied with its opacity, and how much it covers. With 0 there the colour is added like light. Colours are those of the interface, as you would write them for `ui:rect`, not linear light. It is drawn in its place among the other calls of `draw()`, `ui:push`, `ui:clip` and `ui:panel` apply to it, and it works in [2D scenes](2d.md) too. `ddx` and `fwidth` exist here.

A value that names an `Image` needs a texture set that is already loaded, so pictures of the interface better come with `image`.

## Memory

All functions so far forget everything after each picture. `cell` does not: it computes a grid of cells from what they were a moment ago. Every other shader of the game can read the result. `skald recipe life` and `skald recipe waves` are ready to take along.

`shaders/ripple.slang`:

```c
struct Values {
    float3 hit; // x and z in the world, and how hard
    float calm = .985; // what is left of a wave after each step
}

// x is the height of the wave, y its height one step before
float4 cell(Cell c, Values v) {
    float around = c.near(-1, 0).x + c.near(1, 0).x + c.near(0, -1).x + c.near(0, 1).x;
    float h = (around * .5 - c.old.y) * v.calm;
    float2 at = (c.uv.xy - .5) * 10; // the grid covers ten metres
    h += v.hit.z * smoothstep(.4, 0, length(at - v.hit.xy));
    return float4(h, c.old.x, 0, 0);
}
```

`scenes/pond.toml`:

```toml
[[compute]]
name = "ripples"
shader = "ripple"
size = [256, 256]
```

A material reads it with a value of the kind `Grid`. It finds the step by its name, so it is not mentioned in `values`:

```c
struct Values {
    Grid ripples;
}

void surface(inout Surface s, Point p, Values v) {
    float2 uv = p.world.xz / 10 + .5;
    float e = 1.0 / 256;
    float h = v.ripples.at(uv).x;
    float2 slope = float2(v.ripples.at(uv + float2(e, 0)).x, v.ripples.at(uv + float2(0, e)).x) - h;
    s.normal = normalize(float3(-slope.x, .04, -slope.y));
}
```

```lua
world:compute("ripples", { hit = v3(boat.pos.x, boat.pos.z, 0.2) })  -- values stay until they are set again
world:compute("ripples", {})                                         -- back to the scene
print(world:compute("ripples").hit[3])                                -- what scene and scripts have set
```

| Key of `[[compute]]` | Default | Meaning |
|---|---|---|
| `name` | required | How shaders and scripts call it: letters, digits and `_` |
| `shader` | required | A shader with `float4 cell(Cell c, Values v)` |
| `size` | `[256, 256]` | Cells in x, y and z. At most 2 million, and 4 million in all steps of a scene |
| `rate` | 60 | Steps per second, by the clock of the game. The result does not depend on frames per second. After a long pause at most 8 steps are made up for |
| `wrap` | false | What leaves on one side comes back on the other. Otherwise the outermost cells repeat |
| `specks` | 0 | How many columns of cells are [drawn as particles](#particles-that-a-step-moves) |
| `limit` | 0 | [Milliseconds](#what-a-step-may-cost) it may take on the graphics card, 0 to 100. Longer gives a warning, 0 never does |
| `values` | | For `struct Values` |

| Field of `c` | Meaning |
|---|---|
| `id`, `size` | Number of the cell in x, y, z, and of all cells |
| `uv` | Its middle, 0 to 1 in x, y, z |
| `old` | What this function returned for it last time |
| `near(x, y, z)` | The same for the cell that is so many cells away |
| `back(uv)` | The same anywhere, soft between cells. `c.back(c.uv.xy - wind * c.dt)` carries everything along |
| `first`, `number` | `true` in the first step, when everything is 0, and how many there were before |
| `time`, `dt` | Seconds, and the length of a step |
| `ray(from, dir, far)`, `sight` | How many metres it is to the next thing, see [rays of your own](#rays-of-your-own) |

| Call of a `Grid` | |
|---|---|
| `at(uv)` | Soft between cells, 0 to 1 across the grid, with two or three numbers |
| `cell(id)` | One cell |
| `size` | Number of cells. `size.x == 0`: this scene has no such step, then everything is 0 |

Steps run in the order of the scene, before anything is drawn. A `cell` may read the grids of the steps above its own. All cells of a step are computed at the same time, that is why it sees its own only as they were. They live on the graphics card: a saved game contains the values but not the cells, and a rewound or restarted scene begins with empty ones. To begin anew at any time, give it a value for that: `if (v.clear) return 0;`.

A cell takes 32 bytes, and every step computes all of them: 256 × 256 costs little, a million cells sixty times a second do not. Take a smaller grid or a lower `rate` first.

### Reading cells from a script

`world:cell(name, x, y, z)` returns the four numbers of one cell, counted from 0 as in the shader:

```lua
local x = math.floor((boat.pos.x / 10 + 0.5) * 256)
local z = math.floor((boat.pos.z / 10 + 0.5) * 256)
local height = world:cell("ripples", x, z) or 0
```

The graphics card is a few frames behind, so the first call returns `nil`, and later ones what the cell held two or three frames ago. Go on asking every frame as long as you want to know it: a cell nobody has asked for within the last second is no longer fetched. At most 256 cells at a time. To know something about all of them, such as how much is burning, write a second, small `[[compute]]` that sums up the first, and read its cell.

What the script gets to know is part of a recording, so a rewound or replayed game runs the same way again. Where nothing is drawn it stays `nil`: in `skald test`, in `skald check` and on a server. With [several players](networking.md) every computer has its own cells, therefore let only one of them decide something by it.

### Particles that a step moves

[Effects](effects.md) know gravity, wind and swirls. What moves by rules of your own, a shoal, fireflies, sparks along a field, is a grid whose cells are particles: each column is one, and the rows hold what it has to remember. A second function in the same file, `speck`, says what is to be seen of it.

`shaders/drops.slang`:

```c
struct Values {
    float3 from; // they spring from here
    float3 color = float3(2, 4, 8);
}

// Row 0: place and age. Row 1: speed
float4 cell(Cell c, Values v) {
    float4 a = c.near(0, -c.id.y), b = c.near(0, 1 - c.id.y);
    float r = random(float3(c.id.x, c.number, 0));
    if (c.first || a.w > 2) { // after two seconds from the beginning
        a = float4(v.from, r);
        b = float4(cos(r * 6.28), 3 + r, sin(r * 6.28), 0);
    }
    b.y -= 9.8 * c.dt;
    a += float4(b.xyz, 1) * c.dt;
    return c.id.y == 0 ? a : b;
}

void speck(inout Speck s, Values v) {
    s.pos = s.row(0).xyz;
    s.trail = s.row(1).xyz * .02;
    s.size = .01;
    s.color.rgb = v.color * saturate(2 - s.row(0).w);
}
```

```toml
[[compute]]
name = "drops"
shader = "drops"
size = [4000, 2]
specks = 4000
```

All cells of a step are computed at the same time and see each other as they were. So both rows of a column do the same sum here, and each keeps its half. `skald recipe fireflies` is a finished one that follows a place and flees from another.

| Field of `s` | At first | Meaning |
|---|---|---|
| `id`, `count` | | Its number from 0, which is its column, and how many there are |
| `row(y)` | | The cell of its column in this row |
| `random`, `time`, `eye` | | 0 to 1, different for each and always the same; seconds; where the camera is |
| `pos` | 0, 0, 0 | Where it is, in metres in the world |
| `size` | 0.02 | Half its width in metres. 0: it is not there |
| `color` | white, 0 | Light that is added in `rgb`, and in `a` how much of what is behind is hidden, like the result of [`particle`](#particles) |
| `trail` | 0, 0, 0 | How far it reaches back from `pos`, in metres. Speed times a short time makes a streak |
| `soft` | 1 | 0 is a disc with a sharp edge, 1 a soft glow |

If the file has `particle` as well, that function draws them, with `uv` along the trail, `color` from here and `age` 0. Fog, glass and what stands in front are taken care of, as for all particles. They are not sorted: things that glow do not mind, dense smoke does, make it an [effect](effects.md). They cast no light, and rays do not see them. A step has at most 65,536 of them, one for each column.

## The whole picture

`shaders/ink.slang`:

```c
struct Values {
    float3 ink = float3(.05, .04, .06); // colour of the lines
    float width = 1.5; // in pixels
    float wash = .4; // how much colour is lost
}

float3 screen(Pixel p, Values v) {
    float2 e = p.texel * v.width;
    float3 n = p.normal_at(p.uv);
    float turn = 0, jump = 0;
    for (int k = 0; k < 4; k++) {
        float2 at = p.uv + e * float2(k == 0 ? 1 : k == 1 ? -1 : 0, k == 2 ? 1 : k == 3 ? -1 : 0);
        turn = max(turn, 1 - dot(n, p.normal_at(at)));
        jump = max(jump, p.distance_at(at) / p.distance - 1);
    }
    float drawn = p.sky ? 0 : max(smoothstep(.2, .6, turn), smoothstep(.02, .06, jump));
    float grey = dot(p.color, float3(.3, .6, .1));
    return lerp(lerp(p.color, float3(grey), v.wash), v.ink * p.white, drawn);
}
```

`scenes/yard.toml`:

```toml
[[screen]]
shader = "ink"
strength = 0
```

```lua
world:screen("ink", 1, 2)                        -- there after two seconds
world:screen("ink", { ink = v3(0.3, 0, 0) })     -- other values
if world:screen("ink") > 0 then … end            -- how strong it is right now
```

| Key of `[[screen]]` | Default | Meaning |
|---|---|---|
| `shader` | required | A shader with `float3 screen(Pixel p, Values v)`, with `at = "light"` one with `float3 light(Lit l, Values v)`, with `picture` one with `float4 draw(Pixel p, Values v)` |
| `name` | that of the shader | How scripts call it |
| `at` | `"after"` | [Where in the picture](#where-it-runs) it runs: `"after"` last, in the colours of the screen, `"before"` before upscaling, in the light of the scene, `"solid"` before water, glass and particles, `"light"` [instead of the engine's light](#light-of-your-own) |
| `strength` | 1 | How much of the picture it replaces. At 0 it does not run and costs nothing |
| `picture` | | It writes into [a picture of its own](#several-steps) instead of the screen |
| `repeat` | 1 | How many turns in a row, up to 32. Each one sees the result of the one before, in `p.color`, with `picture` in `p.old(uv)` |
| `limit` | 0 | [Milliseconds](#what-a-step-may-cost) it may take, 0 to 100. 0 is no limit |
| `values` | | For `struct Values` |

| Field of `p` | Meaning |
|---|---|
| `uv`, `id` | Place in the picture, 0 to 1 from the upper left, and as the number of the pixel |
| `color` | What is there so far. Several steps follow each other in the order of the scene |
| `size`, `texel` | Of the picture in pixels, and of a pixel in `uv` |
| `distance`, `world`, `view` | To what is seen there, in metres, its place in the world, and the direction from the eye |
| `eye` | Where the camera is |
| `time`, `dt` | Seconds, and how many since the last picture, 0 while the game is paused |
| `sun`, `sun_dir` | Light of the sun or the moon, without shadow, and the direction to it |
| `sky` | Nothing solid is there. Then `distance` is very large |
| `white` | How bright white is. 1 with `"after"`, elsewhere it follows the exposure |
| `at(uv)` | The picture somewhere else, as it was before this step |

### Where it runs

| `at` | The picture holds | Colours | Good for |
|---|---|---|---|
| `"solid"` | All that is solid, with light, sky and fog. Water, glass, particles and glare come afterwards and lie on top of it | Light of the scene | Lines on walls and people that smoke, glass and water still cover |
| `"before"` | All of the scene | Light of the scene. What is bright there glows and blinds afterwards | Outlines, flickering air, all that should be smoothed |
| `"after"` | The developed picture in full size | Of the screen, 0 to 1 | Large pixels, few colours, a wound, a vignette |

With `"solid"` and `"before"` the picture is smaller and moves by parts of a pixel from frame to frame, upscaling smooths that: patterns finer than a pixel do not belong there. Menus and texts are drawn later than all of them. `world.fade` was applied before `"after"`. `[[screen]]` and `[[compute]]` are for 3D scenes.

### What is seen there

Each of these takes a place in the picture, `p.uv` for this pixel:

| | Meaning |
|---|---|
| `distance_at(uv)`, `world_at(uv)`, `normal_at(uv)` | How far away it is, where in the world, and where it faces. The normal is 0 in the sky |
| `base_at(uv)` | Colour of the material, without light. Black in the sky |
| `rough_at(uv)`, `metal_at(uv)` | Roughness and metal of the material |
| `lit_at(uv)` | Whether the sun arrives there, 0 in the shadow, 1 in the sun |
| `around_at(uv)`, `mirror_at(uv)` | All other light that arrives there, and what a mirror would show there |
| `motion_at(uv)` | How far it moved over the picture since the last frame, in `uv`. A step back along it, `p.at(p.uv - p.motion_at(p.uv))`, shows where it came from |
| `thing_at(uv)` | A number that is different for each entity, 0 for the sky and for grass. Good for comparing: a line belongs where it changes |
| `mark_at(uv)` | What the game wrote into `mark` of that entity, 0 to 255 |

Glass, water and particles are in the picture, but not in these: they belong to what is solid behind them.

A card without ray tracing keeps less about each pixel. `base_at` is then the finished picture at that place, `metal_at` is 0, `lit_at` is 1, `around_at` and `mirror_at` are the light of the sky from that side. All others are the same.

`mark` is how the game tells the picture what a thing means. It costs nothing until a shader asks:

```lua
chest.mark = 1                      -- outlined as something to use
for _, e in world:all("guard") do e.mark = if alarm then 3 else 0 end
```

`skald recipe outline --save` draws a line around everything with a mark, in one of three colours. A scene can set `mark` as well, and what hangs on an entity, like a sword, takes its mark.

In the [editor](editor.md), **Object** › **Shaders of the game** adds any of them to the scene. The inspector shows the shaders that fit and a field for each value, there as well as for materials. The panel [*Shaders*](editor.md#shaders) is for writing them: the text with its errors, a picture on a ball or on a thing of the scene, and buttons to use it.

## Several steps

Much of what looks good over a picture cannot be said for one pixel alone: a glow needs a blurred picture, a line around a thing the way to its edge, a trail what was there before. For that a step can write into a picture of its own, and other steps read it. `shaders/glow.slang`:

```c
struct Values {
    Picture soft; // written by `draw`, read by `screen`
    float from = 1.2; // how bright something has to be to glow, 1 is white
    float power = .6; // 0 to 2
}

float4 draw(Pixel p, Values v) {
    if (p.turn == 0) return float4(max(p.color - p.white * v.from, 0), 1);
    float2 e = p.texel * (p.turn + .5);
    return (p.old(p.uv + e) + p.old(p.uv - e) + p.old(p.uv + float2(e.x, -e.y)) + p.old(p.uv - float2(e.x, -e.y))) / 4;
}

float3 screen(Pixel p, Values v) { return p.color + v.soft.at(p.uv).rgb * v.power; }
```

`scenes/yard.toml`:

```toml
[[screen]]
name = "soft"
shader = "glow"
at = "before"
picture = { size = 0.25 }
repeat = 6
limit = 0.4

[[screen]]
shader = "glow"
at = "before"
```

Steps run in the order in which they stand in the scene, first all with `at = "solid"`, then `"before"`, then `"after"`. `draw` gets the same `p` as [`screen`](#the-whole-picture) and returns four numbers that mean whatever you like. `p.uv` goes from 0 to 1 over its own picture, `p.size` and `p.texel` are those of its own picture, and `p.color` is the screen at that place.

| Key of `screen.picture` | Default | Meaning |
|---|---|---|
| `size` | 0.5 | A part of the screen, more than 0 up to 1, or pixels like `[512, 512]`, at most 4096 |
| `format` | `"light"` | What a pixel holds. `"light"`: four numbers from −60,000 to 60,000 with about three digits. `"color"`: four numbers from 0 to 1, half the memory. `"number"`: a single exact number. `"numbers"`: four numbers, each exact, for places and distances |

`picture = {}` takes both defaults.

| Only with `picture` | Meaning |
|---|---|
| `p.old(uv)` | Its own picture as it was after the last turn. In the first turn: as the last frame left it. That is its memory |
| `p.old_cell(id)` | A single pixel of it, `p.old_cell(p.id + int2(1, 0))` |
| `p.turn`, `p.turns` | Which turn this is, from 0, and how many `repeat` asks for |
| `p.first` | Nothing is in it yet: the scene has just begun, or the camera has jumped. `p.old` is 0 then |

Every shader of the game can read such a picture: steps, materials, water, particles, `cell`. It writes `Picture name;` into its `struct Values`, and gets the picture of the `[[screen]]` with that name. With `values = { soft = "other" }` it reads another one, so one blur serves for many things. Whoever comes before the step, like every material, sees what the last frame left.

| Call of a `Picture` | |
|---|---|
| `at(uv)` | Soft between pixels, 0 to 1 over the picture |
| `cell(id)` | A single pixel |
| `size`, `texel()` | Its pixels, and one of them in `uv`. `size.x == 0`: this scene has no such picture, then everything is 0 |

In a file with both functions the picture is empty for its own `draw`, that is what `p.old` is for.

A picture that remembers has to forget at the same speed on every computer. So count with `p.dt`:

```c
float4 draw(Pixel p, Values v) {
    float stays = p.first ? 0 : exp(-p.dt / .3); // a third is left after .3 seconds
    return float4(lerp(p.color, p.old(p.uv - p.motion_at(p.uv)).rgb, stays), 1);
}
```

When the size of the window or `quality.scale` changes, what is in it is carried over. It is not part of a saved game. On a split screen each camera has its own, and with `strength = 0` it is given back to the graphics card. At most 16 in a scene. `skald recipe` lists finished ones: `glow`, `halo`, `afterimage`, `tilt_shift`.

### What a step may cost

`skald perf` shows every step by its name, `[[screen]] soft` or `[[compute]] ripples`, and under `shaders_of_the_game` next to its limit. `limit` is there for the computers of others. If a step takes longer than its `limit` for a second:

- A `picture` whose `size` is a part of the screen gets half as wide and half as high, at most twice. The log says so once. A film, `skald shot` and the pictures of tests keep the full size, they look the same everywhere.
- Everything else gives one warning with the measured time. A step that computes a game's waves cannot leave out half of them.

It stays that way until the scene is loaded again, so nothing jumps to and fro. As a measure: at 60 frames per second a frame has 16 ms, and the engine takes most of them.

### Rays of your own

`screen`, `draw` and `cell` can ask what lies in some direction. This draws what is wet with a mirror of its own:

```c
float3 screen(Pixel p, Values v) {
    if (p.sky || p.rough_at(p.uv) > .3) return p.color;
    float3 n = p.normal_at(p.uv);
    Hit h = p.ray(p.world + n * .02, reflect(p.view, n), 20);
    if (!h.any) return p.color;
    float sun = p.free(h.world + h.normal * .02, h.world + p.sun_dir * 100) ? saturate(dot(h.normal, p.sun_dir)) : 0;
    return lerp(p.color, h.color * (p.sun * sun + p.around_at(p.uv)), .3);
}
```

| Call | |
|---|---|
| `p.ray(from, dir, far)` | The first thing in this direction, up to `far` metres away, 100 if left out |
| `h.any`, `h.distance`, `h.world` | Whether there is one, how far away, and where |
| `h.normal`, `h.color` | Where it faces, and the mean colour of its material without light |
| `p.free(a, b)` | Whether nothing solid stands between two places |
| `c.ray(from, dir, far)` | In a `cell`: metres to the next thing, −1 if there is none |
| `c.sight` | In a `cell`: whether `c.ray` works right now. In the first frame of a scene it does not, then keep what was there |

Start a little above the surface, or the ray hits where it comes from. A `cell` is computed before the new frame, so it feels the things where they were a frame ago, and takes leaves as closed. Glass and particles are not in the way of any of them.

One ray per pixel over the whole screen costs about as much as the shadow of the sun. Take a `picture` with `size = 0.5` for more, and a `limit`. Materials cannot send rays, because every ray that hits them would send another one.

## Light of your own

A step over the picture sees colours that are already lit. For a look with a light of its own, bands instead of gradients, coloured shadows, strokes of a pen, that is too late. `light` is asked at the place where the engine puts material and light together, for every pixel that shows something solid, with both still apart. `shaders/drawn.slang`:

```c
struct Values {
    float3 shade = float3(.5, .55, .8); // colour of the shadows
}

float3 light(Lit l, Values v) {
    // The sun is either there or not
    float sun = step(.5, l.lit * saturate(dot(l.normal, l.sun_dir) * 3));
    return l.color * (l.sun * sun + l.around * lerp(v.shade, float3(1), sun)) + l.glow;
}
```

`scenes/yard.toml`:

```toml
[[screen]]
shader = "drawn"
at = "light"
```

`world:screen("drawn", 0.5, 2)`, `strength`, `values` and saved games work as for any other `[[screen]]`: at half its strength, the picture is half drawn. The scene stays a scene in every other way. Lamps, sun, shadows, bounced light and reflections are computed as always, and only what becomes of them is yours.

| Field of `l` | Meaning |
|---|---|
| `color`, `rough`, `metal` | Of the material, without light |
| `normal` | In the world, with the relief of the texture |
| `sun`, `sun_dir` | Light of the sun or the moon, without shadow, and the direction to it |
| `lit` | How much of it arrives, 0 in the shadow, 1 in the sun |
| `around` | All other light that arrives: lamps, sky, and what the surroundings throw back |
| `mirror` | The reflection, as strong as this material shows it |
| `glow` | What shines by itself |
| `usual` | What the engine makes of it. `return l.usual;` changes nothing. With several of these steps, the next one gets the result of the one before |
| `ao` | 0–1, how open the place is. `around` and `mirror` already contain it |
| `world`, `eye`, `distance` | The place in the world, that of the camera, and the metres between them |
| `view` | Direction to the eye |
| `uv`, `id` | Place in the picture, 0 to 1 from the upper left, and as the number of the pixel |
| `white` | How bright white is. It follows the exposure |
| `time` | Seconds |

A plain surface is `l.color * (l.sun * l.lit * saturate(dot(l.normal, l.sun_dir)) + l.around) + l.mirror + l.glow`, start from there. Lamps are in `around` and have no direction any more, so bands of lamp light come from its brightness, compared to `l.white`.

Fog and fire come afterwards and lie on top. Sky, water, glass, particles and what a mirror shows keep the light of the engine: a shader with [`water`](#water), [`particle`](#particles) or a [`veil`](#shields-ghosts-and-light) brings them to the same look, and a `[[screen]]` with `at = "before"` covers all of it at once. A scene without such a step runs the engine's own light, with nothing added.

`skald recipe toon --save` is a drawn film with bands, highlights and a rim, `skald recipe hatch --save` a pen drawing with strokes that lie on the surfaces. For large pixels take `skald recipe retro`, it works on the finished picture.

## Mistakes

`skald dev` compiles a changed shader beside the running game and puts it in when it is ready, after seconds or, if [many programs](#how-it-works-and-its-limits) need it, minutes. Until then the old one is shown, and `skald change` says what it waits for. A mistake is reported with file and line of your shader, and the last working one keeps running. If it is already broken when `skald dev` or the editor starts, the game starts anyway: the material, the particles or the water look as they would without a shader, the message names file and line, and the shader appears as soon as you save the repaired file. `skald state` shows the message under `file_error`. What the messages mean and what to do about them is in [What went wrong?](first-shader.md#what-went-wrong). `skald check` compiles all of them and compares every material, every effect, `[[water]]`, `[[compute]]` and `[[screen]]` with its shader. It needs no graphics card. `skald build` packs them compiled, a finished game contains no compiler.

## How it works, and its limits

Skald first notes for every pixel only which triangle is there, and computes the materials afterwards. Rays for shadows, reflections and bounced light hit the same materials on another way, and the light that a surface throws back is stored. A shader that is only known to the picture would look different in a mirror and colour nothing around it. That is why your functions become part of every one of these steps.

From all shaders of a game the engine writes one source text with a `switch`, and compiles second versions of those of its own steps that ask for a material. They are used only by games that have a shader. All other games run exactly the steps they had before, with no additional pipeline and no additional branch. In a game with shaders, the picture computes the affected things in a pass of their own, and the pass for all others stays as it was. That pass asks for the ground and for things at two places, and a [landscape](land.md#ground) has one more pass. A shader stands only where a material uses it: one with `special = "terrain"` at the first, one of a `[[ground]]` in the pass of the landscape, all others at the second. If no material uses it, it stands nowhere and costs nothing. If you give a shader its first material of another kind while the game runs, these three passes are compiled once more, the ones with rays are not.

We decided against a step per shader over marked tiles, the way [glass](transparency.md) finds its pixels: rays need the `switch` in any case, and a second path for the picture alone would be a second place where the two could differ.

What follows from it:

- **Every scene draws with its own shaders only.** The picture gets a program with just the shaders that the scene wears, so a shader of another scene costs it nothing. If a script brings a material that the scene does not name, its things show the plain material until the program with all shaders is made, so name such materials and models under [`preload`](scene-format.md). The ground of a land has a program of its own with just the shaders of that land. In there every line counts for the whole ground, also one behind an `if` that is never true, so a pattern that only one land needs belongs into a shader that only this land wears.
- **Every ray may run your shader.** Keep `surface` cheap and use `if (p.ray)` to leave out details nobody sees in bounced light. It also decides how long the first start after a change takes: the driver compiles your functions into eight pipelines that trace rays. With many variants full of patterns that was four and a half minutes on an Intel Arc A750, and under two after `surface` returned a plain colour at once for `p.ray`. The log names every pipeline the driver needs more than 5 seconds for, `SKALD_COLD=1` shows [the first start](shipping.md#the-first-start-on-another-computer) as often as you like.
- **Layers cost more than most shaders.** A pixel whose material has `layers`, `paint`, `fabric`, `groom` or `pores`, that lies under a decal, or that takes [contact](materials.md#contact-with-the-ground) with the ground is drawn with a larger step than one without. This is decided pixel by pixel, so a road without layers stays cheap even if another material of the game has them, and one whose layers all have a [`far`](materials.md#layers-that-end-at-a-distance) is cheap beyond it. If a shader has `move`, this also counts for the other materials of its thing, because all parts of it are drawn together: a wheel with a moving tyre and a painted rim takes the larger step for the rim. `skald perf savings --of materials_slim` shows what it is worth in your view.
- **A shader that paints everything itself takes the smallest program.** Things that stand still or move as a whole and whose material has no texture (no `a` at all, or `a = { set = "" }`), no second layer, no `special`, `cutout`, `wear`, `folds`, `moss` or `pane` get a much smaller program. With [`shader_paints = true`](#a-shader-that-paints-the-whole-surface) they may have a texture, `cutout` and `relief`, and the wind may move them. A road with `special = "road"` gets it too if its shader reads `p.rubber` or `p.dry`: it keeps the marks of tyres and the dry line. It needs no setting: the look is the same, and until the driver has made it the usual one draws them. A `set` counts even if your shader paints over all of it: the texture is what `s` holds when `surface` begins, and the engine cannot know that you do not need it. If the shader reads its pictures itself, write `shader_paints = true` or leave `a` out. The gain depends on how much of the picture such surfaces fill. In one scene, leaving `a` out took 2.2 to 2.4 ms off `materials` at four places, 6.6 → 4.4 ms at one of them, and the picture looked the same (Arc A750, 1080p, scale 0.67). `a` without `set` wears the texture `rock`, so give mirrors and bounced light their colour with `a = { set = "", tint = [0.3, 0.3, 0.35], rough = 0.8, metal = 0 }`. [`skald perf`](performance.md#reading-skald-perf) names every material in view that misses the smallest program, and why.
- **The driver compiles every variant for itself.** Eleven variants that share a file and differ in a color and a pattern cost it eleven times the work, one variant with `int kind` in its `Values` and an `if` for the few lines that differ costs it once. Noise in three dimensions that is computed for every pixel is long code as well: a [`[[screen]]`](#several-steps) with a `picture` of its own can compute it once, slice by slice, and every shader reads it from there. Both together took the largest pipeline of a game from 170 to 21 seconds (Arc A750), and the frame took as long as before.
- **A fixed table may be read with a changing index.** `static const uint TABLE[256] = { … }` can stand in your file and be read as `TABLE[i]`, also in a loop. The engine keeps one copy for all places that read it. Values that a short formula gives are still a bit faster without a table: with one table of 256 and five of up to 24 entries, a frame took 8.6 ms, with formulas in their place 7.8 ms (Arc A750, 1080p).
- **`#pragma rays plain`**, a line of its own in the file, keeps rays out of `surface` and `hole` altogether: they see only the material around the shader. Give it a colour for them, `a = { set = "", tint = [0.3, 0.3, 0.35], rough = 0.8, metal = 0 }`; without `a` it is white. A file with this line is in no pipeline with rays, so a change to it compiles only the passes that draw materials: for a road on an Intel Arc A750 those took the driver 28 and 38 seconds, the ones with rays that are left out 31 to 225 seconds each. If every shader for materials in the game says so (and none has a [`decal`](#decals)), the pipelines with rays are the ones of the engine. The driver is done sooner, and all light gets cheaper, because the mere presence of the code slows every ray down: 4.3 instead of 6.0 ms in a snowy forest with a dozen materials of its own, 21.5 → 19.8 ms for the frame (Arc A750, 1080p). A single file without the line brings the cost back. Leave it out where a mirror or light has to see holes or patterns. On a [`veil`](#shields-ghosts-and-light) you still see the shader, also through other glass. Mirrors, bounced light and beams in fog take the veil as `materials.toml` describes it, with its `opacity` and `emissive`: a glow with `add = true` whose light comes from the shader alone is not there for them, and `opacity = 0` leaves out any other veil. Then write `s.opacity` in `surface` instead of multiplying it. The one program that draws veils keeps the shader, all others are free of it.
- **Write `s.normal` in one place.** Collect the slopes of your branches in a number and write the normal once at the end of `surface`. A ground that wrote it in three branches one inside the other showed white dots on an Intel Arc A750, although every branch wrote the right value.
- **Stored light** learns a changed value within about a second, like a lamp that is switched on.
- **A changed shader** takes seconds to minutes, a changed value none. The driver keeps what it has compiled: a text that was there before comes back at once.
- **`move`**: shadows and reflections follow for the 48 nearest parts of things within 40 m, up to 200,000 triangles. Every ray has to be ready for moved points as soon as one shader of the game has a `move`, no matter where it is used: in a scene full of trees that took 2 ms (Arc A750, 1080p). Without a `move` in the whole game it costs nothing. Beyond that, and for copies from [`[[scatter]]`](scene-format.md) without `collide`, they show the shape at rest. Physics does not know about it either. Triangles stay whole: a coarse mesh moves coarsely, and at hard edges, where a corner has two normals, moving along the normal opens a gap. Move along `p.world - p.at` or a fixed direction there.
- **`hole`**: seen by the picture, the sun, lamps, reflections and bounced light. Rain, contact with the ground and particles that hit something take the surface as closed.
- **Particles and ribbons** are not seen by rays, with a shader as little as without. In [2D scenes](2d.md) they keep the look of the engine.
- **Veils**: mirrors and bounced light see what your shader draws, unless it says `#pragma rays plain`. Shadows take the `opacity` from `materials.toml`, and beams in fog do not see it.
- **`screen`**, **`draw`**, **`light`** and **`cell`** are computed without neighbours on the screen: `ddx`, `fwidth` and the like do not exist there. Use `p.texel`, `l.distance` and `c.size`.
- Not together with `glass`, `fur`, `groom` or a `special` for skin, eyes, teeth, hair and paint. `skald check` says why and what to use instead. Not `relief` together with `move` or `hole`.
