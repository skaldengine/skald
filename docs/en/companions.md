# Companions

Somebody who comes along: follows the player, fights at their side, waits when told to, steps out of the way and can be healed. A companion is a mind from a text file, like every other [character that thinks](ai.md#behaviour-as-a-text-file).

```toml
# minds/runa.toml
like = "companion"
hp = 80
guard = 14
[clips]
calm = "stand"
combat = "fight"
hurt = "hit"
death = "die"
[down]                      # falls down instead of dying
clip = "lie"
up = "get_up"
[[attacks]]
clip = "slash"
damage = 13
reach = [0.8, 1.9]
```
```toml
# scenes/road.toml
[nav]
[[entity]]
name = "runa"
character = "runa"
pos = [2, 0, 3]
parts.mind = { is = "runa" }
parts.use = { text = "Wait / come along" }
```

That is all it takes. With the part [`use`](building-blocks.md#use) the player can tell it to wait and to come along again. From a script it is `ai.companion(e, { … })` with the same keys.

The clips have to exist in the `anims/` file of the character: [Your first character](first-character.md) makes a bearing, a blow and a fall from nothing. With no clips and no attacks at all, somebody still comes along:

```toml
# minds/runa.toml, the smallest one
like = "companion"
```

If the figure should follow without any will of its own, such as a cart or a sheep on a rope, [`e:go_to`](ai.md#walking-ego_to) in a script is less work. A companion that is played by another person is a [player](networking.md).

## Step by step

Start with the smallest file, let `skald dev` run, and add one thing after the other. Minds are read again when the file is saved.

| Step | Add to `minds/runa.toml` | What you see |
|---|---|---|
| 1 | `like = "companion"` | Runa walks behind you, 1.6 m back and 1.3 m to the side, and stops when you stop |
| 2 | `[clips]` with `calm` and `combat` | Another bearing as soon as an enemy is known |
| 3 | `[[attacks]]` | They go for enemies within 12 m of you, and come back afterwards |
| 4 | `stance = "defend"` | Now only for those who strike one of you, or whom you strike |
| 5 | `[bow]` and `arrow` as for an [archer](ai.md#archetypes) | An arrow from more than 7 m, the blade when somebody is closer. No shot while you stand within 0.6 m of the line |
| 6 | `[down]` | At 0 health they lie down, and get up when you stay beside them for 3 s |
| 7 | `mends = 1` | 1 health per second while all is calm |

## What it does by itself

- It follows at an angle behind the player, several of them in rows of two, and runs when it falls behind. While the player stands still it stands too, and looks where something stirs.
- When the player walks towards it, it steps aside, and in a narrow corridor it walks ahead until there is room.
- When it cannot keep up, further than `catch_up` metres or without a way for five seconds, it appears behind the player, but only if nobody can see it vanish or appear.
- It fights enemies that come within `guard` metres of the player, and comes back when they run further. An archer does not shoot while the player stands in the line of fire.
- When it is hurt and the player stops beside it, it holds still, so that the player can heal it.

It belongs into the main file of the scene and not into a [zone](scene-format.md#zone-parts-of-a-large-world), which takes its things along when it goes.

The numbers behind it, which are fixed:

| | |
|---|---|
| Place behind the player | Rows of two: 1.6 m further back and 1.3 m further out per row |
| Stops, starts | Within 3.2 m of a standing player it stops, and starts again beyond 5.5 m |
| Steps aside | Somebody who comes towards it with 0.5 m/s or more, on a line less than 0.85 m beside it |
| Appears behind the player | 8 m back, at least 5.5 m away, and only if both places are out of sight of every player |
| Attacked, or attacking with the player | Somebody counts as an enemy of both for 12 s after the last blow, also with `"defend"` |
| Holds still to be healed | Within 2.2 m of a player who moves slower than 0.4 m/s |
| Sees | 160° wide, 26 m far, unless `senses` says something else |

## Keys

Beside those of [every mind](ai.md#mindsnametoml):

| Key | Default | Meaning |
|---|---|---|
| `of` | the nearest player | Name of the character it follows |
| `team` | `"player"` | Has to be the team of the one it follows |
| `attacks` | none | Blows, as for a guard. Without `attacks` and `bow` it only comes along |
| `bow`, `arrow`, `cover`, `duck` | none | As for an archer. With `attacks` too it shoots from a distance and draws the blade when somebody gets close |
| `speed`, `walk` | 4.8, 1.6 | m/s when it runs, and when it takes its time |
| `guard` | 12 | Enemies this close to the player, or to the place where it waits, are its business |
| `stance` | `"guard"` | Whom it attacks without being told: `"guard"` everybody in range, `"defend"` only who attacks it or the player and whom the player attacks, `"passive"` nobody |
| `order` | `"follow"` | How it begins: `"follow"` or `"wait"` where it stands |
| `catch_up` | 40 | Appears behind the player when it is further away than this. 0: never |
| `begs` | 0.4 | Below this share of health it says `"hurt"` and holds still beside the player |
| `mends` | 0 | Health per second while all is calm |
| `combo`, `rest`, `ring`, `retreat`, `stalk` | as for a guard | |

### `[down]`

With this table it goes down instead of dying. It lies there, nobody attacks it, and whoever it follows helps it up by standing beside it. When nothing is going on, other companions do that too. Without the table it dies like everybody else.

| Key | Default | Meaning |
|---|---|---|
| `clip` | none | How it lies there |
| `up` | none | How it gets up |
| `aid` | none | How a companion helps somebody up |
| `help` | 3 | Seconds somebody has to stand beside it |
| `share` | 0.4 | With this share of its health it gets up |
| `bleeds` | 60 | Seconds until it dies if nobody comes. 0: never |

Somebody helps when they stand within 1.8 m and move slower than 0.6 m/s. Leaving early does not lose everything: the progress runs back as fast as it came. `bleeds` counts only while nobody helps. Other companions come from up to 15 m, one for each who is down. While lying there the character cannot be hit and is not in the way of anybody. When it stands again nothing hurts it for 1.2 s.

## Orders

```lua
local ai = require("skald/ai")
ai.order("runa", "wait")                                -- one of them, by name or entity
ai.order(ai.company(hero), "follow")                    -- everybody who follows the hero
ai.order(ai.company(hero), "go", v3(4, 0, -8))          -- go there and wait. Several stand around it
ai.order(ai.company(hero), "attack", world:find("troll"))
ai.order("runa", "passive")
```

| Order | What it does |
|---|---|
| `"follow"` | Come along |
| `"wait"` | Stay here |
| `"go"`, place or thing | Go there and stay |
| `"attack"`, character | This one before all others, however far away, until it falls or has been lost for 8 seconds. Then the last order holds again |
| `"guard"`, `"defend"`, `"passive"` | Another `stance` |

`ai.order` returns how many heard it, and takes the name of a [squad](squads.md) as well. Orders and stances are part of a [save](saving.md). A companion that is down keeps them for later. In a network game minds think on the server: a player's order goes there as a [message](networking.md#messagename-remote-calls), and `ai.order` on a client does nothing and returns 0.

Several companions sent to one place stand 0.9 m around it. Whoever cannot get there stays where the way ended. An attack order to somebody who is dead or who is the player is ignored.

## Healing

`ai.heal(e, amount)` heals whoever it is, a fighter of [`skald/combat`](scripting.md#skaldcombat) or a thing with the part [`health`](building-blocks.md#health), and returns how much of it was needed. Somebody who is down gets up at once. In a network game this too is for the server.

```lua
-- parts.use = { text = "Bandage", sends = "bandage" }
on("bandage", function(ev)
    if store.herbs > 0 and ai.heal(ev.who, 40) > 0 then store.herbs -= 1 end
end)
```

If the part `use` has a `run` or `sends` of its own, as here, using it does not change the order.

## Events

| Event | When | Values besides `me` and `who` |
|---|---|---|
| `ai:order` | it was told something | `order`, `pos`, `foe` |
| `ai:say` | | `what`: `"hurt"`, `"down"` |
| `ai:down`, `ai:up` | it falls, it stands again | `by`: who did it, who helped |
| `ai:healed` | `ai.heal` helped | `amount`. `me` is nil for somebody without a mind |
| `ai:caught_up` | it appeared behind the player | `pos` |

`me.down.help` goes from 0 to 1 while somebody helps, for a ring on the screen:

```lua
function draw()
    for _, me in ai.company() do
        if me.down then
            local x, y, seen = ui:project(me.e.pos + UP)
            if seen then ui:ring(x, y, 40, 5, me.down.help, { 1, 0.9, 0.6, 1 }) end
        end
    end
end
```

`skald ai who runa` says what it is doing and why, its `order` and `stance`, and why an enemy is none of its business.

## Worked example: two companions and a wheel of orders

Runa fights with the sword, Tjark with the bow. One key makes both wait or come along, another sends them at whoever the camera looks at, a third gives a bandage.

```toml
# minds/tjark.toml
like = "companion"
hp = 60
stance = "defend"
mends = 0.5
arrow = "arrow"
[bow]
clip = "shoot"
damage = 16
range = [7, 28]
[clips]
calm = "stand"
combat = "aim"
hurt = "hit"
death = "die"
[down]
clip = "lie"
up = "get_up"
aid = "kneel"
share = 0.5
```

```toml
# input.toml, add at the end
[[action]]
name = "rally"
keys = ["KeyQ"]
pad = ["DPadDown"]
[[action]]
name = "sic"
keys = ["KeyF"]
pad = ["DPadUp"]
[[action]]
name = "bandage"
keys = ["KeyB"]
pad = ["DPadLeft"]
```

```lua
-- scripts/road.luau, in addition to what moves the player
local ai = require("skald/ai")
local combat = require("skald/combat")
local hero = world:find("hero")
store.bandages = store.bandages or 3

-- The enemy closest to the middle of the view
local function target()
    local best, near = nil, 20
    for _, f in combat.list do
        if f.team ~= "player" and not f:dead() then
            local a = math.abs(wrap(yaw_to(hero.pos, f.e.pos) - hero.yaw))
            if a < near and dist(hero.pos, f.e.pos) < 25 then best, near = f.e, a end
        end
    end
    return best
end

local function orders()
    local all = ai.company(hero)
    if input:pressed("rally") and #all > 0 then
        ai.order(all, if all[1].data.order == "wait" then "follow" else "wait")
    end
    if input:pressed("sic") then
        local t = target()
        if t then ai.order(all, "attack", t) end
    end
    if input:pressed("bandage") and store.bandages > 0 then
        for _, me in all do
            if dist(me.e.pos, hero.pos) < 2.2 and ai.heal(me.e, 40) > 0 then
                store.bandages -= 1
                return
            end
        end
    end
end
```

Call `orders()` in the `tick` of the script. Then give the two a voice, so that the player knows without looking:

```lua
on("ai:order", function(ev)
    if ev.order == "attack" then audio:play("yes", { pos = ev.who.pos }) end
end)
on("ai:say", function(ev)
    if ev.me.company and ev.what == "down" then audio:play("help", { pos = ev.who.pos }) end
end)
```

## Checking it

```sh
skald ai list
skald ai why runa
skald eval "require('skald/ai').order('runa', 'wait')"
skald ai show paths,senses
```

`why` answers with sentences, `who` has the options with their scores. For a companion that waits it has this shape:

```json
{ "name": "runa", "kind": "companion", "level": "calm", "doing": "wait", "why": "waits",
  "order": "wait", "stance": "guard", "going": "",
  "options": [
    { "name": "wait", "depth": 1, "score": 0.3, "why": "waits" },
    { "name": "follow", "depth": 1, "score": 0, "why": "was told to wait" }
  ] }
```

A [bot](testing.md) can test that nobody is left behind: `ai.company(hero)` gives everybody who follows, `me.e.pos` where they are, `me:doing()` what they do.

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| It stands where it was put | `skald ai who runa`: `there is nobody to follow` means that no player was found. Name one with `of`. Is there a `[nav]` in the scene? |
| It follows, but attacks nobody | No `attacks` and no `bow`, or `stance` is `"passive"`, or the enemies are more than `guard` metres from the player |
| It attacks the player's friends, or is attacked by them | `team` of the companion and of the player are not the same. The default is `"player"` |
| It never appears behind the player | The place where it stands or the one behind the player can be seen. Turn the camera, or raise `catch_up` |
| It dies in spite of `[down]` | It lay there for `bleeds` seconds. 0 switches that off |
| It does not get up | Somebody has to stand still beside it, within 1.8 m |
| Pressing the use key does nothing | `parts.use` has a `run` or `sends` of its own, or somebody else than the one it follows used it |

| Message | |
|---|---|
| `minds/runa.toml: stance cannot be 'aggressive'. There are: guard, defend, passive` | The same exists for `order` with `follow, wait` |
| `ai.order: there is no order 'stay'. There are: follow, wait, go, attack, guard, defend, passive` | |
| `ai.order(…, "attack", who) needs somebody to attack` | The third value has to be an entity, not a name |
| `ai.order(…, "go", place) needs a place or a thing` | |

What it cannot do: a companion does not ride along on a [mount](riding.md) by itself, and it does not talk. Lines belong into a [dialogue](dialogue.md), barks into `skald/lines`, see [Residents](residents.md).
