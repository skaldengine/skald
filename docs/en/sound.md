# Sound

Skald has its own sound engine. It works out reverberation, echoes and obstacles from the colliders of the scene, mixes for loudspeakers and headphones, computes wind, fire, water and impacts, and follows the game with its music. A game that uses none of it plays its files and pays for nothing else.

- Put `wind.wav` into `sounds/` and `audio:play("wind")` plays it. That is all a small game needs.
- [`skald sound new`](making-sounds.md) makes the files for you: steps, blows, shots, doors, weather, music.
- [`[sound]` in a scene](#sound-in-a-scene) says what a place sounds like.
- [`sound.toml`](#soundtoml) holds the mixer and the rules for single sounds.
- [`music/<name>.toml`](#music) describes music that changes with the game.
- [`skald sound` and `skald listen`](#hearing-by-looking) turn sound into numbers and pictures.

All levels are in decibels: 0 = as recorded, −6 = half the amplitude, −20 = a tenth. Only `vol` in scripts and scenes is a factor, where 1 = as recorded.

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

Something that opens and closes. The script tells how far: `audio:portal("tavern", 0.5)`. The collider of the door leaf itself does not matter to the ear.

| Key | Default | Meaning |
|---|---|---|
| `name` | `""` | For the script |
| `pos` | `[0, 0, 0]` | Middle of the opening |
| `size` | `[1, 2]` | Width and height |
| `yaw` | 0 | 0 = the opening faces along z |
| `open` | 1 | 0 = shut, 1 = open |
| `loss` | `[-14, -24, -36]` | What a shut door takes away in low, middle and high frequencies, in dB |

An opening that never closes needs no portal.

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

Options for `play`, `loop` and `hit`: `pos`, `on` (an entity to stick to, `pos` is then the offset), `path`, `vol`, `pitch`, `range`, `size`, `least`, `outside`, `bus`, `priority`, `values`, `delay`. `least = 0.3` keeps a distant sound at least that loud. A loop with `outside = true` is all around in the open and comes through the openings indoors. A sound without `pos`, `on` and `path` is not placed in space.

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
