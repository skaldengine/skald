# Hair and fur

Hair grows from a material. Give the coat of an animal, a scalp or a chin a table `groom`, and the graphics card lets single hairs grow there. They follow the skin when it bends, sway when the figure moves, give way to the wind, shade each other and take part in all light. The model needs no strands, no cards and no guide curves.

```toml
# materials.toml
[pony]
a = { set = "coat", size = 0.12, uv = true, tint = [0.17, 0.10, 0.05] }
[pony.groom]
length = 0.05
density = 80
comb = [0, -0.5, 1]
fall = 0.35
```

See it: `skald recipe haar`, in the engine's repository `skald --game labor dev --scene haar`.

Only figures grow hair, so things with a [character file](scene-format.md#characters) or a skeleton. The material is a plain one or one with `special = "skin"`. `groom` does not go together with `paint`, `fabric`, `cloth`, `fur`, `glass` or `veil`. For things without a skeleton and for hair that is part of the model, there are [`fur = true`](beasts.md#fur) and [`special = "hair"`](faces.md#hair).

Three ways to give a figure hair, and when to take which:

| | Take it for | Cost |
|---|---|---|
| `groom` in a material, this page | Coats, scalps up to shoulder length, beards, stubble, down | Up to the limit [below](#cost), the same for one figure as for twenty |
| `special = "hair"` on cards in the model, [Faces](faces.md#hair) | Styled hair that an artist has made | Like any other surface |
| Bones with [`[spring]`](own-characters.md#hair-pouches-and-tails) or [`[cloth]`](moves.md#capes-coats-and-hair) | Plaits, ponytails, long manes that swing as one piece | Little, on the processor |

They can be mixed: a scalp from `groom` and a plait from bones.

## Step by step

The figure of `skald new` is made of wood and bald. This gives it a head of hair, and with every step you see what the values do.

**1. Something grows.** The head belongs to the material `wood`, and so do the arms. A ball says that only the crown is meant:

```toml
# materials.toml, below the section [wood]
[wood.groom]
length = 0.03
density = 100
spots = [{ at = [0, 1.79, 0.04], size = 0.09, soft = 0.02 }]
```

Save, and look at it from close by:

```sh
skald look --at hero --side front
```

Short bristles stand on the crown and the back of the head.

**2. It gets a direction.** `comb = [0, 0.1, 1]` combs it back. With `lift = 0.2` it lies down, with `lift = 0.8` it stands up.

**3. It gets long.** `length = 0.12`, `fall = 0.45` and `bend = 0.8`. It hangs over the back of the head and stays outside of it.

**4. It becomes hair instead of fur.** Fur has underwool and is thick, hair has neither: `under = 0.1`, `width = 0.00007`, `density = 200`.

**5. It gets a colour of its own.** `root = [0.2, 0.15, 0.1]` and `tip = [0.45, 0.35, 0.25]` are factors for the colour of the wood below.

**6. It moves.** Let the figure run. `stiff = 0.3` swings long, `stiff = 0.9` hardly at all. `damp` says how soon that ends.

Try several values next to each other instead of one after the other:

```sh
skald variants material.wood.groom.lift 0.1,0.3,0.6,0.9
```

## All values

| Key of `groom` | Default | Meaning |
|---|---|---|
| `density` | 40 | Hairs per square centimetre. A human head has 200, a horse in summer 400, underwool of a wolf over 1000. 40 to 150 looks like that already, because hairs that stand for others are drawn wider |
| `length` | 0.04 | Length of the longest in metres |
| `vary` | 0.35 | 0–1: how much shorter others are |
| `width` | 0.00015 | Thickness at the root in metres. Human hair 0.00007, a horse's mane 0.00015, bristles 0.0004 |
| `taper` | 0.8 | 0–1: how much thinner the tip is |
| `comb` | `[0, -0.3, 1]` | Direction the hair lies in, measured in the model: −z is forward, y up. The default runs from the nose to the tail and down the legs |
| `lift` | 0.35 | 0 = lies flat, 1 = stands on end |
| `bend` | 0.5 | 0–1: how far it leans towards `comb` along its length |
| `fall` | 0.1 | 0–1: how far it hangs down towards the tip. Long hair wants 0.4 and more |
| `curl` | 0 | Radius of the curls in metres, 0 = straight |
| `turns` | 2 | How often a curl goes round over the length of a hair |
| `clump` | 0.5 | 0–1: how much the tips run together into locks. Clean and dry 0.3, greasy or wild 0.8. Wet hair clumps by itself |
| `clump_size` | 0.012 | Distance from one lock to the next in metres |
| `frizz` | 0.2 | 0–1: disorder. Neighbours turn together, as in a whirl, single hairs go their own way |
| `under` | 0.35 | 0–1: share of underwool, which is half as long, darker and stands up more |
| `root` | `[0.55, 0.5, 0.45]` | Factor for the colour of the material at the root |
| `tip` | `[1.15, 1.1, 1.05]` | And at the tip |
| `stiff` | 0.6 | 0–1: how strongly it returns to its shape. Bristles 1, long hair 0.3 |
| `damp` | 0.35 | 0–1: how quickly it comes to rest |
| `weight` | 1 | How far its own weight and every jolt pull at it, 0–50 |
| `wind` | 1 | How strongly wind moves it, 0–50 |
| `mask` | `"none"` | `red`, `green`, `blue` or `alpha`: this vertex colour sets the length, 0 = bald |
| `spots` | `[]` | Up to four balls in the model in which hair grows, see below |

The colour comes from the material at the root of each hair: its picture, `tint`, the tint of the entity and, with a layer `b`, the vertex alpha that mixes `a` and `b`. So a spotted cow has spotted hair without further work. On skin, choose `root` and `tip` so that skin times factor gives the colour of the hair: 0.1 to 0.3 for dark hair.

A [scene](scene-format.md#entity-a-thing) can dress one entity differently: `paint = { pony_coat = "pony_winter" }`. In a script `e:paint{ … }` shaves and dresses it while the game runs.

The limits of each value, outside of which the game says what is wrong: `length` 0.001 to 2, `width` 0.00002 to 0.01, `clump_size` 0.001 to 0.5 and `curl` 0 to 0.2, all in metres. `density` above 0 and up to 1000. `turns`, `weight` and `wind` 0 to 50. Everything described as 0–1 stays within that.

## Where it grows

Without `mask` and `spots` hair grows on the whole material. There are two ways to tell it where:

**Balls in the model.** Fast, for a model you did not make:

```toml
spots = [
  { at = [0, 1.715, 0.03], size = 0.108, soft = 0.02 },                   # the scalp
  { at = [0.09, 1.64, 0.02], size = 0.03, soft = 0.01, cut = true },      # not on the left ear
]
```

| Key of `spots` | Default | Meaning |
|---|---|---|
| `at` | `[0, 0, 0]` | Middle in metres in the model, as it stands at rest |
| `size` | 0.1 | Radius in metres |
| `soft` | 0.02 | Over this distance hair gets shorter towards the edge |
| `cut` | false | Nothing grows here, whatever an earlier ball says |

**A painted mask.** Exact. Paint a vertex colour in your modelling program and name its channel: `mask = "alpha"`. Values in between give shorter hair, so a beard can run out on the cheek. Import with [`--masks`](cli.md#skald-import-file), or the colours become tints. Take `alpha`, if the material has no layer `b`: red also darkens and green collects snow.

Hair that is longer than half the radius of the head falls over a ball that the engine fits to the hairy part, instead of through the skull.

Where is a place on the head? Ask for the bone and add what you see: the bone `head` sits at the neck, the crown of a person of 1.80 m is about 0.2 m higher.

```sh
skald eval "local h = world:find('hero') return h:bone('head') - h.pos"
```

That is a place in the world. `at` is measured in the model at rest, so ask while the figure stands upright and looks along −z.

## Kinds of hair

| It should be | Change |
|---|---|
| short, smooth coat of a horse | `length` 0.008, `lift` 0.1, `clump` 0.1, `frizz` 0.05, `density` 150 |
| thick winter coat | `length` 0.05, `clump` 0.65, `under` 0.4, pale `tip` |
| wolf, bear, big cat | `length` 0.03 to 0.08, `under` 0.6, `lift` 0.45. Strands of the model may stay above it, then this is the underwool |
| combed hair of a person | `length` 0.1 to 0.3, `lift` 0.2, `bend` 0.8, `fall` 0.45, `under` 0.1, `width` 0.00007 |
| curls | `curl` 0.006, `turns` 5, `clump` 0.8 |
| stubble | `length` 0.003, `lift` 0.7, `clump` 0, `under` 0, `vary` 0.6 |
| down on a face | `length` 0.002, `width` 0.00002, `density` 60, `clump` 0, `wind` 0. Visible against the light |
| wet | Nothing. Rain and water clump and darken it, as they do with the [skin](weather.md) |

## Close up and far away

Each hair has a fixed number, and every beginning of the list is spread evenly over the coat. So the picture takes fewer hairs with distance and draws the rest wider, without a jump. When a hair is only six to two pixels long, hairs fade and the surface below takes over: it has the same mean colour, the same light along the hair and a pattern of strands. Beyond that a coat costs no more than any surface.

Close to the camera, hairs that are behind the body or beside the picture leave their place to visible ones.

## Light

- Two highlights along every hair, one white and one shifted towards the root in the colour of the hair, and light that shines through from behind. It is the light of [fur](beasts.md#fur), for sun, moon, lamps and surroundings.
- The sun gets a small picture of its own of the nearest four coats, in which hairs add up. So a coat is darker in its depth, and a fringe shades the forehead. Not in quality `low`.
- Shadows on the ground, mirrors and light that bounces come from the skin below.

## Cost

The player chooses with [`graphics.hair`](settings.md), otherwise the preset does. Each quality has a fixed budget of hairs per picture for all figures together, so a crowd does not cost more than its nearest members:

| `graphics.hair` | Hairs drawn at most | Hairs for the shadow | Time at most |
|---|---|---|---|
| `off` | 0 | 0 | The surface alone, as from afar |
| `low` | 16,000 | 0 | 0.6 ms |
| `medium` | 45,000 | 5,000 for each of four coats | 1.0 ms |
| `high` | 100,000 | 10,000 each | 1.8 ms |
| `ultra` | 220,000 | 20,000 each | 3.5 ms |

The time is a limit, not a promise of what it costs: while the game runs in a window, the engine measures the passes for hair and draws fewer and wider ones as long as they take longer, down to a fifth. So a slow graphics card gets a coarser coat instead of a slower game. Pictures and recordings always get the full number.

`skald perf` lists the passes `hair` and `hair shadow`. A game without `groom` pays nothing, not even memory for the pictures. A coat takes up to 12 MB of graphics memory, shared by all figures with the same model and material, and is planted when it comes into view for the first time. While you play that takes a few frames, in which it gets denser.

To make it cheaper, lower `length` before `density`: long hairs have more pieces and cover each other. `density` above the budget only changes how wide hairs become.

## Limits

- Only figures. At most 200 hairy surfaces in a picture, the farthest stay smooth, and 500,000 hairs on one.
- Hair does not collide with clothes, hands or the ground. For a plait or a long tail that has to, give it [bones](own-characters.md#hair-pouches-and-tails).
- One `groom` per material. Beard and hair of the same material need two materials, or one style for both.
- It moves with the skin at the detail of the mesh for rays. On a very coarse model roots can sit a millimetre beside the drawn skin.

## Worked example: a wolf that gets its winter coat

One model, two materials, and a script that changes them when the snow comes.

```toml
# materials.toml
[wolf_summer]
a = { set = "wolf", uv = true }
[wolf_summer.groom]
length = 0.02
density = 150
under = 0.3
lift = 0.3

[wolf_winter]
a = { set = "wolf", uv = true, tint = [1.3, 1.3, 1.35] }
[wolf_winter.groom]
length = 0.055
density = 120
under = 0.6
lift = 0.45
clump = 0.6
root = [0.6, 0.58, 0.56]
tip = [1.4, 1.4, 1.4]
```

```lua
-- scripts/valley.luau
local wolf = world:find("wolf")
local winter = false
function tick(dt)
    local now = world.weather.snow_depth > 0.03
    if now ~= winter then
        winter = now
        wolf:paint({ wolf_summer = if winter then "wolf_winter" else "wolf_summer" })
    end
end
```

The model names `wolf_summer` as its material, `paint` puts the other one in its place. The scene needs [`[weather]`](weather.md).

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| No hair at all | The thing is no figure, `graphics.hair` is `off`, or the model uses a material of another name than the one with `groom` |
| Bald patches where hair should be | A ball in `spots` is too small, or the vertex colour of `mask` is 0 there |
| Hair on hands and feet too | The same material covers them. Use `spots`, or give them a material of their own |
| It stands out like a brush | `lift` down, `bend` and `fall` up |
| It looks like felt | Too thick and too dense: `width` down, `clump` up |
| It looks like plastic strands | `clump` below 0.5, `frizz` above 0.15, `vary` above 0.3 |
| Hair in the face | `comb` points forward. −z is forward, so `[0, 0, 1]` combs back |
| It gets coarser while playing | The graphics card needs longer than the limit of the quality. `skald perf` shows the pass `hair` |
| It flickers in motion | `skald calm` measures it and names the hair if it is to blame, see [Calm](calm.md) |

| Message | What to do |
|---|---|
| `Material 'pony': groom.length is in metres and must be between 0.001 and 2, it is 40` | Millimetres or centimetres were meant: 0.04 |
| `Material 'pony': groom.clump must be between 0 and 1, it is 2` | |
| `Material 'pony': groom.density is in hairs per square centimetre and must be above 0 and at most 1000, it is 5000` | |
| `Material 'pony': groom.comb is a direction, it cannot be zero` | |
| `Material 'pony': groom.spots has 6 entries, at most 4 are possible. Paint a mask instead` | |
| `Material 'pony': a spot in groom.spots needs a size above 0 and a soft of at least 0, both in metres` | |
| `Material 'pony': groom grows hair on a plain surface or on skin. It goes together neither with paint, fabric, cloth, fur, glass, veil nor with another special` | Remove one of the two |
| `the ground below its hairs belongs to the engine. Remove groom, or remove shader` | A [shader of the game](shaders.md) cannot draw a surface with `groom` |
