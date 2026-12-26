# Abilities and effects

Everything a character can do besides walking and striking: a dash, a healing circle, a firebomb, a shield, a war cry, a poisoned blade. `skald/ability` works for story games as well as for competitive ones and knows nothing of weapons or matches.

- An **ability** is a file in `abilities/`: what it costs, how long it takes, what it does.
- An **effect** is one thing that happens: damage, healing, a push, a buff.
- A **buff** changes somebody for a while, for better or worse: faster, burning, silenced.
- A **stat** is a number that buffs can change: `speed`, `damage`, whatever you name.

For one single dash or jump you need none of this: [`skald/player`](building-blocks.md#skaldplayer) and [`skald/move`](building-blocks.md#skaldmove) have both. Sword strokes are [`skald/combat`](scripting.md#skaldcombat), guns are [Weapons](weapons.md). Take abilities when there are several, when they cost something or cool down, or when they leave something behind on others.

```toml
# abilities/dash.toml
title = "Dash"
cost = { stamina = 25 }
cooldown = 4
charges = 2

[[effect]]
at = "start"
kind = "dash"
speed = 14
secs = 0.22
```

```lua
local ability = require("skald/ability")
local me = ability.of(hero)
me:pool("stamina", { max = 100, regen = 18, wait = 0.6 })
me:learn("dash")

function tick(dt)
    if input:pressed("dodge") then me:use("dash", { dir = way }) end
    ability.update(dt)
    if me.s.dash then hero.vel = me.s.dash.vel end      -- your script moves the figure
end
```

With [`skald/shooter`](weapons.md#skaldshooter) this is done already: `abilities = { "dash", "grenade" }`. In every other game the script that moves the figure asks for three things: `me.s.dash` while a dash runs, `me:stat("speed", 3)` for the speed with all buffs, and `me:pace()` for the brake while casting.

## Two abilities, whole

This runs in `skald new mygame --kind thirdperson`. The hero of its scene can dash and send out a wave that breaks the crystal. In `scenes/start.toml` take out the line `crystal = { text = "Touch" }`, the crystal answers to the same key. Both files go into a new folder `abilities/`:

```toml
# abilities/dash.toml
title = "Dash"
cooldown = 3
charges = 2
[[effect]]
at = "start"
kind = "dash"
speed = 11
secs = 0.22
```

```toml
# abilities/wave.toml
title = "Wave"
text = "Hurts everything within four metres."
cost = { mana = 30 }
cooldown = 1
cast = 0.3
move = 0.3
[[effect]]
kind = "damage"
amount = 25
area = { radius = 4, sight = false }
[[effect]]
kind = "fx"
fx = { kind = "sparks", count = 60, spread = 7, size = 0.02, life = 0.6, color = [2, 5, 8, 1] }
```

```lua
-- scripts/start.luau
local ability = require("skald/ability")
local camera = require("skald/camera")
local health = require("skald/health")
local board = require("skald/board")
local hero, crystal = world:find("hero"), world:find("crystal")
hero:add("health", { hp = 100, team = "hero" })
crystal:add("health", { hp = 100, gone = 0 })
local me = ability.of(hero)
me:pool("mana", { max = 100, regen = 10, wait = 1 })
me:learn("dash")
me:learn("wave")

function tick(dt)
    local way = dir_of(camera.yaw) * input.y + dir_of(camera.yaw - 90) * input.x
    if input:pressed("jump") then
        me:use("dash", { dir = if vector.magnitude(way) > 0.1 then way else hero.forward })
    end
    if input:pressed("use") then
        local ok, why = me:use("wave")
        if not ok then board.note(why) end
    end
    ability.update(dt)
    local dash = me.s.dash
    hero.vel = if dash then dash.vel else way * me:stat("speed", 3) * me:pace()
    camera.follow(hero, nil, dt)
end
function draw()
    local mana, _, dashes = me.pools.mana, me:left("dash")
    board.bar(mana.at / mana.max, { at = "bottom left", text = "Mana" })
    board.count(dashes, { at = "bottom right", text = "Dash" })
    if crystal.alive then board.bar(health.of(crystal).k, { at = "top", text = "Crystal" }) end
end
```

Space dashes twice in a row, then a charge comes back every three seconds. E spends 30 of the mana, the hero slows down for 0.3 seconds, sparks fly, and the bar of the crystal gets shorter if it is within four metres. After four waves it is gone. Without mana the word `cost` appears.

## An ability file

| Key | Default | Meaning |
|---|---|---|
| `title`, `text`, `icon` | the file name, `""`, `""` | For the player. [Icons](ui.md) are named, not drawn here |
| `cost` | `{}` | From pools: `{ mana = 30 }` |
| `cooldown` | 0 | Seconds until a charge is back |
| `charges` | 1 | How many can be stored |
| `target` | `"self"` | `"self"`, `"ahead"` (a direction), `"point"` (a place on the ground), `"enemy"`, `"friend"` |
| `range` | 20 | For places and characters |
| `sight` | true | The target has to be visible |
| `cast` | 0 | Seconds before it happens |
| `hold` | 0 | Channelled: goes on for so many seconds, or as long as the key is held |
| `every` | 0.5 | Step of a channelled ability, more than 0 |
| `recover` | 0 | Seconds afterwards in which nothing else is possible |
| `move` | 1 | Factor for the speed while casting |
| `breaks` | `[]` | What interrupts casting: `"move"`, `"hurt"`, `"stun"` |
| `queue` | 0.25 | A press this early still counts |
| `group` | – | Abilities of one group share this short pause: `group = { name = "magic", secs = 1 }`. Without `secs` 1 second |
| `clip`, `sound` | `""` | Played by the character at the start |
| `needs` | `[]` | Only with all of these tags or buffs: `needs = ["airborne"]` |
| `slot` | `"upper"` | For `skald/shooter`: the layer on which `clip` is played |
| `blocked` | `["stun", "silence"]` | Not with one of these tags or buffs |

## Effects

`[[effect]]` can appear any number of times. `at` says when:

| `at` | |
|---|---|
| `start` | The key was pressed |
| `cast` | Casting is over. The default |
| `tick` | Every step while it is held |
| `end` | Over or interrupted |

What a projectile does where it hits stands in its own list, `effect` of the kind `shot`.

`power` (1) multiplies the damage, healing or push of an effect.

`on` says who: `"self"`, `"target"`, or everybody in an `area`: `area = { radius = 4, who = "enemy", most = 5, sight = true, edge = 0.3 }`. `who` is `"enemy"`, `"friend"` (with oneself), `"other"` or `"all"`. `edge` is the share that is left at the rim. Defaults: `radius` 4, `who` `"enemy"`, `most` 99, `sight` true, `edge` 1, `offset` 0 (metres ahead of the place, in the direction of `dir`). If there are more than `most`, the nearest count. Without `on` and without `area` an effect hits the target, and if the ability has none, the caster.

An enemy is everybody of another `team`, and everybody at all for somebody without a team. The team comes from [`skald/combat`](scripting.md#skaldcombat) or from [`health`](building-blocks.md#health).

| `kind` | Keys and defaults |
|---|---|
| `damage` | `amount` 10, `type` `""` (a word for resistances), `armour` 0.5 (share that goes past armour in `skald/shooter`). The stat `damage` of the caster counts |
| `heal` | `amount` 10 |
| `buff` | `buff`: a name from `buffs.toml` or a table with its keys, `secs` 0 (0 = as long as the buff says), `stacks` 1, see [Buffs](#buffs) |
| `cleanse` | `tag` `"bad"`: takes away all buffs with this tag |
| `push` | `speed` 6, `up` 0.3: away from the middle. Negative = towards it. `up` is a share of `speed` |
| `blast` | An explosion with light, smoke and sound: `radius` 4, `damage` 90, `edge` 0.2 (share at the rim), `push` 6, `own` 0.5 (share for the caster), `sound` `"blast"`. Walls protect. `power` is the pressure on loose things as in [`world:blast`](physics.md#in-scripts), −1 = six times the damage |
| `dash` | `speed` 14, `secs` 0.2, `up` 0: the caster moves in the direction of `dir`. [Your script](#abilities-and-effects) carries it out, `skald/shooter` does it itself |
| `blink` | The caster stands at the place that was given |
| `shot` | A projectile: `speed` 40, `gravity` 9.8, `drag` 0, `model`, `scale` 1, `radius` 0.05, `fuse` 0 (seconds, 0 = none), `bounce` 0, `spin` 0, and `effect = [ … ]` for where it goes off. It starts at `from`, see below. After 8 seconds it is over in any case |
| `zone` | Something stays at the place: `radius` 3, `secs` 5, `every` 0.5, `height` 2.5, `effect = [ … ]` for everybody inside, `fx` (particles), `light` (a [lamp](lights.md)), `loop` (a sound) |
| `spawn` | `model` or `prefab`, `secs` 0 (0 = stays), `ahead` 0 (metres in front), `collider` (a shape) with `size`: a wall, a totem |
| `restore` | `pool`, `amount` 10 |
| `call` | `name`, `args`: your own function, see [Effects of your own](#effects-of-your-own) |
| `fx` | `fx` = particles as in [`fx:burst`](scripting.md#fx), `height` 1 above the place, `light` for a flash of 0.18 seconds |
| `sound` | `sound`, `vol` 1 |

Inside a `zone`, damage and pushes reach enemies, `heal` and `restore` reach friends, unless `on` says `"friend"`, `"enemy"`, `"other"` or `"all"`.

### A shelf of abilities

```toml
# abilities/firebolt.toml: flies, bursts, sets on fire
cost = { mana = 20 }
cast = 0.25
target = "ahead"
[[effect]]
kind = "shot"
speed = 26
gravity = 0
model = "crystal"
scale = 0.2
effect = [
  { kind = "blast", radius = 2.5, damage = 35, push = 3 },
  { kind = "buff", buff = "burning", area = { radius = 2.5 } },
]
```

```toml
# abilities/circle.toml: a place that heals the team for eight seconds
cooldown = 20
target = "point"
range = 12
[[effect]]
kind = "zone"
radius = 3
secs = 8
effect = [{ kind = "heal", amount = 4 }]
light = { color = [0.35, 1.0, 0.55], power = 5, range = 7 }
```

```toml
# abilities/drain.toml: as long as the key is held, at most three seconds
target = "enemy"
range = 9
hold = 3
every = 0.25
move = 0.4
breaks = ["hurt"]
[[effect]]
at = "tick"
kind = "damage"
amount = 5
type = "shadow"
[[effect]]
at = "tick"
on = "self"
kind = "heal"
amount = 3
```

```toml
# abilities/cry.toml: friends faster, enemies thrown back
cooldown = 30
[[effect]]
kind = "buff"
buff = "haste"
area = { radius = 8, who = "friend" }
[[effect]]
kind = "push"
speed = 8
area = { radius = 4 }
```

The caller gives what the target asks for:

```lua
me:use("firebolt", { from = hero.pos + v3(0, 1.4, 0), dir = dir_of(camera.yaw) })
me:use("circle", { pos = hero.pos + hero.forward * 5 })
me:use("drain", { target = wolf })                      -- and me:release() when the key is let go
me:use("cry")
```

A shot without `from` starts at the feet and hits the ground.

## Buffs

A buff can stand in the effect itself or, if several use it, in `buffs.toml` under its name.

```toml
# buffs.toml
[burning]
secs = 4
stacks = 3
tags = ["fire", "bad"]
every = 0.5
effect = [{ kind = "damage", amount = 3, type = "fire" }]

[haste]
secs = 5
mul = { speed = 1.3 }
```

| Key | Default | Meaning |
|---|---|---|
| `secs` | 0 | 0 = until it is taken away |
| `stacks` | 1 | How often it can lie on somebody. Another one renews the time |
| `add`, `mul` | `{}` | Changes of stats. All `add` first, then all `mul`. Per stack |
| `tags` | `[]` | Words others can ask for: `stun`, `silence`, `root`, `shield` |
| `every`, `effect` | 0.5, `[]` | Effects again and again, every so many seconds. Their strength grows with the stacks |
| `shield` | 0 | Takes this much damage first. Used up, the buff ends |
| `resist` | `{}` | Factors for types of damage: `{ fire = 0.5 }`. `all` counts for every type that is not named |
| `last` | `[]` | Effects when its time or its shield runs out, not when somebody takes it away |
| `tint`, `fx`, `loop`, `sound` | – | How it looks and sounds: a colour of four numbers over the figure, particles, a sound for as long as it lasts, and one at the start |
| `title`, `icon` | `""` | For the display of [`skald/status`](building-blocks.md#skaldlevel-skaldskills-skaldstatus) |

`stun` and `root` keep characters of [`skald/shooter`](weapons.md#skaldshooter) from walking, `stun` and `silence` keep everybody from using abilities. In a game without the shooter ask yourself: `if me:has("stun") then way = v3() end`.

The stat `damage` changes what the damage effects of somebody do, `cooldown` how long their abilities cool down: `mul = { cooldown = 0.7 }`. All other names mean what your script does with them.

A buff that is used only once can stand in the effect: `{ kind = "buff", buff = { secs = 2, tags = ["stun"], tint = [0.4, 0.6, 1, 0.5] } }`.

## In scripts

| | |
|---|---|
| `ability.of(e)` | What this character can do. Created when asked for the first time |
| `u:pool(name, { max, regen, wait, start })`, `u.pools.mana` | A store: `max` 100, `regen` 0 per second, `wait` 0 seconds after spending, `start` = full. Fields `at` (what is in it) and `max` |
| `u:learn(name)`, `u:forget(name)` | An ability has to be learned before it can be used |
| `u:use(name, { pos, dir, target, from })` | true, or false and the reason: `"cooldown"`, `"cost"`, `"range"`, `"sight"`, `"target"` (none, dead or on the wrong side), `"busy"`, `"blocked"`, `"unknown"` (not learned). `dir` is where the figure looks if it is missing |
| `u:release()` | The key was let go, for channelled abilities |
| `u:can(name, { pos, target })` | Like `use`, without doing it |
| `u:interrupt(why)` | Break off what lists this word in `breaks`. Call `u:interrupt("move")` or `("hurt")` yourself, `skald/shooter` does it for its figures |
| `u:pace()` | `move` of what is being cast, otherwise 1 |
| `u:left(name)` | Seconds until the next charge, and charges that are ready |
| `u:buff(name, { secs, stacks, by })`, `u:unbuff(name)`, `u:has(tag)` | `has` takes a tag or the name of a buff |
| `u:cleanse(tag)`, `u:soften(amount, type)` | Take away all buffs with this tag. What is left of a damage after resistances and shields |
| `u:reset()` | No buffs, all charges and pools full |
| `u:stat(name, base)` | `base` with all buffs. `u:stat("speed", 4)` |
| `u.casting` | `{ name, t, secs, hold, pos, dir, target }` or nil |
| `u.s.dash` | `{ vel, left, up }` while a dash runs |
| `ability.update(dt)` | Once in every `tick`. `skald/shooter` and `skald/status` do it themselves |
| `ability.list`, `ability.forget(e)`, `ability.clear()` | All of them, forget one, begin anew: buffs, zones and projectiles are gone |
| `ability.team(e)`, `ability.alive(e)`, `ability.bodies()` | What the effects ask: side, alive, everybody who can be hit |
| `ability.run(effects, u, { pos, dir, on, power })` | Carry out a list of effects without an ability, for traps and items |
| `ability.load(name)` | The file with all defaults, for a menu: `ability.load("dash").title` |
| `ability.define(name, table)`, `ability.define_buff(name, table)` | The same as a file, from a script |
| `ability.kinds`, `ability.keys(name, keys)`, `ability.calls` | [Effects of your own](#effects-of-your-own) |
| `ability.hurt = function(on, amount, x)`, `ability.heal` | What damage and healing do. The default asks [`skald/combat`](scripting.md#skaldcombat) |
| `ability.check()` | List of mistakes in the files, also part of `skald check` |

| Event | Fields |
|---|---|
| `ability` | `u, name, phase` with `phase` = `"start"`, `"cast"`, `"end"`, `"broken"` |
| `buff` | `u, name, on, by, secs`. `by` is the `id` of who gave it, 0 = nobody |
| `shielded` | `u, name, amount`: a shield took this much |

The state of `u` is plain values in `u.s`, and chance is not involved. So the same inputs give the same result on every machine.

## Effects of your own

For a single one take `call`. The function gets a table `x` with `x.by` (who), `x.on` (whom, may be nil), `x.pos`, `x.dir`, `x.power`, `x.u` and `x.desc`, the effect as it stands in the file:

```toml
[[effect]]
kind = "call"
name = "open_doors"
args = { reach = 6 }
```

```lua
function ability.calls.open_doors(x)
    for _, d in world:components("door") do
        if dist(d.object.pos, x.pos) < x.desc.args.reach then d:set(true) end
    end
end
```

A kind with keys of its own is checked like the built-in ones. Register it before the first ability that uses it is learned:

```lua
ability.keys("steal", { what = "coin", count = 1 })
function ability.kinds.steal(x)
    if x.on then require("skald/bag").give(x.desc.what, x.desc.count) end
end
```

`ability.hurt` and `ability.heal` can be replaced as well, when health means something else in your game.

## How to check it

```console
$ skald check                                   # wrong keys, kinds and names of buffs
$ skald eval "return require('skald/ability').of(world:find('hero')):can('wave')"
true
$ skald eval "require('skald/ability').of(world:find('hero')):buff('burning')"
```

## When something is wrong

| What you see | Why | What to do |
|---|---|---|
| `abilities/wave.toml: effect 1: unknown kind 'dmg'. Allowed: blast, blink, buff, …` | | Take one of the list |
| `target = "ground" does not exist. Allowed: self, ahead, point, enemy, friend` | | |
| `buffs.toml has no [burning]` | The effect names a buff that is not in the file | Add it |
| `no function ability.calls.open_doors for an effect with kind = "call"` | It is registered under another name or too late | Write it at the top of the script |
| `use` answers `"unknown"` | The ability was not learned | `me:learn("wave")` |
| `use` answers `"cost"` although nothing was spent | There is no pool of this name | `me:pool("mana")` |
| Nothing cools down, buffs never end | `ability.update(dt)` is not called | Once in `tick` |
| The dash does nothing | Only `skald/shooter` moves the figure itself | `hero.vel = me.s.dash.vel` while it runs |
| Damage reaches nobody | The other one has neither a fighter of `skald/combat` nor `health`, or is of the same team | Give it health and another `team` |
| A zone or a wave ends at a wall | `sight = true` | `area = { radius = 4, sight = false }` |

## What it costs

Characters without abilities cost nothing. Each `ability.of` goes through its cooldowns, pools and buffs once per step. An `area` asks everybody who can be hit, and with `sight` it sends one ray to each of them that is near enough, so a zone with `every = 0.5` in a crowd is cheap and one with `every = 0.02` is not.
