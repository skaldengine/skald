# Characters of your own

From a figure of another program to one that walks, holds things and moves its hair. Everything on this page is done by `skald import` as far as the file allows. What is left is a line or two in text files.

```sh
skald import hero.glb                          # model, materials, skeleton, characters/hero.toml
skald import downloads/ --motions --library hero   # motions from a folder: motions/hero.skmo, moves/hero.toml
```

```toml
[[entity]]
name = "hero"
character = "hero"
pos = [0, 0, 0]
```

Without motions the figure walks too: the engine works out standing, walking, running, stairs and slopes by itself.

Without a figure of your own yet, take the one of `skald new` and change that: [Your first character](first-character.md) takes about 20 minutes. Animals and creatures with four legs have [a page of their own](beasts.md), props and houses are in [Models from other programs](importing.md).

## Five minutes: a figure from Mixamo walks in your game

The same steps work for a figure and motions in glTF, only the file names differ.

**1. A game to walk in.**

```sh
skald new mygame
cd mygame
```

**2. Download.** Create a folder `downloads` next to `mygame`, not inside it.

| What | Settings on the Mixamo page | Save as |
|---|---|---|
| The figure, without choosing an animation | FBX Binary, T-pose | `downloads/hero.fbx` |
| Standing, walking, running, and what else you like | FBX Binary, *Without Skin*, 30 frames per second. *In Place* may be on or off | `downloads/motions/idle.fbx`, `walk.fbx`, `run.fbx`, `wave.fbx`, … |

The files decide the names in the game, because inside they are all called `mixamo.com`. The one for standing needs `idle` or `stand` in its name.

**3. Import.**

```sh
skald import ../downloads/hero.fbx --no-motions
skald import ../downloads/motions --motions --library hero
```

The first command prints the size of the figure. A person should be between 1.5 and 2 m high. The second prints one line for every motion with its length, `loop` and its speed, then what it set up. Now the game has these files:

| File | |
|---|---|
| `models/hero.skraw`, `textures/`, `materials.toml` | How it looks |
| `characters/hero.toml` | Size, weight, and `moves = "hero"`, which switches the recorded walking on |
| `motions/hero.skmo` | All motions, packed |
| `moves/hero.toml` | When it stands, walks and runs |
| `anims/hero.toml` | Everything else as clips, here `wave` |

**4. Put it into the scene.** In `scenes/start.toml` there is an entity `hero` with `character = "wanderer"`. Change this one line:

```toml
[[entity]]
name = "hero"
character = "hero"
pos = [1.2, 0, 21]
ground = true
```

**5. Play.**

```sh
skald play
```

The script of the game looks for the entity `hero` and moves it, so the keys work at once. If the figure walks slower or faster than in its recording, put the speeds that the import printed into `move` in `scripts/start.luau`: `speed` is the walk in m/s, `sprint` the factor from there to the run.

A clip is played by a script: `hero:play("wave")`. To try it without writing one, let `skald dev` run and enter this in a second terminal:

```sh
skald eval "world:find('hero'):play('wave')"
```

