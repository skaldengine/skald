# Your first shader

A shader is a small program that says how a surface looks, at every single point of it. In Skald it is a text file with one function. This page takes you from nothing to a cube with running light in about five minutes. You need no knowledge of graphics cards, and there is no pipeline, no vertex layout and nothing to include.

All that a shader can do is in [Shaders of your own](shaders.md).

## In five minutes

### 1. A cube to work on

```sh
skald new glow --kind empty
cd glow
skald dev
```

A cube turns in the window. Leave it open: everything below shows up in it as soon as you save a file. The first line of every example says where it belongs.

### 2. The shader

Make the folder `shaders/` in the game, and in it the file `pulse.slang`:

```c
// shaders/pulse.slang
void surface(inout Surface s, Point p, Values v) {
    float wave = sin(p.local.y * 40);
    float lit = smoothstep(.8, 1, wave);
    s.glow = float3(6, 1.5, .2) * lit;
}
```

`p` is the point: where it is, which way it faces, what time it is. `s` is the surface as the material gives it: colour, roughness, metal, light. Change what you like, the rest stays.

`v` holds values of your own, step 5 adds some. It has to stand there from the beginning.

### 3. Wear it

In `materials.toml`, one line more for the cube:

```toml
# materials.toml, instead of the section [cube]
[cube]
a = { set = "paint", size = 1.0, tint = [1.35, 0.45, 0.10] }
b = { set = "steel", size = 0.6 }
shader = "pulse"
```

Save. The first shader of a game takes longer than all later ones, because the engine builds versions of its own steps that know it. Then the cube wears glowing bands. They light the ground as well, and a mirror would show them.

`glow` is light, not paint, and may be far above 1: weak at 1, a lamp at 5 to 20.

### 4. Let it move

`p.time` counts seconds. Move the wave with it:

```c
// shaders/pulse.slang, change this line
    float wave = sin(p.local.y * 40 - p.time * 3);
```

### 5. Values instead of numbers

Numbers you want to play with belong into `struct Values`, above the function. This is the whole file again:

```c
// shaders/pulse.slang
struct Values {
    float3 light = float3(6, 1.5, .2); // colour of the bands
    float bands = 6; // per metre
    float speed = .5; // how fast they rise, in metres per second
}

void surface(inout Surface s, Point p, Values v) {
    float wave = sin((p.local.y - p.time * v.speed) * v.bands * 6.283);
    float lit = smoothstep(.8, 1, wave);
    s.glow = v.light * lit;
}
```

Now they can be set from everywhere, and none of it compiles anything:

