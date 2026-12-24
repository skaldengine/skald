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
