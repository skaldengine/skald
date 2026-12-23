# Shaders of your own

A game can bring its own shaders. They are small text files in [Slang](https://shader-slang.org), a language close to HLSL, in `shaders/` of the game or of one of its [packages](packages.md). A file only holds the functions you need. There is nothing to include, no vertex layout and no pipeline to describe: the engine calls the functions wherever the surface shows up.

| To draw | Write | Named in |
|---|---|---|
| [A surface](#a-material), moved points, holes | `surface`, `move`, `hole` | `materials.toml` |
| [Something you can see through](#shields-ghosts-and-light) | `surface` | `materials.toml`, with `veil` |
| [Particles](#particles) | `particle` | `effects/*.toml` |
| [Trails, bolts, rings, tracers](#ribbons) | `ribbon` | `fx:trail{…}` and its siblings |

One file may hold several of them. [Values](#values), `Image` and the helpers are the same everywhere.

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

`wear` is 0 for such a material unless you set it.

### The functions

Write at least one of them. Names and order of the parameters are fixed.

| Function | |
|---|---|
| `void surface(inout Surface s, Point p, Values v)` | What the surface looks like |
| `float3 move(Point p, Values v)` | How far this point moves, in metres in the world. Shadows, reflections and motion blur follow, and the normal is computed anew |
| `bool hole(Point p, Values v)` | `true` where there is nothing. Light falls through |

### Values

Every line of `struct Values` is one value: `float`, `float2`, `float3`, `float4`, `int`, `bool` or `Image`, at most 32, with a default in plain numbers. The comment behind it is shown in the editor. An `Image` is the name of a [texture set](scene-format.md#materials):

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

All but the first parameter can be left out. An image that is not set is white and flat.

### What a point knows

| Field of `p` | Meaning |
|---|---|
| `world`, `local` | Place in the world and in the model at rest, metres |
| `normal`, `view` | Normal of the mesh, and the direction to the eye. For a ray: to where it came from |
| `uv`, `color` | From the model |
| `distance` | To the camera, metres |
| `time`, `seed` | Seconds, and a number from 0 to 1 that differs from thing to thing |
| `at`, `size` | Where the thing stands, and its scale |
| `ray` | `true` in reflections and bounced light |
| `p.pixel()` | Width of a pixel here in metres. Fade out patterns that are finer, they flicker |

| Field of `s` | Meaning |
|---|---|
| `color` | Linear, 0 to 1 |
| `normal` | In the world, it need not be normalised |
| `rough`, `metal`, `ao` | 0 to 1 |
| `glow` | Light it gives off, like `emissive` of a material |
| `opacity` | Only with [`veil`](#shields-ghosts-and-light): 0 is not there, 1 hides what is behind |

Helpers: `noise(p)` and `fbm(p, octaves)` 0 to 1, `random(p)` fixed for a place, `cells(p)` distances to the nearest and second nearest core, `edge(p, power)` 1 at the rim and 0 in the middle, `rotate(p, degrees)` for `float2`, and everything Slang brings, `lerp`, `smoothstep`, `saturate`, `sin` and so on. Shared functions go into a file without any of the functions above, and are used with `#include "tools.slang"`.

### From a script

```lua
local block = world:find("block")
block:shade{ melt = 0.5 }                 -- this one thing, other values stay
block:shade{}                             -- back to materials.toml
print(block:shade())                      -- what scripts have set here, or nil

world:shade("ice", { rim = v3(1, 0, 0) }) -- the material everywhere
```

In a scene, `shade = { melt = 0.5 }` in an `[[entity]]` or `[[place]]` does the same for one thing or one group.

Values may change in every frame, that compiles nothing. Those of a thing go before those of a material, those before `materials.toml`. Both are part of a saved game. An `Image` can be exchanged as well, but the texture set has to be used by some material of the scene, otherwise it is not loaded and shows white.

On the command line: `skald set material.ice.values.melt 0.5`, `skald set block.shade.melt 0.5`.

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

`s` arrives with what `veil` gives: its pattern in `opacity`, the colour of the layer and `emissive`. Colour and glow count as much as `opacity` says, so where it is 0 there is nothing. `add`, `soft`, `edge` and `distort` keep working. `normal`, `rough`, `metal` and `ao` have no effect. `move` and `hole` are not possible here: put `move` into the mesh or the animation, and set `opacity` to 0 for a hole. The shadow of a veil is as dense as its `veil.opacity`, whatever the shader draws.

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

`look` of the [emitter](effects.md#write-one) still decides how the square stands: `leaf`, `shard` and `paper` turn over in space, `flame` stands upright, and with `stretch` it lies along the way it flies. All others face the camera. It does not go together with `haze`, `shock` and `model`. The trail behind a particle keeps the look of the engine.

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

## Mistakes

`skald dev` compiles a changed shader within seconds and puts it into the running game. A mistake is reported with file and line of your shader, and the last working one keeps running. `skald check` compiles all of them and compares every material and every effect with its shader. It needs no graphics card. `skald build` packs them compiled, a finished game contains no compiler.

## How it works, and its limits

Skald first notes for every pixel only which triangle is there, and computes the materials afterwards. Rays for shadows, reflections and bounced light hit the same materials on another way, and the light that a surface throws back is stored. A shader that is only known to the picture would look different in a mirror and colour nothing around it. That is why your functions become part of every one of these steps.

From all shaders of a game the engine writes one source text with a `switch`, and compiles second versions of those of its own steps that ask for a material. They are used only by games that have a shader. All other games run exactly the steps they had before, with no additional pipeline and no additional branch. In a game with shaders, the picture computes the affected things in a pass of their own, and the pass for all others stays as it was.

We decided against a step per shader over marked tiles, the way [glass](transparency.md) finds its pixels: rays need the `switch` in any case, and a second path for the picture alone would be a second place where the two could differ.

What follows from it:

- **Every ray may run your shader.** Keep `surface` cheap and use `if (p.ray)` to leave out details nobody sees in bounced light.
- **Stored light** learns a changed value within about a second, like a lamp that is switched on.
- **A changed shader** takes some seconds, a changed value none.
- **`move`**: shadows and reflections follow for the 48 nearest parts of things within 40 m, up to 200,000 triangles. Beyond that, and for copies from [`[[scatter]]`](scene-format.md) without `collide`, they show the shape at rest. Physics does not know about it either. Triangles stay whole: a coarse mesh moves coarsely, and at hard edges, where a corner has two normals, moving along the normal opens a gap. Move along `p.world - p.at` or a fixed direction there.
- **`hole`**: seen by the picture, the sun, lamps, reflections and bounced light. Rain, contact with the ground and particles that hit something take the surface as closed.
- **Particles and ribbons** are not seen by rays, with a shader as little as without. In [2D scenes](2d.md) they keep the look of the engine.
- **Veils**: mirrors and bounced light see what your shader draws. Shadows take the `opacity` from `materials.toml`, and beams in fog do not see it.
- Not together with `glass`, `decal`, `fur` or a `special` for ground, skin, eyes, teeth, hair, roads and paint. Not `relief` together with `move` or `hole`.
