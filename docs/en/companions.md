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

## What it does by itself

- It follows at an angle behind the player, several of them in rows of two, and runs when it falls behind. While the player stands still it stands too, and looks where something stirs.
- When the player walks towards it, it steps aside, and in a narrow corridor it walks ahead until there is room.
- When it cannot keep up, further than `catch_up` metres or without a way for five seconds, it appears behind the player, but only if nobody can see it vanish or appear.
- It fights enemies that come within `guard` metres of the player, and comes back when they run further. An archer does not shoot while the player stands in the line of fire.
- When it is hurt and the player stops beside it, it holds still, so that the player can heal it.

It belongs into the main file of the scene and not into a [zone](scene-format.md#zone-parts-of-a-large-world), which takes its things along when it goes.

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

`ai.order` returns how many heard it, and takes the name of a [squad](ai.md#squads-and-turns) as well. Orders and stances are part of a [save](saving.md). A companion that is down keeps them for later. In a network game minds think on the server: a player's order goes there as a [message](networking.md#messagename-remote-calls), and `ai.order` on a client does nothing and returns 0.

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
