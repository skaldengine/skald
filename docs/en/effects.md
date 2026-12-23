# Effects

Sparks, dust, smoke, spray, embers, leaves. An effect is a text file, the graphics card moves and lights every particle. A game starts with a library of 37 effects and can change each of them or add its own.

## Use one

On a thing in the scene:

```toml
[[entity]]
name = "torch"
model = "torch"
pos = [2, 0, -3]
ground = true
fire = { pos = [0, 1.6, 0], scale = 0.4, power = 9 }
effect = { name = "torch", pos = [0, 1.7, 0] }
```

`effect = "torch"` is enough if nothing else differs. An entity may consist of a position and an effect only. `[[place]]` takes the same key.

| Key of `effect` | Default | |
|---|---|---|
| `name` | – | A file in `effects/` of the game, or one of the library |
| `pos`, `rot` | 0 | Relative to the entity |
| `scale` | 1 | Size of the place, the particles and the way they fly |
| `rate` | 1 | Factor for the number of particles per second |
| `color` | white | Multiplied with the colors of the effect |

In a script:

```lua
fx:play("stone_hit", { pos = p })
local id = fx:play("torch", { pos = v3(0, 1.7, 0), follow = torch })
fx:rate(id, 0)
```

| Method | |
|---|---|
| `fx:play(name, { pos, rot, scale, rate, color, follow })` | Start an effect, returns an id. With `follow` the position is relative to that entity. |
| `fx:rate(id, n)` | Factor for its number of particles, 0 = pause |
| `fx:color(id, { r, g, b, a })` | Factor for the color of new particles |
| `fx:move(id, pos)` | Move a source that follows nothing. Particles are spread along the way. |
| `fx:stop(id)` | End it. What already flies lives on. |
| `fx:count()` | About how many particles are alive |

`rate`, `color` and `stop` also take an entity and then mean every effect on it. An effect without `rate` ends on its own, one with `rate` goes on until it is stopped or its entity is gone. A hidden entity pauses its effects.

## The library

| | |
|---|---|
| Fire | `torch` `campfire` `brazier` `forge` `candle` `chimney` `smoke_column` `embers` `ash`. The flame is the `fire` of the entity, the effect adds embers, sparks and smoke. |
| Blows | `stone_hit` `metal_hit` `wood_hit` `blood` `explosion` `collapse` `stone_dust` |
| Steps | `dust_step` `snow_step` `water_step` `dust_puff` |
| Water | `splash` `splash_drop` `drip` `waterfall_mist` `ground_mist` |
| Air | `dust_motes` `pollen` `leaves` `flies` `fireflies` `magic` |
| For `fx:burst` | `staub` dust, `glut` embers, `brocken` chunks, `funke` sparks, `flamme` tongues of fire, `gischt` spray |

To change one, put a file of the same name into `effects/` of the game. It replaces the one of the library. The originals are in `crates/skald-core/effects/`.

## Write one

`games/<name>/effects/<effect>.toml`. The file reloads while the game runs.

```toml
range = 45                    # nothing starts farther from the camera, metres

[[emitter]]
name = "embers"
look = "glow"
rate = 9                      # per second
area = [0.05, 0.04, 0.05]
vel = [0, 1.1, 0]
spread = 0.35
life = [0.7, 2.2]             # from, to: each particle gets a random value
size = [0.0025, 0.006]
color = [9, 3.1, 0.6, 1]      # above 1 it glows
colors = [[0, 1, 1, 1, 1], [1, 0.5, 0.25, 0.2, 1]]
gravity = -0.9                # rises
wind = 0.5
swirl = 1.1

[light]
power = 4
range = 6
```

