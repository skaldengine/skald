# A world that stays

A server usually begins anew every time. With a folder for its world it goes on where it stopped: what people built and broke, what each of them owns and where they stood. It saves while it runs, it recognises everybody who comes back without a password or an account, and some of them may keep order.

This is for a village that friends share for months, for a survival server, for an open world with some 60 people. For rounds that begin anew see [Matches](matches.md), for the network itself [Playing together](networking.md).

```sh
skald host --world worlds/home                    # makes the folder the first time, goes on in it every other time
"./My Game Server" --world worlds/home            # the same with a finished server
skald play --host --world home                    # play yourself, in a world among your saved games
```

```lua
net.host({ world = "home" })                      -- the same from a menu. If the world exists already, it is loaded
```

It needs a [`net.toml`](networking.md) with `model = "server"`, and nothing else.

## A garden that stays

A whole game to try it with: everybody has a few seeds, E plants a tree, trees grow, also while nobody is there, and whoever comes back stands where they left and has the seeds they had.

```sh
skald new garden --kind thirdperson
cd garden
```

```toml
# net.toml
players = 8

[world]
every = 10                   # seconds between two saves

[thing.person]
match = "tag:person"
fields = { seeds = "0..99" }
[thing.tree]
match = "tag:tree"
```

In `scenes/start.toml` take out the entity `hero`: figures come when somebody joins. The script is this one alone:

```lua
-- scripts/start.luau
local net, view = require("skald/net"), require("skald/view")
local GROW = 1 / 600                              -- of its full size in each second: ten minutes

net.on("join", function(p)
    local kept, last = p.kept, p.last
    kept.seeds = kept.seeds or 5                  -- only on the first visit
    local at = if last and last.scene == world.scene then last.pos else v3(1.2, world:ground(1.2, 21), 21)
    p.figure = world:spawn({ character = "wanderer", pos = at, tags = { "person" } })
    p.figure.net.seeds = kept.seeds
end)

local function grow(secs)
    for _, tree in world:all("tree") do
        tree.scale = math.min(tree.scale + secs * GROW, 1)
    end
end
local function plant(p)
    if p.kept.seeds == 0 then return end
    p.kept.seeds -= 1
    p.figure.net.seeds = p.kept.seeds
    local at = p.figure.pos + dir_of(p.figure.yaw) * 1.5
    at = v3(at.x, world:ground(at.x, at.z), at.z)
    world:spawn({ model = "tree0", pos = at, scale = 0.05, tags = { "tree" }, save = true })
end

net.move(function(e, input, dt)
    local ahead = dir_of(input.yaw)
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    if vector.magnitude(way) < 0.1 then
        e.vel = v3()
        return
    end
    turn(e, yaw_to(v3(), way), 620, dt)
    e.vel = vector.normalize(way) * (if input:down("sprint") then 5.2 else 3.4)
end)

function start()
    if net.world and not net.world.new then grow(net.world.away) end
end

local mine, eye = nil, nil
function tick(dt)
    if net.server then
        grow(dt)
        for _, p in net.players do
            if p.figure and p.input and p.input:pressed("use") then plant(p) end
        end
    end
    local e = net.me and net.me.figure
    if e and e ~= mine then
        mine, eye = e, view.new("third", e, { dist = 4.6, pitch = 14 })
    end
    if eye and mine.alive then eye:tick(dt, input) end
end
function draw()
    if mine and mine.alive then ui:text(40, 60, `{mine.net.seeds} seeds`, { size = 28, shadow = 0.8 }) end
end
```

```sh
skald play --host --local --world home            # plant two trees, close the window
skald play --host --local --world home            # they are there, larger, and three seeds are left
```

Three things make it stay: `save = true` for what a script makes, `p.kept` for what belongs to a person, and the figure that is made anew in `join` at `p.last`. With `skald host --world worlds/home` the same runs without a picture.

## What stays

**The world.** Everything that is in a [saved game](saving.md) of this scene, `store` included, and what happened in scenes and zones that nobody sees at the moment, as with `remember = "all"`. Things that a script made come back if they were made with `save = true`.

**Everybody who was ever there.** Name, time played, rights, where their figure stood, and what your script puts into `p.kept`. That is a table for each player, like `p.data`, but it is still there on the next visit and after a restart. Only the server has it. It takes numbers, texts, booleans and tables of them.

