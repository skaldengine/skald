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

## A thing in the hand

```toml
[weapon]
model = "sword"
offset = [0, 0, 0]
rot = [0, 0, 0]
blade = [0.1, 0.9, 0.03]
```

If it sits askew, turn it with `rot` while the game runs and look at `skald look --at hero --side right`. How it swings and hits: [`skald/combat`](scripting.md#skaldcombat).

## Many of them

Give every kind of figure its own file in `characters/`. Several can share one model, one library and one graph. Those far away or out of view are [worked out less often](moves.md#many-characters) by themselves.
