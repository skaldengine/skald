# Sound

Skald has its own sound engine. It works out reverberation, echoes and obstacles from the colliders of the scene, mixes for loudspeakers and headphones, computes wind, fire, water and impacts, and follows the game with its music. A game that uses none of it plays its files and pays for nothing else.

- Put `wind.wav` into `sounds/` and `audio:play("wind")` plays it. That is all a small game needs.
- [`skald sound new`](making-sounds.md) makes the files for you: steps, blows, shots, doors, weather, music.
- [`[sound]` in a scene](#sound-in-a-scene) says what a place sounds like.
- [`sound.toml`](#soundtoml) holds the mixer and the rules for single sounds.
- [`music/<name>.toml`](#music) describes music that changes with the game.
- [`skald sound` and `skald listen`](#hearing-by-looking) turn sound into numbers and pictures.

All levels are in decibels: 0 = as recorded, −6 = half the amplitude, −20 = a tenth. Only `vol` in scripts and scenes is a factor, where 1 = as recorded.

For the voices of other players over the network see [Networking](networking.md), for spoken lines and subtitles [Dialogue](dialogue.md), and for how to make the files [Sounds and music from stock](making-sounds.md).

## From silence to a place

Four steps, each of which can be heard before the next. All of them happen in a game from `skald new` with dev mode running.

1. Two sounds from stock, and one line of script:

```sh
skald --game mygame sound new step --like steps
skald --game mygame sound new door --like door_close
```

```lua
-- scripts/<your scene>.luau
on("step", function(e)
    audio:hit("boot", e.pos, clamp(e.force, 0, 1), { pos = e.pos })
end)
```

Every step of a character now sounds like the ground below it: `steps` has written one sound per surface and the [pairs](#pairwhatsurface-footsteps-and-hits) that choose between them.

2. What the place itself sounds like. This needs no script and no file, `synth:` sounds are computed:

```toml
# scenes/<your scene>.toml, above the first [[object]]
[sound]

[[sound.ambience]]
sound = "synth:wind"
values = [0.25, 1, 0.4, 0.1]
outside = true

[[sound.emitter]]
sound = "synth:brook"
pos = [6, 0, -4]
```

Wind lies around you, and the brook is on the right in front of you. Walk towards it: it gets louder and wider. Turn the camera: it moves to the other ear.

3. The room. One key:

```toml
[sound]
space = true
```

The wind stays outside when you enter a house, steps ring in a hall, and a wall between you and the brook takes its brightness away.

4. The mixer. A file `sound.toml` in the game folder:

```toml
# sound.toml
[master]
loudness = -20
[bus.ambience]
duck = [{ by = "voice", amount = -5 }]
```

The game is levelled to the same loudness everywhere, and wind and brook step back while somebody speaks.

## Files

`sounds/<name>.wav`, `.opus`, `.ogg` (Vorbis or Opus), `.flac` or `.mp3`, in the game folder or in `cache/art`. Any sample rate, mono or stereo. A sound at a place is mixed down to mono, so save such sounds in mono.

- Files with `name_1`, `name_2` and so on are versions of `name`. A new one is drawn each time, never the same twice in a row.
- Up to 6 seconds stay unpacked in memory. Longer files are unpacked while they play, on a thread of their own.
- `skald build` turns WAV and FLAC into Opus, about a tenth of the size. Keep WAV while you work.
- A missing sound is a warning, not an error. `skald check` finds missing ones, and [`skald sound new`](making-sounds.md) fills the gap.

### Computed sounds

The name `synth:<kind>` plays a sound that is computed instead of recorded. It never repeats, needs no file and follows its four values without steps. `values = [power, tone, grain, own]`, where `tone` 1 is normal and the others go from 0 to 1.

| Kind | Power | Grain | Own |
|---|---|---|---|
| `wind` | Strength | Gusts | Howling |
| `cloth` | Speed | Flutter | Weight |
| `slide` | Speed | Roughness | Hardness |
| `fire` | Strength | Crackling | Size |
| `brook` | Strength | Bubbles | Depth |
| `waterfall` | Strength | Spray | Size |
| `rain` | Strength | Single drops | Ground: 0 = soft, 1 = hard |
| `roll` | Speed | Unevenness | Hardness |
| `armour` | Movement | Number of parts | Weight |
| `wood`, `stone`, `metal`, `glass` | Force of the blow | How long it rings | Hardness |
| `engine_<kind>` | Load | Roughness | Open exhaust. `tone` is the speed in thousand revolutions per minute. Kinds are those of [`engine.sound`](cars.md#engine) |
| `tyre` | Sliding | Loose ground: 0 = asphalt, 1 = gravel | Wet ground. `tone` is the speed, 1 = 100 km/h |
| `clap` | – | – | A short full bang to measure rooms with |

`power`, `grain` and `own` in the table are the first, third and fourth number. Without `values` they are `[0.5, 1, 0.5, 0.5]`. `wood`, `stone`, `metal`, `glass` and `clap` ring once, the others go on until they are stopped. A computed sound that several places need gets a name and rules of its own in [`sound.toml`](#sounds):

```toml
# sound.toml
[sound.torch]
files = ["synth:fire"]
values = [0.35, 0.55, 0.45, 0.4]     # small, bright, some crackling
volume = -14
size = 0.25
range = 14
```

From then on `torch` works wherever the name of a sound is expected.

## `[sound]` in a scene

```toml
[sound]
space = true

[[sound.ambience]]
sound = "wind_far"
outside = true
[[sound.ambience.detail]]
sound = "bird"
every = [5, 14]
distance = [12, 40]
height = [3, 12]

[[sound.emitter]]
sound = "synth:brook"
path = [[-20, 0, 4], [0, -0.4, 6], [18, -1, 2]]

[[sound.portal]]
name = "tavern"
pos = [6.4, 1.1, 8]
size = [1.1, 2.1]
yaw = 90
open = 0
```

| Key | Default | Meaning |
|---|---|---|
| `space` | false | Compute reverberation, echoes and obstacles from the colliders |
| `reverb`, `echo` | 1 | Strength of the reverberation and of single echoes, 1 = as computed |
| `ground` | `"earth"` | [Surface](#surfaces) of the terrain. On a [landscape](land.md#ground) the `surface` of the road or the `name` and `set` of the ground at that place come first, if they belong to a surface |
| `walls` | `"stone"` | Surface of things whose material belongs to none |
| `rays` | 12 | Paths followed per frame. More makes a room settle faster. |
| `bodies` | false | [Loose bodies](physics.md#loose-bodies) hit, roll and slide audibly |

### What `space` does

In every frame a few rays start at the ear and bounce through the colliders. From their paths the engine learns how large the room is, how much its surfaces swallow in low, middle and high frequencies, and how much of it is open sky. That gives the length and strength of the reverberation, separately for three bands. Walking from a meadow through a tunnel into a cave changes it smoothly.

- **Echoes** come from the nearest large surfaces, with the delay of the real way there and back. A cliff 34 m away answers after 0.2 s.
- **Obstacles** muffle what is behind them. Thin wood lets more through than rock. If there is a way around a corner, the sound comes from the corner.
- **Distance** makes sounds quieter, takes away their high frequencies and delays them: thunder arrives later. Moving sources change their pitch.
- **Under water** everything is muffled by the snapshot `water`.

Only colliders count, so a house without a collider is not there for the ear. Without `space`, sounds in a place share a small general reverberation.

Rays go up to 140 m and bounce up to ten times, so a valley answers and a wall behind the next hill does not. At most 12 sounds have echoes of their own at a time, up to six each. `reverb = 0.6` or `echo = 0` in the scene tones down what the geometry gives, without changing the geometry.

### `[[sound.emitter]]`: things that sound

| Key | Default | Meaning |
|---|---|---|
| `sound` | required | |
| `name` | `""` | |
| `pos` | `[0, 0, 0]` | |
| `on` | `""` | At every entity with this name, model or tag. `pos` is then the offset from it. |
| `path` | `[]` | A line such as a river, its points relative to `pos`. The nearest part is loudest, and beside a long river the sound is wide. |
| `box` | – | Edges of a box around `pos`, for a waterfall or the crown of a forest |
| `yaw` | 0 | Turn of the box |
| `vol`, `pitch` | 1 | |
| `range`, `size` | from the [sound](#sounds) | |
| `values` | from the sound | For [computed sounds](#computed-sounds) |
| `every` | – | `[shortest, longest]` pause in seconds: single sounds instead of a loop |
| `when` | `{}` | Only while these [values](#values-of-the-game) lie in these limits: `{ hour = [20, 6] }`, after eight in the evening and before six. The script [sets](#values-of-the-game) `hour` |
| `fade` | 1 | Seconds to appear and disappear |

Emitters out of earshot cost nothing. A scene can have thousands of them.

`path` and `on` exclude each other, and a path needs two points. Three uses in one scene:

```toml
[[sound.emitter]]            # one line, and every torch of the scene crackles
sound = "torch"
on = "torch"                 # name, model or tag
pos = [0, 0.4, 0]            # at the flame, not at the wall

[[sound.emitter]]            # mugs on a table, now and then, somewhere on its top
sound = "mug"
pos = [9.7, 1.0, 6.8]
box = [2.0, 0.2, 0.8]
every = [0.9, 4.5]

[[sound.emitter]]            # crickets from eight in the evening
sound = "crickets"
pos = [0, 0, 12]
size = 6
when = { hour = [20, 5] }
fade = 8
```

`when` may hold several values, and then all of them have to fit. A value nobody has set counts as 0. `[20, 5]`, with the larger number first, means above 20 or below 5.

### `[[sound.ambience]]`: what a place sounds like

| Key | Default | Meaning |
|---|---|---|
| `sound` | `""` | A loop around the listener |
| `vol`, `values`, `when`, `fade` | 1, –, `{}`, 2 | As for emitters |
| `pos`, `size` | everywhere | Centre and edges of the area |
| `edge` | 5 | It fades over this many metres beyond the edge |
| `outside` | false | Comes from outdoors. Under a roof it is heard only through openings and from their direction. |

Each `[[sound.ambience.detail]]` is something that is heard now and then somewhere around the listener:

| Key | Default | Meaning |
|---|---|---|
| `sound` | required | |
| `every` | `[5, 15]` | Pause in seconds |
| `distance`, `height` | `[8, 25]`, `[0, 5]` | Where, measured from the listener |
| `vol`, `pitch` | `[0.6, 1]`, `[0.95, 1.05]` | Random within these limits |
| `size`, `range`, `when` | 3, –, `{}` | As for emitters |

### `[[sound.portal]]`: doors and windows

Something that opens and closes. The script tells how far: `audio:portal("tavern", 0.5)`. The collider of the door leaf does not block the sound, `loss` alone says what a shut door lets through. A shut one dampens everything that goes through it: the straight way, ways around corners and echoes.

| Key | Default | Meaning |
|---|---|---|
| `name` | `""` | For the script |
| `pos` | `[0, 0, 0]` | Middle of the opening |
| `size` | `[1, 2]` | Width and height |
| `yaw` | 0 | 0 = the opening faces along z |
| `open` | 1 | 0 = shut, 1 = open |
| `loss` | `[-14, -24, -36]` | What a shut door takes away in low, middle and high frequencies, in dB |

An opening that never closes needs no portal.

A door that swings, sounds and lets the tavern out:

```lua
-- scripts/<your scene>.luau
local DOOR = v3(6.4, 1.1, 8)
local leaf = world:find("door")
local shut = leaf.yaw
local open, goal = 0, 0

function tick(dt)
    if input:pressed("use") and dist(cam.pos, DOOR) < 4 then
        goal = 1 - goal
        audio:play("door", { pos = DOOR })
    end
    if open ~= goal then
        open += clamp(goal - open, -dt / 0.9, dt / 0.9)
        audio:portal("tavern", smooth(open))
        leaf.yaw = shut - 105 * smooth(open)
    end
end
```

Windows are portals too: `open = 0` with a `loss` of `[-24, -30, -36]` is glass in a frame, much quieter than a shut door.

## `sound.toml`

The file lies in the game folder. Without it everything has the defaults below. A large game can spread it over files in the folder `sound/`, for example `sound/cave.toml`. They count as one.

### `[master]`

| Key | Default | Meaning |
|---|---|---|
| `loudness` | – | Target in LUFS. The game is levelled slowly towards it. −20 to −24 suits games, −16 films for the web. |
| `peak` | −1 | Nothing gets louder than this, in dB |
| `voices` | 56 | So many sounds are computed at once. The quieter ones run on silently and return when there is room. |
| `fine` | 24 | So many of them with the full treatment |
| `output` | by device | `"stereo"`, `"headphones"`, `"5.1"`, `"7.1"` |
| `quality` | 64 | Kilobits per second and channel in the finished game |

`headphones` filters every sound the way a human head does, so that above, below and behind can be told apart. It sounds wrong on loudspeakers. The filters come from the [SADIE II database](https://www.york.ac.uk/sadie-project/database.html) of the University of York (Apache License 2.0).

### `[bus.<name>]`: the mixer

Every sound runs through a bus, and buses run into others, at the end into `master`. These always exist: `master`, `space` (reverberation), `effects`, `ambience`, `voice`, `music`, `interface`. More come from the file.

```toml
[bus.music]
volume = -4
duck = [{ by = "voice", amount = -9 }]

[bus.swords]
parent = "effects"
eq = [{ kind = "highpass", hz = 90 }, { kind = "peak", hz = 3200, db = 2, q = 1 }]
compress = { over = -16, ratio = 3 }
```

| Key | Default | Meaning |
|---|---|---|
| `volume` | 0 | |
| `parent` | `"master"` | |
| `eq` | `[]` | Filters, `kind` is `lowpass`, `highpass`, `bandpass`, `low` (shelf), `high` (shelf) or `peak`. With `hz`, `db` (0), `q` (0.707). |
| `compress` | – | `over` (−18), `ratio` (3), `knee` (6), `attack` (0.008), `release` (0.18), `makeup` (0) |
| `duck` | `[]` | Quieter while another bus plays: `by`, `amount` (−8), `over` (−45), `attack` (0.12), `release` (0.7) |

### `[snapshot.<name>]`: positions of the mixer

```toml
[snapshot.battle]
fade = 0.8
bus = { ambience = { volume = -8 }, music = { volume = 2 } }
[snapshot.dying]
bus = { effects = { volume = -10, cutoff = 600 }, music = { cutoff = 900 } }
```

`fade` (0.5) is the time it takes in seconds. For each bus, `volume` (0) is added to its own, and `cutoff` (20000) is a low-pass in Hz.

`audio:snapshot("battle", 1)` moves there, `0` moves back. Several add up. `slow` (slow motion) and `water` (camera under water) are built in and switch by themselves. Define them again to change them.

### Surfaces

A surface says how much sound it swallows, what gets through it and what it sounds like when hit. Built in are `stone`, `brick`, `plaster`, `wood`, `metal`, `glass`, `grass`, `earth`, `gravel`, `snow`, `water`, `cloth`, `leaves` and `flesh`. The engine finds them by the names of materials: `wood_dark` is wood. Name your own:

```toml
[surface.stone]
names = ["cliff_*", "temple_floor"]
[surface.straw]
names = ["thatch"]
absorb = [0.2, 0.5, 0.7]
density = 90
```

| Key | Meaning |
|---|---|
| `names` | Materials, models or tags. `*` at the start or end stands for anything. Several files may add names to the same surface. A new surface without `names` stands for everything that begins with its own name. |
| `absorb` | Share it swallows in low, middle and high frequencies, 0–1 |
| `density` | kg/m³. Heavy things let less through. |
| `strike` | `wood`, `stone`, `metal` or `glass`: what a hit sounds like without a recording |

What the engine recognises without a word from you, by the beginning of the name of a material or model. English and German names both count:

| Surface | Names that begin with | Swallows low, middle, high | kg/m³ | Hit |
|---|---|---|---|---|
| `stone` | `stone`, `rock`, `cliff`, `cave`, `wall` | 0.05, 0.07, 0.11 | 2500 | stone |
| `brick` | `brick`, `marble`, `tile`, `concrete` | 0.03, 0.05, 0.07 | 1900 | stone |
| `plaster` | `plaster` | 0.12, 0.06, 0.05 | 1100 | stone |
| `wood` | `wood`, `plank`, `bark`, `trunk` | 0.16, 0.10, 0.09 | 620 | wood |
| `metal` | `metal`, `iron`, `steel`, `gold` | 0.04, 0.05, 0.07 | 7800 | metal |
| `glass` | `glass`, `ice` | 0.20, 0.06, 0.03 | 2500 | glass |
| `grass` | `grass`, `moss`, `meadow` | 0.15, 0.45, 0.70 | 1300 | – |
| `earth` | `earth`, `dirt`, `mud`, `soil`, `ground` | 0.15, 0.35, 0.55 | 1500 | – |
| `gravel` | `gravel`, `sand` | 0.25, 0.60, 0.70 | 1700 | stone |
| `snow` | `snow` | 0.45, 0.85, 0.95 | 300 | – |
| `water` | `water` | 0.01, 0.015, 0.03 | 1000 | – |
| `cloth` | `cloth`, `leather`, `carpet` | 0.10, 0.45, 0.65 | 400 | – |
| `leaves` | `leaves`, `leaf`, `foliage` | 0.08, 0.30, 0.60 | 30 | – |
| `flesh` | `flesh`, `skin` | 0.20, 0.45, 0.50 | 1050 | – |

Your own `names` go before these. A surface of your own that leaves something out has `absorb = [0.1, 0.2, 0.3]`, `density = 1500` and no `strike`. Note what is not in the list: `timber` and `planks_old` are different things, the first is no wood for the ear until you say so. `print(audio:surface(e))` tells how a thing is understood.

### Sounds

`[sound.<name>]` sets rules for the sound of that name. All keys are optional.

| Key | Default | Meaning |
|---|---|---|
| `files` | the file of the same name | Files that take turns. A computed sound stands alone: if the first entry is `synth:…`, only that one plays, and later ones of this kind are left out |
| `volume`, `vary` | 0, 0 | Level, and by how many dB it varies at random |
| `pitch`, `vary_pitch` | 1, 0 | 0.05 = 5 % |
| `bus` | by use | `music` for music, `ambience` for loops of a scene, otherwise `effects` |
| `size` | – | Size of the source in metres. Up to this distance it stays equally loud, after that every doubling takes 6 dB, and what happens far away is heard late. A cup 0.3, a dragon 6. Without it, the sound simply gets quieter up to `range`. |
| `range` | 60 × `size` | Nothing is heard beyond this distance. The default stays between 20 and 600 m. Without `size` it is 30 m, for loops 20 m. |
| `priority` | 50 | 0–100. Who stays when there are too many. |
| `max` | 12 | So many of them at once |
| `every` | 0 | Seconds that have to pass between two |
| `doppler`, `space` | 1, 1 | How much pitch changes with speed, how much echo and reverberation it gets |
| `values` | `[0.5, 1, 0.5, 0.5]` | For computed sounds |
| `by` | `[]` | Follows [values of the game](#values-of-the-game) |

### Values of the game

`audio:set("gust", 0.7)` sets a value. Sounds follow it, and `when` in a scene asks for it:

```toml
[sound.wind_far]
files = ["synth:wind"]
by = [{ value = "gust", to = "power", range = [0.2, 0.8] }, { value = "gust", to = "volume", range = [-6, 0] }]
```

The engine keeps three values up to date by itself: `wind` (`env.wind` of the scene), `open` (how much sky the ear has around it, 0–1, always 1 without `space`) and `depth` (metres that the camera is under water). All others are yours, `hour` too: `audio:set("hour", 21.5)`. On a [split screen](building-blocks.md#skaldplayers) every player has an `open` and a `depth` of their own. A sound at a place follows those of the player closest to it, one that is heard everywhere the larger ones.

`from` (`[0, 1]`) is the span of the value, `range` what becomes of it. `to` is `volume` (dB), `pitch`, `power`, `tone`, `grain` or `own`.

### `[[pair."what/surface"]]`: footsteps and hits

`audio:hit("boot", e.pos, 0.6)` finds out which surface lies there and plays every layer of the pair. `*` stands for anything. The first of these that exists counts: `boot/stone`, `stone/boot`, `boot/*`, `*/stone`, `*/*`. Without one, surfaces with a `strike` get a computed blow.

```toml
[[pair."boot/stone"]]
sound = "step_stone"
[[pair."boot/stone"]]
sound = "step_grit"
volume = -10
[[pair."sword/metal"]]
sound = "clang_hard"
force = [0.6, 1]            # only for strong blows
```

| Key | Default | Meaning |
|---|---|---|
| `sound` | required | |
| `volume` | 0 | In dB, on top of the one the force gives |
| `pitch` | 1 | |
| `force` | `[0, 1]` | Only for blows between these |

Loose bodies use the same pairs with the name of their own surface: `wood/stone`.

How loud a layer gets is `vol` × `volume` × a share that rises with the force from a quarter to the whole. So one recording serves for a careful step and for a stamp, and `force` is only for blows that should sound different, not louder.

`bodies = true` in `[sound]` does the calling for loose things: a jolt of more than 0.7 m/s within 45 m of the ear is a hit, heavier things sound deeper, and what lies and moves rolls or slides, computed, as long as it moves.

### A mixer for a fighting game

What a finished `sound.toml` can look like. Every rule in it answers one complaint of somebody who played:

```toml
# sound.toml
[master]
loudness = -20                       # the boss was twice as loud as the village

[bus.music]
volume = -4
duck = [{ by = "voice", amount = -9 }]
[bus.ambience]
duck = [{ by = "voice", amount = -5 }]
[bus.swords]                         # blades hurt at high volume
parent = "effects"
eq = [{ kind = "peak", hz = 3200, db = -3, q = 1 }]
compress = { over = -16, ratio = 3 }

[snapshot.hurt]                      # nobody noticed that they were about to die
fade = 0.6
bus = { effects = { volume = -6, cutoff = 900 }, ambience = { volume = -12, cutoff = 600 } }

[sound.clash]
bus = "swords"
vary = 1.5
vary_pitch = 0.05
max = 4                              # ten blades at once were a wall of noise
every = 0.03
[sound.roar]
size = 6                             # a dragon is large: loud from afar, late from very far
priority = 90                        # and never left out
```

```lua
-- scripts/<your scene>.luau, in tick
audio:snapshot("hurt", if health.of(hero).k < 0.25 then 1 else 0)
```

`health` comes from [`skald/health`](building-blocks.md#health), whose `k` goes from 0 to 1.

The weight may lie in between, `audio:snapshot("hurt", 0.4)` is there by four tenths. Setting it in every frame costs nothing.

## Volumes of the player

The [settings](settings.md) contain a volume each for everything, music, effects, ambience, voices and the interface, and the output device. They are applied to the buses of the same names. Without `bus`, the kind of the sound decides: keys that begin with `music:` belong to `music`, names or keys that begin with `voice_` or `voice:` and everything from `e:say` and `audio:voice` to `voice`, `ui_` or `ui:` to `interface`. All other loops belong to `ambience`, all other sounds to `effects`. A bus of your own should name one of these as its `parent`, so that the player can turn it down.

Without an output device the game goes on in silence, and it is heard as soon as there is one. The same holds when a device is unplugged: the sound moves to the next one, or waits for it. `skald sound` shows `device: null` meanwhile.

## Music

`music/<name>.toml` describes a piece. All tracks of a part run in step. Which of them are heard depends on the intensity, and parts change in time. Save the file while the piece is playing, and it goes over to the new version in the same part.

```toml
bpm = 72
beats = 4
start = "calm"

[part.calm]
bars = 8
[[part.calm.track]]
sound = "strings"
[[part.calm.track]]
sound = "drums"
rise = [0.6, 0.8]           # comes in between these intensities
fall = [0.95, 1.0]          # and leaves between these

[part.battle]
bars = 4
[[part.battle.track]]
sound = "battle"

[sting.victory]
sound = "brass"
at = "beat"
```

| Key | Default | Meaning |
|---|---|---|
| `bpm`, `beats` | required, 4 | Tempo and beats per bar |
| `volume` | 0 | |
| `start` | required | First part |
| `part.<name>.bars` | required | Length. The files should be exactly as long, a longer one rings out over the next part. A computed track fades out. |
| `part.<name>.next` | itself | What follows |
| `track` | | `sound`, `volume`, `rise`, `fall` |
| `sting.<name>` | | `sound`, `volume`, `at` |

`at` is `now`, `beat`, `bar` or `end` (of the part), `bar` if left out.

`rise = [0.6, 0.8]` means: silent below an intensity of 0.6, full from 0.8, and in between in between. `fall` is the same downwards. Without `rise` a track is always there, without `fall` it never leaves. A part without `next` repeats until the script asks for another one. A track may be computed too, `sound = "synth:wind"`, and runs with the usual four values.

The script only says what happens, never which file plays:

```lua
-- scripts/<your scene>.luau. The piece above is music/journey.toml
require("skald/health")
local hero = world:find("hero")
local fighting = false
function start()
    music:play("journey", { fade = 3 })
end
function tick(dt)
    local near = world:near(hero.pos, 12, "enemy")[1]
    if (near ~= nil) ~= fighting then
        fighting = near ~= nil
        music:part(if fighting then "battle" else "calm", { at = "bar", fade = 1 })
    end
    music:intensity(if near then 1 - dist(near.pos, hero.pos) / 12 else 0.2)
end
on("died", function(e)                  -- from skald/health
    if e.who ~= hero then music:sting("victory") end
end)
```

`music:play` with the name of the piece that is already playing does nothing, so it does not hurt to call it again. For a single track without parts there is `play_music("theme", 0.7, 2.5)`: name, volume and seconds of the cross-fade, `play_music(nil)` fades out. Both ways exist side by side, use one of them.

## Scripts

| Call | Effect |
|---|---|
| `audio:play(name, options)` | Play once |
| `audio:loop(key, name, vol, fade, options)` | Start or adjust a loop. `vol = 0` ends it. `fade` in seconds (1). After a [scene change](scripting.md#scene-changes) and after loading it fades out unless the new scene names it too |
| `audio:hit(what, on, force, options)` | Something meets a surface. `on` is an entity, a position or the name of a surface, `force` 0–1 (0.5). |
| `audio:voice(key, pos, vol)` | Recording of a line from [`voice/`](dialogue.md), at a position or without one. The one before breaks off. Returns its length in seconds, nil if there is none. |
| `audio:voice_stop()` | |
| `audio:surface(on)` | Name of the surface of an entity or at a position |
| `audio:set(name, value)` | Set a [value](#values-of-the-game) |
| `audio:snapshot(name, weight, fade)` | Move the mixer |
| `audio:portal(name, open)` | Open or close a [portal](#soundportal-doors-and-windows), 0–1 |
| `audio:space()` | The room at the ear: `decay` (three bands, seconds), `size` (m, radius of a ball with the volume in view), `open` (0–1), `level`, `path` (m, mean way between two walls), `walls` (distances). nil without `space`. |
| `audio:path(pos, size)` | How a sound from `pos` would arrive: `hidden` (0–1), `direct` (three bands), `around`, `way`, `dir` of the way round the corner |
| `audio:heard(pos)` | The single sounds of this picture, see [Sounds to see](#sounds-to-see) |
| `audio:stop_all(fade)` | End all loops and the music in `fade` (1) seconds |
| `music:play(name, { fade, part })` | Start a piece, the last one fades out in `fade` (1) seconds |
| `music:intensity(x)` | 0–1 |
| `music:part(name, { at, fade })` | Change to a part, `at` (`"bar"`), over `fade` (0.4) seconds |
| `music:sting(name)` | Play a motif in time |
| `music:stop(fade)` | Fade out in `fade` (2) seconds |
| `audio:measure(seconds)` | What the last seconds (1) sounded like, see [Tests](#tests). nil without a recording |
| `play_music(name, vol, fade)` | One looping track, 0.7 and 2.5 seconds. `nil` as the name fades out |

Options for `play`, `loop` and `hit`: `pos`, `on` (an entity to stick to, `pos` is then the offset), `path`, `vol`, `pitch`, `range`, `size`, `least`, `outside`, `bus`, `priority`, `values`, `delay`. `least = 0.3` keeps a distant sound at least that loud. A loop with `outside = true` is all around in the open and comes through the openings indoors. A sound without `pos`, `on` and `path` is not placed in space.

| Option | Type | Meaning |
|---|---|---|
| `pos` | vector | Where, or with `on` how far from its origin |
| `on` | entity | The sound moves along. If the thing disappears, a loop dies away where it was |
| `path` | list of vectors | A line, at least two points |
| `vol`, `pitch` | number, 1 | Multiply what the sound has in `sound.toml` |
| `size`, `range` | metres | Replace those of `sound.toml` |
| `least` | 0–1, 0 | Distance does not make it quieter than this |
| `outside` | boolean, false | Loops only |
| `bus`, `priority`, `values` | | Replace those of `sound.toml` |
| `delay` | seconds, 0 | Begins later, for example with the frame of an animation that lands |

A loop is told apart by its key, not by its name. Call `audio:loop` in every frame if you like: position, volume, `pitch`, `values` and `range` follow at once, the others count when it begins. Another name under the same key fades over to the other sound. So a car is one line in `tick`:

```lua
audio:loop("cart", "synth:roll", clamp(speed / 4, 0, 1), 0.2, { on = cart, values = { clamp(speed / 6, 0, 1), 0.8, 0.6, 0.4 } })
```

```lua
on("step", function(e)
    audio:hit("boot", e.pos, clamp(e.force, 0, 1), { pos = e.pos })
end)
```

### Sounds to see

`require("skald/earshot")` draws signs around the middle of the picture for people who do not hear: where a sound comes from, and whether it was a step, a shot, a blast or something else. The louder it arrives, the clearer the sign. A small angle beside it says that the sound was well above or below. The player switches it on with `access.sounds`, which appears in the menu if the game lists it under `use` in its [`settings.toml`](settings.md#a-games-own-options-settingstoml). Without that it costs nothing. [Matches](matches.md) load the module by themselves.

```lua
local earshot = require("skald/earshot")
earshot.own = hero                         -- nobody needs signs for the own steps. Also function(view) → entity
earshot.names.creak = "step"               -- "step", "shot", "blast", "other", or "" for never
```

A name that is not in `names` is sorted by what it contains: `step`, `foot` and `boot` are steps, `shot`, `gun` and `rifle` shots. `earshot.kinds` has these words, `radius`, `secs`, `most` and `faint` the rest, `earshot.draw.step = function(x, y, out, size, color)` draws another sign, and `earshot.weigh = function(sound, view)` returns how clear it should be, 0 to 1. Loops and sounds without a place have no sign. Signs show only what this computer plays anyway, so in a match over the network nobody learns more from them than others hear.

`audio:heard(pos)` is what lies underneath: the single sounds of this picture so far, as they arrive at `pos` or at the camera, `{ { name, pos, loud, hidden, on }, … }`. `hidden` = something is in between. It works without loudspeakers too, in `skald test` for example.

## Hearing by looking

Agents and test computers have no ears. These commands draw the waves and the frequencies over time and measure loudness, peak, brightness and decay.

```sh
skald sound                         # what is playing: buses, voices, room, music
skald sound --seconds 4             # run on, record cache/dev/sound.wav and .png (headless)
skald listen --scene cave --seconds 10 -o cache/cave.wav
skald listen --bot walk --seconds 60 --output headphones
skald listen sword_hit              # look at one file
```

| Number | Meaning |
|---|---|
| `loudness`, `loudest` | LUFS of the whole and of its loudest 0.4 s |
| `peak`, `rms` | Highest and mean level in dB |
| `centre` | Centre of the frequencies in Hz: muffled sounds have a low one |
| `silence`, `clipped` | Share of silence, and the number of samples at the limit |
| `decays` | Time to fall by 60 dB in low, middle and high frequencies, if something died away |

`skald sound` in a running dev mode with a window answers with everything the mixer knows. Shortened, with numbers from an invented cave:

```json
{
  "output": "stereo", "device": "Speakers",
  "loudness": { "momentary": -23.1, "short": -22.4, "integrated": -21.8, "peak": -6.2, "limited": 0 },
  "voices": { "heard": 9, "all": 14, "halls": 1 },
  "emitters": { "all": 31, "near": 6 },
  "files": { "all": 84, "loaded": 12, "mb": 9.4 },
  "buses": { "ambience": { "level": -27.5, "peak": -19.2, "compressed": 0, "ducked": -5 } },
  "snapshots": {}, "values": { "depth": 0, "open": 0.12, "wind": 0.4 },
  "space": { "decay": [2.9, 2.1, 1.1], "size": 9.4, "open": 0.12, "walls": [4.1, 6.8] },
  "music": { "piece": "journey", "part": "calm", "bar": 3, "beat": 2, "intensity": 0.2 },
  "sounds": [
    { "sound": "torch", "bus": "ambience", "db": -24.6, "heard": true, "distance": 3.1, "echoes_ms": [28.4] },
    { "sound": "fall", "bus": "ambience", "db": -31.0, "heard": true, "distance": 22.7, "hidden": 0.8, "around": 26.3 }
  ]
}
```

| Look at | To find out |
|---|---|
| `sounds` | Whether a sound runs at all, how far away it is and how much stands in front of it. `heard: false` runs on silently: too quiet or no room |
| `ducked`, `compressed` | Which bus steps back, and by how much |
| `loudness.limited` | Above 0 for long: the mix is too loud and `peak` is holding it down |
| `space.open` | 1 in the open, near 0 in a closed room. A house with 0.6 has a hole in its colliders |
| `missed` | How often a file that is unpacked while it plays came too late |

`skald listen` takes the name of a file, or a scene, or a bot:

| Option | Default | Meaning |
|---|---|---|
| file | – | A path, or the name of a sound in `sounds/` |
| `--scene`, `--bot` | start scene | What to run. A bot brings its own scene |
| `--seconds` | 10 | Up to 3600 |
| `--from` | 0 | First second to keep: skips the fading in |
| `--eval` | – | Luau before the first frame, may be repeated: `--eval "audio:loop('t', 'synth:fire', 1)"` |
| `--output` | `stereo` | `stereo`, `headphones`, `5.1`, `7.1` |
| `-o` | `cache/listen.wav` | The picture gets the same name with `.png` |
| `--width` | 1400 | Of the picture, in pixels |

It needs neither a graphics card nor dev mode. `cost` in its answer says what sound takes: `mixer_percent` of one core for the mixer, `frame_ms` per frame for preparing. `skald sound --seconds` takes 0.1 to 120 seconds, needs `skald dev --headless`, and `--reset` begins the measurement of loudness anew.

`skald listen` computes the same samples each time. Films recorded with [`skald film`](cli.md#skald-film---to-secs) get the same mix.

### Tests

A bot whose first lines contain `-- sound: true` can hear. `audio:measure(seconds)` returns the numbers above for the last seconds:

```lua
-- scene: cave
-- sound: true
go(function()
    audio:play("synth:clap", { pos = cam.pos })
    wait(3)
    local m = audio:measure(3)
    if m.decays[2] < 1.2 then fail("the cave does not echo") end
    pass()
end)
return function() return {} end
```

`audio:measure` is nil without the line `-- sound: true`. Two more checks that pay off: `m.clipped == 0` at the loudest moment of the game, and `m.loudness` of two scenes, which should not lie more than a few LUFS apart.

## When something is wrong

| What you hear or read | Why | What to do |
|---|---|---|
| `Sound 'x' is missing (sounds/x.wav in the game or in cache/art)` | No file of that name | `skald sound new x --like …`, or correct the name |
| `[[sound.emitter]] …: sound 'x' is neither in sounds/ nor in cache/art/sounds` | The same, found by `skald check`. It is silent about this while a game has no sounds at all | |
| `There is no sound 'synth:x'. Available after synth: are …` | A typing error in the name of a computed sound | One of the list |
| `Sound 'x' stays silent, because its file cannot be read` | Damaged, or another format than its ending says | Save it again |
| `Sound 'x' is left out: its volume, place or another value is not a number` | A division by zero in the script | Check `vol` and `pos` |
| `there is no bus 'x'. Available: …` | `bus` or `parent` names one that is not in the file | Add `[bus.x]` |
| `[bus.x]: the parents form a circle` | Two buses run into each other | One of them into `master` |
| `there is no [snapshot.x] in sound.toml` | | |
| `there is no [[sound.portal]] called 'x'` | The scene has no portal with this `name` | |
| `[[pair."boot/x"]]: neither 'boot' nor 'x' is a surface. Available: …` | One side of a pair has to be a surface | `[surface.x]` |
| `[surface.stone] has the same value in two files. Only `names` may come from several` | Two files in `sound/` set the same key | Delete one |
| `[sound.x] is already defined in another file` | `skald sound new` wrote `sound/x.toml`, and `sound.toml` has the same table | Keep one of them |
| `music/x.toml is missing. Available: …` | | |
| `no music is playing, start it with music:play` | `music:part` or `music:sting` before `music:play` | |
| `There is no sound without a window. Record some with: skald sound --seconds 3` | Dev mode runs with `--headless` | As it says, or `skald listen` |
| Nothing at all | No device: `device` is `null` in `skald sound`. Or a volume of the player is 0 | `skald settings`, see [Volumes](#volumes-of-the-player) |
| A sound plays everywhere at the same volume | No `pos`, `on` or `path` | `{ pos = e.pos }` |
| It is gone at 30 m | The default `range` without `size` | `size` in `sound.toml`: then 60 times as far |
| Steps ring on a meadow | The ground has a name that belongs to no surface, so `walls` counts | `names` in `[surface.grass]` |
| Everything sounds like a bathroom | Walls count as stone because their names say nothing, or the file has reverberation in it already | `names`, and sounds without `--room` |
| The house keeps nothing out | It has no collider, or a hole | `space.open` in `skald sound` |
| Some sounds are missing in a crowd | `max` of the sound or `voices` is reached | `priority` for what must be heard |
| A loop does not change its `size` or `bus` | They count when it begins | Another key |
| Music starts, but a track is silent | `rise` has not been reached, or its file is missing | `music.intensity` in `skald sound` |
| The part changes late | `at = "bar"` waits for the bar | `at = "beat"` or `"now"` |

## Cost and limits

- Sound is mixed on a thread of its own, and only what is loud enough to be heard is computed. `voices` (56) is the limit you set, 160 the one of the engine. `fine` (24) of them get obstacles, echoes and the filters of the head in full.
- Emitters out of earshot are looked at five times a second and cost nothing else.
- `rays` is the only number that makes `space` cheaper or dearer. 6 are enough where rooms are simple.
- Files of up to 6 seconds stay in memory unpacked, `files.mb` in `skald sound` is the sum.
- The ear hears colliders, not models. Curtains, furniture without collider and leaves are not there.
- Obstacles know straight ways and ways around one corner, or through portals. Sound does not find its way through three rooms.
- The game never waits for sound and never decides by it, except for `audio:heard`, `audio:measure` and `audio:space`, which scripts ask for.

## See also

- [Sounds and music from stock](making-sounds.md): the files, without a download
- [Your first place](first-place.md) builds a small place with wind, water and a loop for the night
- [Weather](weather.md) sets sounds for rain and thunder
- [Physics: sounds and dust](physics.md#sounds-and-dust)
- [Settings](settings.md) for the volumes of the player