| Key of `[[emitter]]` | Default | |
|---|---|---|
| `name` | – | For `skald set` and messages |
| `look` | `"smoke"` | `smoke` soft puffs, `glow` round and bright, `spark` streaks, `chunk` solid pieces, `flame` tongues, `drop` water, `leaf` leaves that turn over, `mote` fine dust |
| `rate`, `burst` | 0 | Particles per second, particles at the start |
| `delay`, `duration` | 0 | Seconds until it starts, seconds it runs, 0 = on and on |
| `at`, `area`, `shape` | 0, 0, `"box"` | Center, half extents and form of the place where they start: `box`, `ball`, `ring` |
| `vel`, `spread`, `outward` | 0 | Speed, random speed in all directions, speed away from the center, m/s |
| `life`, `size` | `[1, 2]`, `[0.05, 0.1]` | Seconds, half width in metres, each from–to |
| `grow` | – | Size over the life: `[[0, 1], [1, 4]]` = four times as large at the end |
| `color`, `colors` | white, – | Color with opacity, and its course: `[part of the life, r, g, b, a]` |
| `fade` | `[0.1, 0.5]` | Part of the life to fade in and out |
| `gravity` | 0 | m/s², negative rises |
| `drag`, `wind` | 1, 0 | How fast a particle takes on the speed of the air, per second, and how much of the wind counts |
| `swirl`, `swirl_size` | 0, 1 | Eddies: speed in m/s and size in metres |
| `spin` | 0 | Degrees per second |
| `hit` | `"none"` | On solid things: `slide`, `bounce`, `land` stays lying, `die`. `none` flies through. |
| `bounce` | 0.3 | Part of the speed that is left |
| `water` | `"ignore"` | On `[[water]]`: `die`, or `float` and drift with the current |
| `ground` | 0 | Part of the color taken from the ground below, 0…1 |
| `child`, `child_on` | –, `"hit"` | An effect that starts where a particle hits something, or at its `"end"`. Only its bursts count. |
| `lit` | by look | How much light of the surroundings it takes, 0 = only its own color |
| `stretch` | by look | Length along the way it flies, in seconds of flight |
| `soft` | 0.25 | Smoke fades this many metres before it cuts into a surface |
| `always` | false | Not thinned out on low settings |

| Key of `[[volume]]` | Default | |
|---|---|---|
| `file` | – | `volumes/<file>.vol` in the game folder |
| `at`, `height` | 0, 3 | Center of its foot, height of its box in metres |
| `seconds`, `loops`, `delay` | 2, false, 0 | Length of the sequence, or of one round when it loops |
| `heat`, `density` | 1, 1 | Brightness of the fire, thickness of the smoke. 0 = none |
| `color`, `tint` | grey, white | Color of the smoke, color of the fire |

| Key of `[light]` | Default | |
|---|---|---|
| `at`, `color`, `power`, `range`, `flicker` | | As in `light` of an entity |
| `life` | 0 | Goes out after so many seconds, 0 = as long as the effect runs |

`[sound]` with `name`, `vol` and `range` plays one sound at the start.

Rough numbers for good pictures: dust and smoke have an opacity of 0.05 to 0.3 and grow three to six times, embers are 2 to 8 millimetres in size and 5 to 15 bright, sparks live less than a second.

## Smoke and fire with a volume

Particles are cheap and go anywhere. A large fire, a column of smoke or an explosion near the camera looks better as a volume: a sequence of frames that a fluid simulation computed in advance. The smoke casts a shadow on itself, takes sun and sky, and its fire lights it from inside. Add the particles, which fly farther than the box, in the same effect. An example is `games/labor/effects/blast.toml`.

`art/labor/effekte/volumen.py` lets Blender compute such a sequence and writes the file: `blender -b --python art/labor/effekte/volumen.py -- blaze`. A `.vol` file starts with `SKVL`, the length of a JSON text as 32 bit number and that text with `size`, `frames`, `min` and `max`, followed by two bytes per point, heat and soot, x first, then y, then z. All volumes that the `effects/` of the game name are loaded with it: 48 frames of 56 × 96 × 56 points take 27 MB of graphics memory. Eight are drawn at once, the nearest ones.

## Try values

```sh
skald set effect.torch.embers.rate 40
skald variants effect.torch.smoke.size 0.05;0.1,0.1;0.2,0.2;0.4
skald strip 0.05,0.15,0.4,1,2 --code "fx:play('explosion', { pos = v3(0, 1, 0) })"
```

`skald set` holds until a file reloads. Particles that already fly keep their look.

## What the light does

Smoke has a form: each puff knows from which side the light comes, light from behind shines through its edges. Particles take light from the sun with its shadow, from the sky, and from the lamps and fires around them, the strongest one with its shadow. They are measured every fourth frame and hidden smoothly by fog. Feet, large flying creatures and swung blades stir up what floats and what lies on the ground.

## Limits

- 262,144 particles at once, all of them on the graphics card: about 25 MB. Further ones do not start.
- The game cannot ask where a single particle is. What decides a fight does not hang on particles.
- Particles hit solid things about every eighth frame anew. Very thin and very fast things can miss each other.
- Leaves that a script or a wall moves away from under them stay in the air until the next measurement.
- At most 2,048 different kinds at once. Do not give `fx:burst` a random `gravity` or `drag` for each call: `size`, `vel`, `life`, `color` and `count` may be random.
