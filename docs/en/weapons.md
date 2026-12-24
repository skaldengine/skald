# Weapons

Guns, throwing weapons and blades as text files, for games in first and third person. A weapon is one file in `weapons/`. The module `skald/shooter` gives it to a character, whoever steers it: the player, a bot, or somebody at the other end of a line.

| Layer | What it does | Module |
|---|---|---|
| Weapon | Magazine, spread, recoil, reloading, damage | [`skald/arms`](#skaldarms) |
| Shot | A ray through walls and bodies, with zones and surfaces | [`world:shoot`](#worldshoot) |
| Shooter | A character that runs, aims, shoots and uses [abilities](abilities.md) | [`skald/shooter`](#skaldshooter) |
| View | Arms and weapon in first person, sway, recoil, aiming | [`skald/shooter/hands`](#first-person) |
| Bot | Somebody to play against | [`skald/ai/gunner`](#bots) |

Teams, rounds and objectives are on the page [Matches](matches.md). Each layer works without the next. A game that uses none of it pays nothing.

```lua
local shooter = require("skald/shooter")
local gunner = require("skald/ai/gunner")
local me, foe

function start()
    me = shooter.new(world:find("hero"), { team = "red", weapons = { "rifle", "knife" } })
    foe = shooter.new(world:find("guard"), { team = "blue", weapons = { "smg" } })
    gunner.new(foe, { level = "normal" })
    shooter.play(me, { view = "first" })     -- the player of this machine
end
function tick(dt) shooter.update(dt) end
function draw() shooter.draw() end
```

## A weapon file

```toml
# weapons/smg.toml
title = "Machine pistol"
slot = 1
kind = "ray"
mode = "auto"
rate = 750
damage = 21
range = 90
falloff = [[14, 1.0], [34, 0.55]]
zones = { head = 1.7, arm = 0.85, leg = 0.8 }
pierce = 0.10
magazine = 32
reserve = 128

[spread]
hip = 2.4
aim = 0.35

[recoil]
pattern = [[0, 0.42], [0.05, 0.50], [-0.10, 0.46], [-0.22, 0.38]]
random = 0.12

[reload]
secs = 2.1
```

| Key | Default | Meaning |
|---|---|---|
| `title` | file name | What the player reads |
| `slot` | 1 | Key it lies on. Several in one slot follow each other. |
| `kind` | `"ray"` | `"ray"` arrives at once, `"shot"` flies, `"blade"` strikes with the [hit system](scripting.md#skaldcombat), `"none"` only holds abilities |
| `mode` | `"auto"` | `"auto"`, `"single"` or `"burst"` with `burst = 3` |
| `rate` | 600 | Shots per minute |
| `damage` | 20 | Per hit, per pellet |
| `pellets` | 1 | Projectiles of one shot |
| `range` | 120 | Metres |
| `falloff` | `[]` | `[[metres, factor], …]`, straight lines in between |
| `zones` | head 2, arm and leg 0.85 | Factor for the part of the body that was hit, see [zones](#zones) |
| `pierce` | 0 | Metres of wood it goes through. Other surfaces resist more or less, see [surfaces](#surfaces-and-penetration). |
| `bodies` | 1 | How many characters one shot can go through |
| `armour` | 0.5 | Share of the damage that ignores armour |
| `force` | 0.12 × `damage` | Push against things in Ns: [breakable](physics.md) ones break, loose ones fly |
| `push` | 0 | Pushes whoever is hit, m/s |
| `magazine`, `reserve` | 30, 90 | `reserve = -1` never ends |
| `cost` | 1 | Rounds per shot |
| `equip` | 0.5 | Seconds until it is ready |
| `speed` | 1 | Factor for running while it is in the hand |
| `noise` | 40 | Metres at which [senses](ai.md#senses) hear it |

| `[spread]` | Default | In degrees, half the angle of the cone |
|---|---|---|
| `hip`, `aim` | 2, 0.2 | Standing, and aiming |
| `move` | 1.5 | Added at full speed |
| `run` | 0 | Added after running and gone soon: who has just sprinted does not hit at once |
| `air` | 5 | Added in the air |
| `land` | 0 | Added after a landing, whole from 0.6 s in the air on, nothing below 0.25 s |
| `crouch` | 0.7 | Factor while crouching |
| `shot`, `most`, `settle` | 0.3, 4, 8 | Added by each shot, at most this much, shrinks by so many degrees per second. `run` and `land` shrink as fast. |
| `pattern` | – | Fixed places of the pellets as `[[x, y], …]` between −1 and 1, instead of chance |

| `[recoil]` | Default | In degrees |
|---|---|---|
| `pattern` | `[[0, 0.5]]` | Kick of each shot of a series, `[right, up]`. Learnable, because it is the same every time. |
| `again` | 1 | So many of the last kicks repeat when the pattern is over. 1 = only the last one. If their sideways parts add up to 0, a long burst swings around one line instead of leaving the picture. |
| `random` | 0.1 | Share of chance in it |
| `aim`, `crouch` | 0.8, 0.85 | Factors |
| `rise` | 0.03 | Seconds the view takes to climb, 0 = in one picture. Shots hit the same places with any value. |
| `back` | 9 | How fast the view returns after the last shot, per second. The part the player has pulled down already stays. |
| `rest` | 0.25 | Seconds without a shot after which the pattern starts again |
| `shake` | 0 | Shakes the picture of the one who shoots, half as much while aiming. 0.01 for a machine pistol, 0.15 for a shotgun. The player can turn it down with the camera shake. |

| `[reload]` | Default | |
|---|---|---|
| `secs`, `empty` | 2, = `secs` | With a round in the chamber, and with an empty magazine |
| `at` | 0.7 | Share of the time after which the rounds count, even if it is interrupted |
| `each` | false | One round at a time, a shot interrupts it. `secs` is then per round. |
| `auto` | true | Reloads by itself when empty |

| `[aim]` | Default | |
|---|---|---|
| `secs` | 0.2 | Until it is at the eye |
| `zoom` | 1.25 | Magnification |
| `speed` | 0.6 | Factor for running while aiming |
| `scope` | false | A telescopic sight: first person shows the picture of the scope |

| `[shot]`, for `kind = "shot"` | Default | |
|---|---|---|
| `speed`, `gravity`, `drag` | 40, 9.8, 0 | |
| `model`, `scale` | `""`, 1 | Models only a weapon uses need no `preload`. |
| `radius` | 0.05 | |
| `fuse` | 0 | Seconds until it goes off, 0 = on impact |
| `bounce` | 0 | Share of the speed that is left after a bounce |
| `blast` | – | `{ radius = 4, damage = 90, edge = 0.2, push = 6 }`. Walls protect. `edge` is the share at the rim. `own = 0.5` is the share the shooter takes. `power` is the pressure on things as in `world:blast`, 6 × `damage` if missing, 0 leaves them alone. `crater = 0.8` digs a hole of this depth into the ground of a [landscape](land.md#digging). |
| `effect` | – | An [ability](abilities.md#effects) effect where it goes off |

| `[blade]`, for `kind = "blade"` | Default | |
|---|---|---|
| `clips` | `[]` | Clips of the character, one after the other |
| `reach`, `arc` | 1.9, 70 | Metres and degrees |
| `at` | 0.12 | Seconds from the button to the hit |
| `back` | 1 | Factor for a stab in the back |

`[hold]` says how a character holds it, `[view]` how it lies [in first person](#first-person), `[sound]` and `[flash]` how it sounds and what comes out of the muzzle:

| | Default | |
|---|---|---|
| `[hold]` `model`, `scale` | | Model. The barrel or the tip points to −z, y is up. Everything below is measured in the axes of the model. |
| `[hold]` `grip` | `[0, 0, 0]` | The point that lies in the right fist |
| `[hold]` `tilt` | 16 | How far the top of the grip leans forward, in degrees. A straight stock has about 30. |
| `[hold]` `left` | – | The point where the left hand takes hold: along the fore-end if it is far from the grip, around the right hand if it is close. Without it the left arm follows the clip. |
| `[hold]` `rot` | – | For unusual shapes instead of `tilt`: `[yaw, pitch, roll]` in the fist, whose stick runs along x with the knuckles towards z |
| `[hold]` `muzzle`, `eject` | `[0, 0, -0.5]`, – | Muzzle, and where empty cases leave, in the axes of the model |
| `[hold]` `pose` | `"rifle"` | Names of the clips, see [clips](#clips-of-a-shooter) |
| `[sound]` `fire`, `empty`, `reload`, `equip`, `hit` | | Sounds. `hit` is a blade that hits somebody. More about them [below](#sound-of-a-shot). |
| `[sound]` `far`, `blend` | –, `[35, 60]` | The shot from far away, and the metres between which `fire` turns into it |
| `[sound]` `tail`, `room` | – | What follows the shot under the open sky, and under a roof |
| `[sound]` `pass` | – | A shot that passes less than 2.6 m from the ear |
| `[sound]` `glance` | – | A shot that glances off. The flatter it arrives and the harder the surface, the more often. |
| `[sound]` `shell` | – | The empty case on the floor |
| `[sound]` `cues` | `[]` | Sounds on the way through a reload: `[[0.24, "clip_out"], [0.58, "clip_in"]]`, 0 = beginning, 1 = end. They fit however long it takes. |
| `[sound]` `after` | `[]` | Sounds so many seconds after a shot: `[[0.32, "pump"]]` |
| `[sound]` `impact` | `"bullet"` | First half of the [pair](sound.md#pairwhatsurface-footsteps-and-hits) that sounds where a shot arrives: `bullet/metal`, `bullet/flesh` |
| `[flash]` `size`, `smoke`, `shells` | 1, 1, 1 | Factors, 0 = none. The pictures are the [effects](effects.md) `muzzle_flash`, from 1.3 on `muzzle_heavy`, then `muzzle_smoke`. |
| `[flash]` `light` | 1 | How much the muzzle flash lights up its surroundings. In first person the flash is drawn smaller so that it does not cover the target, its light is as strong as for everybody else. |
| `[flash]` `shell`, `shell_at` | `"casing"`, 0 | [Effect](effects.md) of the empty case, for example `"hull"`, and seconds after the shot at which it leaves: when the hand opens the pump or the bolt |
| `[flash]` `tracer` | 1 | 1 = every shot leaves a visible line, 3 = every third, 0 = none |

`skald check` reads all weapon files, names unknown keys, and models, sounds, effects and clips that are missing.

### Sound of a shot

Rooms, walls in between and distance come from the [sound engine](sound.md), as soon as a sound has a `size` and the scene `space = true`: a shot in a hall echoes there, one behind a house is dull, and one from 200 m away is heard more than half a second after its flash. So `room` and `tail` are for scenes without `space`, or for a tail that was recorded. A roof is whatever is above the shooter within 14 m.

```toml
# sound.toml
[sound.smg]
size = 3.2          # equally loud up to here, then 6 dB less with every doubling
vary = 0.8
[sound.smg_tail]
size = 5
every = 0.12        # a burst has one tail, not twenty
max = 4
```

`pass`, `glance` and `shell` cost nothing if they are missing. The case is heard when it arrives on the floor, and hardly at all on grass or cloth, up to 14 m away.

## `skald/arms`

Knows weapons, not characters. The state of a weapon in somebody's hand is one flat table of numbers. It only changes through `step`, and the result depends on nothing but the state, the command and the time. So the server and the one who shoots compute the same, including spread and recoil: chance comes from the number of the shot.

| Function | |
|---|---|
| `arms.load(name)` | The file with all defaults filled in, checked |
| `arms.all()` | Names of all weapons |
| `arms.hold(names, seed)` | A set of weapons in a hand: the state |
| `arms.step(state, command, dt, body)` | One step. Returns a list of what happened: `{ kind = "fire", dirs = {…} }`, `"empty"`, `"reload"`, `"loaded"`, `"equip"`. `body` is `{ speed, grounded, crouch, runs }` |
| `arms.spread(state)` | Current spread in degrees, for the crosshair |
| `arms.damage(weapon, dist, zone, armour)` | Damage of one hit, and how much of it the armour takes |
| `arms.kill_time(weapon, dist, { hp, armour, zone, share })` | Seconds from the first to the last necessary shot if `share` of them hit |
| `arms.check()` | List of everything that is wrong in the files |

## `world:shoot`

```lua
local hits = world:shoot{ from = eye, dir = d, range = 90, by = me.e, pierce = 0.1 }
```

A ray against everything solid, the terrain and the bodies of characters as they stand at this moment.

| Key | Default | |
|---|---|---|
| `from`, `dir`, `range` | required | |
| `by` | – | Never hits this entity |
| `skip` | – | List of entities it passes |
| `width` | 0 | Radius in metres, only against characters |
| `pierce` | 0 | Metres of wood |
| `bodies` | 1 | Characters it can go through |

Each hit is `{ pos, normal, dist, entity, surface, zone, left, out, depth }` in the order of the way. `zone` is only there for characters. `left` is the share of the force that arrives there, 1 to 0. `out` is where it leaves the thing again, `depth` how much it went through.

### Marks

What stays where a shot arrives is a [decal](transparency.md) per surface, `any` for all others:

```lua
local impact = require("skald/shooter/impact")
impact.holes.any = { decal = "hole_stone", size = 0.07 }
impact.holes.glass = { decal = "cracks", size = 0.22, cells = 4 }
impact.wound = { decal = "blood", size = 0.13, cells = 4, depth = 0.3, life = 14 }   -- on who was hit
impact.splash = { decal = "blood", size = 0.55, cells = 4, depth = 0.5, life = 60 }  -- on the wall behind
```

`decal` is a material with `decal`, `size` and `depth` are metres, `cells` is how many shapes it has, and `life` 0 stays. The newest `impact.stay = 240` on walls and floors remain, loose things carry theirs along, and wounds are gone after a respawn. A name instead of a table is a model: a flat disc whose y points away from the wall, of which the newest 90 stay.

Things behave as their [physics](physics.md) say: a pane breaks, a crate jumps, a grenade scatters what is loose. In a network game every program works this out from the same shots. Who joins later finds them whole again, so a wall that opens the way is better a [shared](networking.md#thingname-shared-entities) thing that the server hides.

What flies away is the [effect](effects.md) `bullet` of that surface, or `blood`. A file of the same name in `effects/` replaces it.

### Zones

The parts of a character that can be hit stand in its file as [`hurt`](scene-format.md#characters). Which zone they belong to follows from the first bone: `head`, `body`, `arm` or `leg`. A fourth value names another one: `hurt = [["neck", "head", 0.12, "head"], ["tail_0", "tail_3", 0.2, "tail"]]`.

### Surfaces and penetration

What something is made of follows from its material, as for [sound](sound.md#surfaces). One metre of these counts like so many metres of wood:

| cloth, snow | wood | earth, sand | glass | stone | metal |
|---|---|---|---|---|---|
| 0.3 | 1 | 2 | 1.5 | 6 | 12 |

The thickness is that of the collider. A box around a hollow crate counts as solid, so give it `mesh` if it should be two thin walls. A steeper angle means a longer way.

## `skald/shooter`

| Function | |
|---|---|
| `shooter.new(e, { team, weapons, hp, armour, abilities, … })` | Make a character a shooter |
| `shooter.play(s, { view, fov, pane, input })` | It belongs to the player of this machine. `view` is `"first"` or `"third"`. `pane` and `input` are picture and device on a [split screen](matches.md#a-split-screen) |
| `shooter.of(e)`, `shooter.list` | |
| `shooter.command()` | What the player of this machine wants, from keys and mouse |
| `s:step(command, dt)` | One step of one shooter. `shooter.update(dt)` does it for all: the player, bots, and whoever has a `s.command` |
| `s:give(name)`, `s:drop(name)`, `s:take(slot)` | Weapons |
| `s:hurt(amount, { by, zone, pos, dir, weapon })` | Damage from elsewhere |
| `s:respawn(pos, yaw)` | Alive, full, with its loadout |
| `s:eye()`, `s:aim()`, `s:muzzle()` | Place of the eyes, direction, place of the muzzle |

A command is a small table, the same for keyboards, bots and network: `{ x, y, yaw, pitch, fire, aim, reload, jump, crouch, run, slot, use, ability }`. `yaw` and `pitch` are the view in degrees.

`s.s` is the whole state of a shooter as plain values. `s.f` is its fighter in [`skald/combat`](scripting.md#skaldcombat), so blades, bosses and guns meet each other.

`shooter.decides = false` turns a machine into a follower: it still shows shots, recoil and tracers at once, but only the deciding one takes health away. [`skald/match/online`](matches.md#online) sets it and does everything else that a match over a network needs.

| `shooter.new` | Default | |
|---|---|---|
| `team` | `""` | Members of a team do not hurt each other. `shooter.friendly = 0.5` lets half of it through. |
| `weapons` | `{}` | |
| `hp`, `armour` | 100, 0 | Armour takes the share that `armour` of the weapon leaves to it, until it is used up |
| `abilities` | `{}` | See [Abilities](abilities.md) |
| `speed`, `run`, `sneak` | 3.8, 5.6, 1.9 | m/s |
| `jump` | 4.4 | |

| Event | Fields |
|---|---|
| `fire` | `s, weapon, from, dirs, hits` |
| `hurt` | `s, by, amount, armour, zone, pos, dir, weapon` |
| `down` | `s, by, weapon, zone, dist, assists` |
| `reload`, `loaded`, `equip`, `empty` | `s, weapon` |
| `blast` | `pos, by, weapon, radius` |

### Clips of a shooter

In third person, the lower body moves by itself. The upper body takes clips of the character: `<pose>_hold`, `<pose>_aim`, `<pose>_up`, `<pose>_down`, `<pose>_reload`. `_up` and `_down` are the same as `_aim` with the view at +60 and −60 degrees, everything in between is mixed. Clips that do not exist are skipped. `pose` stands in `[hold]`. If the [moves](moves.md) of the character have a number `low` under `[param]`, it is 1 while crouching. Whoever falls plays `die`, `death` or `sterben`, whichever exists.

## First person

```toml
[view]
model = "smg"
hands = ["hand_grip", "hand_fore"]
pos = [0.07, -0.13, -0.32]
aim = [0, -0.062, -0.24]
fov = 50
```

The weapon has a field of view of its own, does not reach into walls, and is lit like everything else. A weak lamp above the left shoulder that lights only hands and weapon keeps dark steel readable. It fades where it is dark: `require("skald/shooter/hands").fill = 1`, 0 switches it off. The engine part of it works for anything that belongs to the eye, a lantern or a map:

```lua
lamp:view{ pos = v3(0.2, -0.2, -0.5), rot = v3(10, 0, 0), fov = 50 }
lamp:view(nil)     -- back into the world
```

| `[view]` | Default | |
|---|---|---|
| `model` | that of `[hold]` | |
| `hands` | `[]` | Models of the right and the left hand with the forearm, in the axes of the weapon |
| `pos`, `rot` | | How it lies in front of the eye, in metres and degrees. −z is ahead. |
| `aim` | | The same while aiming, so that the sights are in the middle |
| `fov` | 50 | Field of view of the weapon |
| `weight` | 1 | How far it lags behind and swings |
| `kick` | `[0, 0.01, 0.05]` | How far a shot throws it back, metres |
| `parts.<name>` | – | Moving parts, see below |
| `reload` | `[]` | Path of weapon and left hand during a reload, see below |
| `blow` | `[]` | For blades: one path per cut, they take turns. `t` in seconds. |
| `muzzle` | that of `[hold]` | |

```toml
[view.parts.bolt]
model = "smg_bolt"
pos = [0, 0.062, -0.082]        # its place in the axes of the weapon
fire = [0, 0, 0.055]            # how far a shot throws it back
secs = 0.07
[view.parts.clip]
model = "smg_clip"
pos = [0, 0.02, -0.1]

[[view.reload]]
t = 0
[[view.reload]]
t = 0.27
pos = [-0.03, 0.03, 0.03]       # the weapon
rot = [14, 10, -32]
left = [0.03, -0.22, 0.13]      # the left hand
clip = [0, -0.1, -0.01]         # the part named clip, clip_rot turns it
[[view.reload]]
t = 1
```

`t` runs from 0 to 1 over the reload, everything in between is smooth, what a key does not name is 0. With `each = true` the path belongs to one round.

| `[view.parts.<name>]` | |
|---|---|
| `model`, `pos`, `rot` | |
| `fire`, `secs` | Way of the part at each shot and how long it takes, there and back |
| `lock` | true: stays back when the magazine is empty |
| `spin` | Degrees per shot, for a drum: `[0, 0, 60]` |
| `cycle` | Path after a shot in seconds, for a pump or a bolt: `[{ t = 0.3 }, { t = 0.42, pos = [0, 0, 0.1] }, { t = 0.63 }]` |
| `hand` | true: takes the left hand along on this path |

`require("skald/shooter/play").show("third")` changes the view at any time. The action `view` does the same, if `input.toml` has one.

## Vehicles

Any [car](cars.md) of the scene can carry shooters. One drives, the others shoot out of it. It takes damage, smokes, explodes with everybody inside and comes back after a while.

```toml
# rides/buggy.toml
title = "Buggy"
hp = 500
[blast]
radius = 6
[[seat]]
drives = true
at = [-0.38, 0.42, 0.10]
[[seat]]
at = [0.38, 0.42, 0.10]
out = [1.6, 0, 0.1]
```

```lua
local ride = require("skald/shooter/ride")
function start() ride.new(world:find("buggy"), "buggy") end
```

`shooter.update` does the rest. The action `use` gets in beside a free seat and out again; the seat of the driver is filled first, and nobody gets in with an enemy. The driver steers with the movement keys and brakes hard with `jump`; both hands are at the wheel, so there is no weapon. Everybody else aims and shoots as on foot. The view turns with the vehicle.

| Key | Default | Meaning |
|---|---|---|
| `hp` | 600 | What it endures |
| `takes`, `blasts`, `crash` | 1, 3, 6 | Factor on the damage of bullets and of explosions; damage per m/s of an impact above 3 m/s |
| `cover` | 0.5 | Share of a bullet that the body stops for those behind it, 1 = nobody inside can be hit |
| `smoke` | 0.4 | Below this share of `hp` the engine smokes. `engine` is the place of it |
| `back` | 25 | Seconds until a wreck, or a vehicle left somewhere, stands where it began. A new round brings it back too |
| `reach` | 1.2 | How far beside it somebody can get in |
| `view` | `[5.4, 0, 1.1]` | Camera of the third person: distance, aside, up |
| `blast` | radius 6, damage 110 | The explosion, with the keys of `[shot] blast` |
| `ram` | `{ from = 4, damage = 14 }` | Running somebody over: damage per m/s above `from` |
| `[[seat]]` | | `at`, `yaw`, `legs` and `out` as in [`e:sit`](cars.md#getting-in), `eye` above the seat, `drives`, `shoots = false` for somebody who only rides along |

| Function | |
|---|---|
| `ride.new(e, name)` | `name` of a file, or a table with the same keys. Returns the vehicle: `hp`, `wreck` (seconds left as a wreck, 0 = intact), `seats[i]` |
| `ride.of(e)`, `ride.list`, `ride.near(s)` | The vehicle of an entity, all, and the one a shooter could get into: vehicle and seat |
| `ride.enter(s, r, i, seconds)`, `ride.leave(s, seconds)` | From scripts, where `shooter.decides` |
| `ride.hurt(r, amount, by, weapon)`, `ride.home(r)` | Damage from elsewhere, and back to the start, repaired |
| `s.ride`, `s.place` | The vehicle of a shooter and the number of the seat |

Events: `ride` `{ s, ride, seat, on }`, `ride_hurt` `{ ride, by, amount, weapon }`, `ride_wreck` `{ ride, by, weapon }`. Whoever dies in it or under it counts for whoever caused it. In a match the [board](matches.md#on-the-screen) shows the state of the vehicle and the key to get in.

Bots shoot at vehicles and at those inside. They use them too if the scene has a [`[[nav.agent]]`](ai.md#navagent-sizes) at least as wide as the vehicle, next to the one for people:

```toml
[[nav.agent]]                    # people, always first
[[nav.agent]]
name = "car"
radius = 1.5                     # half the width of the car and some room for the bends
height = 1.5
step = 0.25
slope = 24
```

Who has more than 45 m to go and a vehicle of nobody or of the own team within 25 m takes the wheel, if the vehicle fits through. It leaves the wheel to a person of its team who is on the way there. It turns the vehicle first if it faces the wrong way. Others with the same goal get in too, shoot from their seats and get out where the driver stops. With a person at the wheel they ride along until their goal is near. It drives round people of its own team and round other vehicles, or waits until they are gone; enemies have to look out for themselves. If it gets stuck, it looks for another way once, and the second time it gets out and walks.

## Bots

```lua
gunner.new(s, { level = "hard", role = "attack" })
```

A bot sees with [senses](ai.md#senses), moves on the [navigation mesh](ai.md) and answers with the same command as a player. It never knows more than it sees and hears.

| `level` | `"easy"` | `"normal"` | `"hard"` | `"master"` |
|---|---|---|---|---|
| Reaction in seconds | 0.55 | 0.35 | 0.24 | 0.17 |
| Error of the first shot in degrees | 6 | 3.5 | 2 | 1.1 |
| How fast it corrects | slowly | | | fast |
| Masters recoil | 20 % | 50 % | 80 % | 95 % |
| Aims at the head | never | seldom | often | mostly |
| Uses cover, changes place, throws | seldom | sometimes | yes | yes |
| Fights from cover | 10 % | 35 % | 60 % | 75 % |

Hurt or with an empty magazine a bot hides behind whatever stands around, see [Cover](ai.md#cover). With a gun that suits the distance it also fights from there: it crouches behind a crate or stands beside a door frame, comes out for a second or two, and goes back in when it is hit or has to reload. It gives the place up when the enemy comes round or after about 9 s. `cover` in the level says how often it does that, 0 is never.

A level can be a table instead: `{ react = 0.3, error = 2, … }`. All values are in `gunner.levels`. `gunner.goal = function(bot) … end` tells bots where to go. Matches do that for their objectives. It returns `{ pos, radius, why }` and, if wanted: `hold` (stays there), `use` (holds the key there), `urgent` (goes on when it sees somebody and shoots on the way), `run` (runs with its back to those who follow and fights only who stands in the way).

## Balance

`skald balance` lets bots play against each other, many games at once and without a picture, and prints who wins with what. See [Balance](matches.md#balance).
