# Abilities and effects

Everything a character can do besides walking and striking: a dash, a healing circle, a firebomb, a shield, a war cry, a poisoned blade. `skald/ability` works for story games as well as for competitive ones and knows nothing of weapons or matches.

- An **ability** is a file in `abilities/`: what it costs, how long it takes, what it does.
- An **effect** is one thing that happens: damage, healing, a push, a buff.
- A **buff** changes somebody for a while, for better or worse: faster, burning, silenced.
- A **stat** is a number that buffs can change: `speed`, `damage`, whatever you name.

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
end
```

With [`skald/shooter`](weapons.md#skaldshooter) this is done already: `abilities = { "dash", "grenade" }`.

## An ability file

| Key | Default | Meaning |
|---|---|---|
| `title`, `text`, `icon` | | For the player |
| `cost` | `{}` | From pools: `{ mana = 30 }` |
| `cooldown` | 0 | Seconds until a charge is back |
| `charges` | 1 | How many can be stored |
| `target` | `"self"` | `"self"`, `"ahead"` (a direction), `"point"` (a place on the ground), `"enemy"`, `"friend"` |
| `range` | 20 | For places and characters |
| `sight` | true | The target has to be visible |
| `cast` | 0 | Seconds before it happens |
| `hold` | 0 | Channelled: goes on for so many seconds, or as long as the key is held |
| `every` | 0.5 | Step of a channelled ability |
| `recover` | 0 | Seconds afterwards in which nothing else is possible |
| `move` | 1 | Factor for the speed while casting |
| `breaks` | `[]` | What interrupts casting: `"move"`, `"hurt"`, `"stun"` |
| `queue` | 0.25 | A press this early still counts |
| `group` | – | Abilities of one group share this short pause: `group = { name = "magic", secs = 1 }` |
| `clip`, `sound` | – | Played by the character at the start |
| `needs` | – | Only with one of these tags: `needs = ["airborne"]` |
| `blocked` | `["stun", "silence"]` | Not with one of these tags |

## Effects

`[[effect]]` can appear any number of times. `at` says when:

| `at` | |
|---|---|
| `start` | The key was pressed |
| `cast` | Casting is over. The default |
| `tick` | Every step while it is held |
| `end` | Over or interrupted |
| `hit` | A projectile of this ability hit something |

`on` says who: `"self"`, `"target"`, or everybody in an `area`: `area = { radius = 4, who = "enemy", most = 5, sight = true, edge = 0.3 }`. `who` is `"enemy"`, `"friend"` (with oneself), `"other"` or `"all"`. `edge` is the share that is left at the rim.

| `kind` | Keys |
|---|---|
| `damage` | `amount`, `type` (a word for resistances), `armour` |
| `heal` | `amount` |
| `buff` | `name`, `secs`, `stacks`, see below |
| `cleanse` | `tag`: takes away all buffs with this tag |
| `push` | `speed`, `up`: away from the middle. Negative = towards it |
| `blast` | An explosion with light, smoke and sound: `radius`, `damage`, `edge` (share at the rim), `push`, `own` (share for the caster), `sound`. Walls protect. |
| `dash` | `speed`, `secs`, `up`: the caster moves in the direction it looks or walks |
| `blink` | The caster stands at the target |
| `shot` | A projectile. Keys as [`[shot]`](weapons.md#a-weapon-file) of a weapon |
| `zone` | Something stays at the place: `radius`, `secs`, `every`, `height`, `effect = [ … ]` for everybody inside |
| `spawn` | `model` or `prefab`, `secs`: a wall, a totem |
| `restore` | `pool`, `amount` |
| `call` | `name`: your own function from `ability.kinds.<name> = function(x) … end` with `x.by`, `x.on`, `x.pos`, `x.power`, `x.desc` |
| `fx`, `sound` | Particles as in [`fx:burst`](scripting.md#fx), a sound |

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
| `every`, `effect` | | Effects again and again |
| `shield` | 0 | Takes this much damage first |
| `resist` | `{}` | Factors for types of damage: `{ fire = 0.5 }` |
| `last` | – | Effects at the end |
| `tint`, `fx`, `loop` | – | How it looks and sounds |

`stun` and `root` keep characters of [`skald/shooter`](weapons.md#skaldshooter) from walking, `stun` and `silence` keep everybody from using abilities.

## In scripts

| | |
|---|---|
| `ability.of(e)` | What this character can do. Created when asked for the first time |
| `u:pool(name, { max, regen, wait, start })`, `u.pools.mana` | |
| `u:learn(name)`, `u:forget(name)` | |
| `u:use(name, { pos, dir, target })` | true, or false and the reason: `"cooldown"`, `"cost"`, `"range"`, `"sight"`, `"busy"`, `"blocked"` |
| `u:release()` | The key was let go, for channelled abilities |
| `u:can(name)` | Like `use`, without doing it |
| `u:left(name)` | Seconds of cooldown, and charges that are ready |
| `u:buff(name, { secs, stacks, by })`, `u:unbuff(name)`, `u:has(tag)` | |
| `u:stat(name, base)` | `base` with all buffs. `u:stat("speed", 4)` |
| `u.casting` | `{ name, t, secs }` or nil |
| `ability.kinds` | Kinds of effects, yours included |
| `ability.hurt = function(on, amount, x)`, `ability.heal` | What damage and healing do. The default asks [`skald/combat`](scripting.md#skaldcombat-fighting) |
| `ability.check()` | List of mistakes in the files, also part of `skald check` |

| Event | Fields |
|---|---|
| `ability` | `u, name, phase` with `phase` = `"start"`, `"cast"`, `"end"`, `"broken"` |
| `buff` | `u, name, on` |

The state of `u` is plain values in `u.s`, and chance is not involved. So the same inputs give the same result on every machine.
