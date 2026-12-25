# Sounds and music in stock

A new game is silent. `skald sound new` fills it: footsteps, blows, shots, doors, weather, animals and whole pieces of music, made from rules. No downloads, no licences, the same file on every computer.

Use it for a first version, so that a game is never tested in silence, and keep what fits. A voice, a famous piece or the one sound that a game is remembered by is recorded or made in another program and [put into `sounds/`](sound.md#files). For an engine, wind or an alarm that has to change while it sounds, take [computed sounds](sound.md#computed-sounds).

## The first sound

In the folder of a game:

```sh
skald sound new found --like reward
```

```lua
-- scripts/start.luau, wherever something is found
audio:play("found")
```

Nothing else is needed. A sound that comes from a place gets the place along, and is then heard from there, quieter with distance and muffled behind a wall:

```lua
audio:play("door", { pos = e.pos })
```

`skald sound new` prints what it wrote, how loud it is and, under `next`, the line that plays it:

```json
{
  "sound": "door",
  "like": "door_close",
  "about": "A wooden door falls shut",
  "files": ["sounds/door_1.wav", "sounds/door_2.wav", "sounds/door_3.wav"],
  "rules": "sound/door.toml",
  "seconds": 1.0,
  "loop": false,
  "loudness": -20.0,
  "peak": -1.5,
  "next": "audio:play(\"door\", { pos = e.pos }) in a script plays it"
}
```

More examples:

```sh
skald sound list                                      # all of them
skald sound list door                                 # names and what they are
skald sound new door --like door_close
skald sound new door --like door_close --size 1.6 --hard 0.3 --seed 4   # heavier, softer, another take
skald sound new step --like steps                     # steps on twelve grounds at once
skald sound new theme --like adventure                # music for calm and for the fight
```

The [editor](editor.md#sound) has the same under *Object → New file → New sound from stock …*.

## What arrives in the game

`skald sound new door --like door_close` writes

- `sounds/door_1.wav` to `sounds/door_3.wav`: [versions](sound.md#files) that take turns. What lasts longer than 6 seconds becomes Opus,
- `sound/door.toml`: [how loud it is, how large](sound.md#sounds), by how much it varies.

`audio:play("door", { pos = e.pos })` plays it. Repeat the command with other values to replace the files. What you changed in the table stays. The two lines at its top say that the files belong to the command: delete them and it leaves this sound alone.

This is the whole table, and the place to turn a sound up or down:

```toml
# Made by 'skald sound new', which replaces the files in sounds/ when you repeat it. Delete these lines to stop that.
# skald sound new door --like door_close --seed 1
[sound.door]
volume = -6                   # dB
size = 1.2                    # metres: as loud as at the source up to here
vary = 1.5                    # up to so many dB louder or quieter each time
vary_pitch = 0.04             # and so much higher or lower
```

Loops and sounds of the interface have no `vary`, they always sound the same. Interface sounds are on the `interface` bus, so they follow that volume in the settings of the player. Because the table stays when you repeat the command, a `volume` that suited `door_close` is still there after `--like explosion`: look at it when you change the kind.

Every sound is dry and in mono unless it surrounds you, such as `rain` or `forest_day`. All have the same loudness, −20 LUFS, and no peak above −1.5 dB. How loud a click is beside an explosion stands in `volume` of its table. Loops have no seam.

## Try one, hear one

Sounds are quick to make, so the way to a good one is to make several and to compare. `--seed` gives another take of the same thing, the other options another thing:

```sh
skald sound new door --like door_close                          # as it is
skald sound new door --like door_close --size 1.8 --hard 0.25   # a heavy oak door in a cellar
skald sound new door --like door_close --size 0.5 --hard 0.8    # a cupboard
skald sound new growl --like growl --size 2.5                   # from a dog to a dragon
```

With `skald dev` open the game uses the new files at once. Whoever cannot listen at the moment looks at the sound: `skald listen` measures a file and draws it, see [Hearing by looking](sound.md#hearing-by-looking).

## Options

| Option | Default | Meaning |
|---|---|---|
| `--like` | required | Sound, set or piece of the lists below |
| `--seed` | 1 | Another number, another take. The same number gives the same file. |
| `--secs` | see `skald sound list` | Length. Loops 2 to 120 seconds, others a quarter to four times the usual one |
| `--hard` | 0.5 | 0 = soft and muffled, 1 = hard and bright |
| `--size` | 1 | 2 = twice as large: deeper and longer. 0.25 to 4. Not for music |
| `--room` | 0 | Reverberation in the file: 0.3 = chamber, 0.6 = hall, 1 = cave. Leave it out in scenes with [`space = true`](sound.md#what-space-does), there the engine computes the real room |
| `--versions` | by sound | How many versions take turns, 1 to 20. Not for music |
| `--wav` | – | Always WAV, for work in another program |

`--size` changes pitch and length together: at 2 a sound is about a third lower in frequency and a fifth longer. `--secs` changes only the length. `--room` adds the time of the echo to the end of the file: at 0.3 about 0.7 seconds, at 0.6 about 1.8, at 1 about 4.4.

## Steps and hits

`skald sound new step --like steps` writes `step_stone`, `step_wood` and ten more, and with each the [pair](sound.md#pairwhatsurface-footsteps-and-hits) that belongs to it. After that one line in a script is enough for the whole game:

```lua
on("step", function(e)
    audio:hit("boot", e.pos, clamp(e.force, 0, 1), { pos = e.pos })
end)
```

The surface under the foot decides what is heard. `hits` does the same for `audio:hit("blade", …)`, where `hit_armour` and `hit_bone` have no surface of their own: play them by name. If the game already has a pair, it stays, and only the sound is written.

| Set | Sounds |
|---|---|
| `steps` | `step_stone`, `step_wood`, `step_metal`, `step_gravel`, `step_sand`, `step_grass`, `step_earth`, `step_snow`, `step_water`, `step_mud`, `step_leaves`, `step_carpet` |
| `hits` | `hit_flesh`, `hit_wood`, `hit_stone`, `hit_metal`, `hit_glass`, `hit_leather`, `hit_earth`, `hit_water`, `hit_armour`, `hit_bone` |
| `breaks` | `break_wood`, `break_glass`, `break_stone`, `break_pot`, `break_metal`, `break_ice` |

The numbers are the versions that `--versions` gives when it is left out: five for each step, four for each blow, three for what breaks. A step that is heard twice a second needs them, or it sounds like a machine.

## All sounds

By purpose, for a quick look. The [table below](#length-loudness-and-size) has every one with its length and loudness.

| For | Sounds |
|---|---|
| Moving | `jump`, `land`, `splash` |
| Fighting | `swing`, `swing_heavy`, `swing_stick`, `whip`, `bow`, `draw`, `clash`, `block`, `punch` |
| Destruction | `collapse`, `tear`, `explosion`, `explosion_small`, `explosion_far`, `fireball`, `thunder` |
| Shooting | `pistol`, `rifle`, `shotgun`, `sniper`, `cannon`, `silenced`, `laser`, `plasma`, `reload`, `dry_fire`, `shell`, `ricochet`, `flyby` |
| Machines, loops | `engine`, `engine_truck`, `engine_sport`, `engine_electric`, `propeller`, `helicopter`, `jet`, `hum`, `fan`, `factory`, `clock` |
| Doors and things | `door_open`, `door_close`, `door_metal`, `door_slide`, `gate_stone`, `chest`, `lock`, `lever`, `drag` (loop) |
| Interface | `click`, `hover`, `tick`, `back`, `confirm`, `error`, `warning`, `open`, `close`, `page` |
| Reward and body | `coin`, `pickup`, `reward`, `levelup`, `win`, `lose`, `drink`, `heartbeat` (loop) |
| Magic | `magic_cast`, `magic_hit`, `magic_heal`, `magic_shield`, `magic_frost`, `magic_lightning`, `magic_charge`, `teleport` |
| Animals | `bird`, `crow`, `owl`, `gull`, `wolf`, `dog`, `roar`, `growl`, `slime` |
| Animals, loops | `birds`, `crickets`, `cicadas`, `frogs` |
| Weather, water, fire, loops | `wind`, `wind_trees`, `wind_howl`, `rain`, `rain_heavy`, `rain_roof`, `sea`, `brook`, `river`, `waterfall`, `fire`, `fire_big` |
| Places, loops | `cave`, `drip`, `forest_day`, `forest_night`, `room`, `hall`, `town`, `ship`, `underwater` |
| A chord that never ends, loops | `pad_warm`, `pad_dark`, `pad_bright`, `pad_tense` |

For a car whose engine follows the speed, and for wind that follows the weather, take the [computed sounds](sound.md#computed-sounds): they need no file at all.

### Length, loudness and size

`dB` is the `volume` that is written into the table, `Size` the `size`. A loop runs without a seam until somebody stops it. The steps and hits of the sets are all 0.2 to 1.2 seconds long.

**Moving**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `jump` | Pushing off from the ground | 0.32 | 3 | −12 | 0.5 |
| `land` | Coming down from a height | 0.4 | 3 | −7 | 0.7 |
| `splash` | Something falls into deep water | 1.4 | 3 | −5 | 1.5 |

**Fighting**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `swing` | A blade through the air | 0.32 | 4 | −9 | 0.8 |
| `swing_heavy` | An axe or a hammer through the air | 0.55 | 4 | −7 | 1 |
| `swing_stick` | A stick or a fist through the air | 0.26 | 4 | −10 | 0.7 |
| `whip` | A whip cracks | 0.4 | 3 | −4 | 1 |
| `bow` | A bow is loosed | 0.6 | 3 | −7 | 0.7 |
| `draw` | A sword leaves its scabbard | 1 | 2 | −10 | 0.6 |
| `clash` | Blade on blade | 1.1 | 4 | −4 | 1 |
| `block` | A shield holds | 0.7 | 4 | −4 | 1 |
| `punch` | A fist lands | 0.28 | 4 | −4 | 1 |

**Destruction**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `break_wood` | A crate or a door bursts | 1.1 | 3 | −2 | 1.5 |
| `break_glass` | A window shatters | 1.5 | 3 | −3 | 1.5 |
| `break_stone` | A boulder breaks apart | 1.6 | 3 | −1 | 2 |
| `break_pot` | A jug or a plate shatters | 1 | 3 | −5 | 1 |
| `break_metal` | Metal tears and falls | 1.6 | 3 | −2 | 2 |
| `break_ice` | Ice cracks | 1.3 | 3 | −3 | 2 |
| `collapse` | A wall comes down | 3.6 | 2 | 0 | 8 |
| `tear` | Cloth or paper tears | 0.55 | 3 | −9 | 0.5 |
| `explosion` | A large explosion with falling debris | 3.2 | 3 | 0 | 12 |
| `explosion_small` | A grenade or a barrel | 1.3 | 3 | −1 | 7 |
| `explosion_far` | An explosion behind the hills | 4 | 3 | −6 | 60 |
| `fireball` | A ball of fire bursts | 1.8 | 3 | −2 | 5 |
| `thunder` | Thunder that rolls away | 7.5 | 3 | −2 | 80 |

**Shooting**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `pistol` | A pistol shot | 0.7 | 4 | −3 | 3 |
| `rifle` | A rifle shot | 1.2 | 4 | −2 | 4 |
| `shotgun` | A shotgun | 1.3 | 4 | −1 | 4 |
| `sniper` | A heavy rifle, long echo of the land | 2.7 | 3 | −1 | 6 |
| `cannon` | A cannon | 3 | 3 | 0 | 10 |
| `silenced` | A shot with a silencer | 0.35 | 4 | −10 | 1 |
| `laser` | A light, fast energy shot | 0.4 | 4 | −6 | 2 |
| `plasma` | A heavy energy shot | 0.7 | 4 | −4 | 3 |
| `reload` | Magazine out, in, bolt | 1.25 | 2 | −11 | 0.5 |
| `dry_fire` | Click of an empty weapon | 0.12 | 3 | −12 | 0.4 |
| `shell` | A cartridge case falls | 0.75 | 4 | −17 | 0.4 |
| `ricochet` | A bullet glances off | 0.7 | 4 | −7 | 1 |
| `flyby` | A bullet passes the ear | 0.3 | 4 | −8 | 1 |

**Machines**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `engine` | A small engine, idling | 4, loop | – | −8 | 2 |
| `engine_truck` | A diesel, idling | 5, loop | – | −6 | 3 |
| `engine_sport` | Eight cylinders at speed | 4, loop | – | −6 | 3 |
| `engine_electric` | An electric motor | 4, loop | – | −12 | 1.5 |
| `propeller` | An aeroplane with a propeller | 5, loop | – | −4 | 6 |
| `helicopter` | A helicopter | 5, loop | – | −2 | 10 |
| `jet` | A jet or a rocket | 6, loop | – | −3 | 12 |
| `hum` | A transformer, a fridge, a neon tube | 4, loop | – | −22 | 0.5 |
| `fan` | A fan or an air duct | 5, loop | – | −18 | 0.8 |
| `factory` | A stamping machine with steam | 6, loop | – | −8 | 3 |
| `clock` | A clock ticks | 4, loop | – | −20 | 0.4 |

**Doors and things**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `door_open` | A wooden door creaks open | 1.5 | 3 | −9 | 1 |
| `door_close` | A wooden door falls shut | 1 | 3 | −6 | 1.2 |
| `door_metal` | A steel door falls shut | 1.8 | 3 | −4 | 1.5 |
| `door_slide` | A sliding door with a motor | 1 | 3 | −9 | 1.2 |
| `gate_stone` | A stone gate grinds open | 3.4 | – | −3 | 4 |
| `chest` | A chest opens | 1.3 | 2 | −9 | 0.8 |
| `lock` | A key turns, the bolt springs | 0.75 | 2 | −13 | 0.5 |
| `lever` | A lever is pulled | 0.9 | 2 | −8 | 0.8 |
| `drag` | Something heavy is pushed over the floor | 4, loop | – | −12 | 1 |

**Interface**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `click` | A button is pressed | 0.07 | – | −8 | – |
| `hover` | The pointer moves onto a button | 0.09 | – | −20 | – |
| `tick` | One step of a slider or a list | 0.06 | – | −16 | – |
| `back` | One menu back | 0.3 | – | −8 | – |
| `confirm` | Yes, done | 0.6 | – | −8 | – |
| `error` | That does not work | 0.45 | – | −8 | – |
| `warning` | Three beeps: danger | 0.9 | – | −8 | – |
| `open` | A window or a bag opens | 0.35 | – | −12 | – |
| `close` | A window or a bag closes | 0.35 | – | −12 | – |
| `page` | A page is turned | 0.5 | 3 | −12 | – |

**Reward and body**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `coin` | Money | 0.6 | – | −8 | – |
| `pickup` | Something is picked up | 0.3 | – | −8 | – |
| `reward` | Something was found or solved | 1.6 | – | −8 | – |
| `levelup` | A level gained | 2.6 | – | −5 | – |
| `win` | Short fanfare: won | 1.8 | – | −5 | – |
| `lose` | Short fanfare: lost | 1.9 | – | −5 | – |
| `drink` | Three gulps | 1.1 | 2 | −11 | 0.5 |
| `heartbeat` | A heart beats: little life left | 3.8, loop | – | −8 | – |

**Magic**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `magic_cast` | A spell leaves the hand | 1.3 | 3 | −6 | 1.5 |
| `magic_hit` | A spell strikes | 1 | 3 | −4 | 2 |
| `magic_heal` | Healing | 2 | 2 | −8 | 1 |
| `magic_shield` | A shield of light rises | 1.5 | 2 | −7 | 1.5 |
| `magic_frost` | Frost spreads | 1.4 | 3 | −6 | 1.5 |
| `magic_lightning` | Lightning from the hand | 0.9 | 3 | −3 | 3 |
| `magic_charge` | Power gathers | 1.4 | – | −8 | 1.5 |
| `teleport` | Gone, and the air closes | 1.2 | 2 | −5 | 2 |

**Animals**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `bird` | One verse of a songbird | 1.2 | 6 | −14 | 1 |
| `crow` | A crow | 1.3 | 3 | −10 | 2 |
| `owl` | An owl | 2.6 | 2 | −12 | 2 |
| `gull` | A seagull | 1.6 | 3 | −10 | 2 |
| `wolf` | A wolf howls | 3.4 | 3 | −9 | 8 |
| `dog` | A dog barks twice | 0.75 | 3 | −6 | 2 |
| `roar` | Something huge roars | 2.1 | 3 | −1 | 6 |
| `growl` | Something growls | 1.5 | 3 | −7 | 1.5 |
| `slime` | Something slimy moves | 0.6 | 4 | −10 | 0.7 |
| `birds` | Many birds in the morning | 20, loop | – | −16 | – |
| `crickets` | Crickets at night | 10, loop | – | −20 | – |
| `cicadas` | Cicadas in the heat | 10, loop | – | −20 | – |
| `frogs` | Frogs at a pond | 14, loop | – | −18 | – |

**Weather, water, fire**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `wind` | Wind over open land | 16, loop | – | −12 | – |
| `wind_trees` | Wind in the leaves | 16, loop | – | −12 | – |
| `wind_howl` | Wind howls around the house | 16, loop | – | −12 | – |
| `rain` | Steady rain | 12, loop | – | −12 | – |
| `rain_heavy` | A downpour | 12, loop | – | −8 | – |
| `rain_roof` | Rain on the roof, heard from inside | 12, loop | – | −12 | – |
| `sea` | Waves on a beach | 28, loop | – | −12 | – |
| `brook` | A brook | 12, loop | – | −12 | 1.5 |
| `river` | A fast river | 12, loop | – | −8 | 5 |
| `waterfall` | A waterfall | 10, loop | – | −4 | 6 |
| `fire` | A camp fire or a hearth | 10, loop | – | −12 | 0.8 |
| `fire_big` | A burning house | 10, loop | – | −4 | 5 |

**Places and chords**

| Sound | What one hears | Seconds | Versions | dB | Size, m |
|---|---|---|---|---|---|
| `cave` | A cave: deep air, drops now and then | 20, loop | – | −16 | – |
| `drip` | Water drips | 12, loop | – | −16 | – |
| `forest_day` | A wood by day | 24, loop | – | −12 | – |
| `forest_night` | A wood at night | 24, loop | – | −12 | – |
| `room` | The silence of a room | 8, loop | – | −30 | – |
| `hall` | The silence of a large hall | 12, loop | – | −26 | – |
| `town` | Voices and traffic far away | 20, loop | – | −18 | – |
| `ship` | Inside a spaceship | 10, loop | – | −18 | – |
| `underwater` | Under water | 14, loop | – | −12 | – |
| `pad_warm` | A warm chord that never ends | 16, loop | – | −14 | – |
| `pad_dark` | A deep, dark chord | 16, loop | – | −14 | – |
| `pad_bright` | A bright, floating chord | 16, loop | – | −16 | – |
| `pad_tense` | Two tones that rub: something is wrong | 16, loop | – | −14 | – |

### A scene with sound

A scene can sound like a place with a few lines:

```toml
[sound]
space = true
[[sound.ambience]]
sound = "forest_day"
outside = true
[[sound.emitter]]
sound = "brook"
pos = [4, 0, -12]
```

The sounds have to be in the game first: `skald sound new forest_day --like forest_day` and `skald sound new brook --like brook`. The name of the game and the name in stock may be the same.

Three layers are enough for most places: one that is everywhere and quiet (`forest_day`, `wind`, `room`), one or two that have a place (`brook`, `fire`, `hum`), and single sounds now and then (`bird`, `owl`, `drip`). The single ones make a place alive, because nobody can predict them:

```lua
-- scripts/start.luau
go(function()
    while true do
        wait(rand(6, 20))
        local side = v3(rand(-1, 1), 0, rand(-1, 1)) * 18
        audio:play("bird", { pos = cam.pos + side + UP * 5 })
    end
end)
```

## Music

`skald sound new theme --like adventure` writes a piece: one file for each track and [`music/theme.toml`](sound.md#music), which says when it is heard.

| Piece | | Tempo | Seconds per part |
|---|---|---|---|
| `adventure` | Setting out: strings, flute, plucked strings. Fight with drums and brass | 92, 4 beats | 21 |
| `calm` | Peace: piano, soft strings, a bell | 72, 4 beats | 27 |
| `dark` | Caves, crypts, horror: drones, a choir, single bells | 66, 4 beats | 29 |
| `battle` | A fight from the first bar | 138, 4 beats | 14 |
| `space` | Wide pads, blips, a slow bass | 84, 4 beats | 23 |
| `village` | A dance in three | 116, 3 beats | 12 |
| `puzzle` | Bells and plucked strings that do not get in the way | 96, 4 beats | 20 |
| `chase` | Racing and flight over a straight beat | 144, 4 beats | 13 |

Each has two parts, `calm` and `fight`, and two short motifs, `win` and `lose`:

```lua
music:play("theme")
music:intensity(0.4)          -- 0: only the quietest tracks, 1: all of them
music:part("fight")           -- changes at the next bar
music:sting("win")
```

A whole game with it, music that follows what happens:

```lua
-- scripts/start.luau
local hero = world:find("hero")
local danger = 0
music:play("theme")
function tick(dt)
    -- 0 when nobody is near, 1 when somebody stands before us
    local near = 0
    for _, e in world:all("enemy") do
        near = math.max(near, 1 - clamp(dist(e.pos, hero.pos) / 25, 0, 1))
    end
    danger = damp(danger, near, 0.8, dt)
    music:intensity(danger)
    music:part(if danger > 0.6 then "fight" else "calm")
end
```

The tracks and when they come in, for `adventure`: the calm part has strings and plucked strings from 0 on, the flute from 0.15, the bass from 0.35 and quiet drums from 0.5. In the fight drums, bass and strings are always there, brass comes at 0.5 and its melody at 0.65. Each needs another 0.15 to be there completely. The other pieces are built in the same way, the numbers stand under `rise` in the table.

The seed chooses key, chords and melody. `--secs` sets the length of the calm part, in whole groups of four bars, up to 32 bars. The fight always has eight. Music has a small room of its own even without `--room`, because dry instruments sound like a toy. All tracks together reach −20 LUFS or stay below where their peaks would clip. The command replaces the whole table when you repeat it. To mix the piece by hand, delete the two lines at its top first.

## When something is wrong

| Message or problem | What to do |
|---|---|
| `There is no sound 'dor' in stock. Available: …` | `skald sound list door` finds it. Sets and pieces are in the same list |
| `'step_2' would count as version 2 of 'step'. Choose a name that does not end in _2` | Files that end in a number are takes of one sound. `step_b` is fine |
| `The game already has a sound 'door' (…), choose another name or delete it` | That file came from somewhere else and is not touched |
| `sound/door.toml was not written by this command or is yours by now, choose another name` | Its first lines are gone |
| `--hard must lie between 0 (soft) and 1 (hard), it is 3` and the like for `--size`, `--room`, `--versions` | See [Options](#options) |
| `'door_close' can be 0.25 to 4 seconds long, not 10` | A door that falls shut for ten seconds is a loop: `drag` |
| `Music has no --size. Its key and tempo come from --like, the seed changes the key` | Another `--seed`, or `--hard` for a brighter sound |
| `Music has no --versions. Write a second piece with another --seed` | Two pieces under two names |
| Nothing is heard | `skald dev` without a window makes no sound. The volume in the settings, then [the tests](sound.md#tests) of the sound page |
| It is heard, but far too quietly | It has a `pos` far from the camera, or a small `size`: at `size = 0.5` a sound is meant for close by |
| Every step sounds the same | `--versions 1`, or the script plays `step_stone_1` instead of `step_stone` |
| The room is heard twice | `--room` in the file and `space = true` in the scene. Make the file dry |

What rules cannot do: speech, singing, and an instrument that somebody knows by ear. A wolf of `wolf` is good behind the hill and not in front of the camera.

## A sound of your own

A kind is a function in `crates/skald-tones/src/kinds/` and a line in `stock.rs`:

```rust
pub fn punch(k: &mut Kit) -> Buf {
    let mut o = k.still(0.28);
    o.lay(0.0, 1.0, k.thump(98.0, 0.035));       // at 0 s, peak 1: a dull push at 98 Hz
    o.lay(0.0, 0.75, k.slap(1250.0, 0.6, 0.011)); // the slap of the skin
    o
}
```

Loudness, peaks, seams, size and reverberation are the same for all and need no line there. The tests of the crate measure every kind. New sounds are welcome in the engine.
