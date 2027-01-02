# Recorded motion

Besides [clips written as poses](animation.md), a character can use recorded motion: motion capture, or animations made in Blender, Maya or taken from an asset pack. Both kinds mix freely. A character can run with motion capture, swing a sword with a clip of poses, and wave with a third one on top.

What the engine adds to a recording:

- **Another body.** The importer carries the motion over to Skald's skeleton. A short and a tall character use the same file.
- **Feet.** A foot that stands in the recording stands still in the world, on whatever ground is there.
- **Transitions.** A change is instant. The difference between the old and the new pose fades out over the next moments, so buttons react at once and nothing jumps.
- **A target.** An attack or a jump can be bent so that it ends exactly where you want.

## The smallest example

You need a human figure in the game, such as the `wanderer` of `skald new`, and one file with a recorded motion, here `bow.bvh`. The figure and the recording do not have to belong together.

```sh
skald import bow.bvh --library mocap --credit "me, CC0"
skald motions mocap/*
```

The first command writes `motions/mocap.skmo`, the second lists what is in it. Add a clip that plays it:

```toml
# anims/wanderer.toml, add at the end
[bow]
motion = "mocap/bow"
```

```sh
skald eval "return world:find('hero'):play('bow')"
```

The figure bows with its own proportions, its feet stay on the ground it stands on, and afterwards it goes back to its resting pose. What was written into the file and what the recording gives can be mixed clip by clip.

## Import

