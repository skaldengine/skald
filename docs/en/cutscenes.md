# Cutscenes

A cutscene is a list of shots in `cutscenes/<name>.toml`: where the camera stands, what it looks at, how long. Tracks beside it move figures, lamps, sound and time. Take one when the player only watches. When somebody talks and the player answers, take a [conversation](dialogue.md), its camera comes by itself. For one camera move from a script without a file, see [`skald/camera`](scripting.md#skaldcamera).

The smallest one is a file with a single shot. It circles a thing of the scene for four seconds:

```toml
# cutscenes/intro.toml
[[shot]]
time = 4
rig = { kind = "orbit", at = "stone", dist = 5, height = 1.5, yaw = [0, 90] }
```

A script plays it and waits for the end:

```lua
-- scripts/start.luau
local story = require("skald/story")

function start()
    go(function()
        story.play("intro")
        print("the player may walk now")
    end)
end
function tick(dt)
    story.update(time.real_dt)
    if story.active then return end
    -- the game itself
end
function draw()
    story.draw()
end
```

One sees black bars slide in above and below, the camera travels a quarter of a circle around the stone, then the picture cuts back to the camera of the game. While `story.active` is true the hero should not move: with [`skald/player`](building-blocks.md#skaldplayer) write `me.active = not story.active`.

The script must call `story.update(time.real_dt)` in `tick` and `story.draw()` in `draw`. Holding the skip key for 0.7 seconds ends the scene. The engine then sends the event `skipped`, so that the script can put everything where it belongs.

## Shots from A to B

```toml
[[shot]]
time = 5.5
from = [2.0, -1.12, 34.9]
to = [2.2, -1.10, 35.1]
look = "held:head"
fov = 30
aperture = 0.8
focus = "held:head"
line = [{ who = "Wanderer", text = "Three nights. And the wood is running out.", t = 1.2 }]
```

`time` is required, and `from` and `look` unless there is a `rig`.

| Key | Default | Meaning |
|---|---|---|
| `time` | required | Seconds |
| `from`, `to` | `to = from` | Camera path |
| `look` | required | What to look at: `"entity"`, `"entity:bone"` or `[x, y, z]` |
| `look_to` | = `look` | The view moves from `look` to here |
| `look_off`, `look_to_off` | 0 | Offset added to a named target |
| `fov`, `fov_to` | current | |
| `roll` | 0 | |
| `aperture` | 0 | Depth of field |
| `blur` | – | Shape of the blur, keys as in [`[camera.lens]`](picture.md#cameralens-blur) |
| `mood`, `mood_time` | –, 0 | Blend to a [mood](picture.md#moods) in so many seconds |
| `focus` | = `look` | Target in focus, written like `look` |
| `cut` | true | false = no hard cut before this shot |
| `blend` | – | Seconds in which the picture before turns into this shot. Not together with `cut` |
| `on` | – | Name of a thing the camera rides on. `from` and `to`, or the points in `key`, then count in its axes: right, up, back. Not together with `rig` |
| `linear` | false | Constant speed instead of a smooth start and end |
| `clear` | false | Turn the shot around its target until nothing blocks the view. For places the player chooses. |
| `fade_in`, `fade_out` | – | Seconds |
| `event` | – | Calls the function registered with `story.hook(name, f)`. Not registered is an error. |
| `lens`, `lens_to` | – | Focal length in millimetres instead of `fov`: 24 wide, 50 normal, 85 for faces |
| `rig` | – | A move of the camera around a target instead of `from`, `to` and `look`, see below |
| `focus_pull` | – | Targets in focus one after the other: `[{ t = 0, at = "hero:head" }, { t = 2, at = "gate", time = 0.7 }]`. `time` is how long the ring turns. |
| `handheld` | from the file | Shake of a camera on the shoulder, 1 = clearly |
| `name` | – | For `go` and for tracks that begin with this shot |
| `when` | – | Only shown if this [condition](quests.md#facts) holds |
| `go` | – | The next shot by its name, `"end"` ends the scene |

At the top of the file: `blend_in` and `blend_out` (seconds from the game camera to the first shot and back, otherwise a cut), `handheld`, `squeeze` (anamorphic lens: 1.6 makes blur oval and draws bright lights out sideways), `bars`.

| Key at the top | Default | Meaning |
|---|---|---|
| `bars` | true | Black bars above and below, 118 of 1080 lines each |
| `blend_in` | – | Seconds from the camera of the game to the first shot. Without it a cut |
| `blend_out` | – | Seconds from the last shot back to the camera of the game. Without it a cut |
| `camera_after` | – | Where the camera of the game looks afterwards: `"shot"` as in the last picture, `"hero"` where the figure looks. Without it as before |
| `skip_fade` | 0.2 | Seconds in which it gets dark when the player skips, so that nobody sees things jump to their places. 0 = not at all |
| `handheld` | 0 | Shake of a camera on the shoulder in all shots, 1 = clearly |
| `squeeze` | – | Anamorphic lens, 1.6 to 2 |
| `path` | – | [Paths for scripts](#paths-for-scripts) |

A name before a colon in `look`, `focus` or `at` is a thing, the word behind it a bone: `"held:head"`. A thing that disappears during the shot stays for the camera where it was.

`lens` is the focal length of a 35 mm camera. The angle is `2 · atan(12 / lens)`: 24 mm are 53°, 50 mm are 27°, 85 mm are 16°. `fov` is the same angle in degrees, from the lower to the upper edge.

### Shots chosen by looking

A camera is found faster with [`skald look`](cli.md#views) than with numbers. `skald cutscene key` writes the view of the last picture into the file:

```sh
skald look --at gate --side front --dist 1.4
skald cutscene key opening                 # creates cutscenes/opening.toml, a shot of 3 seconds with this view
skald look --cam 4,2,6 --target 0,1,0
skald cutscene key opening --at 3          # the end of this shot
skald look --at hero:head
skald cutscene key opening --new           # another shot behind it
```

`--at` counts from the beginning of the cutscene. In a shot from A to B a time in the first half sets `from`, `look` and `fov`, a later one `to`, `look_to` and `fov_to`. In a [flight](#flights-through-many-points) it sets the point at this time or adds one, also behind the last. A name in `look`, such as `"held:head"`, stays. Without a running game give the view with `--pos`, `--look` and `--fov`.

## Moves around a target

```toml
[[shot]]
time = 5
rig = { kind = "crane", at = "beacon", off = [0, 1, 0], dist = [3.4, 9.5], height = [1, 5.5], yaw = [150, 118] }
lens = 28
```

| `kind` | |
|---|---|
| `dolly`, `orbit` | `dist`, `height`, `yaw` run from the first to the second value. One number stays. |
| `crane` | The same on the arc of an arm |
| `follow` | Beside something that moves: `offset = [right, up, back]`, a little late |
| `vertigo` | `dist` changes and the angle against it, so the target keeps its size (`size`, metres) |
| `rail` | Through `points = [[x, y, z], …]` at constant speed, `at` stays in the middle of the picture |

| Key of `rig` | Default | |
|---|---|---|
| `kind`, `at` | required | `at` is `"thing"`, `"thing:bone"` or `[x, y, z]` |
| `off` | `[0, 0, 0]` | Added to a named target |
| `dist` | 4, `crane` 5 | Metres from the target |
| `height` | 0, `crane` 3 | Metres above it |
| `yaw` | 0 | Degrees around it, 0 is north (−z). `[150, 118]` turns by 32° |
| `offset` | `[1.2, 0.3, 2.2]` | Only `follow` |
| `size` | 1.2 | Only `vertigo`: metres that always fill the height of the picture |
| `points` | – | Only `rail`, at least two |

Without `fov` or `lens` a shot with a rig has 40°. `linear = true` takes the soft start and end away, which joins two moves without a stop.

## Tracks

A track is a time line beside the camera: keys with a time `t`, counted from the start of the scene or, with `shot = "name"`, of that shot. Numbers run softly between keys (`ease = "linear"` evenly), everything else happens at its time.

| Key of every `[[track]]` | |
|---|---|
| `kind` | See the table below |
| `who` | The thing it is about, for `actor`, `light` and `looks` |
| `shot` | Name of a shot: its times count from the beginning of that shot |
| `restore` | true = after the scene everything is as it was before |
| `key` | The list of keys. Each has `t` in seconds, ascending |

`ease` on a key says how the way *to* this key goes: `"smooth"` (default), `"linear"`, `"in"` (slow start), `"out"` (slow end), `"hold"` (nothing moves until the key, then it jumps) or four numbers `[x1, y1, x2, y2]` as in `cubic-bezier` of CSS.

```toml
[[track]]
kind = "light"
who = "beacon"
key = [{ t = 0.9, power = 0 }, { t = 1.5, power = 60 }, { t = 3.6, power = 110 }]
[[track]]
kind = "actor"
who = "ketil"
key = [{ t = 0, pos = [1, 0, 4] }, { t = 3, pos = [4, 0, 4] }, { t = 3.2, clip = "wave", mood = "happy" }]
```

| `kind` | Keys |
|---|---|
| `actor` (`who`) | `pos` (characters walk there), `yaw`, `clip`, `base`, `look`, `mood`, `strength`, `fade`, `hold`, `speed`, `visible`, and more [below](#what-an-actor-can-do) |
| `light` (`who`) | `power`, `glow`, `color`, `kelvin`, `range`, `inner`, `outer`, `radius`, `size`, `dir`, `roll`, `fog`, `flicker`, as in [Lights](lights.md) |
| `looks` (`who`) | `snow`, `wet`, `dirt`, `dirt_color`, `dissolve`, `tint`, `glow`, `fire`, `fire_tint`: how a thing looks |
| `camera` | `fov` or `lens`, `roll`, `aperture`, `focus` (metres, a thing or a place), `handheld`, `shake` (once), `offset` `[right, up, back]`. Lies on top of all shots, also across cuts. With `shot` it ends with that shot |
| `env` | Any [environment value](scene-format.md#env-light-weather-look) |
| `time` | `scale`: slow motion |
| `fade` | `value`: 0 = black |
| `sound` | `name`, `vol`, `pitch`, `at` (thing or place), `loop = true` (runs until a key with the same name and `stop = true`, or until the end), `fade` (0.6 s) |
| `music` | `name` (`""` = off), `vol`, `fade` |
| `fx` | `name`, `at` or `pos`, `offset`, `count` (20), `up` (1), `spread`, `size`. Or `effect` = an [effect](effects.md) from `effects/` with `secs`, without them until the end |
| `line` | `who`, `text`, `secs`, `voice`, `id` |
| `event` | `name` for `on(name, f)` |
| `scene` | `name`: plays the tracks of another cutscene file from this moment on, for example a crowd that several scenes need |

### What an actor can do

| Key | |
|---|---|
| `pos` | Where the figure is at this moment. Characters walk there, turn the way they go and arrive in time, at most 7 m/s. Other things are moved |
| `jump` | true with `pos`: it stands there at once |
| `yaw`, `rot`, `size` | Turned around the vertical, `[x, y, z]` in degrees for things that are no characters, scale |
| `clip` | Plays an [animation](animation.md). `""` ends it |
| `start`, `speed`, `fade`, `hold` | Of the clip: seconds to begin at, tempo, blend (0.3 s), stay in the last pose |
| `base` | New basic pose |
| `gesture` | A clip on the upper layer while the legs go on. `""` ends it |
| `look` | A thing or `[x, y, z]`, `""` = ahead |
| `reach` | `{ hand_r = "lever" }`: this hand reaches for a thing or a place, `""` lets go |
| `mood`, `strength` | Expression of the [face](faces.md) and how strong, `""` = none |
| `face` | Single shapes of the face: `{ smile = 0.5 }` |
| `say`, `text` | A recording from `speech/` and its words for the lips |
| `visible` | false hides it |
| `on`, `offset`, `tilt` | Hangs it on a thing or a bone, `"cart:seat"`, moved by metres and turned by degrees. `""` lets it down |

If the player skips, tracks still put everything where it belongs at the end: last values, positions, basic poses, visibility and events.

`story.play("guard", { background = true })` plays only the tracks, without camera and bars, while the game goes on. It returns at once, with a handle whose `stop()` ends the tracks. Lines and recordings: [Texts](texts.md), [Voices](dialogue.md#voices).

## Flights through many points

With `key` a shot becomes a flight on a smooth curve:

```toml
bars = false

[[shot]]
fade_out = 2
key = [
  { t = 0,  pos = [36, 33, 198],    look = [18, 6, 90], fov = 54 },
  { t = 7,  pos = [22, 13, 146],    look = [22, 2, 70] },
  { t = 12, pos = [17.5, 2.2, 110], look = [28, -0.4, 66], fov = 58, env = { fog = 0.004 } },
]
```

Only `t` is required, and at least two keys need a `pos`. Each value runs on its own curve through the keys that mention it.

| Key | Meaning |
|---|---|
| `t` | Seconds, ascending |
| `pos` | Point `[x, y, z]` |
| `look` | Point, or a thing or bone by its name: `"held:head"` |
| `look_off` | Offset added to a named target |
| `fov` or `lens`, `roll`, `aperture` | Degrees or millimetres, degrees, strength of the blur |
| `focus` | Distance in metres, or a target written like `look`. Without it the look target is in focus. |
| `handheld` | Shake of a camera on the shoulder from here on |
| `shake` | Shakes once with this strength |
| `env` | Any [environment value](scene-format.md#env-light-weather-look). Blends to the next key that sets it. |
| `mood`, `mood_time` | Blend to a [mood](picture.md#moods) |
| `event` | Sends an event for `on(name, f)` |

### One take, from the game and back

With `cut = false` and a first key later than `t = 0` the flight starts from wherever the game camera is at that moment, without a cut:

```toml
[[shot]]
cut = false
key = [
  { t = 2, pos = [0, 5.4, 27], look = [0, 8, -12], fov = 56 },
  { t = 7, pos = [-7, 14, 4],  look = [6, 23, -33] },
  { t = 12, pos = [0, 6, 28],  look = [0, 4, -3] },
]
```

Let the last key end near the player and hand the picture back with `camera.take_over(2)` from `skald/camera`: `camera.follow` then moves from there to its own place in two seconds. The same works after a skipped scene, because the camera stays where it was. A button of your own can skip by setting `camera.skip = true` while `story.active` is true.

The two kinds of shot treat `event` differently: in a flight key it is an ordinary event, on a shot it calls a hook.

`bars = false` at the top of the file turns off the black bars.

## Paths for scripts

A file can also hold named paths. The engine does not play them. They are a place for points that belong to the shots, such as the route of a creature:

```toml
[path]
dragon = [[0, 40, 14, 70], [4, 0, 10, 45], [8, -45, 14, 60]]     # second, x, y, z
```

A script reads them with `data`:

```lua
local keys = {}
for _, p in data("cutscenes/flight").path.dragon do
    table.insert(keys, { p[1], v3(p[2], p[3], p[4]) })
end
creature.fly(dragon, { keys = keys })
```

## What happens during a shot

| List | Keys |
|---|---|
| `line` | `text`; `who`, `t` (start, 0), `secs` (depends on the length of the text, at least 2.2), `voice` (sound), `id` (fixed key for translation) |
| `sound` | `name`; `t`, `vol`, `pitch`, `at`, `loop`, `stop`, `fade` as in a track |
| `face` | `who`; `t`, `express` (`""` = none), `strength` (1), `fade` (0.4), `set` (shapes and skin values), `say` (recording from `speech/`), `text`. See [Faces](faces.md) |
| `anim` | `who`; `clip`, `look` (entity), `fade` (0.3), `hold`, `speed` |

```toml
anim = [{ who = "boss", clip = "erwachen", fade = 0.2 }]
sound = [{ name = "eis_bricht", t = 0.4 }]
```

A line without `secs` stands 0.062 seconds per letter. With a recording under `voice/<language>/cutscene/` it lasts as long as that. If `who` is an entry of [`dialogue/cast.toml`](dialogue.md#the-cast), the figure moves its lips.

## From a script

| | |
|---|---|
| `story.play(name, o)` | In `go()`. Returns true if the player saw it to the end, false after skipping. `o`: `from` and `to` = seconds to begin and to stop at, `background` |
| `story.active`, `story.name` | A cutscene is running, and which one |
| `story.hook(name, f)` | What `event = "name"` on a shot calls, as `f(shot)`, in a coroutine of its own |
| `story.say(who, text, secs, voice)` | In `go()`: one subtitle, and waits for it |
| `story.letterbox(on)` | The black bars without a scene |
| `story.skip_hold` | Seconds the skip key is held |
| `on("skipped", f)`, `on("cutscene_end", f)` | Both with `e.name`. `cutscene_end` also comes after skipping |
| `require("skald/cutscene").again(name, o)` | For working on a scene: puts back what the tracks have changed and plays it again. `o.loop = true` repeats it |

After the scene [mood](picture.md#moods) and lens are as before. What tracks have moved stays where it is, unless the track says `restore = true`. The automatic [save](saving.md) waits until the end.

## Example: a gate opens

A lever was pulled. Two shots, a figure that turns around, a sound, a lamp, and an event at the moment the gate moves:

```toml
# cutscenes/gate.toml
blend_in = 0.8
blend_out = 1.2
camera_after = "hero"
handheld = 0.3

[[shot]]
name = "lever"
time = 2.5
rig = { kind = "dolly", at = "hero:head", dist = [2.6, 2.0], height = 0.1, yaw = [200, 188] }
lens = 50
aperture = 0.5

[[shot]]
name = "gate"
time = 4
rig = { kind = "crane", at = "gate", off = [0, 1.5, 0], dist = [6, 11], height = [0.5, 4], yaw = [175, 160] }
lens = 28
line = [{ who = "Hero", text = "It still works.", t = 2.2 }]

[[track]]
kind = "actor"
who = "hero"
key = [{ t = 1.2, look = "gate" }]

[[track]]
kind = "event"
shot = "gate"
key = [{ t = 0.6, name = "gate_moves" }]

[[track]]
kind = "camera"
shot = "gate"
key = [{ t = 0.6, shake = 0.3 }]

[[track]]
kind = "light"
who = "lamp"
shot = "gate"
key = [{ t = 0.5, power = 0 }, { t = 0.7, power = 30, ease = "out" }]
```

```lua
-- scripts/start.luau
local parts = require("skald/parts")
on("gate_moves", function() parts.of(world:find("gate"), "door"):open() end)
```

The event also comes when the player skips, so the gate is open in any case. A `story.hook` would not: put into events what the game depends on.

## Checking

```sh
skald check                                          # keys, times, names of shots, sounds
skald eval "go(function() require('skald/story').play('gate') end)"
skald eval "go(function() require('skald/story').play('gate', { from = 2.5 }) end)"
skald film --to 7 -o cache/gate.mp4                  # the first seven seconds of the game as a film
```

`skald edit` opens the [editor](editor.md#cutscenes), its panel *Sequence* shows shots and tracks on a time line and lets one drag them.

## When something is wrong

| Message or what one sees | What to do |
|---|---|
| `[[shot]] no. 1 needs time, from and look, or a flight in key, or a rig` | One of the three ways to say where the camera is |
| `… has a rig, so from and key have no effect` | Take one of the two out |
| `… needs at least two points for its rail` | `points` of the rig |
| `… needs at least two points with pos in key` | A flight needs a beginning and an end |
| `… needs ascending times in key`, `the times in key must ascend` | Order the keys by `t` |
| `… has both lens and fov, use one` | |
| `… has both blend and cut, blend already says there is no cut` | Remove `cut` |
| `there is no shot named 'b' to go to` | `go` and `shot` name a shot by its `name` |
| `needs at least one [[shot]] or [[track]]` | The file is empty |
| `no script registers the event 'x' with story.hook("x", …)` | Register it, or use an event track instead |
| `the scene has no entity 'x'` | Only comes while it runs: the file does not know in which scene it plays |
| No bars, no subtitles in the scene, the skip key does nothing | `story.update(time.real_dt)` in `tick` or `story.draw()` in `draw` is missing |
| Walls stand in front of the target | `clear = true` on the shot, or another `yaw` |
| A figure slides instead of walking | It has to be a character with a walk among its clips. Other things are pushed |
| The scene begins with a jump of the picture | Set `blend_in` |

`skald check` reads every cutscene and reports missing keys, times out of order and unknown sounds. It also reports an `event` on a shot if no script contains `hook("name"` for it. If a script passes a name that is not written out, such as `story.hook(name, f)`, this test is skipped.