```lua
local net = require("skald/net")
net.on("join", function(p)
    local kept = p.kept
    kept.gold = kept.gold or 10                   -- the first time there is nothing in it
    kept.bag = kept.bag or { "torch" }
    local at = p.last and p.last.scene == world.scene and p.last.pos or v3(0, 0, 0)
    p.figure = world:spawn({ character = "hero", pos = at, tags = { "player" } })
    p.figure.net.gold = kept.gold                 -- what others may see goes into net.toml
end)

function buy(p, price, what)
    if p.kept.gold < price then return end
    p.kept.gold -= price
    table.insert(p.kept.bag, what)
end
```

Do not give the figure of a player `save = true`: it would stand there without its player after a restart. Make it in `join`, as above. In `start()` it says `world.restored` when the scene comes out of a save, so do not build things a second time then.

`p.kept` also works without a world that stays. Then it lasts as long as the visit.

| | |
|---|---|
| `p.kept` | Server: what stays of this player. A change of the scene does not touch it either |
| `p.last` | Server: `{ scene, pos, yaw }`, where the figure stood when this player was last here, `nil` on the first visit |
| `p.key` | Server: a text that always means the same person in this world, whatever name they choose. `nil` without a world that stays |
| `p.rank` | Everywhere: `"player"`, `"helper"` or `"host"`, see [Who may do what](#who-may-do-what) |
| `net.world` | Server: `nil` without such a world, otherwise `name`, `new` (it begins right now), `age` (seconds it has run in all), `away` (seconds it stood still before this start), `version` (of the save it came from), `people` (how many were ever here), `locked` |

`away` is what lets plants grow while nobody was there: `if net.world and not net.world.new then grow(net.world.away) end`.

## Saving

```toml
# net.toml
[world]
every = 30            # seconds between two saves, 1 to 3600
```

The game does not wait for the disk. If saving fails, because the disk is full for example, the server says so and tries again with the next save. If the last save fails when it stops, `skald host` ends with the error and exit code 1. At the end of a step the engine only notes what is different, another thread makes text of it and writes it. `net.stats().save_ms` tells how long that took. What lies in scenes and zones that nobody is near, and did not change since the last time, is not looked at again. A large [simulation](simulation.md) is the exception: all of it is noted in one step.

The server also saves when it ends: after `quit`, after the command `stop` or `restart`, after Ctrl+C, when a service is stopped or the computer shuts down. If it crashes, or the power fails, what happened since the last save is lost, at most `every` seconds.

**The world and its people never drift apart.** Somebody takes ten coins out of a chest, and the computer dies in the middle of saving: after the restart the coins are in the chest or in the bag, not in both and not in neither. Everything goes back to the same save.

`on("saving", f)` comes before each save, with `e.slot == "world"`, to put into `store` what is only in variables.

If something in `store` or `p.kept` gets another meaning in a new version of your game, raise `version` in `[save]` and add steps to [`scripts/migrate.luau`](saving.md#a-new-version-of-the-game). The same file lifts saves and worlds. What belongs to people is under `people`:

```lua
return {
    [2] = function(store) store.doors, store.gates = store.gates, nil end,
    people = {
        [2] = function(kept) kept.gold *= 10 end,
    },
}
```

People who were away for a long time are lifted from the version they were last here with.

### The folder

| | |
|---|---|
| `world.save`, `world.bak` | The world, and the save before |
| `players/<key>.save`, `.bak` | One file for each person |
| `server.key` | Who the server is. Keep it to yourself. With another key invitations that you sent are void, and the server recognises nobody |
| `world.lock` | Only one program at a time can use the folder |

- **Backup**: stop the server and copy the whole folder. On Linux `backup.sh` of a [finished server](your-own-server.md#back-it-up) does it while the server runs.
- **A new world with the same people**: delete `world.save` and `world.bak`.
- **Somebody begins anew**: stop the server and delete their file in `players/`. The command `people` shows how its name begins.
- **To another computer**: take the folder along. In a [room](networking.md#rooms) even the code stays the same.

`net.host({ world = "home" })` and `--host --world home` keep it in `worlds/home` in the [folder of the saves](saving.md#files).

## Who somebody is

Every computer that plays makes a key for itself, `player.key` in the folder of the saves, without asking anybody. That is all it takes: no password, no e-mail address, no account, and no other computer that would have to know about it.

The key never leaves the computer. A server gets something that is computed from it and from its own key. It is different for every server, so nobody who runs one server can come in as you on another, or find out that the same person plays on both. The server does not even store that, only a number made from it. It is asked for only by a server with a world that stays.

- The key belongs to a computer, not to a person. To be the same person on a second computer, copy `player.key` there. Whoever has the file is you.
- If it is lost, the server takes you for somebody new. Whoever runs the server can give you your things back: with the server stopped, rename the old file in `players/` to the name of the new one.
- A second window on the same computer is somebody else, and so is the second person at a [split screen](networking.md#two-people-at-one-computer), each always the same.
- If the same person joins once more from another computer, that one gets the place and the figure, and the first connection ends.
- Names are free. Two people can have the same one, so scripts should use `p.key` for whatever counts.

## Who may do what

| | May |
|---|---|
| `player` | Play |
| `helper` | Remove and ban players, lock the door |
| `host` | Everything: also name helpers and hosts, save, restart and stop the server |

Whoever plays on the computer of the server is always a host. For a server without a player `skald host` prints a line like `{"event":"claim","code":"k7m2px9q",…}` as long as the world has no host. Whoever sends the command `claim k7m2px9q` in the game becomes one, and the code is used up.

| Command | From | |
|---|---|---|
| `help` | helper | The commands you may use |
| `who` | helper | Everybody who is here: place, name, rights, ping, time played, key |
| `people [TEXT]` | helper | Everybody who was ever here, the latest first, or those with TEXT in their name |
| `kick NAME [WHY]` | helper | Remove somebody. They may come back |
| `ban NAME [30m\|12h\|7d] [WHY]` | helper | Remove somebody and keep them out, without a time for good. It counts for the person and for the internet address they had |
| `unban NAME`, `bans` | helper | Let somebody in again, and who is kept out why, by whom and for how long |
| `lock`, `unlock` | helper | Only people who have been here before may join, or everybody |
| `helper NAME`, `host NAME`, `demote NAME` | host | Give these rights to somebody, who does not have to be here, or take them away |
| `save` | host | Save now |
| `restart` | host | Save, read all files of the game again and go on. Everybody stays and is back within a few seconds, as long as they have the same files as the server |
| `stop` | host | Save and end the server |

A name with a space goes into quotes: `kick "Old Bob" enough now`. If several people have the same name, the answer lists what to say instead: `#3` is the place, `k7m2px9q` the beginning of a key. A helper cannot remove another helper or a host.

`restart` and `stop` work with `skald host` and a finished server. In a game with a picture close the game.

**From the console** of the server every line that begins with `/` is such a command: `/who`, `/ban Bob 7d`. The answer comes as `{"answer":"…"}`. Everything else is as described under [Commands](networking.md#commands): `stats`, `quit`, and Luau.

**From the game** your script passes them on. The engine shows nothing by itself:

```lua
function entered(line)                            -- what somebody typed into your chat
    if line:sub(1, 1) == "/" then net.command(line) else net.send("chat", line) end
end
net.on("answer", function(text) show(ui:plain(text)) end)    -- only to whoever asked
```

The server checks who asks, so it does no harm if the script of a player tries it. For a rule of your own use `p.rank` on the server: `if p.rank == "player" then return end`.

`net.kick(p, text, { ban = seconds })` and `net.pardon()` from a script are kept as well.

## Around the clock

A finished server is made with [`skald build --server linux`](shipping.md#a-server-by-itself). It comes with a script that turns it into a service on a rented computer. The service starts with the computer and comes back after a crash. [A server of your own](your-own-server.md) shows it step by step, with the firewall, updates and backups.

The script saves the world and replaces the server when there is a new version of the game. The players need the new version too, because the engine compares the files. A server that is stopped says goodbye, so everybody has to join again.

After the command `restart` nobody has to: they see the world stand still for a moment and play on. After a crash it is the same with a few seconds more, if the server is back within `grace` seconds (60, see [`net.toml`](networking.md#nettoml)). Where they stood and what they own is as in the last save.

## Checking it

The server prints a line of JSON for everything that happens. With a world the first ones look like this:

```console
{"event":"open","game":"garden","join":"192.168.1.20#…","scene":"start","world":{"name":"home","new":true,"people":0}}
{"event":"claim","code":"k7m2px9q","text":"nobody is a host of this world yet: who sends the command 'claim CODE' in the game is"}
{"event":"join","name":"Ada","player":1}
```

`"new":false` and the number of `people` say that it took up the old world. Then, typed into its console:

```console
/who
{"answer":"#1 Ada, host, 24 ms, 3.2 h in all, k7m2px9q"}
stats
print(net.world.age, net.world.away)
/save
{"answer":"the world is being saved"}
```

Try the case that hurts before others do: join, change something, wait for longer than `every`, end the server the hard way (`kill -9`, or the task manager), start it again. Everything up to the last save has to be there.

## When something is wrong

| Message or sight | What to do |
|---|---|
| `the world in … already runs in another program, close that first` | One folder, one program. A server that hangs still holds it |
| `the world in … was saved by a newer version of the game, update the game first` | `version` in `[save]` of `game.toml` is lower than in the save |
| `scripts/migrate.luau has no step [3] for the world 'home'` | You raised `version` without saying what has to be done. A step that does nothing is `[3] = function() end` |
| `world = "my home": use up to 40 letters, digits, - and _` | No spaces in the name. `skald host --world` takes a folder, and that may be called anything |
| `a world that stays does not exist with model = "rollback": there no computer is the server` | Use `model = "server"` |
| `[world] every = 0: possible are 1 to 3600 seconds` | |
| `p.kept: only the server knows it. Send what a player may see, or put it into [thing.…]` | The script read it on a client. Ask `if net.server` first, and show a field of the figure |
| `there is no command 'who?', 'help' lists them`, `only a host may use 'stop'` | The answer to a command, only for whoever sent it |
| What somebody built is gone after a restart | It came from `world:spawn` without `save = true` |
| Things stand there twice after a restart | `start()` built them again. Ask `if not world.restored then … end` |
| A figure without a player stands there | It was made with `save = true` |
| Everybody is new and has nothing | `server.key` is missing: the folder was copied without it, so nobody is recognised |

## Sixty people

One server can hold up to 64 people. What matters then:

- **The line.** 60 people with the usual `budget = 64` can need 31 Mbit/s of upload. `budget = 32` and `send = 20` are enough for most open worlds and halve it. See [Many players](networking.md#many-players).
- **`range`** for everything in `net.toml`. People at different ends of the world then cost each other nothing.
- **Zones.** They are loaded on the server around every figure. 60 people in 60 places keep that many zones in memory, 60 people in one village only one.
- **The steps.** `tick = 30` halves the work of the server. Characters of players are computed again for every input, so people cost more than animals or things that lie around.
- **A relay** passes on 1500 kB per second for each room by default. When the relay as a whole is close to its limit, all rooms opened from one address together get at most a quarter of it. For 60 people through a [room](networking.md#rooms) raise `--room-rate`, or give the server an address that everybody reaches.
- `per_address = 8` lets in eight people from one house. For a school or a club write 0.

`skald net sim --players 60 --seconds 30` plays it on your computer, with a bot from `bots/` in every client and without graphics, and prints the slowest step and the bytes per person. `players` in `net.toml` has to allow that many. Do that early, with your own scene. Nobody has tried 60 real people yet.

## What it does not do

- One server is one scene at a time for everybody. Large worlds are made of [zones](scene-format.md#zone-parts-of-a-large-world), not of scenes.
- One world is one program. It cannot be spread over several computers.
- With `hand_over = true` nobody takes over a world that stays: it lies on the computer of its host. When the host leaves, the game ends for the others, and the world waits for the next time.
- It does not exist with `model = "rollback"`.
- What a player owns lies on the server. Whoever runs it can read and change it, as always when somebody else is the host.

## Further

- [A server of your own](your-own-server.md): the same on a rented computer, day and night
- [Saving](saving.md): what is in a save, `scripts/migrate.luau`
- [Your first multiplayer game](first-online-game.md) and [Playing together](networking.md)
- [Safety](networking.md#safety): what a player can and cannot do to your world