| Where | How |
|---|---|
| For the material | `values = { bands = 12 }` below `shader = "pulse"` |
| Trying it out | `skald set material.cube.values.bands 12` |
| Comparing | `skald variants material.cube.values.bands 3,6,12` |
| In the editor | `skald edit`, click the cube: a field for each value, with the comment beside it. The panel [*Shaders*](editor.md#shaders) shows the text, a picture and the values side by side |
| For one thing | `shade = { bands = 12 }` in its `[[object]]` |
| From a script | `cube:shade{ bands = 12 }` |

### 6. Play with it

In the script of the scene:

```lua
-- scripts/start.luau, directly below function tick(dt)
    cube:shade{ light = v3(1, 3, 8) * (1 + math.sin(time.now * 4)) }
```

The light turns blue and breathes. `cube` is the thing that the script has found further up.

### 7. Holes

A second function in the same file. Where it says `true`, there is nothing:

```c
// shaders/pulse.slang, add at the end
bool hole(Point p, Values v) {
    return noise(p.local * 5) < .4;
}
```

The sun falls through the holes, and the shadow has them too. Write `two_sided = true` at the material to see the walls from inside.

A third function, `move`, shifts points. It is in [The functions](shaders.md#the-functions).

### 8. Is everything right?

```sh
skald look --at cube    # a picture
skald check             # compiles all shaders, compares all values
```

## Ready to take along

Small shaders that games often need. `skald recipe` lists them, `skald recipe hologram` prints one, and with `--save` it goes into `shaders/` of your game. In the editor they are behind the plus of the panel [*Shaders*](editor.md#shaders). The first lines of each file say how to use it.

| | What it is | Goes on |
|---|---|---|
| `comic` | Light in steps, ink outlines | The whole picture |
| `retro` | Large pixels, few colours | The whole picture |
| `toon` | Light in bands, coloured shadows, a bright rim | The light of a scene |
| `hatch` | A pen drawing, strokes for the shadows | The light of a scene |
| `outline` | A line around the things a script marks | The whole picture |
| `underwater` | Red goes first, light dances on the ground | The whole picture |
| `heat` | Flickering air above a fire or an engine | The whole picture |
| `glow` | What is bright shines beyond its edge, as wide as you like | The whole picture |
| `halo` | A wide, soft line of light around the things a script marks | The whole picture |
| `afterimage` | Marked things leave fading copies behind | The whole picture |
| `scan` | A ring of light runs over the ground and shows shapes behind it | The whole picture |
| `water_light` | The dancing net of light below waves, on every surface | The whole picture |
| `rain_glass` | Drops run down the lens | The whole picture |
| `tilt_shift` | Sharp in a strip, soft above and below, like a toy | The whole picture |
| `speed_lines` | Strokes from the edge towards a place | The whole picture |
| `wound` | Blood from the edges, the less life, the more | The whole picture |
| `glitch` | The picture tears into blocks for moments | The whole picture |
| `crt` | An old television with a round glass | The whole picture |
| `old_film` | Brown, scratched, trembling | The whole picture |
| `oil` | Strokes of a brush instead of details | The whole picture |
| `night_vision` | Green and grainy, lights the way itself | The whole picture |
| `thermal` | Warm things glow, all else is blue | The whole picture |
| `life` | Cells that live and die, the Game of Life | A material and a `[[compute]]` |
| `waves` | Rings run out where something falls in | A material and a `[[compute]]` |
| `fireflies` | Thousands of lights that follow a place and flee | A `[[compute]]` |
| `asphalt` | A race track with tyre marks and a line that cars drive dry | A material with `special = "road"` |
| `bricks` | A wall without a texture: clean, mossy, or with bricks missing | A material |
| `dissolve` | Burns away with a glowing edge | A material |
| `snowcap` | Snow, moss or ash on all that faces up | A material |
| `xray` | Walls open in front of the hero | A material |
| `triplanar` | Two textures without UVs, one on the sides, one on top | A material |
| `marble` | Veins through the whole stone | A material |
| `ice` | Cracks at several depths | A material |
| `gem` | Facets that break the light, sparks | A material |
| `pearl` | Colours that wander when you walk past | A material |
| `scales` | The skin of a snake or a dragon | A material |
| `velvet` | Bright at the edge, stroked by a hand | A material |
| `circuit` | Paths of light over dark metal | A material |
| `cosmos` | A window into a sky full of stars | A material |
| `rooms` | Rooms behind the windows of a flat wall | A material |
| `vines` | Climb over a thing while you watch | A material |
| `flag` | Cloth in the wind, held at one side | A material |
| `jelly` | Wobbles after a push | A material |
| `prototype` | Squares of one metre, for a level without textures | A material |
| `hologram` | Rising lines, a bright rim, flicker | A material with `veil` |
| `shield` | Invisible until it is hit, then a wave | A material with `veil` |
| `portal` | A whirl in a glowing ring | A material with `veil` |
| `rune` | A circle of light that draws itself onto the ground | A material with `decal` |
| `lava` | A drifting crust with glowing cracks | `[[water]]` |
| `toon_water` | Flat colours, a white line at the shore | `[[water]]` |

```sh
skald recipe hologram --save
```

They are yours then: change them as you like.

## Coming from another engine

| | Unity | Unreal | Godot | Skald |
|---|---|---|---|---|
| Language | HLSL, Shader Graph | Material Editor, HLSL in a Custom node | Godot shading language, VisualShader | [Slang](https://shader-slang.org), almost HLSL. For surfaces also [nodes in the editor](editor.md#shaders) |
| The surface | Fragment, Surface Description | Base Color, Roughness, … | `void fragment()` | [`void surface(…)`](shaders.md#the-functions) |
| Moving points | Vertex Position | World Position Offset | `void vertex()` | `float3 move(…)`: the way in metres in the world, plus `reach` in the material |
| Cutting out | Alpha clipping, `clip()` | Opacity Mask | `discard` | `bool hole(…)` |
| See-through | Surface Type Transparent | Translucent | `ALPHA` | [`veil`](shaders.md#shields-ghosts-and-light) and `s.opacity` |
| Glow | Emission | Emissive Color | `EMISSION` | `s.glow` |
| Smoothness | Smoothness | Roughness | `ROUGHNESS` | `s.rough` is 1 − smoothness |
| Parameter | `Properties` | Scalar, Vector Parameter | `uniform` | A line in [`struct Values`](shaders.md#values) |
| Variants | `#pragma multi_compile`, keywords | Static switches in material instances | `#ifdef`, a second file | [`#pragma variant`](shaders.md#variants-of-one-shader), all of them ready when the game starts |
| For one thing | `MaterialPropertyBlock` | Dynamic Material Instance, Custom Primitive Data | `instance uniform` | [`e:shade{…}`](shaders.md#from-a-script) |
| For all that wear it | `material.SetFloat` | Material Parameter Collection | `set_shader_parameter` | `world:shade("name", {…})` |
| Texture | `SAMPLE_TEXTURE2D` | Texture Sample | `texture(t, UV)` | `Image` in `Values`, `v.image.color(p)` |
| Without UVs | Triplanar | World Aligned Texture | Triplanar | `v.image.wrap(p, metres)` |
| Time | `_Time.y` | Time | `TIME` | `p.time` |
| Place in the world | `positionWS` | Absolute World Position | `MODEL_MATRIX * VERTEX` | `p.world`, in the model `p.local` |
| Rim light | Fresnel Effect | Fresnel | `dot(NORMAL, VIEW)` | `edge(p, 3)` |
| Noise | Gradient Noise, Voronoi | Noise | `FastNoiseLite` | `noise`, `fbm`, `cells`, `random` |
| Differs per thing | Object position | Per Instance Random | `INSTANCE_ID` | `p.seed`, 0 to 1 |
| The whole picture | Full Screen Pass | Post Process Material | `screen_texture` | [`[[screen]]`](shaders.md#the-whole-picture) |
| How light falls | Custom Lighting in Shader Graph | A shading model, built into the engine | `void light()` | [`float3 light(…)`](shaders.md#light-of-your-own), once for the whole scene |
| Memory | Custom Render Texture, compute shader | Render target | Compute shader | [`[[compute]]`](shaders.md#memory) |
| Decal | Decal shader graph | Deferred Decal material | `Decal`, without a shader | [`void decal(…)`](shaders.md#decals) |
| Water | Water Surface, or a graph of your own | Single Layer Water | A material on a plane | [`void water(…)`](shaders.md#water) on top of the water of the engine |
| Particles | Shader Graph in VFX Graph | Material in Niagara | Material of the particles | [`float4 particle(…)`](shaders.md#particles) |

What is different from what you are used to:

- **Metres and world space.** `p.normal` and `s.normal` are directions in the world, not in the tangent space of a texture.
- **Light is not yours to compute.** Say what the surface is, the engine lights it. There is no light loop and no unlit mode: black `color` and your colour in `glow` give that.
- **Reflections and bounced light run your shader as well.** That is why `ddx`, `ddy` and `fwidth` do not exist: a ray has no neighbours. `p.pixel()` is the width of a pixel in metres.
- **No keywords, no variants.** Use `if` and a value of the kind `bool`.
- **Nothing needs a mesh with UVs.** `p.local` and `wrap` work on everything.

## What went wrong?

A mistake never stops the game: the last working shader keeps running until the file is right. If there is none yet, because the file was already broken at the start, the material shows its plain surface until you save the repaired file. Dev mode shows the message, and so do `skald change` and `skald check`.

| Message | What to do |
|---|---|
| `there is no shader 'puls'. Write shaders/puls.slang … This game has: pulse` | The name in `materials.toml` is the name of the file without `.slang` |
| `undefined identifier 'smothstep'`, with file and line | A spelling mistake. The names of the helpers are in [What a point knows](shaders.md#what-a-point-knows) |
| `line 7: this function has to be …` | Parameters are missing or too many. The message contains the right line, copy it |
| `… has none of the functions the engine calls` | Its name is spelled differently, or it returns something else: `void surface`, `float3 move`, `bool hole` |
| `without 'inout' the surface stays as it was` | Write `inout Surface s`, otherwise the function changes a copy |
| `needs a function 'void surface(…)'` | The file is for particles or for the whole picture, not for a material |
| `line 2: a value has to be 'float', 'float2', …` | Other kinds do not exist in `struct Values`. For a colour take `float3` |
| `'struct Values' is empty` | Remove it, or write a value into it |
| `line 3: give the default of 'light' as plain numbers` | Defaults are not computed: `.5`, not `1.0 / 2` |
| `line 3: write one value per line` | `float a, b;` has to become two lines |
| `shaders/pulse.slang has no value 'band', it has …` | In `values`, `shade` or a script there is a name that `struct Values` does not have |
| `'light' has to be …` | The number of values does not fit the kind: `float3` takes `[1, 2, 3]`, in a script `v3(1, 2, 3)` |
| `… moves points, so add 'reach'` | Tell the material how far `move` goes at most: `reach = 0.2` |
| `on a veil a shader can only have 'surface'` | Set `s.opacity = 0` instead of `hole` |

And when there is no message, but the picture is wrong:

| What you see | Why |
|---|---|
| Nothing changes | The thing wears another material: click it in `skald edit` to see which. Or a script sets the value in every frame, scripts go before files |
| Black | A number became infinite: a division by 0, `pow` or `sqrt` of something negative. Put `max(x, 0)` or `max(x, 1e-4)` there |
| It flickers from afar | The pattern is finer than a pixel. Fade it out: `lerp(pattern, .5, saturate(p.pixel() * per_metre * 2))` |
| The pattern swims through the thing | It uses `p.world` and the thing moves. Take `p.local` |
| All copies pulse alike | Add `p.seed * 10` to the time |
| Parts are cut off while moving | `reach` is smaller than what `move` returns |
| Steel no longer shines through at the edges | `wear` is 0 with a shader. Write `wear = 0.5` at the material |
| A texture of the shader is missing, all is white | One of those who use the shader does not name its `Image`. A `[[ground]]` of a land counts too, not only `materials.toml`: `skald check` says which |
| The glow does not dazzle | It is too weak for daylight. Take 5 to 20 |

## Where to go from here

- [Shaders of your own](shaders.md): everything a shader gets and gives, for materials, veils, decals, landscapes, particles, ribbons and the whole picture
- `skald recipe shader`: one scene with every kind of shader in it
- [Materials](materials.md): much is there without a shader, such as layers, wear, wetness, moss, snow and paint
- [Effects](effects.md): fire, smoke, sparks and trails that are ready to use
