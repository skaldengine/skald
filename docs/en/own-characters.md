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

## Where the figure comes from

| From | Do this |
|---|---|
| Mixamo | Download FBX: the figure with skin, the motions without. Both are imported [as they are](importing.md#fbx). Motions called `mixamo.com` take the name of their file, so name the files `idle`, `walk`, `run` |
| Unreal mannequin | Export the skeletal mesh and the animations as glTF or FBX from the Content Browser. Bones for tools, such as `ik_hand_gun`, come along and do nothing |
| VRoid and other VRM figures | Import the `.vrm` as it is. The file says which bone is which, and which ones swing |
| Blender, Maya, Character Creator, Daz | Export glTF or FBX with the skeleton. In a T-pose or A-pose, standing upright |

The figure may be of any height and in any unit. If it comes out too large or too small, use [`--scale`](cli.md#skald-import-file).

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

- **Single fingers.** They close together with the hand. A thing in the hand closes them: how thick it is there is measured on its model, and each joint bends until it lies on it. `fist` under [`[weapon]`](scene-format.md#characters) sets it by hand, and `e:fingers("hand_r", 0.8)` does it from a script.
- **Twist bones** in arms and legs. They share the twist of hand and foot, so that the forearm does not look like a candy wrapper.
- **More vertebrae.** They bend with those above and below them.
- **Eyes.** They become `eye_l` and `eye_r`, which [faces](faces.md) turn.

Everything else is rigid and moves with the bone it hangs on.

## Hair, pouches and tails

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

For a new figure the import writes these sections, for bones whose names speak of hair, braids, ribbons, straps, pouches, skirts, tails and ears, and for all that a VRM file lets swing. [All keys](scene-format.md#characters) are listed with the characters. The bones go around the body and fly in the wind. `x_hair*` stands for all bones that begin like this, and what hangs on them swings along.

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
