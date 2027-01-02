# Animals

A character with a `[beast]` section walks on its own legs: wolf, horse, tiger, deer, spider, beetle, or a bird on the ground. You set its velocity, the engine does the rest. It chooses the gait, plants each foot on the ground and leaves it there until the foot lifts again, bends the spine in curves, tilts the body with the slope and moves shoulder blades, neck, tail, ears and ribs. Clips add what is special: a bite, a howl, lying down.

```toml
# characters/wolf.toml
model = "wolf"
anims = "wolf"
idle = "rest"
radius = 0.24
height = 0.95
weight = 45

[beast]
kind = "dog"
```

```lua
wolf.vel = dir_of(wolf.yaw) * 9     -- gallops. An animal moves where it looks, so turn it first
```

The scene `quadruped` of the game `lab` shows all of this: `skald --game lab dev --scene quadruped`.

## An animal from an asset pack

Most packs bring a wolf together with its animations. Those play as they were made:

```sh
skald import wolf.glb                               # model, characters/wolf.toml, and every animation as a clip
skald import wolf_anims --motions --library wolf    # more animations for it, from a folder or a single file
```

The import prints which clips it wrote to `anims/wolf.toml`:

```toml
[idle]
motion = "wolf/idle"
[run]
motion = "wolf/run_cycle"
loop = true
[bite]
motion = "wolf/bite"
```

- **Standing.** `idle` of the character names the clip. The import puts a recorded one there if one is called `idle` or `stand`.
- **Walking and running.** Clips called `walk`, `trot`, `canter`, `run` or `gallop` are gaits. The engine sees from the feet how fast each is meant, picks the one for the speed of the animal, plays it faster or slower to fit and blends from one to the next with the feet in time. One gait is enough. Clips with other names go into the list `gaits` in `[beast]`. Between standing and the slowest gait the two are mixed. An animal without recorded gaits walks as computed by the engine.
- **Everything else.** `wolf:play("bite")` fades in and out over whatever the animal does and reports `done` and its events. If the wolf moves ahead in the recording, the character moves along. `wolf:base("swim")` keeps a loop on, moving or not, until `wolf:base("idle")`.

| Key of a clip with a `motion` | Meaning |
|---|---|
| `motion` | `"library/name"`, listed by `skald motions` |
| `from`, `to` | Only this part, in seconds |
| `loop` | Repeat it. Rounds do so by themselves |
| `speed` | For a gait: m/s, if the feet do not tell it or tell it wrong |
| `upper` | Only neck, head and what hangs on them, the legs keep walking |
| `event` | As in every clip: `[{ t = 0.4, name = "on" }]` |

