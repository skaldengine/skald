# Recorded motion

Besides [clips written as poses](animation.md), a character can use recorded motion: motion capture, or animations made in Blender, Maya or taken from an asset pack. Both kinds mix freely. A character can run with motion capture, swing a sword with a clip of poses, and wave with a third one on top.

What the engine adds to a recording:

- **Another body.** The importer carries the motion over to Skald's skeleton. A short and a tall character use the same file.
- **Feet.** A foot that stands in the recording stands still in the world, on whatever ground is there.
- **Transitions.** A change is instant. The difference between the old and the new pose fades out over the next moments, so buttons react at once and nothing jumps.
- **A target.** An attack or a jump can be bent so that it ends exactly where you want.

## Import

```sh
skald --game mygame import run.bvh --loop --credit "me, CC0"
skald --game mygame import pack.glb --motions --library pack
skald motions pack/* -o cache/pack.png
```

This writes `motions/<library>.skmo`, a packed file with any number of motions. A motion is addressed as `library/motion`. Libraries are looked up in `games/<game>/motions/` and then in `cache/art/motions/`.

| Option | Default | |
|---|---|---|
| `--motions` | off | Import the animations of a glTF file, not its model. Always on for `.bvh`. |
| `--library NAME` | file name | Library to add to. A motion with the same name is replaced. |
| `--range A,B` | everything | Only this part, in seconds |
| `--loop` | off | Look for a part that repeats, and close the seam |
| `--bones FILE` | – | TOML file that assigns bones when the names are not recognised, for example `hips = "MyPelvis"` |
| `--credit TEXT` | – | Origin and licence. Stays in the file. |

Bones are recognised by name: Mixamo, Unreal mannequin, Rigify, Biped, VRM, CMU, Rokoko, Xsens and similar. Capitals, prefixes, `.` and `_` do not matter. The size of the source does not matter either: centimetres, inches and actors of any height are brought to the same leg length.

The importer needs one moment in which the source stands upright, to learn how its bones are turned. It takes the resting pose of the file, the first frame, or the most upright frame, in this order, and says which. If arms or feet come out twisted, name a better moment with `ref` in a recipe.

A skeleton that is not human keeps its own bones. Its motions only work for characters whose model has the same bones.

### Recipes

A recipe is a TOML file that builds a whole library. It shows later where every motion came from, and it can be run again.

```toml
library = "hero"
folder = "cache/art/mocap"        # where the files are, from the project folder

[source.jog]
file = "jog.bvh"
credit = "100STYLE, CC BY 4.0"

[[take]]
name = "run"
source = "jog"
range = [3.0, 9.0]
loop = true
speed = 4.6
heading = 0
```

```sh
skald --game mygame import hero.toml
```

| `[source.<name>]` | |
|---|---|
| `file`, `clip` | The file, and in a glTF file the name of the animation |
| `credit` | Required. Origin and licence |
| `ref`, `ref_file` | Second in which the source stands upright, and another file of the same actor in which it does |
| `bones` | Skald bone → name in the file |

| `[[take]]` | Default | |
|---|---|---|
| `name`, `source` | required | |
| `range` or `frames` | everything | Part of the file in seconds or in frames |
| `loop` | false | Find the best seam. `lap = [0.8, 1.6]` limits the length of one round in seconds. |
| `mirror` | false | Swap left and right |
| `speed` or `tempo` | – | Play faster or slower: until it covers this many m/s, or by this factor |
| `heading` | – | Direction a loop moves in, seen from the character: 0 forward, 90 left, −90 right, 180 back |
| `face` | `body` | Where forward is: `body` follows the body, `line` the direction from start to end, `first` stays as at the start, `last` is from the beginning as at the end, `file` is always +z of the file, right for most animations made for games |
| `still` | false | The character stays on the spot |
| `treadmill` | false | The file walks on the spot, as many asset packs do. The way comes from the feet. |
| `soft` | 0.12 | Smoothing of the path in seconds. The rest of the hip movement stays in the pose. |
| `marks` | – | Events: `marks = { an = 0.3, aus = 0.5 }` |
| `rate` | 30 | Frames per second in the file |
| `error` | 0.5 | Largest error from packing in millimetres, measured at the fingertips and toes |

`shared = true` at the top writes to `cache/art/motions`, for all games.

### Looking at motions

`skald motions` lists all libraries as JSON. With names it lists only these, and `-o sheet.png` draws a sheet without a graphics card: the figure from the side and from the front, when each foot stands, the speed, and the way seen from above.

In the running game, debug view 8 draws the skeleton, a green ring under every standing foot, the path the character wants in yellow and the path of the recording in magenta. Above the head stands which motion plays.

```sh
skald look --at hero --debug 8
skald strip 0.1,0.2,0.3,0.4 --at hero --side right --debug 8
```

## Recordings as clips

In `anims/<name>.toml`, `motion` takes the place of `key`:

```toml
[slash]
motion = "hero/slash_1"
from = 0.2
to = 1.1
event = [{ t = 0.31, name = "an" }, { t = 0.46, name = "aus" }, { t = 0.6, name = "frei" }]
```

| Key | Default | |
|---|---|---|
| `motion` | | `library/motion` |
| `from`, `to` | whole | Part in seconds. `event` counts from `from`. |
| `mask` | `full` | Which part of the body: `full`, `upper`, `lower`, `arms`, `arm_l`, `arm_r`, `head`. `upper = true` is short for `mask = "upper"`. |
| `add` | false | Put only the difference to the first frame on top of what the character does |
| `mirror` | false | Swap left and right |
| `two` | 0 | 1 = the left hand is put on the grip of the weapon |
| `plant` | true | Standing feet stay where they are |
| `turn` | true | The character turns with the recording |
| `loop` | from the motion | |

