# Animation

A clip does not store bone rotations. It says where the hands, the feet, the hips and the blade are at certain moments, and the engine works out the arms, the legs and everything in between. A clip is therefore short enough to write by hand and fits characters of any size.

Walking, running, jumping, landing, falling over, foot placement, breathing, leaning, looking and hit reactions are procedural and need no clips. A character needs a resting pose and the movements that are special to it.

Motion capture and animations from other programs are a second way, and both mix: [Recorded motion](motion.md). For a figure and animations from Mixamo or an asset pack, begin with [five minutes](own-characters.md#five-minutes-a-figure-from-mixamo-walks-in-your-game). Animals have [poses of their own](beasts.md), and doors, wheels and other things without a skeleton move with [`parts.mover` and `tween`](building-blocks.md) or a [cutscene](cutscenes.md). A guided way from a new game to a blow and an opponent is [Your first character](first-character.md).

## The smallest clip

In a game from `skald new mygame` the character `wanderer` has one clip, `stand`. Add a second one at the end of its file:

```toml
# anims/wanderer.toml, add at the end
[wave]
base = "stand"
upper = true
key = [
  { t = 0.0 },
  { t = 0.30, ease = "out", hand_r = [0.34, 0.30, -0.16], blade = [0, 1, 0], elbow_r = 20 },
  { t = 0.55, hand_r = [0.48, 0.28, -0.16] },
  { t = 0.80, hand_r = [0.32, 0.30, -0.16] },
  { t = 1.05, hand_r = [0.48, 0.28, -0.16] },
  { t = 1.50, hand_r = [0.27, -0.50, -0.06], blade = [0, 0, -1], elbow_r = 12 },
]
```

With `skald dev` running, play it from a second terminal:

```sh
skald eval "return world:find('hero'):play('wave')"
```

The figure lifts the right hand, waves twice and lowers it again. The command answers with the length, 1.5 seconds. If the figure is walking meanwhile, it goes on walking, because of `upper`. In a script it is the same call:

```lua
-- scripts/start.luau, inside function tick(dt)
if input:pressed("use") then hero:play("wave") end
```

## A clip file

`anims/<name>.toml` holds any number of clips. A character names the file in `anims` and one of its clips as `idle`, the pose for doing nothing. Several characters can share a file.

```toml
[slash]
base = "guard"
key = [
  { t = 0.0 },
  { t = 0.20, ease = "out", hips_rot = [-46, -4, 0], hand_r = [0.40, -0.04, -0.02], blade = [0.55, 0.62, 0.55] },
  { t = 0.32, ease = "in", hips_rot = [10, -8, 0], hand_r = [0.02, -0.26, -0.50], blade = [-0.10, -0.10, -1.0], move = [0, 0.45] },
  { t = 0.92, hips_rot = [-24, -4, 0], hand_r = [0.16, -0.34, -0.33], blade = [-0.22, 0.55, -0.80] },
]
event = [{ t = 0.24, name = "on" }, { t = 0.45, name = "off" }, { t = 0.50, name = "free" }]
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

- `base` has to be a clip of the same file, and it may have a `base` of its own. Only its first pose is taken, not its movement. A recording cannot be a base.
- A clip with a single key at `t = 0` is a pose. As a resting pose it still breathes, because the engine adds the breath itself.
- With `loop = true` the last pose should be the same as the first, otherwise the round jumps. `move` has no effect in a resting pose that repeats.
- A clip can take a recording instead of `key`. The keys `motion`, `from`, `to`, `add`, `mirror`, `two`, `plant` and `turn` then apply, see [Recordings as clips](motion.md#recordings-as-clips).

## Pose keys

The character faces −z. x is right, y is up. All lengths are given for a person 1.80 m tall and are scaled to the actual character.

| Key | Neutral | Meaning |
|---|---|---|
| `t` | | Seconds |
| `ease` | `smooth` | How to get here from the previous pose |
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
| `smooth` | Smooth start and end |
| `in` | Accelerates into the pose |
| `out` | Decelerates into the pose |
| `linear` | Constant speed |
| `hold` | Hold the previous pose, then jump |

`move` is the total since the start of the clip, not the step from the last key. It moves the character through the world. A lunge ends in front of an opponent instead of passing through, controlled by `gap` in the character file.

### Which way is plus

The three numbers of a rotation are turn, bend and tilt. Mistaking a sign is the most common reason why a clip looks wrong:

| Number | Plus | Minus |
|---|---|---|
| Turn | To the left | To the right |
| Bend | Backwards | **Forwards**: a bow is `chest = [0, -20, 0]` |
| Tilt | To the left | To the right |

The rotations add up along the back: `spine` turns on top of `hips_rot`, `chest` on top of `spine`, `head` on top of `chest`. Whoever turns the chest 24 degrees to the right and wants to keep looking ahead turns the head about as much to the left. The positions of the hands do not turn with the chest. They count in the directions of the whole figure, from the point between the shoulders wherever that is at the moment, so `hand_r = [0, -0.1, -0.6]` is in front of the figure however the hips are turned.

### Getting a feeling for the numbers

| Pose | Keys |
|---|---|
| Arm hanging down | `hand_r = [0.26, -0.56, -0.04]` |
| Hand in front of the belly | `hand_r = [0.05, -0.40, -0.27]` |
| Hand on the hip | `hand_l = [-0.25, -0.42, -0.03], elbow_l = 45` |
| Arm stretched out ahead | `hand_r = [0.15, -0.05, -0.62]` |
| Hand above the head | `hand_r = [0.25, 0.55, -0.05]` |
| Knees bent | `hips = [0, -0.10, 0]` |
| One foot in front | `foot_l = [-0.14, 0, -0.20, 8], foot_r = [0.16, 0, 0.18, -36]` |
| Lying on the back | `hips = [0, -0.79, 0.32], hips_rot = [8, 78, 0], exact = 1`, feet at `z = -0.5` |

A hand that is further away than the arm is long is put where the arm ends, so nothing is stretched. The knees and the elbows follow from the positions, `knees` and `elbow_l` or `elbow_r` only turn them.

### How a blow gets weight

A movement of 0.7 seconds needs four or five poses, not fifty:

1. **Wind up.** About 0.15 to 0.25 s against the direction of the blow, with `ease = "out"`: it slows down at its end.
2. **Strike.** About 0.1 s, with `ease = "in"`: it is fastest where it hits. Hips first, so turn `hips_rot` more than `chest`, and `move` a step forward.
3. **Follow through.** One pose further in the same direction, with `linear`.
4. **Return.** 0.3 to 0.5 s back to the first pose, with the default ease.

If it looks weak, the hips do not take part, or the wind-up is as fast as the strike.

## Events

Every marker arrives in the script as an `anim` event. Four names have a meaning for [`skald/combat`](scripting.md#skaldcombat):

| Marker | Meaning |
|---|---|
| `on` | The blade does damage from here |
| `off` | and stops here |
| `free` | The next action may begin |
| `turn_off` | Stop turning towards the target |

Every other name is yours. The editor offers `step` for a foot that comes down and `sound` for a noise, a script decides what they do:

```lua
on("anim", function(ev)
    if ev.name == "sound" then
        audio:play("cloth", { pos = ev.who.pos })
    end
end)
```

`ev.who` is the character, `ev.name` the marker, `ev.value` its number, 0 without one. With a value one name serves many clips:

```toml
event = [{ t = 0.30, name = "dust", value = 0.4 }, { t = 0.90, name = "dust", value = 1.0 }]
```

A marker has to lie within the clip. In a clip that repeats it comes again in every round. If two clips fade into each other, only the newer one sends markers. With `skald/combat` the marker is also sent as `clip:<name>` with the fighter: `on("clip:on", function(ev) … ev.f … end)`.

Feet that touch the ground while somebody walks need no marker, they send the event [`step`](scripting.md#events) by themselves. In the [editor](editor.md#markers-and-hits), markers are dragged on a time line.

## Playing clips

```lua
local secs = hero:play("slash", { fade = 0.12, speed = 1.1 })
hero:play("die", { hold = true })     -- keep the last pose
hero:stop(0.2)                        -- back to the resting pose
hero:base("guard")                    -- another resting pose
```

A clip that does not loop returns to the resting pose by itself and then sends `done`.

| Option of `e:play` | Default | Meaning |
|---|---|---|
| `fade` | 0.14 | Seconds from the pose of now into the clip |
| `speed` | 1 | 2 = twice as fast. Markers and `move` go along |
| `start` | 0 | Begin at this second. Beyond the end, a clip stands at its end and one that repeats goes on in its round |
| `hold` | false | Keep the last pose. There is no `done` then |
| `to`, `yaw`, `from`, `until`, `most`, `within` | – | [Arrive exactly](motion.md#arriving-exactly) at a place |

`e:play` returns the seconds that are left until the clip ends, with `speed` and `start` taken into account.

| | |
|---|---|
| `e.clip` | Name of the clip that plays, or nil. Read only |
| `e.clip_time` | Its second. Can be set, for a clip that follows a count of your own: it stays between 0 and the end of the clip, and markers in between are not reported |
| `e.clip_speed` | Its speed, can be changed while it plays: 0 holds it still, for a blow that hits a wall |
| `e.mirrored` | true exchanges left and right in every pose from `anims/`, so that a figure seen from the side shows the camera the same side in both directions. Recorded motion stays as it is, and what hangs on a hand stays on that hand |
| `e.base_clip` | Name of the resting pose. Read only |
| `e.root_scale` | Factor for the distance of `move`, 1. With 0 every clip stays on the spot |
| `e.frozen` | true stops the character and its clip where they are |
| `e:events(name)` | The markers of a clip: `{ { t, name, value }, … }` |

```lua
-- When does the blow land? Then a warning can come half a second earlier
for _, m in boss:events("smash") do
    if m.name == "on" then lands = m.t end
end
```

Things worth knowing:

- Only one clip plays on the whole body. A new `play` takes the place of the one before, which fades out and sends no `done`. For something on top, such as a wave over a limp, use [`e:overlay`](motion.md#in-scripts).
- `done` has `who` and `clip`, so a script can tell which one ended.
- Go on after a clip with `wait`: `go(function() wait(hero:play("open")) door_opens() end)`. If the clip may be interrupted, listen to `done` or to a marker instead.
- `e:stop` without a clip does nothing. `e:base` changes the pose under the clip that plays, and it is seen when that one ends. The change takes about 0.3 s.
- The names `jump`, `land`, `dash`, `slide`, `crouch`, `wall` and `air` are played by [`skald/move`](building-blocks.md#skaldmove) on its own if the file has them.
- With several clips for the same thing, [`e:act`](motion.md#which-recording-fits) chooses the one that fits best. That works for clips made of poses as well.

## What the engine adds

A clip is only a part of what one sees. These things lie on top of it, so you do not have to write them:

| | When | Set it with |
|---|---|---|
| Walk and run | From 0.25 m/s on. Between 2.4 and 4.6 m/s, for a person of 1.80 m, the walk becomes a run. The steps get longer with the speed, so the feet do not slide. On stairs they get shorter | `e.vel`, [`skald/move`](building-blocks.md#skaldmove) |
| Feet | A standing foot stays where it is. When the body has moved 0.17 m or turned 38 degrees away from it, it takes a step. With `exact = 1` it follows the pose | `foot_l`, `foot_r`, `exact` |
| Breath | Always. It gets deeper from running, takes about 12 s to get out of breath and 18 s to recover | `breath` in the [character file](scene-format.md#characters), `e.effort` |
| Weight | Knees give way when starting, braking and landing | [`[life]`](scene-format.md#characters) |
| Gaze | Head and chest turn to a target, up to 52 degrees to the side, 35 down and 34 up. Nobody looks at what is behind them | `e:look(target)` |
| Hits | The part that was hit gives way | [`e:hit`, `e:flinch`](physics.md#hits) |
| Tiredness, load, wounds | When a script says so | [`e:strain`](moves.md#weight-gaze-and-wounds) |
| Fingers | Close around what the hand holds | `grip`, `e:fingers("hand_r", 0.8)`; nil gives them back to the pose |

The walk is added to the resting pose. A figure that stands bent also walks bent, and arms that are crossed swing only a little around where they are.

## Worked example: a guard who salutes

A stance, a salute that keeps the legs free, and a sound at the moment the fist meets the chest.

```toml
# anims/guard.toml
[stand]
key = [{ t = 0, hand_l = [-0.24, -0.54, 0.02], hand_r = [0.24, -0.54, 0.02], foot_l = [-0.09, 0, 0, 12], foot_r = [0.09, 0, 0, -12], grip = [0.8, 0.8] }]

[salute]
base = "stand"
mask = "arm_r"                    # only the right arm: legs, trunk and left arm go on with what they do
key = [
  { t = 0.0 },
  { t = 0.22, ease = "in", hand_r = [-0.06, -0.12, -0.20], elbow_r = 40, grip = [0.8, 1] },
  { t = 1.10 },                   # the same pose until here
  { t = 1.60, hand_r = [0.24, -0.54, 0.02], elbow_r = 0, grip = [0.8, 0.8] },
]
event = [{ t = 0.22, name = "fist" }]
```

```toml
# characters/guard.toml
model = "wanderer"
anims = "guard"
idle = "stand"
radius = 0.30
height = 1.8
```

```lua
-- in the script of the scene
local guard, hero = world:find("guard"), world:find("hero")
local greeted = false

on("anim", function(ev)
    if ev.who == guard and ev.name == "fist" then audio:play("thump", { pos = guard.pos + UP * 1.3 }) end
end)

function tick(dt)
    local near = dist(guard.pos, hero.pos) < 3
    guard:look(if near then hero else nil)
    if near and not greeted then guard:play("salute") end
    greeted = near
end
```

## Looking at a movement

`skald strip` photographs a movement at several moments and rewinds afterwards. `hero` is the name of the entity, `slash` the clip:

```sh
skald strip 0.1,0.2,0.3,0.4 --code "world:find('hero'):play('slash')" --at hero --side right
```

Clip files reload without restarting the scene. Change a number, save, and run the same command again. The character then stands in the pose of `idle` again. If the file has a mistake, the last version that worked stays, and the terminal says what is wrong.

Without times, `skald strip` chooses the moments itself, where the most happens:

| Option | Default | Meaning |
|---|---|---|
| `--code` | – | What to do before the first picture |
| `--auto` | on without times | Choose the moments |
| `--seconds` | 1.5 | Length of the movement to look at, 0.1 to 30 |
| `--count` | 8 | Number of pictures, 1 to 32 |
| `--versus` | – | A second code. Its pictures stand below the first ones, to compare |
| `--move "0;1"` | – | Hold the stick while it runs |
| `--who` | what the camera looks at | The character that is measured |
| `--cols` | 4 | Pictures side by side |
| `--at`, `--side` | the last view | As for `skald look` |

The answer names the picture and, with chosen moments, says why each one was taken (`moments`) and what was measured. With `--versus` there is one `summary` for each of the two:

```json
{
  "images": ["cache/dev/strip.png"],
  "times": [0.02, 0.2, 0.25, 0.33, 0.45, 0.92],
  "summary": [{
    "way_m": 0.68, "speed_mean": 0.74, "speed_top": 3.1, "joint_speed_top": 14.2,
    "left_foot_down_percent": 100, "right_foot_down_percent": 71, "strikes_at": 0.33
  }],
  "who": "hero"
}
```

[Judging a movement](seeing.md#judging-a-movement) says what to look for in it.

`skald anim` says which character plays what, and `skald anim explain hero` why its pose is as it is. For a character without a [`moves` file](moves.md) the walk is called computed:

```json
{ "clip": { "name": "slash", "at": 0.21, "length": 0.92 }, "walk": "computed: this character has no moves file" }
```

To set the numbers with the mouse, open the clip in the [editor](editor.md#posing-by-hand): hands, feet, hips and blade can be dragged in the picture, and it writes the same file.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| `Animation 'wav' is missing in anims/wanderer.toml. Available: […]` | A typing error, or the character uses another file. `anims` in `characters/` says which one |
| `the idle clip 'stand' is missing in anims/guard.toml. Available: […]` | `idle` in the character file has to be a clip of this file |
| `times must ascend (key 3 at t = 0.2)` | Every `t` has to be greater than the one before |
| `event 'off' is at 1.2 s, but the animation ends at 0.92 s` | The marker lies behind the last key |
| `unknown ease 'soft'. Allowed: smooth, in, out, linear, hold` | A typing error, or a clip from before 0.3.0. [What has a new name](changed-names.md) |
| `the base pose is missing or refers to itself for ["slash → gard"]` | The clip on the right does not exist, or two clips are each other's base |
| `needs at least one [[slash.key]]` | The clip has neither `key` nor `motion` |
| `from, to, two, add and mirror need a motion` | These keys belong to recordings. `two` for poses is written inside a key |
| The figure leans back instead of forward | Bend is negative forwards, see [Which way is plus](#which-way-is-plus) |
| The figure does nothing for the whole clip | Every pose is the same as the base. A key only counts from its own time on, so the change has to be in a later key than the first |
| The clip jumps at the end of each round | The last pose is not the first one |
| The legs stop although the figure moves | The clip leads the whole body. Give it `upper = true` |
| Feet slide in a roll or a fall | Give the poses `exact = 1` |
| The blow does not hurt | The marker `on` is missing, or the opponent has no `hurt` in its [character file](scene-format.md#characters) |
| After a clip the script waits for ever | It was interrupted, or played with `hold = true`: neither sends `done` |

## Cost and limits

A clip made of poses is a few hundred bytes of text and is read once. How much time all characters take is in `ms_per_frame` of `skald anim`. Far characters are worked out less often by themselves, see [Many characters](moves.md#many-characters).

What it cannot do:

- Poses describe a human. For animals see [their own keys](beasts.md), for snakes, dragons and fish [`skald/creature`](scripting.md#skaldcreature).
- There are no keys for single fingers, the shoulders, the neck or the toes. A recording has them.
- Between two poses, hands move on the way that the ease gives. A path around something needs a pose on the way.
- A face is not part of a clip, see [Faces](faces.md).