Clips with keys and clips with a motion can stand in the same file. Those with keys, like the bite [below](#clips), are differences from the computed gait and show it while they play.

What to know:

- Bones turn and slide as they were recorded, so lips, eyelids and folds of the nose that move away from their parent work. Clips that were imported with Skald 0.3.23 or older have no sliding: import the file again.
- The recording decides about the feet. They are not held on steps and stones, the body only tilts with the slope. For rough ground set `gaits = []`: then the engine walks and the recordings are for the rest.
- Turning on the spot shows the standing clip.
- Files that only have animations need the same bones with the same names, in the same resting pose as the model. If too few match or they lie elsewhere, the character says so when it loads.
- If the model came without a usable [skeleton for an animal](#the-skeleton), such as a dragon or a fish, it can still play recordings as a [free-body creature](scene-format.md#free-body-creatures), but not choose a gait.

## The skeleton

The engine finds the roles by itself. Legs are the branches that end at the ground, the head is in front, the tail behind. Names only decide where the shape is not enough: `head`, `jaw`, `ear`, `tail`, and `scapula` or `shoulder` for a shoulder blade. A leg has two or three bones and a foot. Use three for paws and hooves, thigh, shin and metatarsus: the lowest bone folds and unfolds with the length of the leg. The model stands on y = 0 and looks along −z, with all bones unrotated in the rest pose.

`skald import wolf.glb` recognises such skeletons, turns them to the front, prints which bone it takes for what, and writes `characters/` and `anims/` files that walk at once, [with the animations of the file](#an-animal-from-an-asset-pack) if it has any. Small bones beside a foot that only correct the skin are no legs. If it takes the animal for a human, because the bones are called `upperarm` and `hand`, say `skald import wolf.glb --beast`. If it has already written `characters/wolf.toml` and `anims/wolf.toml` for a human, delete these two first. `--human` is the opposite.

If a guess is wrong, name the bones:

| Key of `[beast]` | Default | Meaning |
|---|---|---|
| `kind` | `"dog"` | `dog`, `horse`, `cat`, `insect` or `bird`: order of the feet, posture of neck and tail, how far the back bends |
| `spine` | found | Bones from the pelvis to the chest |
| `neck`, `head`, `jaw` | found | `neck` is a list from the shoulders up |
| `ears`, `tail` | found | Lists |
| `legs` | found | `[{ girdle = "scapula_l", bones = ["humerus_l", "radius_l", "carpus_l", "paw_l"] }, …]`. The last bone is the foot. |
| `swim` | 1.32 for a horse, 1.2 for a dog or cat, otherwise 0 | How deep it stands before it swims, in hip heights. 0 = it cannot, and walks on the bottom |
| `trot`, `canter`, `gallop` | from the leg length | Speeds in m/s from which these gaits begin |
| `gaits` | those called `walk`, `trot`, `canter`, `run` or `gallop` | [Recorded](#an-animal-from-an-asset-pack) clips to walk and run with. `[]` = the engine always computes the gait |
| `flex` | 1 | How far the back curls in a gallop |
| `carry` | `[0, 0]` | Raise the neck when standing and when running, in degrees |
| `tail_lift` | 0 | Raise the tail |
| `long` | from the legs | Half the length of the body for collisions, in metres at scale 1 |

`hair` lists bone chains `<name>_0, <name>_1, …` that swing: mane, forelock, long ears. The capsule of `radius` and `height` stands in the middle. Chest and rump are pushed out of walls as well, and others walk around the whole length.

### Gaits

| Gait | Begins | Footfall |
|---|---|---|
| `walk` | | Four beats, always two or three feet on the ground |
| `amble` | just below the trot | Faster walk, where the kind has one |
| `trot` | `trot` | Diagonal pairs, with a moment in the air |
| `canter` | `canter` | Three beats |
| `gallop` | `gallop` | Four beats and a leap. Dogs and cats gather and stretch their backs. |

In canter and gallop one foreleg reaches further than the other. In a curve that is the inner one, and the animal changes in the leap when it turns the other way. `e.lead` says which it is.

The defaults follow the Froude number, the ratio of speed to leg length at which real animals change gait. A wolf with legs of 0.65 m trots from about 1.8 m/s and gallops from 5.8 m/s. With six or eight legs, two groups of legs take turns. Turning on the spot steps from foot to foot.

Between solid colliders each foot feels for a level place close to where it wants to go, stays outside of walls and lifts over what lies in its way. The body sinks until every standing leg reaches the ground. Beyond 45 m from the camera, feet use the plane under the character. On terrain alone all of this costs a few microseconds per animal.

### Water

A horse, dog or cat that gets into deep water swims: only the head and the line of the back stay above it, and the legs paddle. You still set `e.vel` and nothing else, about 1.5 to 2 m/s look right. Where the bank rises, it feels the ground again and walks out. `e.swimming` is true meanwhile, and `e.swims` says whether it can at all. The current of a river carries it along.

### Wings

```toml
[beast.wings]
left = ["wing_l_0", "wing_l_1", "wing_l_2"]     # from the shoulder outwards
right = ["wing_r_0", "wing_r_1", "wing_r_2"]
```

| Key of `[beast.wings]` | Default | Meaning |
|---|---|---|
| `left`, `right` | required | Bones of each wing. In the model they are spread out to the sides |
| `beat` | from the span | Beats per second. Large wings beat slowly |
| `fold` | `[72, -146, 152]` | How far each bone folds on the ground against the one before, in degrees: > 0 to the back |

With `e.flying = true` the animal flies: from then on `e.vel` counts upwards too, nothing pulls it down, and the legs are tucked up. The wings beat as hard as climbing and hovering need, glide in fast and falling flight, and brake before the landing. When it comes down on the ground or on water, `e.flying` ends by itself. On the ground the wings lie folded at its sides.

```lua
eagle.vel = dir_of(eagle.yaw) * 9
eagle.flying = true
eagle.vel = dir_of(eagle.yaw) * 12 + UP * 3      -- climbs
```

[`skald/mount`](riding.md#flying) flies such an animal with a rider.

## Clips

`anims/<name>.toml` has the [usual format](animation.md) with other keys. Every value is a difference from what gait and ground do. A clip that sets nothing changes nothing, so one clip fits every gait and every animal. Angles are `[turn, lift, roll]` in degrees: turn > 0 to the left, lift > 0 up, roll > 0 raises the right side. Lengths are in hip heights: x right, y up, −z forward.

```toml
[bite]
key = [
  { t = 0.0 },
  { t = 0.10, neck = [0, 8, 0], jaw = 22, ears = -1.0, chest = [0, -0.06, 0.06] },
  { t = 0.20, neck = [0, -10, 0], jaw = 34, chest = [0, 0, -0.16], move = [0, 0.38], ease = "out" },
  { t = 0.26, jaw = 2 },
  { t = 0.60, neck = [0, 0, 0], jaw = 0, chest = [0, 0, 0], ears = 0 },
]
event = [{ t = 0.13, name = "on" }, { t = 0.30, name = "off" }, { t = 0.50, name = "free" }]
```

| Key | Meaning |
|---|---|
| `shift`, `turn` | Move and rotate the whole body |
| `hips`, `hips_rot`, `chest`, `chest_rot` | Move and rotate the hindquarters and the forequarters. The spine between them bends. |
| `neck`, `head` | Angles, spread over all bones of the neck |
| `jaw` | Degrees |
| `ears` | −1 flat, 0 relaxed, 1 pricked |
| `tail` | `[turn, lift]` |
| `foot_fl`, `foot_fr`, `foot_hl`, `foot_hr` | Move a foot away from its place: front left, front right, hind left, hind right |
| `loose` | 1 = the feet hang from the body and do not stand: leap, fall, lie on the side |
| `exact` | 1 = the feet follow at once and do not step: scrape, strike with a paw |
| `move` | `[right, forward]`: distance the clip has travelled so far |

Keys that a line leaves out keep their last value. `loop`, `base`, `ease` and `event` work as for humans. With `upper = true` the animal keeps walking: growl on the move, snap at full gallop. `e:look(target)` works on top of every clip.

## In scripts

| | |
|---|---|
| `e.pace` | `"stand"`, `"walk"`, `"amble"`, `"trot"`, `"canter"`, `"gallop"`, `"air"`, `"swim"` or `"fly"`. nil for other characters |
| `e.lead` | `"left"` or `"right"`: the foreleg that leads in canter and gallop |
| `e.swims`, `e.swimming` | It [can swim](#water), it swims now |
| `e.winged`, `e.flying` | It has [wings](#wings), it flies. `flying` can be set |
| `e.saddle` | Position of its saddle in the world, nil without one |
| `e.stride` | Position in the beat, 0…1 |
| `e:feet()` | List of `{ pos, down }`: tip of each foot and whether it stands |
| `step` event | One per footfall, with `force`. Play hoofbeats here. |
| `e:attack{ bone = "jaw", radius = 0.2 }` | Teeth, paws and hooves hit like blades. In `skald/combat` write `bone` and `radius` into the attack. |

### `skald/beast`

Steering for animals, which cannot walk sideways. `s` is a table of your own with `s.e`, the animal. The module keeps `s.speed` in it.

| Function | Effect |
|---|---|
| `beast.steer(s, to, speed, { turn, others, stop }, dt)` | Run to a point, around walls and past `others` (a list of such tables). `turn` = degrees per second (150), `stop` = distance at which it halts (0.5). Returns the distance. |
| `beast.halt(s, dt)` | Slow down and stand |
| `beast.face(s, pos, dt)` | Standing, turn towards a point once the neck cannot reach any further |
| `beast.ride(s, x, y, sprint, { walk, trot, gallop, turn, cam }, dt)` | The simplest way to ride. With weight, jumps, water and flight: [`skald/mount`](riding.md). Relative to the camera, with `input.x`, `input.y`. `cam` = that of the rider on a [split screen](building-blocks.md#skaldplayers), otherwise the first |

### `skald/pack`

A pack that hunts: it stalks, surrounds its prey, attacks from the side and from behind, retreats in an arc, pursues whoever runs, howls, and flees when too many have fallen. Every animal is a fighter of [`skald/combat`](scripting.md#skaldcombat). A game with its own combat can pass its own tables instead: they need `e`, `hp`, `max_hp` and the methods `dead()`, `ready()`, `update(dt, prey)`, `attack(a)` and `action(name, clip, o)`, and the game emits `stagger` and `death` with `f`. The wolves of [Klamm](https://github.com/skaldengine/klamm) do this.

```lua
local combat, pack = require("skald/combat"), require("skald/pack")
local wolves = {}
for _, e in world:all("wolf") do
    table.insert(wolves, combat.fighter(e, { hp = 70, poise = 12, team = "pack" }))
end
local p = pack.new(wolves, { home = v3(20, 0, 5), roam = 12 })
p:hunt(hero)            -- hero is a fighter of another team. nil ends the hunt
function tick(dt) pack.update(dt) end
```

| Key | Default | |
|---|---|---|
| `home`, `roam` | first animal, 14 | Where they wander without prey |
| `sight` | 26 | For your script: distance at which they should notice prey |
| `ring` | 5.2 | Distance while they circle |
| `attackers` | 2 | How many attack at once |
| `pause` | `{ 1.2, 3.0 }` | Seconds between attacks |
| `walk`, `trot`, `run` | 1.1, 2.9, 9 | m/s |
| `turn` | 150 | Degrees per second |
| `leap` | 3.4 | Distance from which they leap |
| `brave` | 0.3 | An animal with less than this share of its life retreats |
| `moral` | 0.5 | If this share of the pack falls, the rest flees |
| `keep` | | `function(to, w)`: returns where animal `w` should run instead of `to`. Keeps a pack out of a river or on a path. `w.e` is the entity |
| `howl` | 0 | Seconds between howls while they wander. 0 = only when a hunt begins |
| `bite`, `lunge` | | Attacks as in `skald/combat` |
| `clips` | | Names of the clips `howl`, `growl`, `hurt`, `die`, `rest` |

`p:sing()` makes them howl one after the other. `p.mood` is `roam`, `stalk`, `circle` or `flee`. Events: `pack` with `pack, mood`, `pack_howl` and `pack_growl` with `pack, who`. Play the voices there. `pack.clear()` forgets all packs.

## Riding

This is what the engine does with a rider. The module [`skald/mount`](riding.md) makes a mount of it: steering with weight, jumping, swimming, flying, fighting, falling, coming when called.

```toml
[beast.seat]
bone = "back"
at = [0, 0.165, -0.05]
reins = ["rein_l", "rein_r"]
```

| Key of `[beast.seat]` | Default | Meaning |
|---|---|---|
| `bone` | required | The saddle moves with this bone |
| `at` | required | Where the rider sits, from that bone, in metres at scale 1 |
| `stirrup` | `[0.36, 0.72]` | Stirrups: distance to the side, depth below the seat |
| `reins` | – | Two bones at the ends of the reins, left and right. The hands take them along |

| | |
|---|---|
| `e:mount(horse, seconds)` | A human climbs on from the side where it stands. Default 1.7 s, 0 = sits at once. Ends with the event `done` and `clip = "mount"`. |
| `e:dismount(seconds, side)` | Default 1.3 s, `"left"` or `"right"`. Ends with `clip = "dismount"`. |
| `e.mounted`, `horse.rider` | The animal under a rider and the rider on an animal, or nil |
| `e.seated` | 0 = on the ground, 1 = firmly in the saddle |
| `e:reins(hands)` | Which hands of the rider stay on the reins while a clip moves the upper body: `"left"`, `"both"` or `"none"` |
| `e:unseat(push)` | Off at once, with the speed of the animal and `push` in m/s on top. The rider lands on their feet if they can. To let them fall, use [`e:fall`](physics.md#ragdolls) |

The rider absorbs the movement of the back, rises to the trot, leans forward in a gallop, back on the way downhill and into every curve, and holds the reins, which follow the hands. The feet stay in the stirrups. Clips of the rider move the upper body only, so a sword stroke works from the saddle. Steer the animal, not the rider. While mounted, the rider does not collide.

A rider who falls, leaves the saddle. An animal that falls takes its rider with it. A [hit](physics.md#hits) throws them off when the character file says `unseat`. [Free-body creatures](scene-format.md#free-body-creatures) carry somebody too, with `[seat]` in place of `[beast.seat]`.

## Fur

The shortest way to a coat is a table `groom` in its material: single hairs grow on the skin of any figure, without strands in the model. See [Hair and fur](hair.md). What follows is for strands that belong to the model. Both go together, `groom` as underwool below long strands.

Such fur is made of real strands: thin ribbons in the model that grow from the skin, move with the bones and sway in the wind. A [material](scene-format.md#materials) with `fur = true` shades them as hair, with one highlight in the colour of the light, a second one shifted towards the root in the colour of the hair, and light that shines through from behind. Far away the strands merge into fewer and wider ones, so a pack in the distance costs little.

- Give every strand its own loose ribbon with u running from root to tip. The shader reads the direction of the hair from the UVs.
- Vertex colours: red = light that reaches this point between the hairs, blue = variation of the tint, alpha = how far the wind moves it (1 = 10 cm at the tip).
- Rays pass through loose strands and meet the skin below. Let the skin have the colour of the coat.
- A short, smooth coat needs no strands: `fur = true` on the body itself shades it as hair that lies flat. There the UVs run along the coat. If the material has a layer `b`, alpha selects that layer and there is no wind.

`art/lab/quadruped/` builds a wolf with 100,000 strands and a horse with mane and tail in Python.
