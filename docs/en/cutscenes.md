# Cutscenes

A cutscene is a list of shots in `cutscenes/<name>.toml`. A script plays it and waits for the end:

```lua
local story = require("skald/story")
go(function()
    story.play("intro")
    hero.frozen = false
end)
```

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
| `rail` | Through `points = [[x, y, z], …]` at constant speed |

## Tracks

A track is a time line beside the camera: keys with a time `t`, counted from the start of the scene or, with `shot = "name"`, of that shot. Numbers run softly between keys (`ease = "linear"` evenly), everything else happens at its time.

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
| `actor` (`who`) | `pos` (characters walk there), `yaw`, `clip`, `base`, `look`, `mood`, `strength`, `fade`, `hold`, `speed`, `visible` |
| `light` (`who`) | `power`, `glow` |
| `env` | Any [environment value](scene-format.md#env-light-weather-look) |
| `time` | `scale`: slow motion |
| `fade` | `value`: 0 = black |
| `sound`, `music` | `name`, `vol`, `at` or `fade` |
| `fx` | `name`, `at` or `pos`, `offset`, `count`, `up`, `spread`, `size` |
| `line` | `who`, `text`, `secs`, `voice`, `id` |
| `event` | `name` for `on(name, f)` |

If the player skips, tracks still put everything where it belongs at the end: last values, positions, basic poses, visibility and events.

`story.play("guard", { background = true })` plays only the tracks, without camera and bars, while the game goes on. Lines and recordings: [Texts](texts.md), [Voices](dialogue.md#voices).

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
| `pos`, `look` | Points `[x, y, z]`. Names are not possible here. |
| `fov`, `roll`, `aperture` | |
| `focus` | Distance in metres. Without it the look target is in focus. |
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
| `sound` | `name`; `t`, `vol`, `pitch` |
| `face` | `who`; `t`, `express` (`""` = none), `strength` (1), `fade` (0.4), `set` (shapes and skin values), `say` (recording from `speech/`), `text`. See [Faces](faces.md) |
| `anim` | `who`; `clip`, `look` (entity), `fade` (0.3), `hold`, `speed` |

```toml
anim = [{ who = "boss", clip = "erwachen", fade = 0.2 }]
sound = [{ name = "eis_bricht", t = 0.4 }]
```

`skald check` reads every cutscene and reports missing keys, times out of order and unknown sounds. It also reports an `event` on a shot if no script contains `hook("name"` for it. If a script passes a name that is not written out, such as `story.hook(name, f)`, this test is skipped.
