# Seeing, measured

A picture costs an agent about 1500 tokens, and small mistakes in it are easy to miss. These commands say in words and numbers what is in the picture and what is wrong with it. Everything is measured: from the picture itself, from the buffer that says which thing covers each pixel, and from the surfaces and colliders in the world.

| Question | Command |
|---|---|
| What is in the picture, and what is around me? | `skald describe` |
| What is wrong here? | `skald inspect` |
| What did my change do? | `skald change`, `skald compare` |
| How does this movement run? | `skald strip --auto` |
| Where could this go? | `skald place` |
| How is this feature used? | `skald recipe` |

In a [2D scene](2d.md#tools) they measure in the plane and look for other mistakes.

Every answer ends with `tokens`, its estimated size. If it names a picture, `picture_tokens` says what looking at it costs. `describe`, `inspect` and `place` only take pictures with `--picture`.

Things without a name are called `model#number`, for example `rock_03#212`. Every command that takes a name understands this form: `skald look --at rock_03#212`. The number is valid until the scene is built again.

## `skald describe`

```sh
skald describe                    # the current view
skald describe --at boss          # framed like skald look --at boss
skald describe --only around --around altar --budget 300
```

```json
"visible": [
  "hero: 3.1 % center, 7.2 m, bright 34, contrast 21, sun partly",
  "altar: 1.8 % right, 12.4 m, bright 18, contrast 9, sun shade, 60 % hidden by rock_03#212",
  "fern x41: 1.2 % bottom, 5.8 m (fern#96), bright 22, sun partly"
]
```

| Field | |
|---|---|
| `visible` | Things in the picture, important ones first: share of the picture, place, distance in metres, brightness 0–100, sun (full, partly, shade). Characters and named things also have a contrast, the colour distance to what is next to them. Below 8 they blend in. Then what stands in front. Things without a name are grouped by model: how many, and the nearest one. |
| `hidden` | Named things in front of the camera that something covers |
| `picture` | Mean brightness, black and burnt-out share |
| `fade` | Only if the game is fading to black right now. The description shows the scene without it. |
| `around.way_m` | How far one can walk in eight directions, seen from the camera, up to 30 m |
| `around.empty` | The largest free circles on walkable ground |
| `around.near` | The nearest things with distance and side |
| `around.light` | Where sun or moon come from, and the strongest lamps |

`--budget` limits the answer, 500 tokens by default. The least important rows are left out first, and `left_out` counts them. `--full` answers with objects instead of sentences, for programs. `--only visible` or `--only around` gives one half.

The walkable ground follows the rules of the game: `step` and `slope` of the character, walls, ceilings and gaps.

## `skald inspect`

```sh
skald inspect                               # the current view and everything within 60 m of it
skald inspect --at altar --picture          # with one small picture per finding
skald inspect --only floats,z_fighting --radius 200
skald inspect --seconds 3 --move "0;1"      # walk for three seconds and watch the feet
skald inspect --reach chest,exit            # can the hero get there?
```

Each finding names the thing, the measured `value`, its `limit`, what it means and how to fix it, and in `file` the line that places it. The worst kinds come first. The same mistake on several things of one model is one row, with `also` saying how many more there are.

| Kind | Reported when |
|---|---|
| `stuck` | A character stands inside a collider, or the camera is inside a model |
| `unreachable` | No way leads from the hero to a character, to a thing with the tag `goal`, or to a name in `--reach` |
| `no_floor` | The hero can stand on more than 2 m² of one thing although no ground is visible there |
| `no_collider` | The hero walks through a thing at knee height, on more than 1 m². Plants and what has `wind = true` do not count. With a collider, more than half of its footprint must be missing. |
| `hole` | The picture shows sky below the horizon, or the inside of a closed model |
| `floats` | A thing, together with everything that touches it, has no contact with the ground. Or the feet of a character are more than 12 cm above it. What a script moves may float. If it rests right now, use `--seconds` so that `inspect` sees it move. |
| `sunk` | More than 90 % of the surface of a named thing is below the terrain |
| `doubled` | The same model stands twice in one place |
| `overlaps` | More than 70 % of a named thing is inside another one made of other materials |
| `z_fighting` | More than 0.05 m² of two surfaces lie in one plane, closer than 1.5 mm |
| `slides` | A foot on the ground moves more than 12 cm. Needs `--seconds`. |
| `flicker`, `noise` | The picture changes although nothing moves |
| `too_dark`, `too_bright` | A quarter of the picture is black in one piece, 3 % is burnt out, or a character is a black shape |
| `no_contrast` | The hero differs from the background by less than 8 |
| `repeats` | At least twelve tiles of a texture show the same pattern |
| `blurry` | One texel covers more than 4 pixels, 12 with `detail` |
| `density` | A texture is 8 times coarser or finer than usual in this picture |
| `buried` | A thing without a name is completely inside another one or below the terrain. All of them share one row. |

The hero is the character called `held`, `hero` or `player`, otherwise the one the camera follows. `--hero` names another.

If something is meant to be that way, say so in the scene file, with the reason:

```toml
[[accept]]
kind = "floats"
thing = "lantern"           # a name or a model, * at the end for any rest. Without it: the picture as a whole
reason = "a magic lantern"
```

`inspect` then only counts it in `accepted`. `--accepted` lists what was allowed.

`inspect` looks at the picture from one place. Mistakes in textures, light and holes are found only where the camera looks, so run it for the views that matter.

## Comparing pictures as the eye does

`change` and `compare` use [FLIP](https://github.com/NVlabs/flip) by Andersson et al., which estimates how strongly a person notices a difference when switching between two pictures. The answer has four parts:

| Field in `change` → `difference` | |
|---|---|
| `flip` | Mean over the picture, 0 = the same, 1 = as different as possible. Below 0.01 nobody notices anything. |
| `seen_percent` | Share of the picture where the difference is visible |
| `cause` | What happened there: brighter, darker, another colour, moved, noise, more or less detail, or new content |
| `spots` | The regions with the largest difference: place, rectangle in pixels, value and cause |

The third picture on the sheet is the map: black = no difference, yellow = large.

Every picture is taken with the same random numbers and after the same number of frames. Two pictures of the same moment are therefore equal, no matter what the engine did before, and `flip` of an unchanged scene is 0.

## Judging a movement

```sh
skald strip --auto --seconds 1.2 --code "world:find('hero'):play('slash')" --at hero --side right
skald strip --auto --at hero --code "world:find('hero'):play('slash')" \
                             --versus "world:find('hero'):play('thrust')"
```

`--auto` runs the movement once without pictures and picks the moments that matter: hits, begin and end of a strike, take-off and landing, a new animation, footfalls, the fastest and the calmest pose. `moments` says why each was chosen.

Below the pictures is a time line: speed over the ground, mean speed of the joints, which foot stands, when the weapon strikes, which animation plays, and the numbers of the pictures. `summary` has the same as numbers.

`--versus` runs a second movement from the same start and shows it below the first one, at the same moments and with its own time line.

## `skald place`

```sh
skald place lantern --beside altar:left --facing altar
skald place bench --against wall_north --reachable hero --picture
skald place bowl --on table --near hero --name bowl --apply 1
skald place altar --near "3;0;-5" --far 4         # move an existing entity
```

| Option | |
|---|---|
| `--on` | `ground` (default) or a thing |
| `--against` | Its back touches this wall, rock or building |
| `--beside` | Next to a thing, `--gap` metres away. `altar:left` is the left hand of the altar. |
| `--facing` | Where its front (−z) looks: a thing, `camera` or degrees |
| `--reachable` | This character must be able to walk there |
| `--near`, `--far` | Centre and radius of the search |
| `--count` | Number of proposals, default 3 |
| `--apply N` | Writes proposal N. A new thing goes into `scenes/<name>.toml` with a box collider in its size. An existing one changes where it stands, in any file of the scene, also a row of a `[[place]]` (`rock#412`). Comments stay. |

Proposals stand on real surfaces, not in anything else, and with all corners on the ground. The better ones are more level, have more space, are in view and closer to the centre. `why` says what counted. If nothing fits, the answer says what was in the way most often.

`--picture` shows a new model only if the scene already loads it. Otherwise write it first and look at `skald change`.

## `skald recipe`

```sh
skald recipe                # all examples with one sentence
skald recipe water          # one of them: special keys, materials, shaders, calls
skald recipe caustics       # the example that uses this key or function
skald recipe hologram --save  # a shader to take along, into shaders/ of your game
skald recipe --measure      # take the pictures and measure the cost on this computer
```

Each example is a scene that shows one feature of the engine. The texts come with the engine, the models do not: they belong to the [laboratory](demos.md#the-laboratory). In the repository, where they exist, a recipe also names its cost and picture and how to run it. `recipe` reads the files themselves, leaves out what every scene has, and prints the rest. It needs no dev mode.

Below the scenes it lists small [shaders to take along](first-shader.md#ready-to-take-along): a file each, with the lines for `materials.toml` or the scene at its top. They need no model and work in every game.

## Licence of FLIP

The comparison is a port of FLIP. Its licence, BSD-3-Clause, asks that this notice stays with every copy:

```text
Copyright (c) 2020-2025, NVIDIA CORPORATION & AFFILIATES. All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the
following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following
   disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the
   following disclaimer in the documentation and/or other materials provided with the distribution.
3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote
   products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```