The way of the recording moves the character like `move` in a clip of poses. Everything that works with clips works with these too: `e:play`, `e:base`, events, `gap`, [`skald/combat`](scripting.md#skaldcombat).

## Moves

`moves/<name>.toml` says how a character gets around. `moves = "<name>"` in `characters/<name>.toml` switches it on. Scripts still only set `e.vel` and call `turn`. Without `moves`, the engine works out walking and running by itself as before.

```toml
start = "free"

[match.free]
motions = ["hero/walk*", "hero/run*", "hero/turn*", "hero/stop*", "hero/idle*"]
mirror = true

[state.free]
match = "free"
to = [{ state = "guard", when = "armed", fade = 0.25 }]

[state.guard]
blend = { axes = ["side", "ahead"], motions = [
  { motion = "hero/guard_idle", at = [0, 0] },
  { motion = "hero/guard_f", at = [0, 1.8] },
  { motion = "hero/guard_b", at = [0, -1.5] },
  { motion = "hero/guard_l", at = [-1.6, 0] },
  { motion = "hero/guard_l", at = [1.6, 0], mirror = true },
] }
to = [{ state = "free", when = "not armed" }]

[param]
armed = 0
```

A state has exactly one of these:

| | |
|---|---|
| `match` | **Motion matching.** Ten times a second the engine looks for the moment in all given recordings that fits best to the current pose and to where the character wants to be in one third, two thirds and one second. Starts, stops and turns come out by themselves if they were recorded. |
| `blend` | **Blend space.** Recordings stand at points along one or more axes. The nearest are mixed in step. `follow` (8) is how fast the point follows, per second. |
| `motion` | One recording. When it is over, `done` is true. |
| `rest = true` | No recording: the resting pose set with `e:base` and the built-in gait, as for a character without `moves`. Good for a stance that was written as a pose. |

`upper = "guard"` puts a clip of the character on the upper body in this state, `upper_weight` (1) how strongly. If the clip has a `mask` of its own, only that part is covered. This is how a run that was recorded with empty hands becomes a run with a sword: a pose with `mask = "arm_r"` and `upper_weight = 0.75` holds the weapon and still lets the arm swing a little.

`hips = 80` turns the hips and legs of this state towards the way, by at most this many degrees, while the upper body keeps looking ahead. With `upper` this lets a character run around an opponent although only running straight ahead was recorded. Walking backwards does not turn the hips.

When a script changes the resting pose with `e:base("guard")` and a state has the same name, the character also enters this state. Conditions can lead on from there.

| `[match.<name>]` | Default | |
|---|---|---|
| `motions` | required | `hero/run*` takes all that begin like this |
| `mirror` | false | Use everything a second time with left and right swapped |
| `body`, `path` | 1 | How much the pose and how much the path count |
| `every` | 0.1 | Seconds between two searches. A new direction does not wait for it. |
| `fade` | 0.3 | How long the difference after a change takes to fade |
| `rate` | `[0.85, 1.2]` | How much a recording may be slowed down or sped up to match the speed of the character |

`when` compares numbers, joined with `and`: `speed > 0.3 and grounded`, `not armed`, `done`.

| | |
|---|---|
| `speed`, `want` | Actual and wanted speed in m/s, for a character 1.80 m tall |
| `ahead`, `side` | Speed forward and to the right |
| `face`, `turn` | Degrees still to turn, and degrees per second |
| `grounded`, `time`, `done` | Standing on something, seconds in this state, recording over |
| names under `[param]` | Your own numbers, set with `e:param(name, value)` |

The table for motion matching is built on the first start and kept in `cache/cooked`. `skald build` packs it with the libraries that the game uses.

While feet stand, the figure can be up to 25 cm away from the place where the game keeps it (`e.pos`). This is what lets a heavy start look heavy while the control stays exact. Collision, hits and the camera use `e.pos`.

## In scripts

| | |
|---|---|
| `e:enter(state)` | Change the state of `moves` now |
| `e:param(name, value)` | Set a number from `[param]` |
| `e.state`, `e.motion` | Current state, and recording that plays. Read only. |
| `e.heading` | Where the character is turning to, in degrees. `turn()` sets it. |
| `e:play(clip, { to, yaw, from, until, most, within })` | Arrive exactly, see below |
| `e:overlay(slot, clip, { fade, speed, weight })` | Put a clip on top, for example a wave or a limp. One per slot, `nil` takes it away. A clip with one key is a pose and stays, others end by themselves unless they have `loop`. |
| `e:reach("hand_r", pos, { fade, weight, rot })` | Bring a hand to a place in the world and keep it there. `nil` lets go. |

### Arriving exactly

```lua
-- The hit lands on the opponent, however far away it was
hero:play("slash", { to = boss.pos + away * 1.3, yaw = yaw_to(hero.pos, boss.pos), until = "an" })
```

| Option | Default | |
|---|---|---|
| `to` | – | Where `e.pos` should be at `until` |
| `yaw` | – | And how it should be turned |
| `from`, `until` | start, end | Part of the clip that is bent. Seconds or the name of an event |
| `most` | 1.5 | How many metres the way may become longer or shorter. If more is missing, the character ends short of the target. |
| `within` | – | Seconds until `until` is reached. Plays this part faster or slower. |

## Cost

A packed motion takes about 3 kB per second: the 65 motions of the test scene, 224 seconds, are 0.6 MB. The table for motion matching over 190 of these seconds, mirrored as well, takes another 1.3 MB.

A character that finds its way through this table costs 0.18 ms per frame on one core of an i5-12600K, with script, collision and cloth. The same character with the built-in gait costs 0.17 ms. Characters without recorded motion pay nothing.
