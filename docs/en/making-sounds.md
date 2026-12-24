# Sounds and music in stock

A new game is silent. `skald sound new` fills it: footsteps, blows, shots, doors, weather, animals and whole pieces of music, made from rules. No downloads, no licences, the same file on every computer.

```sh
skald sound list                                      # all of them
skald sound list door                                 # names and what they are
skald sound new door --like door_close
skald sound new door --like door_close --size 1.6 --hard 0.3 --seed 4   # heavier, softer, another take
skald sound new step --like steps                     # steps on twelve grounds at once
skald sound new theme --like adventure                # music for calm and for the fight
```

The [editor](editor.md#sound) has the same under *Create, New sound from stock …*.

## What arrives in the game

`skald sound new door --like door_close` writes

- `sounds/door_1.wav` to `sounds/door_3.wav`: [versions](sound.md#files) that take turns. What lasts longer than 6 seconds becomes Opus,
- `sound/door.toml`: [how loud it is, how large](sound.md#sounds), by how much it varies.

`audio:play("door", { pos = e.pos })` plays it. Repeat the command with other values to replace the files. What you changed in the table stays. The two lines at its top say that the files belong to the command: delete them and it leaves this sound alone.

Every sound is dry and in mono unless it surrounds you, such as `rain` or `forest_day`. All have the same loudness, −20 LUFS, and no peak above −1.5 dB. How loud a click is beside an explosion stands in `volume` of its table. Loops have no seam.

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

## All sounds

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

## Music

`skald sound new theme --like adventure` writes a piece: one file for each track and [`music/theme.toml`](sound.md#music), which says when it is heard.

| Piece | |
|---|---|
| `adventure` | Setting out: strings, flute, plucked strings. Fight with drums and brass |
| `calm` | Peace: piano, soft strings, a bell |
| `dark` | Caves, crypts, horror: drones, a choir, single bells |
| `battle` | A fight from the first bar |
| `space` | Wide pads, blips, a slow bass |
| `village` | A dance in three |
| `puzzle` | Bells and plucked strings that do not get in the way |
| `chase` | Racing and flight over a straight beat |

Each has two parts, `calm` and `fight`, and two short motifs, `win` and `lose`:

```lua
music:play("theme")
music:intensity(0.4)          -- 0: only the quietest tracks, 1: all of them
music:part("fight")           -- changes at the next bar
music:sting("win")
```

The seed chooses key, chords and melody. `--secs` sets the length of the calm part, in whole groups of four bars. All tracks together reach −20 LUFS or stay below where their peaks would clip. The command replaces the whole table when you repeat it. To mix the piece by hand, delete the two lines at its top first.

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
