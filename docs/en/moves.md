# Movement graphs

`moves/<name>.toml` says how a character gets around: which recordings it uses for walking, stopping, turning and standing, when it changes from one to the next, and what lies on top. `moves = "<name>"` in `characters/<name>.toml` switches it on. Scripts still only set `e.vel` and call `turn`. Without `moves`, the engine works out walking and running by itself.

The recordings come from [motion libraries](motion.md#import). The import [writes a first graph](motion.md#what-it-sets-up) if they contain a walk or a run.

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

[layer.wounded]
motion = "hero/limp"
mask = "upper"
weight = "pain"

[param]
armed = 0
pain = 0
```

## When you need one

The computed gait is enough for most games. A graph is worth it when you have recorded walks and runs, when a character moves differently in different situations (armed, sneaking, tired), or when a wound or a load should lie on top of everything. It needs a [human skeleton](scene-format.md#humanoid-skeleton): recorded gaits of an animal go into [`[beast] gaits`](beasts.md).

The smallest file that does something has one state:

```toml
# moves/hero.toml
start = "walk"
[state.walk]
blend = { axes = ["ahead"], motions = [
  { motion = "hero/idle", at = [0] },
  { motion = "hero/walk", at = [1.6] },
  { motion = "hero/run", at = [4.2] },
] }
```

```toml
# characters/hero.toml, one more line at the top, before the first [table]
moves = "hero"
```

Save both and walk. From standing to 4.2 m/s the three recordings are mixed by speed, in step with each other. Then grow it:

| Step | What to add | What you see |
|---|---|---|
| 1 | A second axis `"side"` with sidesteps | The character strafes instead of turning into every direction |
| 2 | `[state.guard]` and `to` with `when = "armed"`, `armed = 0` under `[param]` | `hero:param("armed", 1)` changes the whole bearing |
| 3 | `[match.free]` over all recordings instead of the blend | Starts, stops and turns as they were recorded |
| 4 | `[layer.wounded]` | One more number, `pain`, and the character holds its side while it walks |

The other way round works as well: a graph with only `rest = true` keeps the computed gait, and layers and other states lie on top. That is a way to give a figure without recordings a wound or a carried torch:

```toml
# moves/farmer.toml
start = "free"
[param]
torch = 0
[state.free]
rest = true
[layer.torch]
clip = "torch_up"           # a pose from anims/farmer.toml
mask = "arm_l"
weight = "torch"
```

## States

A state has exactly one of these:

| | |
|---|---|
| `match` | **Motion matching.** Ten times a second the engine looks for the moment in all given recordings that fits best to the current pose and to where the character wants to be in one third, two thirds and one second. Starts, stops and turns come out by themselves if they were recorded. |
| `blend` | **Blend space.** Recordings stand at points along one or more axes. The nearest are mixed in step. `follow` (8) is how fast the point follows, per second. |
| `motion` | One recording. When it is over, `done` is true. |
| `rest = true` | No recording: the resting pose set with `e:base` and the built-in gait, as for a character without `moves`. Good for a stance that was written as a pose. |

More keys of a state:

| Key | Default | |
|---|---|---|
| `to` | `[]` | Ways out: `state`, `when`, `fade` (0.3 seconds). The first that holds is taken. |
| `sync` | – | Name of a group. When one state of the group follows another, the new recording starts at the same point of the step, left foot on left foot. |
| `upper`, `upper_weight` | –, 1 | Puts a clip of the character on the upper body in this state. If the clip has a `mask` of its own, only that part is covered. This is how a run that was recorded with empty hands becomes a run with a sword: a pose with `mask = "arm_r"` and `upper_weight = 0.75` holds the weapon and still lets the arm swing a little. |
| `hips` | 0 | Turns hips and legs towards the way, by at most this many degrees, while the upper body keeps looking ahead. With `upper` this lets a character run around an opponent although only running straight ahead was recorded. Walking backwards does not turn the hips. |

`to` at the top of the file, before the first table, holds ways out of every state. They are looked at first.

When a script changes the resting pose with `e:base("guard")` and a state has the same name, the character also enters this state. Conditions can lead on from there.

`skald moves rename guard alert` renames a state together with `start` and every way that leads to it, and lists the lines of scripts that contain the old name.

## Motion matching

| `[match.<name>]` | Default | |
|---|---|---|
| `motions` | required | `hero/run*` takes all that begin like this |
| `mirror` | false | Use everything a second time with left and right swapped |
| `body`, `path` | 1 | How much the pose and how much the path count |
| `every` | 0.1 | Seconds between two searches. A new direction does not wait for it. |
| `fade` | 0.3 | How long the difference after a change takes to fade |
| `rate` | `[0.85, 1.2]` | How much a recording may be slowed down or sped up to match the speed of the character |
| `only` | `[]` | Recordings for special moments, see below |

```toml
only = [
  { motions = ["hero/tired*"], when = "stamina < 0.2" },
  { motions = ["hero/armed*"], when = "armed" },
]
```

While `when` holds, the search looks only at these recordings. Otherwise it leaves them out.

The table for motion matching is built on the first start and kept in `cache/cooked`. `skald build` packs it with the libraries that the game uses.

While feet stand, the figure can be up to 25 cm away from the place where the game keeps it (`e.pos`). This is what lets a heavy start look heavy while the control stays exact. Collision, hits and the camera use `e.pos`.

## Conditions

`when` compares numbers, joined with `and` and `or`: `speed > 0.3 and grounded`, `not armed`, `done or want > 1`. `and` binds more tightly. There are `>`, `<` and `=`, each with a number on its right, and no brackets. A name alone holds from 0.5 upwards, `not` goes only with a name alone.

| | |
|---|---|
| `speed`, `want` | Actual and wanted speed in m/s, for a character 1.80 m tall |
| `ahead`, `side` | Speed forward and to the right |
| `up` | Speed upwards, negative while falling |
| `slope` | How steep it goes up in the direction of the way, in degrees, negative downhill |
| `face`, `turn` | Degrees still to turn, and degrees per second |
| `aim_side`, `aim_up` | Where [`e:aim`](#aiming) points, in degrees from straight ahead, right and up |
| `grounded`, `time`, `done` | Standing on something, seconds in this state, recording over |
| names under `[param]` | Your own numbers, set with `e:param(name, value)` |

## Layers

A `[layer.<name>]` lies on top of every state, in the order of their names. It belongs to the character and costs nothing while its weight is 0.

| Key | Default | |
|---|---|---|
| `motion`, `clip` or `blend` | one of them | A recording, a clip of the character, or a blend space as in a state |
| `mask` | `full` | `upper`, `lower`, `arms`, `arm_l`, `arm_r`, `head`, or one from `[mask]` |
| `add` | false | Put only the difference to the first frame on top |
| `weight` | 1 | A number, or the name of a number: `weight = "pain"` |
| `when` | – | Only while this holds |
| `fade` | 0.2 | Seconds to come and go |
| `step` | false | Runs in step with the legs instead of by the clock |

Own masks say how much of each bone belongs to them. What is not listed is 0.

```toml
[mask]
spear = { chest = 0.5, arm_r = 1, fore_r = 1, hand_r = 1, fingers_r = 1 }
```

Bones: `hips`, `spine`, `chest`, `neck`, `head`, and with `_l` or `_r`: `leg`, `shin`, `foot`, `toe`, `clav`, `arm`, `fore`, `hand`, `fingers`.

`e:overlay` puts a layer on from a script, without a line in this file.

## Events

Recordings can carry markers from their [recipe](motion.md#recipes). More can be added here. They arrive in scripts as `anim` events, like those of clips.

```toml
[[event]]
motion = "hero/run*"
name = "jingle"
foot = "l"          # whenever this foot lands, or t = 0.4 for a moment in seconds
```

## The body

What the engine does to every pose, whatever it came from:

```toml
[body]
lean = 1
slope = 1
```

| Key | Default | |
|---|---|---|
| `lean` | 1 | Into curves, into a start, against a stop. 0 = only what was recorded |
| `slope` | 1 | Uphill the body leans forward, downhill it sits back. From about 6 degrees the steps become shorter and quicker, by a quarter at 24 degrees and more |
| `stride` | 1 | Longer or shorter steps when the character is faster or slower than `rate` allows, instead of sliding feet |

### Weight, gaze and wounds

What follows from the way itself needs no script and no recording. Whoever brakes sinks into the knees while the trunk wants to go on, then swings back. Whoever is about to turn looks there first, then the chest follows, then the feet. On stones and steps the feet go higher and the eyes look for the next foothold. Every bit of it can be weakened or switched off with [`[life]`](scene-format.md#characters) in the character's file, and it also works without a moves file. There a jump needs no clip either: the legs fold at the top and reach for the ground, and the landing goes into the knees, the deeper the higher the fall was. A clip that also leads the legs takes precedence.

The rest is told by a script:

```lua
hero:strain{ tired = 0.6 }                 -- head and shoulders hang, the feet hardly leave the ground
hero:strain{ load = 35 }                   -- 35 kg on the back: bent forward, short quick steps
hero:strain{ load = 15, side = 1 }         -- in the right hand: leans to the left, the free arm balances
hero:strain{ leg_l = 0.7, belly = 0.4 }    -- limps on the left leg, holds an arm in front of the belly
hero:strain(false)                         -- fit again
```

| Value | |
|---|---|
| `tired` | 0 to 1 |
| `load` | kg. What counts is the share of the character's own `weight` |
| `side` | Where the load is: −1 = left hand, 0 = back, 1 = right hand |
| `head`, `chest`, `belly`, `arm_l`, `arm_r`, `leg_l`, `leg_r` | How much it hurts there, 0 to 1 |

A wounded leg carries the body for a shorter time than the other, so the steps limp in time as well. The computed gait of characters without a moves file keeps its rhythm and shows a limp only in the body. The values change how somebody looks, not how fast they are: set the speed yourself. While a clip plays or the character aims, rides or climbs, its own bearing steps back.

### Aiming

```lua
hero:aim(boss)                              -- turns back, shoulder and arm so that the weapon points at the head
hero:aim(v3(3, 1, -8), { with = "hand_r", weight = 1, fade = 0.15 })
hero:aim(nil)
```

The target is a place or an entity, which is then followed. `at` moves the point, in the axes of the entity. The engine turns the back bone by bone, at most 70° to the side and 50° up or down. A layer with `blend = { axes = ["aim_side", "aim_up"], … }` uses recorded aiming poses instead.

### Hands on things

`e:reach` also takes an entity. The hand then follows it, wherever it goes:

```lua
hero:reach("hand_l", crate, { at = v3(-0.4, 0, 0), rot = { 90, 0, 0 } })
hero:reach("hand_r", crate, { at = v3(0.4, 0, 0), rot = { -90, 0, 0 } })
```

`bone = "hand_r"` holds on to a bone of another character, `at` and `rot` then count from there.

`round = 0.02` closes the fingers around something of this radius, in metres. Without it the hand stays open. A handrail, a pole or the handle of a cart has two ends:

```lua
hero:reach("hand_r", stairs, { at = v3(0.9, 0.95, 0), to = v3(0.9, 2.95, -4), round = 0.022 })
```

The hand takes hold where the bar from `at` to `to` is closest, stays there while the character walks on, and takes a new grip before the arm gets too short. Where the bar is out of reach it lets go, and it comes back by itself. With a place instead of an entity, `at` and `to` count from that place.

If a hand cannot get to a single point, the back bends and turns towards it before the arm is stretched.

## Two characters

`pairs/<name>.toml` describes movements that two characters do together: grabs, finishing moves, handshakes, getting onto a horse.

```toml
[finish]
a = "execute"             # clip of the first character
b = "executed"            # clip of the second
at = [0, 0, -1.3]         # where b stands, seen from a
yaw = 180                 # and how it is turned
meet = "stab"             # by this event of a, or this second, both are in place
hold = [{ who = "b", hand = "hand_l", on = "hand_r", from = "stab", to = "out" }]
```

```lua
world:pair("finish", hero, boss)
```

| Key | Default | |
|---|---|---|
| `a`, `b` | required | Clips. `b` may be missing if the second only has to be in the right place. |
| `at`, `yaw` | `[0, 0, -1]`, 180 | Place of b in the axes of a at the moment of `meet`, in metres if a is 1.80 m tall |
| `meet` | 0.25 | Second or event of a at which the places are exact |
| `after` | 0 | Second or event of a at which b begins. Until then b goes on standing. |
| `lead` | `"b"` | Who stays where it is: `a`, `b`, or `both` for half the way each |
| `stay` | true | Until the end, the other follows the one who leads, on slopes and moving ground as well |
| `most` | 1.5 | How many metres may be bridged. If more is missing, `world:pair` returns `nil` and nothing happens. |
| `hold` | `[]` | A hand of `who` stays on a bone (`on`) of the other, `from` (default: `meet`) and `to` (default: the end) as in `meet`, `at` in the axes of this bone |

`world:pair(name, a, b, { speed, fade, hold })` returns the seconds it takes. With `hold = true` both keep their last pose at the end, with `"a"` or `"b"` only this one. The event `pair` has `name`, `a`, `b` and `what`: `meet`, `done`, or `apart` when one of the two was interrupted.

## Capes, coats and hair

Chains of bones called `cape_<column>_<row>`, `skirt_…` (closed around the body) and others hang from the body as cloth. `[cloth.<name>]` in `characters/<name>.toml` changes how:

```toml
[cloth.cape]
weight = 0.8
stiff = 0.2
[cloth.skirt]      # scales on leather
weight = 3
stiff = 0.6
air = 0.4
room = 0.5
```

When a raised knee throws a skirt up to the hip, lower `room`: weight and stiffness change little about it.

| Key | Default | |
|---|---|---|
| `weight` | 0.5 | kg per m². Light cloth flies in the wind and brakes in the air, heavy cloth swings. |
| `stiff` | 0.1 | Against folding: 0 = silk, 1 = leather |
| `stretch` | 0 | How much it gives, 0.1 = 10 % at its own weight |
| `air` | 1 | How much wind and headwind it catches |
| `follow` | 0.3 | Share of the movement of the body that takes the cloth with it at once. 1 = no swing at all |
| `thick` | 0.015 | Distance to body and ground in metres |
| `rub` | 0.3 | Friction on body and ground |
| `room` | 0.9 | How far a point may get away from its resting place, as a share of the length above it |
| `wide` | 0.5 | How much of its width it keeps at least when something pushes it together. The rest becomes folds. A garment whose folds are modelled wants 0.9: pushed together further, they turn inside out and show dark spots |
| `arms` | 0 | For a cape that lies on the shoulders: how much of it goes along where it rests on an upper arm. 0 = it only slides over the arm, 1 = as if sewn on. 0.9 keeps the sleeves below a short collar from poking through |

Arms hang outside a `skirt`: they press it towards the hips and never carry it. After kneeling or reaching through a coat it falls back below the arm. Many narrow columns follow a knee better than a few wide ones: 12 to 16 for a long coat.

The body shelters its cloth: a third of its own movement goes with the air around it, so a cape flies in a sprint without lying flat in the headwind.

Cloth made of triangles instead of bones, which tears and hangs on walls, is described under [Physics](physics.md#cloth).

## Many characters

The engine spends time where it is seen. What counts is how large a character is in the picture, given here as a distance for a person of 1.80 m at a field of view of 50 degrees. Giants stay exact for longer, and so does everybody when the camera zooms in. On a split screen the camera that sees most of a character decides.

| Beyond | |
|---|---|
| 12 m | Cloth is worked out in fewer steps, less and less up to 40 m, also on whoever falls |
| 20 m | A new pose 30 times per second, then 20 (32 m), 15 (44 m), 10 (64 m) and 7.5 (90 m). Every frame in between shows a mix of the last two, so nothing stutters |
| 26 m | Hair and pouches swing less, from 36 m on they are rigid. Weight, looking ahead and care on uneven ground from `[life]` fade, from 40 m on they are not worked out. Tiredness, load and wounds stay visible |
| 40 m | Fingers and everything else that hangs on the body without moving by itself follow their bone |
| 45 m | Feet use the plane the character stands on instead of feeling for steps and stones |
| 60 m | Characters of one kind that are at the same place of the same recording share one pose. Each keeps its own state, time, path and footsteps |

All of these changes are gradual, a character that comes closer does not jump. Characters out of view and more than 8 m away get at most 15 poses per second, for their shadows. An attack, a pair, climbing, `e:aim` or `e:reach` always gets the full pose, so that hits do not depend on the camera.

Poses are shared only while nothing but the recording moves the character: no action, no layer, no hit, no load, wound or tiredness, level ground.

`detail = 2` in `characters/<name>.toml` keeps every step twice as far away.

## Worked example: a soldier with a rifle

Calm the rifle hangs across the chest, in a fight it is raised, and when the soldier crouches everything becomes slower. Three states, one number each.

```toml
# moves/soldier.toml
start = "calm"

[param]
fight = 0
low = 0

[match.calm]
motions = ["soldier/idle*", "soldier/walk*", "soldier/run*"]
mirror = true

[state.calm]
match = "calm"
upper = "carry"             # a pose in anims/soldier.toml: both hands at the rifle
upper_weight = 0.8          # the arms still swing a little
to = [{ state = "fight", when = "fight", fade = 0.2 }]

[state.fight]
blend = { axes = ["side", "ahead"], motions = [
  { motion = "soldier/rifle_idle", at = [0, 0] },
  { motion = "soldier/rifle_f", at = [0, 2.2] },
  { motion = "soldier/rifle_b", at = [0, -1.6] },
  { motion = "soldier/rifle_l", at = [-1.8, 0] },
  { motion = "soldier/rifle_l", at = [1.8, 0], mirror = true },
] }
sync = "steps"
to = [
  { state = "crouch", when = "low", fade = 0.25 },
  { state = "calm", when = "not fight and speed < 3", fade = 0.4 },
]

[state.crouch]
blend = { axes = ["ahead"], motions = [
  { motion = "soldier/crouch_idle", at = [0] },
  { motion = "soldier/crouch_walk", at = [1.2] },
] }
sync = "steps"
to = [{ state = "fight", when = "not low", fade = 0.25 }]

[body]
lean = 0.7
```

```lua
on("ai:level", function(ev)
    if ev.who.name == "soldier" then ev.who:param("fight", if ev.level == "calm" then 0 else 1) end
end)
on("anim", function(ev)
    if ev.name == "raised" then audio:play("rifle_up", { pos = ev.who.pos }) end
end)
```

`skald anim graph soldier` shows the three states with the present values of `fight`, `low` and `speed`, and `skald eval "world:find('soldier'):param('fight', 1)"` tries the change without an enemy.

## Why does it do that?

```sh
skald anim                          # every character: state, recording, clip, and the time all of them take
skald anim explain hero             # why the pose is as it is
skald anim graph hero               # states, ways out and layers, with the current values
skald anim slide hero --seconds 5   # how far standing feet slide
skald look --at hero --debug 8      # skeleton, feet and paths as a picture
```

`explain` answers in the order in which the pose came about:

```json
{
  "state": "free", "since": 1.4, "because": "want > 0.1",
  "from": { "match": "free", "motion": "hero/run_stop_2", "at": 0.63, "rate": 1.04,
    "cost": { "total": 3.1, "feet": 0.8, "speed": 0.4, "path": 1.9 },
    "instead": [{ "motion": "hero/run", "at": 0.2, "total": 5.7 }] },
  "layers": [{ "name": "wounded", "weight": 0.4, "because": { "pain": 0.4 } }],
  "body": { "drift_cm": 6.2, "lean": 3.5, "fade_left": 0.12, "feet": ["stands", "swings"] },
  "act": { "asked": "dodge", "clip": "dodge_left", "cost": 0.4, "instead": { "clip": "roll", "cost": 2.2 } },
  "waiting": [{ "state": "guard", "when": "armed", "now": { "armed": 0 }, "missing": ["armed"] }]
}
```

`cost` is what motion matching compares: smaller fits better. `instead` lists the best recordings that were not taken. `waiting` lists every way out, the numbers it looks at and what its condition still lacks (`missing`). The [editor](editor.md#movement) shows the same beside the graph while the game runs.

In the running game, [debug view 8](motion.md#looking-at-motions) draws the skeleton, a green ring under every standing foot, the path the character wants in yellow and the path of the recording in magenta.

## When something is wrong

Errors of a graph name the file and the state: `moves/hero.toml, state 'guard': …`. The last version that worked goes on.

| Message | What to do |
|---|---|
| `needs exactly one of match, blend, motion, rest` | A state has two of them or none. A layer says `needs exactly one of motion, clip, blend` |
| `there is no state 'gaurd'. Available: […]` | A name under `start` or `to` is wrong |
| `there is no [match.free] in this file` | `match = "free"` needs a table of this name |
| `'armd' is unknown. Allowed: speed, want, …, and the names under [param]` | Every number of your own needs a line under `[param]` with its first value |
| `'fast' is not a number. Write it like: speed > 0.3` | Only a number may stand on the right of `>`, `<` and `=` |
| `'not' goes with a name alone, for example: not grounded` | Turn the comparison around: `speed < 3` instead of `not speed > 3` |
| `'hero/walk': at needs 2 numbers, one per axis` | Two axes need two numbers at every recording |
| `hips has to be between 0 and 120` | |
| `rate needs [at most 1, at least 1]` | The first number is for slowing down, the second for speeding up |
| `at most 30 entries in only` | Join some of them |
| `event 'jingle' needs either t = seconds or foot = "l" or "r"` | One of the two, not both |
| `mask 'spear': there is no bone 'hand'. Available: …` | Bones have a side: `hand_r` |
| `moves needs a human skeleton. …` | The model is an animal or a free body |
| `this needs a character with moves = "…" in characters/` | `e:param` and `e:enter` only work with a graph |
| `there is no pair 'finish' in pairs/. Available: […]` | The name is the table in the file, not the name of the file |
| `world:pair needs two different characters` | |

| What you see | Why, and what to do |
|---|---|
| The character stays in one state | `skald anim explain hero`: `waiting` lists every way out and under `missing` what its condition lacks |
| It jumps between two states | Both conditions hold at the same time. Leave a gap: in with `speed > 0.5`, out with `speed < 0.2` |
| It slides | `skald anim slide hero`. The recording is slower than the character: raise `rate`, add a faster one, or lower `speed` in the script |
| It reacts late to the stick | `fade` or `every` is too large, or `accel` in the script is low |
| It takes small steps on the spot | The search finds no recording for standing. Add one to `motions` |
| The hands go through each other while running with a weapon | `upper` with a pose that holds it, `upper_weight` 0.75 to 1 |
| `world:pair` returns nil | They stand too far apart: bring them closer, or raise `most` |
| A shoulder follows the aim but the head does not | [`e:look`](animation.md#what-the-engine-adds) is a thing of its own, call both |

A graph has no states within states, and one character has one graph. Do not let the rules of a game depend on `e.state`: it says how something looks, and the script that decides already knows why.

## In scripts

| | |
|---|---|
| `e:enter(state)` | Change the state now |
| `e:param(name, value)` | Set a number from `[param]` |
| `e.state`, `e.motion` | Current state, and recording that plays. Read only. |
| `e.slide` | How fast the standing feet slide right now, m/s. Read only, for bots |
| `e:aim(target, { with, at, weight, fade })` | See [Aiming](#aiming) |
| `e:reach(hand, target, { at, to, round, rot, bone, fade, weight })` | See [Hands on things](#hands-on-things) |
| `world:pair(name, a, b, { speed, fade, hold })` | See [Two characters](#two-characters) |
| `e:grip(at, { aim, line, up })` | For long weapons: the left hand goes to `at`, a place in the axes of the weapon in the right hand. `aim` is a direction in which the weapon points, `line` and `up` say which of its axes is the barrel and which is up, by default z and x. `nil` lets go. [`skald/shooter`](weapons.md) uses it |
