# Riding

A horse is not a fast pair of legs. It has weight: it needs a few lengths to stop, cannot turn on the spot at a gallop, looks at a jump before it takes it, tires, takes fright, and comes when it is called. The module `skald/mount` does all of this for every character with a saddle, and in the same way for what flies: animals with wings, dragons, sea serpents.

Use it for everything alive that carries somebody. For a car, a motorcycle or a boat with a seat there is [getting in](cars.md#getting-in), for a plane with stick and throttle [Planes](planes.md). An animal that only runs beside the player needs no saddle: that is a [companion](companions.md).

```lua
local mount = require("skald/mount")
local camera = require("skald/camera")
local hero = world:find("hero")
local horse = mount.new(world:find("horse"))

function tick(dt)
    if input:pressed("use") then horse:use(hero) end    -- mount and dismount
    if hero.mounted then
        horse:control(input, dt)
        horse:look(camera, dt)
    else
        walk(dt)                                        -- your own walking
        if input:pressed("lock") then horse:call(hero) end
    end
    camera.follow(hero.mounted or hero, nil, dt)
end
```

The animal needs a [saddle](beasts.md#riding) in its character file. A complete example is the scene `reiten` of the game `labor`: `scenes/reiten.toml`, `scripts/reiten.luau` and the bot `bots/reiten.luau`, which rides, jumps, swims, strikes and flies once around. A player of [`skald/player`](building-blocks.md#skaldplayer) lets go of the controls by itself while in the saddle.

A scene without `skald/mount` pays nothing for it.

## A horse in a new game

`skald new` brings no horse, so this begins with a model of one from an asset pack, a file with a skeleton:

```sh
skald new mygame --kind thirdperson
cd mygame
skald import downloads/horse.glb        # model, characters/horse.toml, anims/horse.toml
```

The import prints which bone it takes for what: legs, spine, neck, head, tail. The [saddle](beasts.md#riding) hangs on one of the bones of the spine it names:

```toml
# characters/horse.toml, add at the end
[beast.seat]
bone = "back"                 # a bone of your model
at = [0, 0.17, 0]             # the seat, seen from that bone, in metres
```

```toml
# scenes/start.toml, add at the end
[[entity]]
name = "horse"
character = "horse"
pos = [3, 0, 2]
ground = true
```

```toml
# input.toml, add at the end
[[action]]
name = "call"
keys = ["KeyQ"]
pad = ["North"]
```

The script is the whole game: walk, call, mount, ride, jump.

```lua
-- scripts/start.luau
local mount, camera = require("skald/mount"), require("skald/camera")
local glyphs = require("skald/glyphs")
local hero = world:find("hero")
local horse = mount.new(world:find("horse"), { high = 1.1 })

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw, 9, 4.6
end

local function walk(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local push = math.min(vector.magnitude(way), 1)
    if push < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * push * (if input:down("sprint") then 4.5 else 1.9)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    if input:pressed("use") then horse:use(hero) end
    if hero.mounted then
        horse:control(input, dt)
        horse:look(camera, dt)
    elseif not hero.down then
        walk(dt)
        if input:pressed("call") then horse:call(hero) end
    end
    camera.follow(hero.mounted or hero, nil, dt)
end

function draw()
    local x, y = ui.width / 2 - 100, 960
    if hero.mounted then
        glyphs.hint("jump", "Jump", x, y, 40)
        ui:rect(ui.width / 2 - 110, 1020, 220 * horse.s.wind, 5, { 0.9, 0.8, 0.5, 0.9 })
    elseif mount.near(hero) then
        glyphs.hint("use", "Mount", x, y, 40)
    else
        glyphs.hint("call", "Call the horse", x, y, 40)
    end
end
```

`skald dev`, then go to the horse and press E: the figure climbs on from the side where it stands, sits after 1.7 seconds, and from then on the stick is the horse's. The thin bar is its breath. Press E again at a gallop, and it stops first. Go away and press Q, and it trots up to you.

A wrong seat is easy to see with `skald look --at horse --side right` while somebody rides: move `at` until the rider neither floats nor sinks in. The file is read again on every save.

## What an animal does by itself

| Situation | What happens |
|---|---|
| Stick pushed | Half the stick is a walk, all of it a trot, with `sprint` it canters and then gallops. It takes its time to get faster and slower, and each [gait](beasts.md#gaits) has its own beat |
| Curve | The faster, the wider. It leans in and leads with the inner foreleg, and changes the leg when the curve changes |
| Stick pulled back at speed | It brakes first, then turns |
| Slope | Slower uphill, careful downhill. The body follows the ground |
| Fence, trunk, ditch in the way | It jumps by itself over whatever is lower than `high`, and over gaps its speed carries it across. With `auto = false` only when `jump` is pressed |
| Too high, too deep, too steep | It refuses and stops in front of it. The event says why. Down a drop of up to `leap` metres it goes when `jump` is pressed |
| Wall at full gallop | It crashes into it, and the rider flies on |
| Water | Wades, then swims, if it [can](beasts.md#water). If it cannot, it refuses |
| `wind` seconds of gallop | It is tired and only canters until it has caught its breath |

## Keys

| Action | On the ground and in the water | In the air |
|---|---|---|
| Stick | Where to, seen from the camera | The same |
| `sprint` | Gallop | Faster |
| `jump` | Jump. An animal with wings takes off from a trot | Climb while held |
| `walk` | Walk, if the game has this action | |
| `crouch`, without it `dodge` | | Sink while held, and land |

`keys = { jump = "leap", down = "dodge" }` in the options takes other actions of your [`input.toml`](settings.md#keys-inputtoml). With `steer = "reins"` the stick turns and drives the animal itself instead of pointing somewhere: left and right turn it, forward and back make it faster and slower.

## Options

`mount.new(animal, options)`. All of them are optional. Lengths are for an animal at scale 1 and grow with it.

| Option | Default | |
|---|---|---|
| `walk`, `trot`, `canter`, `gallop` | 1.6, 3.7, 6.6, 11.5 | m/s |
| `swim` | 1.7 | m/s in the water |
| `turn` | 130 | Degrees per second it turns at most |
| `agile` | 10 | m/s² to the side in a curve. More = tighter curves at speed |
| `push`, `brake` | 3.4, 6.5 | m/s² when it gets faster and slower |
| `high`, `drop`, `leap` | 1.2, 1.3, 5 | Metres: highest jump, deepest step down it takes by itself, deepest one when `jump` is pressed |
| `wade` | 0.9 | Depth it still walks through, if it cannot swim |
| `long` | 1.2 | From the middle of the animal to its chest |
| `auto` | true | Jumps by itself |
| `wind`, `rest` | 26, 12 | Seconds of gallop, and seconds until it has recovered |
| `glide`, `air`, `dash` | 11, 17, 27 | m/s in the air: without the stick, with it, with `sprint` |
| `climb`, `dive` | 36, 42 | Degrees up and down |
| `length`, `wave` | 45, 1.4 | Only for [free-body creatures](scene-format.md#free-body-creatures): length of the body, width of its undulation |
| `reach` | 2.8 | From how far one can mount |
| `on`, `off` | 1.7, 1.3 | Seconds to mount and to dismount |
| `steer` | `"camera"` | Or `"reins"` |
| `keys` | `{}` | Other actions for `jump`, `sprint`, `walk`, `down` |
| `gap` | 4 | Distance while it follows |
| `far`, `near` | 70, 26 | From how far away it takes a short cut nobody sees, and how near it then appears |
| `roam`, `idles` | 9, `{ "graze" }` | How far it strolls when it is free, and clips it shows while it waits |
| `trust` | 0.6 | How well it knows its rider, 0 to 1. [See below](#fear-and-falling) |
| `throws` | true | The rider can fall off |
| `crash` | 7 | m/s from which a wall hurts. A quarter faster, and the rider falls |
| `charge` | 0.8 | How much harder a stroke is at full gallop: 0.8 = 80 % more damage |
| `trample` | false | `{ damage = 24, push = 420 }`: whoever gets under the hooves, at full gallop, in points and Ns |
| `hoof` | false | [Sound of the hooves](#hooves) |

## Functions

| | |
|---|---|
| `mount.of(e)` | The mount that belongs to an animal or to its rider, or nil |
| `mount.near(who)` | The nearest free one that `who` could mount now |
| `mount.clear()` | Forget all. The animals stay |
| `mount.list` | All mounts of the scene |
| `h:use(who)` | One button for both. Returns `"on"`, `"off"` or nil: too far away, somebody else sits there, `who` lies on the ground |
| `h:board(who, seconds)`, `h:leave(seconds)` | Mount, dismount. 0 = at once. When it moves, it stops first. High in the air `leave` returns false. `board` returns false when it carries somebody or lies on the ground. The rider gets off on the left, on the right if a wall is there |
| `h:control(input, dt, eye)` | Steer with the input of a player. `eye` = their camera, or the direction they look in, in degrees |
| `h:go(way, dt, { sprint, walk, jump, up, down })` | Steer from a script: `way` is a direction in the world, its length 0 to 1. Good for riders who are not players |
| `h:look(camera, dt)` | [`skald/camera`](scripting.md#skaldcamera) stands further back and opens up at speed |
| `h:call(who)` | Come here, then stay. Event `here` |
| `h:follow(who)`, `h:stay()`, `h:graze()` | Follow, wait, stroll and graze around this place |
| `h:strike(fighter, attack)` | [Strike from the saddle](#fighting) |
| `h:throw{ vel, rise, limp }` | Throw the rider off. `vel` is added to the speed of the animal, the rest as in [`e:fall`](physics.md#ragdolls) |
| `h:scare(k, from)`, `h:calm(k)`, `h:rear()` | [Fear](#fear-and-falling) |
| `h:rider()`, `h.e` | Who sits on it, or nil, and the animal itself |
| `h:distance(p)` | Metres on the ground from the animal to a place, for a free body from its saddle |
| `h:show(clip)` | Plays a clip of the animal if it has one of this name, and returns how long it takes, otherwise nil |
| `h:breathe(hard, dt)` | Use breath (`true`) or get it back. The module does this by itself. For an animal that a cutscene lets gallop |
| `h:crash(speed)` | As if it had run into a wall at this speed: event, clip `hurt`, and the rider falls from `crash` × 1.25 on |
| `h:tell(what, more)` | Sends the event `ride` with a word of your own, for what your game adds |
| `h.friends`, `h.others` | `h.friends = function(e) … end`: true for whom it does not trample. `h.others`: a list of entities it goes round while it comes or follows |
| `h.s.speed`, `h.s.wind` | m/s, and breath from 0 to 1 |
| `h.s.sky` | True while an animal with wings is in the air |
| `h.trust`, `h.mode` | 0 to 1, and `"stay"`, `"come"`, `"follow"` or `"free"` |

Everything it does is reported by the event `ride` with `mount`, `who` (the animal), `rider` and `what`:

| `what` | |
|---|---|
| `on`, `off` | Somebody mounted or left the saddle |
| `jump`, `land` | |
| `refuse` | It does not go on. `by` says in front of what |
| `crash` | It ran into something, with `speed` |
| `rear`, `throw`, `trample` | It rears, throws its rider off, runs over `target` |
| `tired` | Out of breath |
| `here`, `appear` | It has come. It took the short cut |
| `fly`, `landed` | |

```lua
on("ride", function(ev)
    if ev.what == "refuse" or ev.what == "rear" then audio:play("neigh", { pos = ev.who:bone("head") }) end
end)
```

If the character of the animal has clips called `rear`, `hurt` and `graze`, they are used. [Clips of animals](beasts.md#clips) are short to write.

## Hooves

Every footfall is a [`step`](scripting.md#events) event, so the rhythm is always that of the legs. `hoof` turns it into sound:

- `hoof = "hoof"` names a [striker](sound.md) in `sound.toml`. What is under the hoof decides how it sounds: grass, planks, stone.
- `hoof = { soft = "hoof_grass", hard = "hoof_stone" }` are two sounds, one for terrain and one for things that lie or are built on it.

## Fighting

```lua
local me = combat.fighter(hero, { hp = 100, team = "hero" })
-- in tick, while riding
if input:pressed("attack") then horse:strike(me, { clip = "slash", damage = 17 }) end
```

The [attack](scripting.md#skaldcombat) is the same as on foot. The upper body strikes, the legs stay in the stirrups, the left hand holds the reins, and speed adds damage. The clip should be one that works from above.

Whoever staggers in the saddle falls off. Without `skald/combat`, set how hard a [hit](physics.md#hits) must be for that: `unseat = 3` in `[hit]` of the rider's character file. An animal that is brought down takes its rider with it. An animal with `trample` runs over everybody in front of it. `h.friends = function(e) return … end` names those it spares.

## Fear and falling

`h:scare(k, from)` frightens the animal, for example with an explosion or a wolf. How it takes that depends on its trust:

- **More than 0.75:** it rears and stays.
- **Less:** it rears and bolts for two and a half seconds, away from `from`. Nobody steers meanwhile.
- **Less than 0.35:** it also throws its rider off.

`k = 1` is enough for an animal with little trust, one with much of it needs more. Trust grows while somebody rides, by 1 in half an hour, and with `h:calm(0.05)` when somebody strokes or feeds it. With `throws = false` the rider never falls.

## Flying

**Animals with wings** walk like others and have [`[beast.wings]`](beasts.md#wings). `jump` from a trot, a gallop or on the way down takes off. Holding `jump` climbs, holding the key for down sinks and lands. Without the stick they glide.

**Free-body creatures** such as dragons and serpents have no legs in the engine's sense and are always in the air. They need [`[seat]`](scene-format.md#free-body-creatures) in their character file, and `length` in the options. When nobody pushes the stick near the ground, they lie still, and one can get off.

Both rise over hills and turn away upwards from walls before they hit them.

Fins, jaws and wings of a free body are yours to move with [`e:turn`](scripting.md#characters). The script of `reiten` lets the fins of a serpent beat with its speed.

## With several players

With a [server](networking.md#moving-the-own-figure), the animal becomes the figure of its rider. It then answers at once, like a figure on foot:

```lua
local function of(e)
    local h = mount.of(e)
    if not h then
        h = mount.new(e)
        net.keep(e, h.s)              -- takes back what it remembers when the server corrects it
    end
    return h
end
net.move(function(e, input, dt)
    if e.pace then of(e):control(input, dt, input.yaw) else walk(e, input, dt) end
end)
```

- Mounting is decided by the server. After `h:board(p.figure)` set `p.figure = h.e` there, and after the event `off` set it back to `ev.rider`.
- Both the people and the animals have to be [shared](networking.md#thingname-shared-entities). Who sits where, and falls, is then seen by everybody.
- Fear, trust, trampling, following and coming when called are decided by the server. Strokes from the saddle start when the server has seen them.

## In a save

Who sits on which animal, the place of the animal, its trust, its breath and whether it follows somebody are in every [save](saving.md). The animal needs a name for that. Call `mount.new` as at the start of the scene.

## Two examples

**A whistle that costs trust.** Whoever calls all the time gets a horse that takes its time, and an apple makes up for it. This stands beside `tick` in the script [above](#a-horse-in-a-new-game):

```lua
local bag = { apples = 3 }
local function whistle()
    horse.trust = math.max(horse.trust - 0.02, 0)
    if rand() < horse.trust + 0.3 then horse:call(hero) else horse:show("rear") end
end
local function feed()
    if bag.apples == 0 or horse:distance(hero.pos) > 2.5 then return end
    bag.apples -= 1
    horse:calm(0.05)
    horse:show("graze")
end
```

**A messenger who is not a player.** A second horse with a rider follows a list of places, waits at the end and rides back. `h:go` wants a direction for every step:

```lua
local rider, post = world:find("rider"), mount.new(world:find("post_horse"), { throws = false })
local WAY = { v3(40, 0, -10), v3(80, 0, 20), v3(60, 0, 60) }
local at = 1

function start() post:board(rider, 0) end          -- sits from the first picture on
on_tick(function(dt)
    local way = flat(WAY[at] - post.e.pos)
    if vector.magnitude(way) < 3 then
        at = at % #WAY + 1
        return
    end
    post:go(vector.normalize(way), dt, { sprint = vector.magnitude(way) > 25 })
end)
```

It jumps over a trunk that lies across the way, as the horse of the player does, and the event `ride` with `what = "refuse"` says when it cannot go on.

## Checking it

```sh
skald check                                            # says so if the saddle or an option is wrong
skald describe                                         # where the horse is and who is near
skald eval "local h = require('skald/mount').of(world:find('horse')) return { h.mode, h.trust, h.s.speed, h.e.pace }"
skald press sprint --move "0;1" --frames 120           # two seconds of gallop
skald strip --auto --code "require('skald/mount').of(world:find('horse')):board(world:find('hero'))" --at hero
```

`h.e.pace` names the gait: `stand`, `walk`, `trot`, `canter`, `gallop`, `air`. If the legs slide, `skald anim slide horse` measures it.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| `skald/mount: 'horse' has no saddle. Add [beast.seat] to its character file` | The section is missing, or it is a free body: that one needs `[seat]` |
| `skald/mount.new needs an animal, see riding.md` | `world:find` found nothing, or an entity with `model` instead of `character` |
| `skald/mount has no option '…', see riding.md` | A typing error, or a function in the options. `friends` is set on the mount: `h.friends = …` |
| `skald/mount: steer = "…" is not known, use "camera" or "reins"` | Only these two exist |
| E does nothing | Too far away: `reach` plus the radius of the animal counts from its middle. Or somebody sits there already |
| It does not gallop or jump | The action `sprint` or `jump` does not exist in this game. An action that is missing counts as not pressed, without an error |
| It stops in front of every fence | It is higher than `high`, or the collider is a box that is larger than the model. `skald eval "world.show_physics = true"` shows it |
| It stops at the shore | It cannot swim and the water is deeper than `wade`. Give it [`[beast.water]`](beasts.md#water) |
| It comes to a halt although a script steers it | After 8 steps without `control` or `go` the reins count as let go. Call one of them in every step, not once |
| It does not come when called | Further away than `far`, or 7 seconds without getting nearer: then it appears `near` metres away, but only where nobody looks and the ground is even. On a narrow ledge there is no such place |
| The camera stays far away after a fall | `h:look` was not called with the camera that you use |

## What it costs

Each mount looks along its way with a ray and a few heights of the ground per step. An animal that stands or grazes does not do that. What costs more is the animal itself, its legs and its fur: see [Animals](beasts.md).

## What to know

- Recorded clips of a rider are not shown in the saddle, only those with [key poses](animation.md).
- Speeds should fit the size: a pony gallops at 8, a wolf with a small rider at 10. If the legs look hurried, lower `gallop`.
- A `[place]` or `[[scatter]]` without `collider` is air, for horses as well. Give a fence a collider, or it runs through.

## Further

- [Animals](beasts.md): skeleton, gaits, clips, swimming, wings
- [Companions](companions.md) and [Behaviour](ai.md) for animals that decide themselves
- [Physics](physics.md#ragdolls) for falls and hits
