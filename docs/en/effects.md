# Effects

Sparks, dust, smoke, spray, embers, leaves. An effect is a text file, the graphics card moves and lights every particle. A game starts with a library of 140 effects and can change each of them or add its own.

## Your first effect

Write `effects/sparks.toml` in the folder of your game:

```toml
[[emitter]]
name = "sparks"
look = "spark"
burst = 40                    # all at once
spread = 3                    # m/s in all directions
vel = [0, 2, 0]
life = [0.3, 0.8]
size = [0.004, 0.008]
color = [9, 4, 1, 1]          # above 1 it glows
gravity = 9.8
hit = "bounce"
```

Look at it. With `skald dev` running, this starts it one metre above the origin and photographs four moments:

```sh
skald strip 0.05,0.2,0.4,0.7 --code "fx:play('sparks', { pos = v3(0, 1, 0) })" --cam 0,1.5,4 --target 0,1,0
```

Change a number in the file and run the same command again. The file reloads by itself.

A script starts it with `fx:play("sparks", { pos = p })`. With `rate = 30` instead of `burst = 40` it goes on and on. Then it belongs on a thing in the scene: `effect = "sparks"`.

Often the [library](#the-library) already has what you need, or something close to begin with.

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
| `values` | – | Values for the [shaders of the game](shaders.md#particles) on its particles |
| `light` | 1 | Factor for its [light](#what-the-light-does) |

In a script:

```lua
fx:play("stone_hit", { pos = p })
local id = fx:play("torch", { pos = v3(0, 1.7, 0), follow = torch })
fx:rate(id, 0)
```

| Method | |
|---|---|
| `fx:play(name, { pos, rot, scale, rate, light, color, values, … })` | Start an effect, returns an id. The keys are those of the table above |
| … `follow = e` | It moves and turns with this entity, `pos` is relative to it |
| … `normal = v` | Turns the effect so that its y points along `v`: away from a wall, along a barrel |
| … `vel = v` | Speed of what it comes from, m/s, for `inherit`. With `follow` it is measured. |
| … `on = e` | What it happens on: an entity, `true` for the terrain or the name of a [surface](sound.md). Picks a variant, see below. |
| `fx:rate(id, n)` | Factor for its number of particles, 0 = pause |
| `fx:color(id, { r, g, b, a })` | Factor for the color of new particles. Always four numbers, as in `color` of `fx:play` |
| `fx:shade(id, { … })` | Values for its [shaders](shaders.md#particles), `{}` goes back to the file |
| `fx:move(id, pos)` | Move a source that follows nothing. Particles are spread along the way. More than 30 m in one step is a jump and leaves nothing in between. |
| `fx:stop(id)` | End it. What already flies lives on. |
| `fx:count()` | About how many particles are alive |

`rate`, `color`, `shade` and `stop` also take an entity and then mean every effect on it. An effect without `rate` ends on its own, one with `rate` goes on until it is stopped or its entity is gone. A hidden entity pauses its effects.

### By surface

A bullet in wood looks different from one in steel. With `on`, `fx:play("bullet", …)` looks for `bullet_wood`, then for the variant of a similar surface (brick and plaster count as stone, gravel and grass as earth), and takes `bullet` if there is none. The surface of an entity follows from its material, the same way as for [sounds](sound.md). Own effects work alike: `effects/laser.toml`, `effects/laser_metal.toml`.

```lua
local hit = world:ray(from, dir, 200)
if hit then fx:play("bullet", { pos = hit.pos, normal = hit.normal, on = hit.entity or true }) end
```

In a game over the network with `model = "rollback"`, moments that are computed again do not show their effects twice. An effect that turns out to be missing, such as the shot of a player whose button arrived late, is added and starts at the age it should have by now.

## The library

| | |
|---|---|
| Fire | `torch` `campfire` `brazier` `forge` `candle` `chimney` `smoke_column` `embers` `ash`. The flame is the `fire` of the entity, the effect adds embers, sparks and smoke. |
| Blows | `stone_hit` `metal_hit` `wood_hit` `blood` `explosion` `collapse` `stone_dust` |
| Steps | `dust_step` `snow_step` `water_step` `dust_puff` |
| Water | `splash` `splash_drop` `drip` `waterfall_mist` `ground_mist` |
| Air | `dust_motes` `pollen` `leaves` `whirl` `flies` `fireflies` `magic` `charge` |
| On a thing | `burning` `dissolve` `crumble` come off the surface of the entity in `follow` |
| For `fx:burst` | `staub` dust, `glut` embers, `brocken` chunks, `funke` sparks, `flamme` tongues of fire, `gischt` spray |

Weapons, vehicles and games:

| | y points | |
|---|---|---|
| `muzzle_flash` `muzzle_heavy` `muzzle_smoke` | along the barrel | Rifle; shotgun to tank (`scale` 1 to 5); what curls out afterwards |
| `casing` `hull` | up | Leave along x: a brass case, the hull of a shotgun |
| `bullet` + `_stone` `_earth` `_wood` `_metal` `_glass` `_water` `_snow` | away from the surface | |
| `grenade` `explosion` `blast_wave` `flashbang` `smoke_grenade` `fire_pool` `rocket_trail` | up | `rocket_trail` leaves along z |
| `tyre` + `_earth` `_gravel` `_grass` `_snow` `_water` | up | On the car, at the foot of a wheel. `rate` = slip |
| `exhaust` `backfire` `nitro` `scrape` `boat_spray` | up | Leave along z, which is behind the car |
| `crash` `engine_smoke` | up | `crash` with `vel` |
| `heal` `shield_hit` `plasma_hit` `teleport` | up | Other colors through `color` |
| `pickup` `sparkle` `confetti` `firework` | up | |
| `welding` `steam` `water_leak` `sawdust` `bubbles` `building_dust` | where it comes out | `sawdust` leaves along z |

```lua
-- One source per wheel, once. Then every frame:
local smoke = fx:play("tyre", { follow = car, pos = v3(-0.8, 0, 1.3), rate = 0 })
fx:rate(smoke, math.clamp(slip * 2 - 0.3, 0, 2))
```

### Ready for a fight

Slashes, blows, spells and explosions with all their layers: core, sparks, smoke, light, bent air, a mark on the ground. The wind-up, the moment of the strike and the end have fixed times, written in the first lines of each file, so an animation and the damage can rely on them.

| | |
|---|---|
| Blades | `slash_sword` `slash_heavy` `slash_dagger` `slash_spear` `slash_staff` `slash_claws`. y stands on the plane of the cut, the last number of `rot` rolls it |
| Blows | `strike` + `_flesh` `_metal` `_wood` `_stone`. y points away from what is struck, `on` picks the variant |
| Force | `power_up` full after 1 s, `shockwave`, `ground_crack`, `ground_slam` |
| Spells | `fire` `ice` `lightning` `poison` `light`, each as `_cast` in the hand with a wind-up of 0.5 s, `_bolt` in flight, `_burst` at the target |
| On a figure | `shield` `shield_break` `aura` `burn_away` |
| Magic | `heal_circle` `portal` `summon` after 1.5 s, `blink_out` `blink_in` |
| Barrels | `muzzle_shotgun` `muzzle_cannon` `muzzle_plasma`. y points along the barrel |
| Explosions | `explosion_small`, `explosion`, `explosion_large` |
| Whirls and water | `leaf_whirl` `snow_whirl` `sand_whirl` `splash_big` |
| Rewards | `coin_rain` `confetti_rain` |

```lua
-- A cut from the upper right, on the frame on which the blade moves
fx:play("slash_sword", { follow = hero, pos = v3(0, 1.15, 0), rot = { 0, 0, 30 } })

-- A fireball: wind-up in the hand, then flight, then impact
fx:play("fire_cast", { follow = hero, pos = v3(0.1, 1.25, -0.55), rot = { 0, -90, 0 } })
wait(0.5)
local ball = fx:play("fire_bolt", { pos = from })
while dist(from, to) > 0.3 do
    from += vector.normalize(to - from) * math.min(18 * time.dt, dist(from, to))
    fx:move(ball, from)
    wait(0)
end
fx:stop(ball)
fx:play("fire_burst", { pos = to })
```

None of them has a sound of its own, because sounds belong to a game: write `[sound]` into a copy, or give `--sound` to the command below. The scene `zauber` in `games/labor` shows all of them one after the other.

### Make your own from one

```sh
skald effect list                 # all, with particles alive at once and seconds
skald effect list slash           # those with this word
skald effect new cold_cut --like slash_sword --color 0.1,0.3,1 --size 1.3
skald effect new witch_fire --like fire_burst --color 0.3,1,0.2 --power 1.5 --seed 4 --sound whoosh
```

This writes `effects/<name>.toml` into the game, an ordinary file to change further.

| | |
|---|---|
| `--like` | One in stock or of the game |
| `--color` | Everything that glows, with the lamp, takes this color and keeps its brightness. Smoke, dust, stones and marks keep theirs |
| `--size` | All measures. Speeds grow with the root of it, as with `scale` |
| `--power` | Number of particles, brightness, light, pressure |
| `--seed` | Another number, another one of the same kind: numbers, sizes, speeds and a breath of the color differ, the times of the strike do not |
| `--sound` | A sound of the game that plays at the start |
| `--replace` | Writes over a file of this name |

For a color that changes while playing, `color` of `fx:play` is enough: it multiplies, so it suits white and pale effects. `--color` replaces the hue.

### Change one everywhere

Put a file of the same name into `effects/` of the game. It replaces the one of the library, also where the engine starts it. The originals are in `crates/skald-core/effects/`.

## Write one

`games/<name>/effects/<effect>.toml`. The file reloads while the game runs. The [editor](editor.md#effects) shows it running while you change it.

```toml
range = 45                    # nothing starts farther from the camera, metres. 60 if left out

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

| Key | Default | |
|---|---|---|
| `range` | 60 | Nothing starts farther away from the camera than this, metres |
| `ignites` | 0 | Sets things on fire up to this many metres away, if their material [burns](materials.md#fire). It heats like four seconds beside a flame when it starts, and like a flame as long as it runs. `explosion`, `grenade` and `fire_pool` of the library have it |

| Key of `[[emitter]]` | Default | |
|---|---|---|
| `name` | – | For `skald set` and messages |
| `look` | `"smoke"` | `smoke` soft puffs, `glow` round and bright, `spark` streaks, `chunk` solid pieces, `flame` tongues of fire from the recorded flow that `fire` uses, `drop` water, `leaf` leaves that turn over, `mote` fine dust, `flash` a jagged flash, `star` a glint with four points, `shard` glass, `paper` scraps, `bubble` air under water, `coin` metal, `zap` lightning, `shell` a dome of force. `ring`, `arc`, `rune`, `crack`, `stain` and `vortex` [lie in a plane](#looks-that-lie-in-a-plane). `haze` and `shock` draw nothing, they bend the picture behind them: hot air, the front of an explosion. The opacity is their strength |
| `shader`, `values` | – | A [shader of the game](shaders.md#particles) draws them. `look` then only says how they stand in space |
| `rate`, `burst` | 0 | Particles per second, particles at the start |
| `per_metre` | 0 | Particles per metre that the source moves: a trail stays equally dense at any speed |
| `delay`, `duration` | 0 | Seconds until it starts, seconds it runs, 0 = on and on |
| `model` | – | Throws this model instead of a drawn particle, see [below](#models-as-particles). `size` is then its scale |
| `at`, `area`, `shape` | 0, 0, `"box"` | Center, half extents and form of the place where they start: `box`, `ball`, `ring`, or `surface`, see [below](#from-the-surface-of-a-thing) |
| `vel`, `spread`, `outward` | 0 | Speed, random speed in all directions, speed away from the center, m/s. If all start at one point, `outward` sends each its own way |
| `inherit` | 0 | Part of the speed of the source that particles take along |
| `life`, `size` | `[1, 2]`, `[0.05, 0.1]` | Seconds, half width in metres, each from–to |
| `grow` | – | Size over the life: `[[0, 1], [1, 4]]` = four times as large at the end |
| `color`, `colors` | white, – | Color with opacity, and its course: `[part of the life, r, g, b, a]` |
| `palette` | – | Up to six colors `[r, g, b]`. Each particle gets one, times `color` |
| `fade` | `[0.1, 0.5]` | Part of the life to fade in and out |
| `gravity` | 0 | m/s², negative rises |
| `drag`, `wind` | 1, 0 | How fast a particle takes on the speed of the air, per second, and how much of the wind counts |
| `swirl`, `swirl_size` | 0, 1 | Eddies: speed in m/s and size in metres |
| `spin` | 0 | Degrees per second |
| `sweep` | 170 | How far around the look `arc` goes, in degrees. Negative cuts from left to right |
| `follow` | 0 | Part of the movement of their source that particles take part in while they live, 0…1: 1 sticks to it, turns included |
| `pull`, `orbit` | 0 | Acceleration towards a point of the source, m/s², negative pushes away, and around its y axis |
| `pull_at`, `pull_range` | 0, 0 | That point, relative to the source, and how far both reach, 0 = everywhere |
| `sink` | false | What arrives at that point is gone |
| `trail`, `trail_width` | 0, 0.6 | A ribbon behind each particle: how many seconds it reaches back, and its width relative to the particle |
| `light` | – | `{ count = 3, power = 20, range = 8, fog = 0.5 }`: so many of them are real lamps. They have the color of the particles, `power` is shared |
| `hit` | `"none"` | On solid things: `slide`, `bounce`, `land` stays lying, `die`. `none` flies through. |
| `bounce` | 0.3 | Part of the speed that is left |
| `water` | `"ignore"` | On `[[water]]`: `die`, or `float` and drift with the current |
| `ground` | 0 | Part of the color taken from the ground below, 0…1 |
| `child`, `child_on` | –, `"hit"` | An effect that starts where a particle hits something, or at its `"end"`. Only its bursts count, up to 24 particles for each emitter. |
| `lit` | by look | How much light of the surroundings it takes, 0 = only its own color |
| `stretch` | by look | Length along the way it flies, in seconds of flight |
| `soft` | 0.25 | Smoke fades this many metres before it cuts into a surface |
| `always` | false | Not thinned out on low settings |
| `in_flow` | by look | While the [smoke nearby flows](#smoke-and-fire-that-flow): `hide` pauses this emitter, `above` lets it start over the box, where the calculated smoke ends, `keep` changes nothing. `smoke` and `flame` are `hide` if nothing is written |

| Key of `[[volume]]` | Default | |
|---|---|---|
| `file` | – | `volumes/<file>.vol` in the game folder |
| `at`, `height` | 0, 3 | Center of its foot, height of its box in metres |
| `seconds`, `loops`, `delay` | 2, false, 0 | Length of the sequence, or of one round when it loops |
| `heat`, `density` | 1, 1 | Brightness of the fire, thickness of the smoke. 0 = none |
| `wind` | 1 | How much the wind bends it. High columns rise faster and bend less |
| `color`, `tint` | `[0.2, 0.19, 0.18]`, white | Color of the smoke, color of the fire |

| Key of `[flow]` | Default | |
|---|---|---|
| `at`, `area`, `shape` | 0, 0.3, `"box"` | Where it burns, relative to the source: center, half extents and form, `box`, `ball` or `surface`, which is the whole thing that the source follows |
| `size`, `below` | 4, 0.25 | Width of the box in which the smoke flows, in metres. It is one and a half times as high. And how far it reaches below the source |
| `range` | 0 | A camera has to be this close, metres. 0 = eight times the width |
| `heat`, `fuel` | 1, 1.5 | How hot it is there, 0 = only smoke. Fuel per second that the air carries along until it has burned: more of it makes the flames higher |
| `flame` | 0.6 | Seconds a flame lives |
| `ragged` | 0.7 | 0 = burns evenly, 1 = in single tongues |
| `swell` | 0 | How much burning fuel expands. An explosion has about 1 |
| `smoke`, `soot` | 0.3, 0.5 | Smoke per second, and smoke from the fuel that burns |
| `linger` | 9 | Seconds until smoke is gone |
| `density`, `color`, `tint` | 1, dark grey, white | Thickness and color of the smoke, color of the fire |
| `vel` | `[0, 0.8, 0]` | Speed at the source, m/s |
| `rise`, `swirl` | 1, 1 | How strongly heat rises, how lively the eddies are |
| `delay`, `seconds` | 0, 0 | When it begins and how long it burns, 0 = as long as the effect |

| Key of `[push]` | Default | |
|---|---|---|
| `at` | 0 | Center of a shock wave: air that shoots away from there |
| `radius`, `power`, `life` | 6, 12, 0.5 | How far it comes in metres, speed of the air at the start in m/s, seconds until it is calm |
| `delay` | 0 | Seconds until it starts, for a blow with a wind-up |

| Key of `[light]` | Default | |
|---|---|---|
| `at` | 0 | Where it is, relative to the source |
| `color`, `power`, `range` | `[1, 0.45, 0.14]`, 10, 12 | Color, strength, and how far it reaches in metres |
| `flicker` | 0.3 | How much it flickers, 0 = steady |
| `life` | 0 | Goes out after so many seconds, 0 = as long as the effect runs. An effect that is only a light ends with it |
| `delay` | 0 | Seconds until it goes on |
| `fog` | 1 | How much it brightens fog. A flash that repeats many times a second wants little, or the whole room flickers |

A `[sound]` plays once at the start:

| Key of `[sound]` | Default | |
|---|---|---|
| `name` | required | A [sound](sound.md) of the game |
| `vol` | 1 | Loudness |
| `range` | 30 | How far it carries, metres |

Rough numbers for good pictures: dust and smoke have an opacity of 0.05 to 0.3 and grow three to six times, embers are 2 to 8 millimetres in size and 5 to 15 bright, sparks live less than a second.

### Looks that lie in a plane

Most particles turn towards the camera. These lie in the plane of their source: its y axis stands on it, −z is ahead.

| `look` | |
|---|---|
| `arc` | The bow of light behind a blade. In the first third of its life it runs from right to left through −z, then its end catches up. `size` is the reach, `sweep` how far around it goes, in degrees |
| `ring` | A thin ring that drags a frayed veil inwards. With `grow` it runs outwards |
| `rune` | A magic circle that draws itself during the first sixth of its life. Each particle is another one |
| `vortex` | A whirl that draws in and is dark behind, for portals |
| `crack` | Broken ground. `color` is the glow in the cracks, and may go out in `colors` while the opacity keeps them dark |
| `stain` | A mark: soot, frost, blood, slime. It takes light like the ground |

`crack` and `stain` cling to the ground, also to slopes, steps and stones, and need something solid within about a tenth of their size. The others float, and only where they are just below the ground they lie down on it. None of them can `hit` anything. As the `child` of a drop, a stain lands on the wall or the floor that the drop met.

Three more face the camera: `shell` is a dome of force that is bright at its outline and where it cuts other things, `zap` a jagged discharge with a branch that jumps three times while it lives (with `stretch` it spans along its `vel`, a stroke from the sky), `coin` a piece of metal that blinks as it turns over. In 2D scenes `ring`, `shell` and `coin` work, the others are left out.

## Forces, trails and what a shock wave does

A source can hold on to its particles. With `pull` they fall towards it, with `orbit` they circle it, with `follow` they come along when it moves. The source stays in force until its last particle is gone, also after `fx:stop`. `charge` and `whirl` of the library are examples:

```toml
[[emitter]]
look = "spark"
shape = "ball"
rate = 220
area = [1.1, 1.1, 1.1]
drag = 1                      # without it they swing back and forth for ever
pull = 13
orbit = 7
sink = true
trail = 0.14
```

`[push]` blows away everything light in its surroundings: smoke, dust, leaves on the ground, and it bends grass and the smoke of other volumes. How strongly a particle reacts follows from its `wind`. What starts together with the wave, the cloud of the same explosion, is left alone: its speed is part of its own emitter. A wave does not hurt or move anybody, that is up to the [weapon](weapons.md).

### From the surface of a thing

With `shape = "surface"` particles start all over the entity that the source follows, on a figure in its pose of this moment. `outward` then points away from the surface. If the source follows nothing, it is a ball.

```lua
fx:play("burning", { follow = guard })
fx:play("crumble", { follow = statue })
go(function()
    wait(0)                   -- the picture has to see it once more
    statue.visible = false
end)
```

### Models as particles

With `model = "brick"` an emitter throws models: shells, bricks, bottles. They are lit like any other thing, cast shadows, bounce off the ground and colliders, come to rest on their broad side and dissolve at the end of `life`. The model has to exist in the game. Those that a file in `effects/` names are loaded on their own.

```toml
[[emitter]]
model = "brick"
burst = 14
size = [0.8, 1.1]             # scale of the model
area = [0.5, 0.5, 0.2]
vel = [0, 2, 0]
spread = 2
life = [8, 14]
fade = [0, 0.1]               # the second number: part of the life in which it dissolves
gravity = 9.8
drag = 0.1
spin = 400
hit = "bounce"
```

They need more than drawn particles, so there are 256 at most, the oldest go first. `child`, `follow`, `pull`, `orbit`, `swirl`, `trail`, `light`, `grow`, `colors` and `water` do not work with them, `hit = "none"` falls through the floor. They push nothing and nobody trips over them: for that there are [bodies](physics.md).

## Smoke and fire that flow

With `[flow]` the fire and the smoke of an effect are calculated while the game runs, on a small grid on the graphics card. The smoke rolls along ceilings, around pillars and through an open door, not through a closed one. The wind carries it, but hardly under a roof. Whoever walks through drags it along, a shock wave tears it apart, and lamps and the sun shine into it with the shadows of what stands around. Embers, sparks and other particles with `wind` drift in its air.

```toml
[flow]
area = [0.6, 0.1, 0.6]
shape = "ball"
size = 5
fuel = 2.5
```

That is all it needs beside the emitters of the effect. Only fires near a camera flow, and only as many as the option `graphics.smoke` allows: 1, 2, 3 or 4 from `low` to `ultra`, none with `off`. All others stay particles. The two change softly: as the calculated smoke appears, the emitters with the look `smoke` and `flame` and the `[[volume]]` of the same effect step back, and the other way round. So an effect needs both, and should look alike in both. Fires of the same effect that stand close together share a box.

`explosion`, `grenade`, `fire_pool`, `smoke_column`, `smoke_grenade` and `burning` of the library have a `[flow]`, so things that [catch fire](materials.md#fire) flow too. `campfire`, `torch` and `brazier` have none, because their flame is the `fire` of the entity. Smoke alone goes well with it: `heat = 0.1`, `fuel = 0`.

The time for all of it is fixed, 0.8, 1.3, 2 or 3.5 ms per picture from `low` to `ultra`. If a card needs longer, each grid is calculated in fewer pictures and drawn with fewer steps, and in between the smoke glides on. Pictures of `skald shot` and `skald film` do not depend on that. `skald perf` lists the passes `flow` and `smoke`.

What stops smoke is everything solid that casts a shadow, with doors and other things that move. Something new in its way is noticed within four steps. Leaves that wave in the wind and figures let it pass. A gap narrower than a cell, that is `size` divided by 56 with `high`, can be closed for the smoke.

## Smoke and fire with a volume

Particles are cheap and go anywhere. A large fire, a column of smoke or an explosion near the camera looks better as a volume: a sequence of frames that a fluid simulation computed in advance. The smoke casts a shadow on itself, takes sun and sky, and its fire lights it from inside. It leans with the wind, flutters when it loops, and makes way for whoever walks through it. Add the particles, which fly farther than the box, in the same effect. An example is `games/labor/effects/blast.toml`.

`art/labor/effekte/volumen.py` lets Blender compute such a sequence and writes the file: `blender -b --python art/labor/effekte/volumen.py -- blaze`. A `.vol` file starts with `SKVL`, the length of a JSON text as 32 bit number and that text with `size`, `frames`, `min` and `max`, followed by two bytes per point, heat and soot, x first, then y, then z. These bytes may be packed with zstd. All volumes that the `effects/` of the game name are loaded with it: 48 frames of 56 × 96 × 56 points take 14 MB of graphics memory, because the card gets them packed in blocks. Eight are drawn at once, the nearest ones.

## Try values

```sh
skald set effect.torch.embers.rate 40
skald variants effect.torch.smoke.size 0.05;0.1,0.1;0.2,0.2;0.4
skald strip 0.05,0.15,0.4,1,2 --code "fx:play('explosion', { pos = v3(0, 1, 0) })"
```

`skald set` holds until a file reloads. Particles that already fly keep their look.

## What the light does

Smoke has a form: each puff knows from which side the light comes, light from behind shines through its edges. Particles take light from the sun with its shadow, from the sky, and from the lamps and fires around them, the strongest one with its shadow. Smoke shades smoke: a cloud of many puffs is dark on the side away from the light and in its depth, and fire inside it lights only what is near. Light is measured every fourth frame and hidden smoothly by fog. Feet, large flying creatures and swung blades stir up what floats and what lies on the ground.

## Limits

- 262,144 particles at once, all of them on the graphics card: about 30 MB. Further ones do not start.
- 4,096 trails at once. The newest take the place of the oldest.
- 4,096 particles with a `child` can meet something in one picture. The children of further ones do not start.
- Four fires at most [flow](#smoke-and-fire-that-flow) at once, with twelve sources in one box. Each takes 3 to 30 MB of graphics memory. The first picture after a jump to a place shows particles, the smoke has to form first.
- 16 shock waves at once move particles, the nearest ones.
- 1,024 sources at once with `follow`, `pull` or `orbit`, and 32 lamps from particles. Lamps fly the average way of their particles, not that of a certain one, and know the ground but no walls.
- `fx:burst`, a `child` and 2D scenes know no source: `follow`, `pull` and `orbit` do nothing there. 2D has no trails, surfaces and models either.
- The game cannot ask where a single particle is. What decides a fight does not hang on particles.
- Particles hit solid things about every eighth frame anew. Very thin and very fast things can miss each other.
- Leaves that a script or a wall moves away from under them stay in the air until the next measurement.
- At most 2,048 different kinds at once. Do not give `fx:burst` a random `gravity` or `drag` for each call: `size`, `vel`, `life`, `color` and `count` may be random.
- A burst whose place, speed or color is not a number is left out, with one warning in the log. `v3(0, 0, 0)` has no direction: dividing it by its length gives such numbers.
