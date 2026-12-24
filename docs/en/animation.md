# Animation

A clip does not store bone rotations. It says where the hands, the feet, the hips and the blade are at certain moments, and the engine works out the arms, the legs and everything in between. A clip is therefore short enough to write by hand and fits characters of any size.

Walking, running, jumping, landing, falling over, foot placement, breathing, leaning, looking and hit reactions are procedural and need no clips. A character needs a resting pose and the movements that are special to it.

Motion capture and animations from other programs are a second way, and both mix: [Recorded motion](motion.md). For a figure and animations from Mixamo or an asset pack, begin with [five minutes](own-characters.md#five-minutes-a-figure-from-mixamo-walks-in-your-game).

## A clip file

`anims/<name>.toml` holds any number of clips. A character names the file in `anims`.

```toml
[slash]
base = "guard"
key = [
  { t = 0.0 },
  { t = 0.20, ease = "raus", hips_rot = [-46, -4, 0], hand_r = [0.40, -0.04, -0.02], blade = [0.55, 0.62, 0.55] },
  { t = 0.32, ease = "rein", hips_rot = [10, -8, 0], hand_r = [0.02, -0.26, -0.50], blade = [-0.10, -0.10, -1.0], move = [0, 0.45] },
  { t = 0.92, hips_rot = [-24, -4, 0], hand_r = [0.16, -0.34, -0.33], blade = [-0.22, 0.55, -0.80] },
]
event = [{ t = 0.24, name = "an" }, { t = 0.45, name = "aus" }, { t = 0.50, name = "frei" }]
```

| Key | Default | Meaning |
|---|---|---|
| `base` | – | Start from the first pose of this clip. Without it, from the engine's neutral standing pose. |
| `loop` | false | Repeat |
| `upper` | false | Upper body only, the legs keep walking |
| `mask` | – | Another part of the body: `arm_r`, `arms`, `head` and [others](motion.md#recordings-as-clips) |
| `key` | required | Poses, times ascending |
| `event` | `[]` | Markers: `t`, `name`, and an optional number `value` |

A pose only lists what changes. Everything else stays as in the pose before. The clip lasts until its last key.

## Pose keys

The character faces −z. x is right, y is up. All lengths are given for a person 1.80 m tall and are scaled to the actual character.

| Key | Neutral | Meaning |
|---|---|---|
| `t` | | Seconds |
| `ease` | `weich` | How to get here from the previous pose |
| `hips` | `[0, 0, 0]` | Shift of the hips |
| `hips_rot`, `spine`, `chest`, `head` | `[0, 0, 0]` | Rotation in degrees: turn, bend, tilt |
| `hand_l`, `hand_r` | `[∓0.26, −0.56, −0.04]` | Position of the hand, measured from the point between the shoulders |
| `elbow_l`, `elbow_r` | 0 | Raise the elbow, in degrees |
| `blade`, `blade_l` | `[0, 0, −1]` | Direction in which the object in the right or left hand points |
| `roll` | 0 | Rotate the blade around its own axis |
| `two` | 0 | 1 = the left hand grips the weapon as well, at the distance `second` of the [weapon](scene-format.md) |
| `exact` | 0 | 1 = the feet follow the pose exactly instead of standing still until a step is due. For rolls, kicks and falls. |
| `grip` | `[0.35, 0.35]` | How closed the left and right fists are |
| `foot_l`, `foot_r` | `[∓0.11, 0, 0, ±8]` | Position and turn of the foot |
| `knees` | `[0, 0]` | Turn the left and right knee outwards |
| `move` | `[0, 0]` | Distance covered since the start: right, forward |

| `ease` | |
|---|---|
| `weich` | Smooth start and end |
| `rein` | Accelerates into the pose |
| `raus` | Decelerates into the pose |
| `linear` | Constant speed |
| `halt` | Hold the previous pose, then jump |

`move` is the total since the start of the clip, not the step from the last key. It moves the character through the world. A lunge ends in front of an opponent instead of passing through, controlled by `gap` in the character file.

## Events

Every marker arrives in the script as an `anim` event. Four names have a meaning for [`skald/combat`](scripting.md#skaldcombat):

| Marker | Meaning |
|---|---|
| `an` | The blade does damage from here |
| `aus` | and stops here |
| `frei` | The next action may begin |
| `drehen_aus` | Stop turning towards the target |

Every other name is yours. The editor offers `step` for a foot that comes down and `sound` for a noise, a script decides what they do:

```lua
on("anim", function(ev)
    if ev.name == "sound" then
        audio:play("cloth", { pos = ev.who.pos })
    end
end)
```

Feet that touch the ground while somebody walks need no marker, they send the event [`step`](scripting.md#events) by themselves. In the [editor](editor.md#markers-and-hits), markers are dragged on a time line.

## Playing clips

```lua
local secs = hero:play("slash", { fade = 0.12, speed = 1.1 })
hero:play("die", { hold = true })     -- keep the last pose
hero:stop(0.2)                        -- back to the resting pose
hero:base("guard")                    -- another resting pose
```

A clip that does not loop returns to the resting pose by itself and then sends `done`.

## Looking at a movement

`skald strip` photographs a movement at several moments and rewinds afterwards. `hero` is the name of the entity, `slash` the clip:

```sh
skald strip 0.1,0.2,0.3,0.4 --code "world:find('hero'):play('slash')" --at hero --side right
```

Clip files reload without restarting the scene. Change a number, save, and run the same command again.