New to it? [Five minutes](own-characters.md#five-minutes-a-figure-from-mixamo-walks-in-your-game) go from a downloaded figure to one that walks in your game.

```sh
skald import run.bvh --loop --credit "me, CC0"
skald import pack.glb --motions --library pack
skald import downloads/ --motions --library hero   # a folder: the motions of every file in it
skald motions pack/* -o cache/pack.png
```

This writes `motions/<library>.skmo`, a packed file with any number of motions. A motion is addressed as `library/motion`. Libraries are looked up in `motions/` of the game and then in `cache/art/motions/`.

| Option | Default | |
|---|---|---|
| `--motions` | off | Only the animations of a glTF or FBX file, not its model. Without it a figure brings both. Always on for `.bvh` and `.vrma`. |
| `--no-motions` | off | The opposite: only the model |
| `--library NAME` | file name | Library to add to. A motion with the same name is replaced. A library belongs to one skeleton: motions of another one go to `NAME_file`. |
| `--range A,B` | everything | Only this part, in seconds |
| `--loop` | off | Look for a part that repeats, and close the seam. Not needed for a motion that is one round from its first to its last frame |
| `--bones FILE` | – | TOML file that assigns bones when the names are not recognised, for example `hips = "MyPelvis"` |
| `--beast` | off | The skeleton is an animal, even if its bones are called like those of a human |
| `--human` | off | The skeleton is a human, even if it stands on four feet |
| `--credit TEXT` | – | Origin and licence. Stays in the file. |

Bones are recognised by name: Mixamo, Unreal mannequin, Rigify, Auto-Rig Pro, Biped, Daz, Character Creator, VRM (also its animations), CMU, Rokoko, Xsens and similar. Capitals, prefixes, `.` and `_` do not matter. The size of the source does not matter either: centimetres, inches and actors of any height are brought to the same leg length.

The importer needs one moment in which the source stands upright, to learn how its bones are turned. It takes the resting pose of the file, the first frame, or the most upright frame, in this order, and says which. If arms or feet come out twisted, name a better moment with `ref` in a recipe.

Three things are seen in the motion itself, so that animations made for games work without a recipe:

- **Walking on the spot.** If the hips stay where they are while the standing foot slides back, the figure is given the way that its feet ask for.
- **Rounds.** If the last frame is like the first and the figure is walking, or the name says `idle`, `stand`, `breath` or `wait`, the motion becomes a loop. If it goes almost straight ahead, to the side or diagonally, it then goes exactly there.
- **Forward.** If the body looks roughly along +z of the file and does not turn, +z is forward, even if the hips are twisted, as they are when a figure steps sideways.

The list that the import prints shows the result: length, `loop`, speed and turn. If one of them is wrong, use a [recipe](#recipes).

### What it sets up

If there is a walk or a run that repeats, the import also writes [`moves/<library>.toml`](moves.md), a graph that uses these motions for standing, walking and running. A `characters/<library>.toml` without `moves` gets it switched on. How a motion is used is decided by its way and its name:

| Motions | Become |
|---|---|
| Standing, and rounds only ahead | Motion matching, and a state for standing |
| Rounds to the side or back as well | A blend space with every direction. A missing side is the other one mirrored |
| Starts, stops and turns as well | Motion matching over all of them |
| Names with `crouch` or `sneak`; `guard`, `combat`, `rifle` and other weapons | States of their own, if they have a motion for standing: `e:param("crouch", 1)`. If all motions have such a name, it means nothing |
| Everything else, such as `slash`, `wave` or `death` | Clips in `anims/<library>.toml`, so `e:play("slash")` works. Falling becomes `air` and landing becomes `land`, which [`skald/move`](building-blocks.md#skaldmove) plays by itself |

The graph is written again with every import into the library, until you delete its first line. Then it is yours. Existing clips stay as they are, and a character only gets the one line `moves`.

A skeleton that is not human keeps its own bones, and its motions only work for characters whose model has the same bones: [animals](beasts.md#an-animal-from-an-asset-pack) and [free-body creatures](scene-format.md#free-body-creatures). They become clips, there is no graph for them: `moves`, `mirror`, `mask` and `e:overlay` need a human.

In such a skeleton bones also slide: a lip, an eyelid or a brow that a recording moves away from its parent does so in the game. Less than a thousandth of the size of the skeleton counts as noise and is left out. Scaling of bones is not taken over. A human keeps one turn for each bone and the way of the hips, nothing else slides, and the import says so if the file has more. Its face moves with [shapes](faces.md).

### Recipes

A recipe is a TOML file that builds a whole library. It shows later where every motion came from, and it can be run again.

```toml
library = "hero"
folder = "cache/art/mocap"        # where the files are, from the project folder. Without it, next to this file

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
skald import hero.toml
```

| `[source.<name>]` | |
|---|---|
| `file`, `clip` | The file, and in a glTF or FBX file the name of the animation |
| `credit` | Required. Origin and licence |
| `ref`, `ref_file` | Second in which the source stands upright, and another file of the same actor in which it does |
| `bones` | Skald bone → name in the file |
| `things` | Bones of the file that are a thing: `{ weapon = "sword", sheath = "scabbard" }`, see [below](#a-weapon-that-moves-in-the-hand) |
| `exact` | `true` if the file was made for exactly the figure that will move this way, with its bones, its size and its resting pose. Nothing is guessed then: the resting pose of the file counts as it is, and knees, elbows and the ground are not corrected. Default `false` |

| `[[take]]` | Default | |
|---|---|---|
| `name`, `source` | required | |
| `range` or `frames` | everything | Part of the file in seconds or in frames |
| `loop` | false | Find the best seam. `lap = [0.8, 1.6]` limits the length of one round in seconds. |
| `mirror` | false | Swap left and right |
| `speed` or `tempo` | – | Play faster or slower: until it covers this many m/s, or by this factor |
| `heading` | – | Direction a loop moves in, seen from the character: 0 forward, 90 left, −90 right, 180 back |
| `face` | `body` | Where forward is: `body` follows the body, `line` the direction from start to end, `first` stays as at the start, `last` is from the beginning as at the end, `file` is always +z of the file, right for most animations made for games |
| `root` | – | Name of a bone in the file that travels over the ground and carries the way and the direction, as in many animations made for games. The way is then taken from it as it is, without `face` and `soft`. |
| `still` | false | The character stays on the spot |
| `treadmill` | false | The file walks on the spot, as many asset packs do. The way comes from the feet. |
| `soft` | 0.12 | Smoothing of the path in seconds. The rest of the hip movement stays in the pose. |
| `marks` | – | Events: `marks = { an = 0.3, aus = 0.5 }` |
| `rate` | 30 | Frames per second in the file |
| `error` | 0.5 | Largest error from packing in millimetres, measured at the fingertips and toes |

`moves = true` at the top also writes the [graph](#what-it-sets-up). `shared = true` writes to `cache/art/motions`, for all games of a [workspace](cli.md#which-game).

### Fingers

If the file moves single fingers, the recording keeps them: up to three joints each, and the bones inside the palm. Fingers are recognised by name (`thumb`, `index`, `mid`, `ring`, `pinky` or `little`, and `Finger0` to `Finger4`), palm bones by `meta` or `inhand` in it. A figure whose hands have such bones shows them, another one closes its hand as before. Fingers count as stretched in the resting poses of both the file and the figure, so these should look alike.

A clip that only moves some bones brings its fingers along with `hand_l` and `hand_r`. `e:fingers` and a hand that is led somewhere, for example with `e:reach`, go before the recording. The recording goes before a [thing in the hand](own-characters.md#a-thing-in-the-hand).

### A weapon that moves in the hand

A sword normally lies firmly in the right hand. In a recording it can roll or tilt there: with `things = { weapon = "…" }` a bone of the file shows it. Its x axis points along the weapon, from the grip to the tip, its z axis to the knuckles. `sheath` does the same for the bone that `sheath` under [`[weapon]`](scene-format.md#characters) names, for a hand that takes the scabbard from the back and puts the sword into it. Where a motion does not know them, the weapon lies firmly in the hand and the sheath on the body, and the change between both takes a moment. To keep the scabbard on the blade in every other motion, for someone who fights with the closed sword, call `e:sheathe(true)` when the recording has pushed it on. `e:sheathe(false)` gives it back to the recordings: call it when the motion that draws begins.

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
event = [{ t = 0.31, name = "on" }, { t = 0.46, name = "off" }, { t = 0.6, name = "free" }]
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

## Which recording fits

A good fighter has five ways to dodge and a dozen to be hit. You do not have to pick one of them in a script. Say what should happen, and the engine takes the recording that comes closest:

```lua
hero:act("dodge", { way = right * 2.5 })                             -- from all clips with "dodge" in the name
hero:act("slash", { to = boss.pos + away * 1.3, until = "on" })      -- the slash that gets there
guard:act("hit", { push = ev.dir * 1.2, at = ev.pos })               -- thrown the way it was pushed
```

It returns how many seconds the clip takes, and its name. The way of the recording is then bent so that the character [arrives exactly](#arriving-exactly).

| Option | |
|---|---|
| `way` or `to` | How far and in which direction, in metres, or the place itself. Direction counts more than distance, since a distance can be stretched |
| `yaw` | Where the character looks at the end, in degrees |
| `push`, `at` | A blow in m/s and where it strikes. Compared with where chest and head go in the first moments of a recording: a blow from the left needs one that goes to the right, one to the belly one that folds |
| `rise` | How much higher it stands afterwards |
| `until` | The place counts at this event. Clips without it are out |
| `within`, `most`, `fade`, `speed`, `hold` | As with `e:play` |

The pose counts too. If the left foot is in front, a recording that begins with the left foot in front wins, or a later moment of one from which the movement goes on without a jerk. The same goes for the hands: after a slash to the left comes the one that begins on the left, so a combo needs no list of which strike follows which. The start is never moved past the first event. The same clip twice in a row costs a little, so two equal ones take turns. A clip that stays in place is a bad match for `way`, so keep the way of a recording when you import it.

By default the clips are found by name, word by word: `dodge` finds `dodge_left` and `roll_dodge2`, `hit` does not find `white`. To choose them yourself, name them in the file of the character:

```toml
# characters/hero.toml
[act.dodge]
mirror = true                # every clip also with sides swapped: two recordings cover four directions

[act.slash]
clips = ["slash_*", "thrust"]
```

| Key | Default | |
|---|---|---|
| `clips` | by name | Names from `anims/`. `*` stands for any characters |
| `mirror` | false | Also use each one with left and right swapped, called `<clip>_mirrored`. For people only. A weapon changes hands with it, so not for blows with a sword |
| `swing` | 30 | If no recording goes exactly there, the character turns by up to this many degrees |
| `fade` | 0.12 | Seconds from the old movement into the new one |

If the wrong one plays, `skald anim explain hero` says what was asked last, what it cost and what came second. To look at all of them: `skald eval "return world:find('hero'):acts('dodge', { way = v3(2,0,0) })"` lists every clip with its `cost`, the best first, and plays nothing. A cost of 1 is a difference that is easy to see. If even the best one costs more than 3, a recording is missing.

Some names the engine plays by itself once they are in the file: `[act.flinch]`, `[act.stagger]` and `[act.knee]` when [something hits](physics.md#hits) the character, `[act.mantle]`, `[act.vault]` and others when it [climbs](traversal.md#recordings-for-climbing).

When the recording is over and a [movement graph](moves.md) takes over again, walking goes on with the foot that is in front, not with the first step of the walk.

In a game with several players, decide on the server. The choice depends on the pose, and the pose is not the same everywhere.

## Getting around

`moves/<name>.toml` describes how a character walks, runs, stops, turns and stands, and what lies on top of that: [Movement graphs](moves.md).

## Worked example: a dodge in every direction

Two recordings, one roll ahead and one sidestep, give a dodge that goes wherever the stick points and ends exactly there.

```sh
skald import roll.fbx --motions --library hero
skald import sidestep.fbx --motions --library hero
```

```toml
# anims/hero.toml, add at the end
[dodge_roll]
motion = "hero/roll"
event = [{ t = 0.62, name = "free" }]        # from here the next action may begin

[dodge_side]
motion = "hero/sidestep"
event = [{ t = 0.40, name = "free" }]
```

```toml
# characters/hero.toml, add at the end
[act.dodge]
mirror = true          # the sidestep to the left also goes to the right
swing = 45             # between two directions the figure turns by up to 45 degrees
fade = 0.08
```

```lua
-- in the script of the scene. `f` is a fighter of skald/combat
if input:pressed("dodge") and f:ready() then
    local way = me.view:way(input.x, input.y)
    if vector.magnitude(way) < 0.2 then way = -dir_of(hero.yaw) end      -- stick in the middle: backwards
    f:choose("dodge", "dodge", { way = way * 2.5, invuln = { 0.05, 0.35 } })
end
```

Look at what it chooses before you play it:

```sh
skald eval "return world:find('hero'):acts('dodge', { way = v3(2.5, 0, 0) })"
skald strip --code "world:find('hero'):act('dodge', { way = v3(2.5, 0, 0) })" --at hero --side front
skald anim explain hero
```

If a direction looks wrong, its `cost` in the first answer is high. Then a recording for that direction is missing, or the file had no way in it: `skald motions hero/* -o cache/hero.png` draws the way of each one from above.

## In scripts

| | |
|---|---|
| `e:enter(state)` | Change the state of [`moves`](moves.md) now |
| `e:param(name, value)` | Set a number from `[param]` |
| `e.state`, `e.motion` | Current state, and recording that plays. Read only. |
| `e.heading` | Where the character is turning to, in degrees. `turn()` sets it. |
| `e.effort` | Out of breath, 0 to 1. Rises by itself while the character runs or goes uphill, falls while it rests. Set it after a fight |
| `e:play(clip, { to, yaw, from, until, most, within })` | Arrive exactly, see below |
| `e:act(name, { way, to, yaw, push, at, … })` | Do something and let the engine [find the recording](#which-recording-fits) |
| `e:acts(name, …)`, `e:can(name)` | What it could choose from, the best first, without playing it. Is there anything at all? |
| `e:overlay(slot, clip, { fade, speed, weight })` | Put a clip on top, for example a wave or a limp. One per slot, `nil` takes it away. A clip with one key is a pose and stays, others end by themselves unless they have `loop`. |
| `e:reach("hand_r", target, { fade, weight, rot, at, to, round, bone })` | Bring a hand to a place in the world or to an entity and keep it there, or to a [bar](moves.md#hands-on-things) that it slides along. `nil` lets go. |
| `e:aim(target)`, `world:pair(name, a, b)` | [Aiming](moves.md#aiming), [two characters](moves.md#two-characters) at once |

### Arriving exactly

```lua
-- The hit lands on the opponent, however far away it was
hero:play("slash", { to = boss.pos + away * 1.3, yaw = yaw_to(hero.pos, boss.pos), until = "on" })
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

A clip that is only played, not searched, costs about the same as one made of poses. The length of a recording does not matter for the time, only for the memory.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| `motions/hero.skmo is missing. Available: […]. Create it with: skald import` | The library has another name, or lies in another game. The name before the `/` is the library |
| `no motion fits. 'skald motions' lists all; 'skald import' creates them` | The name is wrong. Put `*` after its beginning |
| `has a motion, so it cannot have keys or a base` | A clip is either a recording or poses. For poses on top of a recording use [`e:overlay`](#in-scripts) |
| `from and to must lie within 0 and 1.4 s` | The part is outside of the recording. The message has its length |
| `event 'on' is at 1.6 s, but the animation ends at 0.9 s` | Markers count from `from`, not from the beginning of the file |
| `the bone 'fore_l' was not recognised. Name it under [bones], …` | Write `fore_l = "MyElbowL"` into a file and pass it with `--bones` |
| `the reference pose is not upright. Choose one with 'ref' where the figure stands` | No moment was found in which the source stands. Name one in a [recipe](#recipes) |
| `no loop between 0 and 2.1 s found. Give the range and 'lap' by hand` | The recording never comes back to a similar pose. Take a longer part |
| `'climb' does not move, 'speed' cannot be reached` | `speed` needs a motion with a way. Use `tempo`, or `treadmill = true` if it walks on the spot |
| `'wolf/run' is not a human motion` | Recordings of animals only work for the animal, see [Animals](beasts.md#an-animal-from-an-asset-pack) |
| `'dodge_side' has no event 'on'` | `until`, `from` and `meet` need a marker of the clip that is played |
| `'hero' has nothing to play for 'dodge'. Name clips under [act.dodge] …` | No clip of the character has this word in its name |
| `play: yaw needs 'to', the place where the character should arrive` | Turn the figure with `turn()` instead, or give the place as well |
| Arms or feet are twisted in every motion of a file | The moment the import took for standing was a wrong one. It prints which one it took |
| The figure walks on the spot, or glides | The file has no way in it: `treadmill = true`. A figure that should not move at all gets `still = true` |
| The character ends short of the target | More than `most` metres were missing. Raise it, or begin closer |
| Feet turn or slide on the ground | `skald anim slide hero --seconds 5` measures it. With `plant = false` they are not held at all |
| It looks past the enemy after a turn in the recording | `turn = false` keeps the direction of the character |

What it cannot do: a motion without a skeleton cannot be read, a face is not part of a recording (see [Faces](faces.md)), and contact between two people is only kept if both were imported and are played as a [pair](moves.md#two-characters). A skeleton can have at most 256 bones.
