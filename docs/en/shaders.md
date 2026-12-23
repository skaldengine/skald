# Shaders of your own

A game can bring its own shaders. They are small text files in [Slang](https://shader-slang.org), a language close to HLSL, in `shaders/` of the game or of one of its [packages](packages.md). A file only holds the functions you need. There is nothing to include, no vertex layout and no pipeline to describe: the engine calls the functions wherever the surface shows up.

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

## Mistakes

`skald dev` compiles a changed shader within seconds and puts it into the running game. A mistake is reported with file and line of your shader, and the last working one keeps running. `skald check` compiles all of them and compares every material with its shader. It needs no graphics card. `skald build` packs them compiled, a finished game contains no compiler.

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
- Not together with `glass`, `veil`, `decal`, `fur` or a `special` for ground, skin, eyes, teeth, hair, roads and paint, and not for the [ground of a landscape](land.md#ground). Its plants and models take one. Not `relief` together with `move` or `hole`.