| If | Then |
|---|---|
| the import says that bones are missing | [assign them](#bones-are-recognised-by-name) |
| the figure is too large or too small | the import puts a wrong unit right by itself and says so. For anything else import it again with `--scale 1.1` or the like |
| it walks backwards | the import could not tell front from back. Import the figure again with `--turn 0`, and if that changes nothing with `--turn 180` |
| it glides without moving its legs like in the recording | look whether `walk` has `loop` in the printed list. If not, import this file alone with `--loop` |
| its feet slide | `skald anim slide hero` measures it. Mostly the speed in the script does not fit the recording |
| arms or feet are twisted | the pose used for comparing was not upright, name a better one with `ref` in a [recipe](motion.md#recipes) |

An import can be repeated at any time. It replaces model and motions, and leaves `characters/hero.toml` and the clips you changed alone.

## What the import tells you

It prints lines, no JSON. For a figure without motions they have this shape:

```console
  Model      models/hero.skraw  18240 triangles, 0.98 × 1.82 × 0.41 m (width, height, depth), 71 bones
  Materials  hero_skin, hero_cloth
  Character  characters/hero.toml
  Prepared   …
  Note: Character moved by 0.02 m so that it stands on the ground
Done, the files are in …. Add this to a scene:
[[entity]]
name = "hero"
character = "hero"
pos = [0, 0, 0]
```

Read the notes. Nothing is corrected silently, and these are the ones that concern figures:

| Note | What it means for you |
|---|---|
| `scaled by 0.01 because the figure would be 181.000 m tall (--scale 1 keeps it)` | The unit was wrong and is right now. The import tries centimetres, millimetres, inches, feet and metres until the figure is between 1.2 and 2.6 m tall. It does so only below 0.3 m and above 5 m, so a giant of 4 m stays one |
| `The figure is 7.200 m tall. If the unit is wrong, import again with --scale` | No unit makes a person of it. Decide yourself |
| `If this is a human: fore_l was not recognised. Name them in a TOML file, …` | [Assign the bones](#bones-are-recognised-by-name) |
| `The skeleton is an animal: … Change that in [beast] if it is wrong` | Four feet on the ground, or two and a tail. [Animals](beasts.md) |
| `The skeleton is neither human nor an animal with legs: it only moves as a bone chain …` | Snakes and fish, see [free-body creatures](scene-format.md#free-body-creatures). For a statue import with `--static` |
| `hero.… was changed by hand and stays as it is` | A file under `faces/` that you have edited is never overwritten |
| `characters/mia.toml does not use its face yet. Write `face = "mia"` at the top` | The character file is older than the face. Add the line |
| `The animations are left out: …` | The model is there, the reason why its motions are not stands behind the colon |
| `The shades and outlines of MToon are left out, Skald lights the figure itself` | See [VRM figures](#vrm-figures) |

These errors stop the import before it writes a figure:

| Error | What to do |
|---|---|
| `300 bones are too many, the limit is 256. --static imports the model without its skeleton` | Remove the bones of the control rig before the export: in Blender *Only Deform Bones* |
| `--bones: 'elbow_l' is not a bone of the common skeleton. Available: …` | The name on the left of the TOML file is one of the engine: `fore_l` |
| `--bones: the model has no bone 'MyElbow'. Available: …` | The name on the right is one of the file, with capitals as printed |
| `the named bones do not make a human: hips, spine, arms and legs have to hang together` | An arm was given a bone of a leg, or a hand is above its elbow in the skeleton |
| `'hero' is already there and came from another file, …. Keep both with --name and a name of its own, or replace it with --replace` | Two files called `hero` |

## The character file

The import writes `characters/hero.toml` once and never touches it again. It begins like this:

```toml
# characters/hero.toml
model = "hero"
anims = "hero"              # anims/hero.toml
idle = "stand"
radius = 0.30
height = 1.82
weight = 80
print = [0, 0, 0]           # footprints (length, width, depth), for example [0.15, 0.06, 0.05] on snow
```

`radius` and `height` are measured on the model, in metres. `weight` is a guess, in kilograms: correct it, because it decides how far a [blow](physics.md#hits) throws the figure and who pushes whom. `anims/hero.toml` holds the bearing `stand`. The pose is the one of the `skald new` figure, so a queen stands like a wanderer until you change it: [Animation](animation.md).

What you add, one table at a time:

| Table | Gives the figure | Described in |
|---|---|---|
| `moves = "hero"` | Recorded walking | [Movement graphs](moves.md) |
| `[weapon]` | A thing in the hand | [below](#a-thing-in-the-hand) |
| `[spring.<name>]` | Hair, pouches and straps that swing | [below](#hair-pouches-and-tails) |
| `[cloth.<name>]` | A cape, a coat, a skirt | [Capes, coats and hair](moves.md#capes-coats-and-hair) |
| `[hair]` | Hair that grows from a material | [Hair](hair.md) |
| `face = "hero"`, `voice = "hero"` | Expressions, blinking, lips | [Faces and speech](faces.md) |
| `[hit]`, `[ragdoll]` | How it takes blows and falls | [Physics](physics.md#hits) |
| `[life]` | How much weight and tiredness one sees | [All keys](scene-format.md#characters) |

## Where the figure comes from

| From | Do this |
|---|---|
| Mixamo | [As above](#five-minutes-a-figure-from-mixamo-walks-in-your-game): the figure with skin, the motions without |
| Unreal mannequin | Export the skeletal mesh and the animations as glTF or FBX from the Content Browser. Bones for tools, such as `ik_hand_gun`, come along and do nothing |
| VRoid and other VRM figures | Import the `.vrm` as it is, see [below](#vrm-figures) |
| Blender, Maya, Character Creator, Daz | Export glTF or FBX with the skeleton. In a T-pose or A-pose, standing upright |

The figure may be of any height and in any unit. If it comes out too large or too small, use [`--scale`](cli.md#skald-import-file).

## VRM figures

A `.vrm`, for example from VRoid Studio, says more about itself than other files. `skald import mia.vrm` makes a complete figure of it, from version 0 and version 1:

| In the file | In the game |
|---|---|
| Which bone is which | The skeleton, however the bones are called |
| Expressions: joy, anger, sorrow, those of the author | `faces/mia.toml`, for `e:express("happy")`. The import prints the names |
| Blinking, sounds, gaze | [`[shapes]`](faces.md#shapes-with-other-names) and `[eyes]` in the same file: it blinks by itself, looks at things and moves its lips when it [speaks](faces.md#speech) |
| Hair, skirt and other bones that swing | `[spring]` in `characters/mia.toml`, with the stiffness, damping, gravity and size of the file. They go around the body by themselves, so its colliders are not needed |
| Author and licence | Printed, and in the first line of `characters/mia.toml`. Look at them before you publish the game |

`joy`, `sorrow` and `fun` of version 0 are called `happy`, `sad` and `relaxed`. A figure from VRoid Studio also has single shapes for brows and mouth, and with them it can do all the [built-in expressions](faces.md#expressions). For others the import mixes `stern`, `afraid`, `pain` and similar ones from what is there. Both are a start: open `faces/mia.toml` and change what you do not like. From then on the import leaves the file alone.

Drawn shading and outlines (MToon) do not come along, the figure is lit like everything else.

## Bones are recognised by name

The import finds hips, spine, chest, head, arms and legs by their names and gives them [the names of the engine](scene-format.md#humanoid-skeleton). Neck, collarbones and vertebrae that are missing are added. Feet that hang on the root are put back on the legs. Every other bone keeps its name with `x_` in front, and stays where it was.

If a bone is not found, the import prints which one is missing and what the bones of the file are called. Put them into a file and import again:

```toml
# bones.toml
hips = "MyPelvis"
fore_l = "MyElbowLeft"
```

```sh
skald import hero.glb --bones bones.toml
```

The same file works for the motions of this skeleton.

What it knows without help: names from Mixamo, Unreal, CMU, Rokoko, VRM, Rigify, Auto-Rig Pro, Biped, Daz, Character Creator and SMPL, and skeletons that are named after joints, `Knee` instead of `Shin`. A side can be written `_L`, `.l`, `Left` or `left_`. These 13 have to be there, recognised or assigned by hand: the head, and on both sides upper arm, forearm, hand, thigh, shin and foot.

| Missing | What happens |
|---|---|
| Hips, chest | The bone where the two legs or the two arms meet is taken |
| Spine | Added halfway between hips and chest |
| Neck | Added at three quarters of the way from chest to head |
| Collarbone | Added between chest and upper arm |
| Toes, fingers | Left out. The foot is then one piece, the hand stays open |

An added bone moves nothing by itself, because no skin hangs on it. It only gives the recordings a place.

## Motions from somewhere else

A motion does not have to be made for your figure. It is carried over to the common skeleton once, and from there to every human figure, tall or short: every arm and leg points where it pointed in the recording, and the feet stay on the ground.

A motion that walks on the spot is given its way, and one that repeats becomes a loop. If there is a walk or a run, the import writes a graph that uses it for standing, walking and running, and everything else becomes a clip. [What it sets up](motion.md#what-it-sets-up) explains the rules, [Movement graphs](moves.md) how to go on from there: states, blend spaces, motion matching, layers.

Then look at it:

```sh
skald motions hero/* -o cache/hero.png         # all motions as a sheet
skald anim explain hero                        # why it moves like this right now
skald anim slide hero                          # do the feet slide?
```

## More bones than needed

Most skeletons have more bones than the 23 that motions are made of. For these the engine finds out by itself what they are for:

- **Single fingers.** A [recording that has them](motion.md#fingers) moves each one. Otherwise they close together with the hand. A thing in the hand closes them: how thick it is there is measured on its model, and each joint bends until it lies on it. `fist` under [`[weapon]`](scene-format.md#characters) sets it by hand, and `e:fingers("hand_r", 0.8)` does it from a script.
- **Twist bones** in arms and legs. They share the twist of hand and foot, so that the forearm does not look like a candy wrapper.
- **More vertebrae.** They bend with those above and below them.
- **Eyes.** They become `eye_l` and `eye_r`, which [faces](faces.md) turn.

Everything else is rigid and moves with the bone it hangs on.

How it recognises fingers: the bone hangs below a hand and is called `thumb`, `index`, `mid…`, `ring`, `pink…` or `little`, or `Finger0` to `Finger4` as in Biped, where 0 is the thumb. Bones with `string`, `weapon`, `attach`, `nub`, `_end` or `ik_` in their name are no fingers. A hand that does nothing is closed by 0.35, a fist is 1:

```sh
skald eval "world:find('hero'):fingers('hand_r', 1)"      # a fist
skald look --at hero --side right
skald eval "world:find('hero'):fingers('hand_r', nil)"    # as the pose wants it again
```

## Hair, pouches and tails

Short and shoulder-length hair can [grow from the material](hair.md) and needs neither bones nor cards. This is for hair that belongs to the model, and for everything else that dangles.

Bones that hang loosely swing if the character file says so:

```toml
[spring.hair]
bones = ["x_hair*"]
stiff = 0.5
damping = 0.35

[spring.pouches]
bones = ["x_pouch_l", "x_pouch_r"]
stiff = 0.5
air = 0
limit = 30
```

For a new figure the import writes these sections, for bones whose names speak of hair, braids, ribbons, straps, pouches, skirts, tails and ears, and for all that a [VRM file](#vrm-figures) lets swing. [All keys](scene-format.md#characters) are listed with the characters. The bones go around the body and fly in the wind. `x_hair*` stands for all bones that begin like this, and what hangs on them swings along.

| It | Change |
|---|---|
| dangles like a rope | `stiff` up |
| trembles for too long | `damping` up |
| lags behind in a run | `follow` up |
| bends in ways it should not | `limit` down |
| goes through the body | `thick` up |

Springs cost little and suit strands. For a wide cape or a coat that folds, use a grid of bones as [cloth](moves.md#capes-coats-and-hair).

What the import writes for each kind of thing, recognised by the words in the names of the bones:

| Section | Words | Values |
|---|---|---|
| `[spring.hair]` | hair, pony, braid, bang, fringe, strand, ahoge, beard | `stiff = 0.5`, `damping = 0.35` |
| `[spring.straps]` | ribbon, strap, tassel, rope, scarf, tie, necklace, earring, feather | `stiff = 0.2`, `damping = 0.3`, `air = 0.8` |
| `[spring.pouches]` | pouch, bag, bottle, flask, lantern, holster, scabbard, quiver | `stiff = 0.5`, `damping = 0.55`, `air = 0`, `limit = 30` |
| `[spring.skirt]` | skirt, coat, cloak, cape, robe, tabard, apron, dress | `stiff = 0.45`, `damping = 0.5`, `thick = 0.03`, `limit = 60` |
| `[spring.tail]` | tail | `stiff = 0.6`, `gravity = 0.5` |
| `[spring.ears]` | ear, ears | `stiff = 0.8`, `damping = 0.5`, `limit = 40` |

An older character file does not get them, because the import leaves it alone. Copy the section from here, then try the figure:

```sh
skald eval "world:find('hero').vel = v3(0, 0, -4)"
skald look --at hero --side left
```

Mistakes are named with the bones that are still free:

| Error | |
|---|---|
| `spring.hair: no bone is called 'hair*'. Free bones: x_hair_l_01, …` | Bones that are not part of the body begin with `x_` |
| `spring.hair: bones is missing. Free bones: …` | The section has no `bones` |
| `spring.hair: the bone 'head' already belongs to the body, its hair or its cloth. Free bones: …` | The pattern is too wide, or a `[cloth]` has the bone |
| `spring.hair: the bone 'x_tail_1' is already in spring.tail` | One bone, one section |

Up to 26 m from the camera everything swings in full, from there on less, and beyond 36 m the loose bones hang rigidly on the body.

## A thing in the hand

```toml
[weapon]
model = "sword"
offset = [0, 0, 0]
rot = [0, 0, 0]
blade = [0.1, 0.9, 0.03]
```

`offset` is in metres and `rot` in degrees, both from the middle of the right hand. `blade` is where the edge begins and ends along the thing and how thick it is, in metres: that is what hits. If it sits askew, turn it with `rot` while the game runs and look at `skald look --at hero --side right`. How it swings and hits: [`skald/combat`](scripting.md#skaldcombat).

## Many of them

Give every kind of figure its own file in `characters/`. Several can share one model, one library and one graph. Those far away or out of view are [worked out less often](moves.md#many-characters) by themselves.

## Worked example: from a download to a guard in the scene

A guard with a lantern, a pouch and a scarf, from one file `guard.glb` with a skeleton and without motions.

```sh
skald import ../downloads/guard.glb
skald model new lantern --like lantern
```

The import prints 1.79 m, recognises the skeleton and writes `[spring.pouches]`, because a bone is called `Pouch_01`. The scarf is called `Cloth_A` in the file, which says nothing, so it gets its section by hand:

```toml
# characters/guard.toml
model = "guard"
anims = "guard"
idle = "stand"
radius = 0.32
height = 1.79
weight = 95                 # with armour

[weapon]
model = "lantern"
rot = [0, 0, 0]
blade = [0, 0.3, 0.05]     # required, even if it never hits

[spring.pouches]
bones = [
  "x_pouch_01",
]
stiff = 0.5
damping = 0.55
air = 0
limit = 30

[spring.scarf]
bones = ["x_cloth_a*"]
stiff = 0.2
damping = 0.3
air = 0.8
```

```toml
# scenes/start.toml, add at the end
[[entity]]
name = "guard"
character = "guard"
pos = [2, 0, 18]
yaw = 180
ground = true
```

```sh
skald check                          # reads every file of the game
skald look --at guard --side front   # does it stand straight, is the lantern in the fist?
skald inspect                        # does something float or stick in the ground?
```

From here on it is a character like any other. A [mind](ai.md#behaviour-as-a-text-file) makes it walk its round.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| The figure lies on its back or its face | z is up in the file. For humans the import sees that by itself, for others use `--up z` |
| `the skeleton needs a bone called 'chest'` when the scene loads | The model was made by hand or imported with an old version. Import it again |
| Shoulders are pulled up, arms stand away from the body | The figure was exported in the middle of a movement. Export it in T-pose or A-pose |
| The hand stays open around the thing | It has no single fingers, or they have names the engine does not know. `skald eval "world:find('hero'):fingers('hand_r', 1)"` shows whether the hand can close at all |
| Hair stands out stiffly | The bones are there, but no `[spring]` names them. The model line of the import says how many bones there are |
| Skirt goes through the legs | Raise `thick`, or build it as [cloth](moves.md#capes-coats-and-hair) |
| Eyes do not move | The names of the bones have to end in `eye` or `eyeball`, with a side, and they have to hang on the head. See [Faces](faces.md) |
| The surface looks wrong | [Materials](importing.md#materials) says what is taken over and where to change it |

What the import cannot do: it does not make a skeleton for a figure that has none, does not carry over control rigs and constraints, and does not repair skin weights. Those are jobs for the program the figure comes from.
