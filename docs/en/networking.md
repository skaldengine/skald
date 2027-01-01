# Playing together

A game becomes a multiplayer game with one file, `net.toml`, and a few lines of Luau. The file says what is shared. The engine sends it, hides the delay, checks what clients ask for and lets people join late, drop out and come back.

A game without `net.toml` has no networking: nothing is loaded, no port is opened, and no frame does any work for it.

There are two models. Scripts look the same in both.

| Model | Who computes | For |
|---|---|---|
| `server` | One program decides, the others send their input. Your own figure answers at once and is corrected if the server disagrees, everything else is shown a moment late but smooth. | Up to 64 players, large worlds, competitive games, [worlds that stay](worlds.md) |
| `rollback` | Everyone computes everything. Missing input is guessed, and if a guess was wrong the last moments are computed again. | 2 to 8 players: fighting, racing, co-op |

[Your first multiplayer game](first-online-game.md) builds a small one file by file. The next section takes one that is finished.

## Two of you in five minutes

```sh
skald new mygame --kind arena
cd mygame
skald play
```

*Play* begins a match with five bots. That is already the whole game: with other people nothing else runs, they only take the places of the bots.

**On two computers in the same network**

1. Both need the same files. Copy the folder `mygame` to the other computer, or build the game with `skald build` and copy that. Whoever has other files is shown as *another version* and cannot come in. If it is a [package](packages.md#the-same-packages-on-all-sides) that differs, the message names it.
2. One chooses *Host a game* and is in the [waiting room](matches.md#a-waiting-room). Windows asks once whether Skald may be reached from the network: allow it for private networks. The pause menu shows the address, for example `192.168.1.20`.
3. The other one chooses *Join a game*. The match of the first one is in the list. If it is not, *Type a code or an address* always works. When everybody has pressed Enter, or A on a gamepad, the match begins.

**Without a menu**, for example from a terminal on both sides: `skald play --host`, and `skald play --join 192.168.1.20`.

**Over the internet** most routers let nobody in who was not asked. With a small [relay](#rooms) somewhere that everybody reaches, players meet in a room. Write `relay = "relay.example.org"` into `net.toml` of both copies: *Host a game* then asks where the others are, the waiting room shows a code, and the others type it at *Join a game*. Without a menu: `skald play --host --room --relay relay.example.org` prints a code, and `skald play --join K7M2-PX9Q-R4TB --relay relay.example.org` finds it. Without a relay the host has to forward the UDP port 7461 in the router, or `skald host` runs on a rented computer.

**At one screen** choose *Split screen* and press D-pad right on every gamepad that wants to play. Somebody with keys and mouse is always the first.

**On your own**, to see how it feels over a bad line: `skald net sim --players 4 --loss 5 --delay 80` lets four clients and a server play in one program, `skald test` does the same with the bot in `bots/together.luau`.

What to change first:

| File | |
|---|---|
| `matches/clash.toml`, `hold.toml`, `last.toml` | Players per team, points, time, where they come from. More modes: [Matches](matches.md#modes) |
| `weapons/*.toml` | Damage, rate, spread, recoil, magazine: [Weapons](weapons.md) |
| `scenes/start/walls.toml` | The yard, on a grid of 4 m |
| `scripts/title.luau` | The menu: `net.host`, `net.find`, `net.join`, and nothing else |
| `net.toml` | How many may play and how many may [look on](matches.md#watching-a-match). `with = ["match"]` shares the whole match |

Your own things, a door, a flag, a message, are shared as the next section shows.

## Quick start

```toml
# net.toml in the folder of the game
players = 8

[thing.hero]
match = "tag:player"          # every entity with this tag
fields = { health = "0..100", team = "red|blue" }

[state]
red = "0..99"
blue = "0..99"

[message.throw]
from = "client"
args = ["direction"]
rate = 4                      # per second and player, more is ignored
```

```lua
-- scripts/arena.luau: the same script runs on the server and on every client
local net = require("skald/net")

function start()
    net.state.red, net.state.blue = 0, 0
end

-- A player is here. Only the program that decides hears this
net.on("join", function(p)
    p.figure = world:spawn({ character = "fighter", pos = v3(p.id * 2, 0, 0), tags = { "player" } })
    p.figure.net.health = 100
end)

-- How input moves a figure. Runs on the server for everybody and on each client for its own figure,
-- there again and again if something has to be corrected. Only change the figure in here.
net.move(function(e, input, dt)
    e.vel = v3(input.x, 0, -input.y) * 5
    if input:pressed("jump") and e.grounded then e.jump = 7 end
end)

function tick(dt)
    if net.me and net.me.figure then follow_with_camera(net.me.figure) end
    if input:pressed("attack") then net.send("throw", net.me.input.dir) end
end

net.on("throw", function(p, dir)
    if not p.figure then return end
    world:spawn({ model = "ball", pos = p.figure.pos + UP, tags = { "ball" } }):push(dir * 14)
end)
```

```sh
skald net sim --players 4 --loss 5 --delay 80     # four clients and a server in one process, no graphics
skald host --scene arena                          # a server without graphics
skald play --scene arena --join 127.0.0.1         # a player
skald play --scene arena --host                   # a player who is also the server
```

Without a connection the same script runs as if you were alone on your own server: `net.server` is true, `net.me` is player 1. There is no second version of the game for one player.

## `net.toml`

| Key | Default | |
|---|---|---|
| `model` | `"server"` | `"server"` or `"rollback"` |
| `players` | 8 | Most players at once. Up to 64, with `rollback` up to 8 |
| `watchers` | 0 | Places for people who only watch, besides `players` and at most 64 together with them. Only with `server`. See [Watching](#watching) |
| `per_address` | 8 | Most players from one internet address, so that one person cannot take all places. This computer does not count. 0: no limit, for example for a school behind one line |
| `tick` | 60 | Steps per second of the server, and of everybody with `rollback` |
| `send` | 30 | Snapshots per second to each client |
| `budget` | 64 | Most kB per second to each client. The engine sends less if the line is worse |
| `buffer` | 0 | Shown delay of other figures in ms. 0: as little as the line allows |
| `rewind` | 250 | How far `net.rewind` looks back at most, ms. A player sees others by their ping plus the shown delay (about 0.1 s) in the past, so 250 is fair up to a ping of 150 |
| `delay` | 1 | `rollback`: steps between a press and its effect. More means fewer corrections |
| `window` | 10 | `rollback`: steps that are guessed at most before the game waits |
| `grace` | 60 | Seconds in which somebody who was cut off finds their place again |
| `hand_over` | false | If the program of the host ends, one of the players goes on as the server. Only with `server`. See [When the host leaves](#when-the-host-leaves) |
| `version` | `""` | Your own version. The engine also compares the text files of the game and of its [packages](packages.md#the-same-packages-on-all-sides) |
| `port` | 7461 | UDP |
| `directory` | `""` | Computer that keeps the list of open games, see [Hosting and finding games](#hosting-and-finding-games) |
| `relay` | `""` | Computer that brings [rooms](#rooms) together, `name` or `name:port`. It is only asked when somebody opens a room or joins one |
| `direct` | true | Whether two players in a room may learn each other's address to play without the relay in between |
| `with` | none | Ready-made parts for modules of the engine: `["match"]` adds what [`skald/match/online`](matches.md#online) shares. An entry of the same name in your file replaces theirs. A part can also be a file of your own, `net/<name>.toml`, or come from a [package](packages.md#what-a-package-adds-to-the-engine) |

### `[thing.<name>]`: shared entities

| Key | Default | |
|---|---|---|
| `match` | required | `"tag:x"`, `"name:x"`, `"model:x"` or `"character:x"` |
| `fields` | none | Own values, read and written as `e.net.<name>`. Types below |
| `send` | everything it has | What of the engine's own state is shared: any of `"pos"`, `"turn"`, `"scale"`, `"clip"`, `"look"`, `"visible"`, `"glow"`, `"tint"`, `"light"`, `"solid"`, `"bones"` |
| `priority` | 1 | Who goes first when the budget is short. Near things and those in front of the player go first anyway |
| `range` | 150 | Metres. Further away a client does not know the entity. 0: always |
| `for` | `"all"` | `"all"`, `"owner"` or `"team"` (entities whose field `team` equals that of the player's figure) |
| `step` | 0.004 | Precision of positions in metres |
| `sight` | false | `true`: whoever cannot see it does not learn where it is, see [Nothing to find behind a wall](#nothing-to-find-behind-a-wall). A number does the same, and further away than so many metres nobody sees it, 5 to 10000 |
| `open` | none | With `sight`: names from `fields` that everybody learns all the same, for example `["team", "score"]` |

An entity that is in the scene file exists on both sides, and only what changes is sent. An entity that the server creates with `world:spawn` appears on every client in range, and disappears when the server removes it. Entities that match nothing are local: use them for effects. As long as a client has heard nothing about an entity of the scene, because it is just joining or because the entity is out of range, `e.net.<name>` is what every field begins with: the lowest number, `false`, the first word or `nil`.

Every client knows the tree of objects from the files. A child that keeps its place below its parent sends nothing, however far the parent moves: share the parent as well, or it stands still for the others. A child sends its place, measured from the parent, once that place, its parent or `active` changes. What moves by itself, such as figures and loose bodies, sends its own place also below a parent. A child that arrives before its parent stays hidden until the parent is there, and a client sees a child only as far as its parents, so give a parent at least the `range` of its children. If the parent is an entity that a script made and that is not shared, the child is sent without a parent, at the right place.

[Zones](scene-format.md#zone-parts-of-a-large-world) come and go on the server around the figure of every player, on a client around its own camera. An entity from the file of a zone can be shared like one from the scene. With `rollback` all zones are there from the start, because everybody has to compute the same.

What [breaks](physics.md#things-that-break), which plants of a [landscape](land.md) are felled and where its ground is [dug](land.md#digging) is decided by the server, for everything that every program has: the scene, its zones and shared entities. A client that calls `smash`, `crumble` or `mend` only pushes pieces that already lie loose. Cracks open for everybody and close when something is mended. Who joins later sees the same holes, cracks and gaps. A [building](physics.md#buildings) comes down when the server says so. A client that calls `world:dig` changes nothing: send the wish to dig as a message. How single pieces fly is computed on each client, so loose debris lies a little differently everywhere: do not let a game depend on it. Things that a script spawned and that are not shared break on each client by themselves. Marks on walls (decals), particles and sounds are local: a script that makes them for everybody sends a message.

The server may go on from a [save](saving.md) or return to a scene it remembers. Everybody then learns which entities of the scene and its zones are gone, and sees what a script had placed with `save = true` if it is shared. What the save of a client says about scenes and zones does not count while it plays in the world of a server, and stays as it was.

Characters bring their animation along. Velocity, walking, jumping, the clip that `e:play` started and its time, the base pose and the look target are shared, and hands and feet are computed on each client. So is the lean of a body that swims, dives or climbs. Where exactly its hands hold on is not sent, they follow the animation. A rope swings with everybody who hangs on it.

Everything else a script changes on an entity stays on the program that did it: `e:paint`, `e:shade`, another `e.model`, faces and speech, wet or dirty skin, effects, [fire](materials.md#fire). Share the reason as a field and let every program draw the consequence. `field` also comes for entities that appear later, so somebody who joins late sees the same:

```toml
[thing.boss]
match = "name:boss"
fields = { angry = "yes/no" }
```
```lua
net.on("field", function(e, name, new)
    if name == "angry" then e.model = if new then "boss_angry" else "boss" end
end)
```

A [simulation](simulation.md) is computed by the server. Everybody else sees the same town or herd, a third of a second later, and what they build or order is a request to the server. Nothing has to be written for it, and `[share]` in the file of the simulation says how much may be sent and what they may ask for: [Several players](simulation.md#several-players). For a very large town, `way = "together"` there lets every program calculate the same simulation from the same commands. With `model = "rollback"` every program runs its own.

In a [2D scene](2d.md) a sprite brings along its picture, the clip and its time, where it faces and how opaque it is, and a [figure of parts](2d.md#figures-of-parts-and-bones) also the motion on top and what a script did with `e:turn`, `e:reach` and `e:part`: up to six turned bones, four goals and any number of parts. `order`, `outline`, `values`, `flash` and `squash` are local. Bodies stand where the server has them. The own figure of a player answers at once if it has `body = { kind = "mover" }` and `net.move` moves it, see [Moving the own figure in 2D](#moving-the-own-figure-in-2d). For a fighting game, where two figures touch all the time, `model = "rollback"` is still the better choice.

#### Nothing to find behind a wall

What a client knows, a changed client can show: enemies behind walls, for example. With `sight = true` the server looks for a line of sight from every player to every such entity and sends only what can be seen. Of the rest a client learns that it exists, whose it is and the fields in `open`. There it is invisible, solid for nobody, and stays where it was last seen; `e.net.hidden` is true.

- Whoever is about to be seen is sent a moment earlier: the server looks from where a player will be in 0.3 s and one ping, from both sides of a corner and from the camera, and keeps showing for 0.8 s. When in doubt, it shows. Nearer than 3 m nothing is hidden.
- Entities whose field `team` equals that of the own figure are always known. So is everything to whom `p.sees_all = true` on the server, to watchers with a free camera, and to the player who takes over with `hand_over`.
- What can be heard has to be told: `net.reveal(e, 1.2, 60)` shows an entity for 1.2 s to everybody within 60 m, with a player instead of metres only to this one, without the third value to all. `net.reveal(e, 0)` forgets who knows it, for somebody who comes back at another place.
- Messages are not filtered: one that carries a position gives it away. `net.send_to(net.known_to(e), …)` reaches those who know where `e` is.
- Solid bodies and the ground hide, loose things and clear glass do not. An entity with the tag `see_through` does not either, for a fence whose collider is a box.
- It costs at most 700 rays per step of the server, however many players there are. Everybody looks around in turn, and further than 80 m away only every second time. What is out of `range` or further than `sight` in metres costs no ray at all.
- `net.see(250)` on the server narrows the view of everybody for this scene, for example because of thick fog, and `net.see()` lifts that again. Somebody in the open 300 m away is then not sent either. `net.knows(p, e)` is true if player `p` learns at the moment where `e` is.

### `[state]`: shared values

Names and types of `net.state`. Only the program that decides may write them, on a client a write does nothing. Everybody can read them, and `net.on("state", f)` tells about changes. What arrives is the latest value: if a value changes and changes back within a few hundredths of a second, some clients see neither. Send a message for something that has to be noticed.

### Types

| Type | Bits | |
|---|---|---|
| `"yes/no"` | 1 | `true` or `false` |
| `"0..100"` | 7 | Whole number in this range |
| `"-90..90 step 0.5"` | 9 | Number in steps |
| `"red\|blue\|none"` | 2 | One of these words, the first is the default |
| `"number"` | 32 | Any number |
| `"direction"` | 24 | Vector of length 1 |
| `"position"` | about 60 | Place in the world, in steps of 4 mm |
| `"vector"` | 96 | Any vector |
| `"entity"` | about 12 | A shared entity, or `nil` |
| `"player"` | 7 | A player, or `nil` |
| `"text 40"` | per letter | Text of at most 40 bytes, without a number 64 |

A value outside its range is clamped, a value of a wrong type is an error that names the field.

### `[voice]`: talking

| Key | Default | |
|---|---|---|
| `to` | `"all"` | Who hears somebody who talks: `"all"`, `"team"` (whose figure has the same field `team`), `"near"` or `"nobody"` |
| `range` | 25 | `"near"`: how far a voice carries, in metres |
| `rate` | 24 | kbit per second and speaker, 8 to 64 |
| `watchers` | false | `true`: people who only watch may talk too |

An empty `[voice]` is enough. See [Talking](#talking). Not with `rollback`.

### `[world]`: a world that stays

| Key | Default | |
|---|---|---|
| `every` | 30 | Seconds between two saves while the server runs, 1 to 3600 |

It only counts for a server that was told to keep its world, see [A world that stays](worlds.md).

### `[message.<name>]`: remote calls

| Key | Default | |
|---|---|---|
| `from` | `"server"` | Who may send it: `"server"`, `"client"` or `"both"` |
| `args` | none | List of types. Anything else is refused before a script sees it |
| `rate` | 10 | Per second and client. What goes beyond is ignored and counted |
| `reliable` | true | `false`: sent once, may get lost, never waits. For effects |
| `watchers` | false | `true`: also from people who only watch, for example a chat. Otherwise `net.send` does nothing for them |

## `skald/net`

| | |
|---|---|
| `net.server` | This program decides: the server, a player who hosts, or a game without a connection. With `rollback` true everywhere |
| `net.online` | Connected or hosting |
| `net.me` | The player at this screen, `nil` on a server without graphics |
| `net.persons` | The players at this computer, `net.me` first, see [Two people at one computer](#two-people-at-one-computer) |
| `net.person(n, o)` | The `n`th person at this computer, 1 to 4. With `o` they sit down |
| `net.players` | List of all players, sorted by number |
| `net.watchers` | List of all who only watch |
| `net.player(e)` | Whose figure is this? |
| `net.state` | Shared values from `[state]` |
| `net.move(f)` | `f(figure, input, dt, player)` moves a player's figure, see below |
| `net.keep(e, t)` | What a script remembers about the figure `e` in the table `t` is corrected together with it. Returns `t` |
| `net.send(name, …)` | A client sends to the server, the server to everybody |
| `net.send_as(p, name, …)` | The same from another player at this computer. Inside `net.move` a message always comes from the player whose figure moves |
| `net.send_to(p, name, …)` | Server: only to this player, or to a list of players |
| `net.hearer` | While a message is handled: which player at this computer it was for. For messages to several it is the first |
| `net.send_near(pos, metres, name, …)` | Server: to players whose figure is near, and to watchers who look at something near |
| `net.on(name, f)` | Messages: `f(player, …)`, where `player` is `nil` if it came from the server. And the events below |
| `net.rewind(p, f)` | Server: call `f` with all shared figures standing where player `p` saw them. Elsewhere it just calls `f` |
| `net.reveal(e, seconds, whom)`, `net.known_to(e)` | Server: for things with `sight`, see [Nothing to find behind a wall](#nothing-to-find-behind-a-wall) |
| `net.after(seconds, f)` | Call `f` later, in game time. Returns a function that cancels it. Also works with `rollback` |
| `net.add_bot(name)` | Server: a player without a person, moved by your script. Returns the player, or `nil` if the game is full. Their `bot` is true, and `join` comes as for everybody. Bots take the last places, people the first. If the game is full, the last bot leaves for a person |
| `net.kick(p, text, { ban = 600 })` | Server: remove a player, also a bot. With `ban` nobody comes in from the address of this player for so many seconds. The server forgets it when it ends, unless its [world stays](worlds.md): then the ban stays too, and it also counts for the person at another address |
| `net.pardon()` | Server: let everybody in again who was banned |
| `net.command(text)` | A [command](worlds.md#who-may-do-what) such as `kick Bob` or `who`, for hosts and helpers. Anybody may call it, the server checks who may do what. The answer comes as the event `answer` |
| `net.world` | Server: the [world that stays](worlds.md), `nil` if this one does not |
| `net.talk(on)` | While on, the others hear this player, see [Talking](#talking) |
| `net.can_talk` | This player has allowed a microphone |
| `net.relay` | The relay that `net.toml` names, `nil` without one. For a menu: only with a relay there are rooms to offer |
| `net.room` | The code of the [room](#rooms) this game is in, `nil` without one |
| `net.recording` | The microphone of this player records right now |
| `net.voice_to(who)` | Server: changes `to` of `[voice]`, for example everybody in the lobby and only the team in the match |
| `net.stats()` | Ping, loss, kB since the start, corrections, delay. On a server also `sight_ms` and `send_ms`, what looking for lines of sight and sending cost per step, and `rays_per_step`, and with a world that stays `save_ms`, what the last save took on its own thread |
| `net.stats(p)` | Server: what player `p` costs and what was refused, see [Many players](#many-players). Empty for whoever has no connection |

| Event | Where | |
|---|---|---|
| `join` `(p)` | decides | A player is ready and wants a figure. After a change of the scene it comes again for everybody, as soon as the new scene stands for them |
| `leave` `(p, why)` | decides | Gone for good. After a lost line this comes when `grace` is over. The figure goes too, unless this function sets `p.figure = nil`. It also comes for the player at the screen when a running game becomes a server on which nobody plays |
| `watch` `(p)`, `unwatch` `(p, why)` | decides | The same for somebody who only watches |
| `lost` `(p)`, `back` `(p)` | decides | The line broke, and the player returned. The figure stays |
| `player` `(p, here)` | everywhere | The list of players changed |
| `state` `(name, new, old)` | everywhere | A shared value changed |
| `field` `(e, name, new, old)` | everywhere | A field of an entity changed. On a client also when an entity appears whose fields are not at their first value |
| `takeover` `()` | client | The host left and this program decides from now on, see [When the host leaves](#when-the-host-leaves) |
| `denied` `(n, why)` | client | The `n`th person at this computer got no place in the game or lost it. The others play on |
| `room` `(code, why)` | everywhere | This game is in a [room](#rooms), and others join with this code. For the host `code` can be `nil`: then there is no room, and `why` says the reason in a sentence |
| `answer` `(text)` | where the command came from | What the server says to `net.command` |
| `closed` `(why)` | client | The connection ended: `"host left"`, `"kicked: …"`, `"timeout"`, … The game goes on alone |

A player has `id` (1 to `players`), `name`, `figure`, `input`, `ping` in ms, `ago` (server: how many seconds in the past this player sees the others, at most `rewind`), `here` (false while the line is lost or the scene is loading), `bot`, `watcher`, `watching`, `sees_all`, `voice` (how loud this player talks right now, 0 to 1), `muted`, `rank` (`"player"`, `"helper"` or `"host"`), and `data`, a table for your own values that is not sent. The server also has `kept`, `last` and `key`, for [what stays of a player](worlds.md#what-stays). `e.net.owner` is the player who owns an entity, `nil` for most.

`p.input` has `x`, `y`, `look_x`, `look_y`, `wheel`, `pad`, `steer`, `steer_degrees`, `steer_range`, `pressed(name)`, `down(name)`, `value(name)` and `consume(name)` like the global `input`, and `yaw` (degrees) and `dir`, where the camera of that player looks. The server has it for everybody, a client only for itself.

### Two people at one computer

Up to four people in front of one screen can play in the same game over the network, on a server of somebody else as well as on their own.

```lua
net.person(1, { device = "keys" })                          -- who is there already, now with the keyboard alone
net.person(2, { device = "pad1", view = 2, name = "Anna" }) -- one more
cam:split(2)
function tick()
    for n, p in net.persons do
        if p.figure then look_after(cam:view(n), p.figure) end
    end
end
```

| `net.person(n, o)` | |
|---|---|
| `device` | A name from [`input:device`](building-blocks.md#skaldplayers). Without it all devices count together |
| `view` | The picture this person looks at, `n` if left out. `p.input.yaw` and `p.input.dir` come from its camera |
| `name`, `token` | For the list of players, and for servers that want a token. The password is that of the first |

Everybody is a player of their own for the server: `join` comes for each, each gets a figure, `net.move` moves each at once, and nobody else sees a difference. The answer is the player, or `nil` as long as the server has not given them a place. Called again it only changes device and picture. `net.person_leaves(n)` ends it for that person. The first one leaves with `net.leave()`, and then the game goes on here with all of them.

People can sit down before or after `net.join` and keep their places when the scene changes. The world comes over the line once, however many look at it, so a second person costs a few hundred bytes per second and what is near them. A message to several players arrives once per computer. There is one microphone, and its voice is that of the first player.

[`skald/players`](building-blocks.md#skaldplayers) does all this with `net = true`: whoever presses a button gets a place, a part of the screen and a camera. It is not possible with `rollback`, where every program is one player. Each person counts for `per_address`.

### Watching

With `watchers = 10` in `net.toml` ten people can come in without playing: `net.join(address, { watch = true })` or `skald play --join <address> --watch`. They have no figure, are not in `net.players`, do not count for `net.find`, and their numbers begin after those of the players. The camera is theirs: the script of the client moves it, and the server sends what is near it.

The server can also decide through whose eyes somebody sees, with a figure or without. With `p.watching = e` they learn everything around the entity `e` as if they were its owner, including things that only a team may know. This also works for players: give somebody who died the eyes of a team mate, and nobody can scout for others with a free camera. Set it to `nil` when the player is back; a new `p.figure` does that by itself.

```lua
net.on("watch", function(p) p.watching = net.players[1] and net.players[1].figure end)
net.on("died", function(p) p.watching = mate_of(p).figure end)
```

A free camera sees everything that is not hidden by `for`, with `sight` too. For a serious match let watchers in only where that does not matter, or set `watching` for everybody.

### Talking

With `[voice]` in `net.toml` players talk to each other. No service in between is needed: the server passes the sound on and decides who hears whom.

```lua
on_tick(function()
    net.talk(input:down("talk"))              -- "talk" is an action of your input.toml
    for _, p in net.players do show_lamp(p, p.voice > 0) end
end)
```

- The microphone records only while all of this is true: the game has a `[voice]`, the player has chosen a microphone in the settings (`sound.microphone`, off at first), the game is connected and running, and `net.talk` is on. As soon as one of them ends, for example when the key is let go, the game pauses or another scene begins, the engine stops the device. Without `[voice]` the option is not even shown and no microphone is ever opened.
- 20 seconds after the last word the engine lets go of the device altogether. Until then it is stopped, not recording, so that the first word of the next sentence is not lost.
- `net.recording` tells whether it records. Show it: people want to know.
- For an open microphone call `net.talk(true)` once per scene, and only for a player who asked for it. Silence is not sent.
- With `"near"` a voice comes from the figure and passes through walls and rooms like every other sound. Otherwise it sounds the same everywhere, like a radio. Somebody without a figure and without `watching` is neither heard nor hears anything with `"near"`.
- `p.muted = true` silences a player on this computer. On the server nobody hears them any more.
- `[sound.players]` in `sound.toml` sets how all of them sound: `volume`, `bus`, `space`. Without it they are on the bus `voice`, so the volume for voices belongs to them.
- A speaker costs about 4 kB per second for each listener. A listener hears at most eight people at once, and what they say comes out of the `budget`, so figures get a little less of it. Somebody who sends more than one person can say is cut short.
- The server passes the packets on without looking inside. What is said is not stored anywhere by the engine.

### Moving the own figure

`net.move` is the one function that has to work without knowing everything. It gets the figure, the input of its player and the time, and it may read and change the figure: `vel`, `yaw`, `jump`, `play`, `root_scale`, `pos` and `e.net.<field>`. The client calls it at once, so the figure answers without delay. The server calls it with the same input and the same `dt` when it arrives and is always right. If the results differ, the client takes the state of the server, calls the function again for all input that is still on the way, and lets the picture glide over the difference.

- Keep what the function needs to remember in `e.net` fields, for example `cooldown = "0..3 step 0.01"`. A local variable is not corrected. For a table there is `net.keep(figure, table)`: when the figure is corrected, the table gets back the numbers, texts and vectors it held at that input, also those in tables directly inside it. It is not sent, so the server and the player each have their own.
- Sounds, particles and shaking in it are only carried out the first time.
- `net.again` is true while old input is walked again, and `input.n` is the number of an input, the same both times. With them a script can note what it worked out the first time and take that instead of computing it again.
- `input` is the same as the [global one](scripting.md#cam-input-time), but belongs to that player.
- The figure may be a [car](cars.md): set `throttle`, `brake`, `steer` and `handbrake` of `e.car`, or let [`drive.pedals`](https://github.com/skaldengine/packages/blob/main/packages/cars/docs/drive.md#over-the-network) do it. Both sides then drive it once for every input, along walls and barriers too. A contact with another car, a loose thing or a tree is decided by the server, and the picture glides over the difference. For races wheel to wheel take `rollback` and [`@racing/online`](https://github.com/skaldengine/packages/blob/main/packages/racing/docs/race.md#over-the-network).
- The figure may be an animal with its rider in the saddle. It answers at once, and everybody sees who sits on it. [Riding](riding.md#with-several-players) shows how.
- Climbing, swimming and ropes are computed ahead when the function steers them, with [`skald/traverse`](traversal.md#with-a-server) or `e:steer`. Traversal that is switched on only on the server is shown as the server sends it.
- Loose bodies are not computed ahead, nor an animal that is not the figure of its rider. The client shows them as the server sends them.
- A client that claims more time than has passed is held back by the server.

### Moving the own figure in 2D

A figure with a [mover](2d.md#bodies) as its body goes once for every input of its player, on the server exactly as on the player's own computer. The package [`platformer`](2d.md#the-package-platformer) and [`skald/topdown`](2d.md#skaldtopdown) fit in as they are:

```lua
local net = require("skald/net")
local platformer = require("@platformer")
local heroes = {}
net.on("join", function(p)
    p.figure = world:spawn({ sprite = { image = "hero" }, body = { kind = "mover", size = { 0.6, 1.2 } },
        pos = v3(p.id, 2, 0), tags = { "player" } })
end)
net.move(function(e, input, dt)
    if not heroes[e] then heroes[e] = net.keep(e, platformer.new(e, { speed = 6 })) end
    heroes[e]:step(dt, platformer.input(input))
end)
```

- On the server `heroes` has everybody, on a client only its own figure. The others are shown as the server sends them, with their clips and bones.
- What the picture of the own figure does comes from `net.move` too: `play`, `flip`, `turn`, `reach`, `part`. A clip that only the server starts is shown as soon as it hears of it. Bones that only the server turns are not shown on the own figure. `alpha`, another picture, `scale` and `tint` come from the server.
- Share what a figure can stand on and what moves: platforms, lifts and crates need an entry in `net.toml`. Then the player stands on them at the place where the server has them. Tiles and things that do not move need nothing.
- A loose crate is moved by the server. The own figure stops at it, and one ping later it gives way.
- A tile that a script changes with `map:set` is not sent. Share the reason, for example with a message, and let every program change it.
- The camera follows the own figure with `canvas.follow = net.me.figure`, for example in `tick` when `net.me.figure` is a new one.

### Hits

Others are seen a little in the past. When a player shoots, the server has to look at the world as it was on that player's screen:

```lua
net.on("shoot", function(p, from, dir)
    net.rewind(p, function()
        local hit = net.ray(from, dir, 80, p.figure)
        if hit and hit.figure then hurt(hit.figure, hit.part) end
    end)
end)
```

`net.ray(from, dir, metres, without)` returns the nearest of a solid thing or a hurt zone of a character: `{ pos, normal, dist, entity, figure, part }`. `part` is the number of the zone in the character file. Inside `net.rewind` the positions of all shared entities and `e:bone` are those of that moment. It looks back as far as the player's ping and shown delay, at most `rewind`. A client says itself which moment it saw. The server believes it within 0.1 s around what is usual for this line, so nobody can pick the best moment for every shot.

### Rollback

With `model = "rollback"` all programs start from the same state and exchange only input. What the game remembers is saved every few steps and restored when a guess was wrong: entities, characters with their animation, loose bodies, debris, joints, cloth and soft bodies, random numbers, time, gravity, `env`, the sky and the weather, the level, swell and sea of water, the [mesh of paths](ai.md) with its doors and what is still being built of it, in a 2D scene also its maps, camera and water, `net.state`, `store`, and the variables and tables of your scripts. As long as nothing is guessed, nothing is saved. The rules:

- Use `p.input` of the players, not the global `input`, for everything that changes the game. The camera and menus use the global one.
- `wait()` cannot be rewound. Use `net.after(seconds, f)`, which can. A script that waits inside the game gets an error that says so.
- Every program is the server: `net.server` is true everywhere and `join` comes everywhere. `net.me` and `net.online` differ, so use them only for the camera, the display and sounds.
- Make figures in `join`, not in `start()`. Even a player who is alone joins with the first step.
- `net.send` with `from = "client"` reaches everybody in the same step, with at most 240 bytes. `from = "server"` is not sent at all, every program calls its own function. `lost` and `back` do not come: whoever is cut off stands still.
- The order of `pairs` over a table with names as keys can differ between computers. Go through lists when the order matters.
- Water that is computed (`sim` in `[[water]]`) and a [simulation](simulation.md) are not taken back. Nothing that has to be equal may depend on them. Water looks again where a wall, a rock or a tree came back.
- The camera is somewhere else on every computer. The weather of a [region](land.md#regions), the event `region` and lightning therefore follow the oldest character of the scene. The sound of a region follows the camera of each player.
- Put what has to be equal on all computers into `net.state` or on entities. Every second all programs compare a checksum of it. If they differ, the log names the first value that does, on which step, and what each side had. The one that differs computes the round again, and after the third time it is disconnected.

A picture and a step are not the same thing here. Steps come at the fixed rate `tick`, and pictures between two steps are blended.

Somebody who joins late gets the input of the whole round and computes it. How long that takes depends on the game: a minute of play at 1 ms per step takes 4 seconds. A new scene begins a new round.

Rollback needs the same program on all sides. Processors differ in how they round some functions, the engine switches Windows to the common way. Windows and Linux together are not promised to stay equal.

Everybody should have finished [the first start of the game](shipping.md#the-first-start-on-another-computer), and seen a scene in 3D once, before they join: while one computer still prepares a scene, nothing comes from it, and after `grace` its player is out. With `model = "server"` such a player keeps the place, however long it takes.

## Hosting and finding games

```lua
net.host({ name = "Friday", password = "elk", public = true })   -- the running game becomes a server
net.host({ world = "home" })                                      -- the same in a world that stays, see worlds.md
net.join("192.168.1.20")                                          -- address, address:port or an invitation
net.leave()
net.find(function(games) … end)    -- called whenever the list changes: { name, tags, players, most, scene, ping, address, locked, fits }
net.describe({ tags = "duel, canyon", hidden = false })            -- change what others find while the game runs: name, tags, hidden, public
net.invite()                       -- text to send to a friend: address and key of this game, or the code of its room
```

`net.find` looks in the local network. `tags` is free text of at most 128 bytes, also for `net.host`: the map, the mode, or whatever helps to choose. `players` counts people, not bots, because bots make room for them. `fits` is false if that game has other files than yours. With `directory = "example.org"` in `net.toml` it also asks that server, and `public = true` lists the game there. The directory is a small program that you run yourself:

```sh
skald directory --port 7460
skald directory --web 8080 --only "mill=The Quiet Mill"      # only this game, and also as a page for browsers
```

On a rented computer it runs without Skald, as part of the [server program](your-own-server.md#a-list-of-open-games).

It knows the open games and nothing about people. What it says is not encrypted, but it answers only senders that have proved their address. It also introduces both sides to each other, so that a player behind an ordinary home router can host without setting up anything. Routers that give every connection a new port are an exception. There a [room](#rooms) helps, or the host has to forward the port.

Nobody needs an account, and a server with a [world that stays](worlds.md#who-somebody-is) still recognises everybody. To decide yourself who may join, start the server with `--tokens key.txt` and hand out tokens from your own login: `skald net token --keys key.txt --name Ada --minutes 5`. A token is valid once.

A waiting room is a scene like any other. Everybody joins it, a field or a message says who is ready, and the server loads the next scene for all:

```lua
net.on("ready", function(p, on)          -- [message.ready] from = "client", args = ["yes/no"]
    p.data.ready = on
    for _, q in net.players do if not (q.data.ready or q.bot) then return end end
    net.describe({ hidden = true })
    world:load("arena")
end)
```

Somebody whose program crashed gets their old place back, with figure and points, if they join the same game again within `grace` seconds. The engine remembers the place in the folder of the saves until the player leaves on purpose. Whoever closes the window leaves on purpose.

### Rooms

A room is a place at a relay, a small program on a computer that everybody reaches. All of them, the host included, call the relay from inside, so no router has to be set up. Others join with a code instead of an address:

```lua
local net = require("skald/net")
net.on("room", function(code, why)
    if code then show("Your friends join with " .. code) else show("No room: " .. why) end
end)
net.host({ room = true })           -- the relay is the one in net.toml, or relay = "relay.example.org"
net.join("K7M2-PX9Q-R4TB")          -- upper or lower case, with or without the dashes
```

`net.toml` names the relay with `relay = "relay.example.org"`. A code for another relay is written `K7M2-PX9Q-R4TB@relay.example.org`, and `net.room` and `net.invite()` give it in this form when it is needed. A code never contains letters that are easy to mix up, and with its dashes a typing error is noticed at once.

The game begins over the relay without waiting. In the background both sides then try the direct way through their routers. If that works, which it does with most home routers, the packets go straight from one to the other, the ping gets shorter and the relay has nothing more to do for these two. If the direct way breaks, everything goes over the relay again within two seconds. The game notices none of this. `net.stats()` counts the connections of both kinds as `direct` and `relayed`.

For a direct way two players have to learn each other's internet address. With `direct = false` in `net.toml`, `net.host({ room = true, direct = false })`, `net.join(code, { direct = false })` or `--relay-only` nobody learns the address of that player except the relay.

**Running a relay.** Nobody runs one for you, and Skald knows none by itself. Every computer with an address of its own will do, such as the [smallest rented one](your-own-server.md#a-relay):

```sh
skald net relay --port 7459                    # with Skald
./skald-server-linux-x86_64 relay              # without it, see A server of your own
```

It needs no game, no graphics card and no database, and only this one UDP port. One relay serves any number of games. `--rooms` (1000), `--room-rate` (1500 kB per second for one room) and `--rate` (12,000 kB per second in total) keep the bill small. Every ten seconds it prints how many rooms and connections there are, but neither addresses nor codes. If it is started again, running games find their way back by themselves.

What a relay learns are the internet addresses of the players, when they play and how much they send. It cannot read what they send: half of the code is a secret that is part of the encryption and is never sent to the relay. That secret is short enough to type, so somebody who runs a relay and lets computers guess for days could find it and then step in between new players. If you do not trust the relay that far, add a password of some length. And do not put the code where strangers can read it.

With `hand_over = true` a room outlives its host: the successor takes over the room, the code stays the same, and nobody has to be reachable from outside. See the next section.

### When the host leaves

If the program of the host ends, the game ends for the others with the event `closed`, and each goes on alone. With `hand_over = true` in `net.toml` one of the players becomes the server instead, and the others find it by themselves. If the host closes the game that takes about as long as a ping, after a crash or a broken line about six seconds. Everything stays where it is: figures, shared entities, `net.state`, fields and places.

The server names the successor in advance: a player whom the others can reach by the address the server sees or in the same [room](#rooms), and among those the one with the shortest ping. That program gets everything that `for = "all"` allows, however far away it is. It hears `takeover`, `net.server` turns true for it, and then `leave` for everybody who did not come along, and `back` for each player who has arrived.

```lua
-- What only the server knew has to be found again. Keep it in net.state, in fields or on the entities themselves
net.on("takeover", function()
    for _, p in net.players do p.data.score = p.figure and p.figure.net.score or 0 end
    start_enemies()
end)
```

- What a script of the old server kept in variables, in `p.data` or in running `wait()` is gone. Things that only another player or another team was allowed to see begin as in the scene file, and so do zones in which the successor was not.
- The players learn the address of the successor, and the successor those of all players. Tell people that before you switch it on. Who does not want to be it joins with `net.join(address, { take_over = false })` or `--no-take-over`.
- The successor could change its program and so cheat, as every player who hosts can. It gets a value of its own for each seat, which is good for nothing at the server that is still there. For ranked matches use a server of your own.
- With `--tokens` nobody new can come in after the change, because only you can check a token.
- The game is no longer in the lists. `net.describe({ name = "Friday", hidden = false, public = true })` puts it there again.
- Behind routers that give every connection a new port the others do not find the successor, except in a [room](#rooms).
- A successor is found by those who came the same way. If some joined with the code of a room and others with an address, only those of the kind of the successor come along.

`skald net sim --players 4 --host-leaves 10` shows whether your game survives it.

## Many players

A server sends each player only what changed, and at most `budget` kB per second. If that is not enough for everything, nobody waits for ever: what is close, in front of the player or belongs to the player comes with every state, a figure 50 m behind the player's back less often. The others see it move just as smoothly, only a little later corrected.

- The upload of the server is `players` × `budget`: 64 players with 64 kB/s need up to 4 MB per second, that is 33 Mbit/s. A home connection rarely has that. `budget = 32` and `send = 20` halve it and are enough for most games.
- Give things a `range`. What is out of range costs neither bytes nor time.
- Things that stand still cost almost nothing, however many there are. A door that changes twice a minute may be shared without a second thought, a leaf that moves with every step should not be.
- `skald net sim --players 64 --seconds 20` prints bytes per second and kind and the slowest step of the server, and how much of a step went into sight and into sending.

`net.stats(p)` tells for one player:

| | |
|---|---|
| `ping`, `loss`, `lag` | The line, and how many milliseconds behind the server this player usually sees the others |
| `sent_kb`, `got_kb` | Since the connection began |
| `rays_per_step` | The share of the 700 rays per step that went into what this player may see |
| `waiting` | Things that found no room in the last packet. If it is always high, `budget` is too small |
| `denied` | Inputs that asked for more time than had passed, and were not carried out. A few come with a bad line. Hundreds per minute mean a changed clock |
| `refused` | Messages that came more often than their `rate` |

## Commands

| | |
|---|---|
| `skald host` | Server without graphics: no pictures, no sound, no cloth, and `draw` is not called. `--scene`, `--port`, `--players`, `--name`, `--tags`, `--password`, `--tokens`, `--directory`, `--room`, `--relay`, `--relay-only`, `--keep`, `--world`, `--local` (only this computer) |
| `skald play --join <address>`, `--host` | Also with `skald dev`. `--name` sets the name of the player, `--watch` only watches. `--host --room` opens a [room](#rooms), `--join` also takes its code, `--relay` names the relay |
| `skald directory` | The list of open games: `--port`, `--web PORT` (also a page for browsers), `--only NAME=TITLE` (only this game), `--title` (headline of the page), `--local` |
| `skald net relay` | A [relay](#rooms) for rooms: `--port`, `--rooms`, `--room-rate`, `--rate`, `--local` |
| `skald net sim` | Server and clients in one process over a simulated line, faster than real time: `--players`, `--loss` (%), `--delay` (ms there and back), `--jitter` (ms), `--reorder` (%), `--duplicate` (%), `--limit` (kB/s), `--watchers`, `--host-leaves` (seconds), `--relay` (everything goes through a relay), `--bot`, `--seconds`, `--scene` |
| `skald net stats` | The connections of the running dev mode |
| `skald net find` | Games in the local network and in the directory |
| `skald net token` | A key for `skald host --tokens`, and tokens for players |

`skald host` prints one line of JSON per event and reads commands from its input: `stats`, `quit`, a [command](worlds.md#who-may-do-what) that begins with `/`, for example `/who`, and anything else is run as Luau, for example `net.kick(net.players[2])`. Ctrl+C and the end of a service count as `quit`. With `--room` a line `{"event":"room","join":"K7M2-…"}` follows as soon as the relay has answered.

A server forgets its [`store`](scripting.md#store) when it ends. With `--keep standings.json` it reads it from this file at the start and writes it there within a second of every change. Give every server a file of its own. With `--world FOLDER` it keeps everything instead: the [world](worlds.md), and what each player owns.

A finished game from `skald build` knows `--join <address>`, `--watch`, `--host`, `--server` (no window), `--scene`, `--players`, `--name`, `--password`, `--port`, `--room`, `--relay`, `--relay-only`, `--keep`, `--world` and `--local`. For a rented computer `skald build --server` makes a [much smaller package](shipping.md#a-server-by-itself) that is only a server, `skald build --server linux` also from Windows. [A server of your own](your-own-server.md) goes from there to a service that runs day and night.

In the dev mode a changed file starts the scene again for everybody, the connections stay. Changes in `net.toml` only count after `net.leave()` and `skald restart`. `skald rewind` works only without a connection.

A connected game does not stand still: `skald pause` and an unfocused window only take the input away, `skald dev --headless` runs on in real time, and `skald press` and `skald step` take as long as the time they cover. `skald rewind` needs a game that is not connected.

With `SKALD_NET=local` in the environment every program speaks only with this computer, also with no relay elsewhere. Use it for tests. A room can be tried on one computer: `skald net relay --local`, then `skald host --room --relay 127.0.0.1 --local` and `skald play --join CODE --relay 127.0.0.1 --local`.

`skald net sim` prints how far clients were from the truth, how often and how far figures were corrected, bytes per second and kind, and the slowest step. It fails if a script fails, a client is thrown out or, with `rollback`, the states differ. The simulation is computed from a seed, so the same command gives the same result.

Bots play together over a simulated line in `skald test`:

```lua
-- scene: arena
-- net: players=4 loss=5 delay=80 jitter=20
local net = require("skald/net")
return function(dt)          -- runs in every client, net.me says in which
    if net.state.red + net.state.blue >= 10 then pass("ten points") end
    return { y = 1, attack = math.floor(time.now * 3) % 2 == 0 }
end
```

The test ends with the first `fail`, or when all clients have passed.

## Safety

Every connection is encrypted (Noise `NXpsk2` with X25519, ChaCha20-Poly1305 and BLAKE2s). An invitation, the local network and the directory carry the key of the server, so nobody in between can pretend to be it. With an address alone the connection is encrypted, but the client has to trust whoever answers. A password is part of the encryption and is never sent. Both sides turn it into a key with Argon2id (64 MB, three passes) and the key of the server, which takes about a tenth of a second and makes guessing slow, and the same password gives another key on every server. A short word can still be guessed by somebody who has enough time, so take something long for a server that stays open. The same goes for the secret half of the code of a [room](#rooms): whoever does not have the code cannot come in, and the relay cannot listen. What a relay could do with a lot of time stands under [Rooms](#rooms).

Nothing speaks with the outside by itself. A relay is only called by who opens a room or joins with a code, a directory only by who looks for games or lists one.

A server answers a stranger with less than it received and remembers nothing until the sender has proved its address. Each address and the server as a whole have limits for new connections and packets. A client can only send input and the messages that `net.toml` allows, in the types and as often as it says. Whatever a client sends that does not fit is dropped and counted, and somebody who keeps doing it is thrown out. If a message names an entity its sender may not see, the script gets `nil` in its place. Asking for the whole world again and again also ends with being thrown out.

Speech has the same kind of limit: 60 pieces per second and player, of at most 400 bytes, and nobody hears more than eight people at once. The microphone records only if the game has `[voice]` and the player has switched it on or holds the key.

A server that keeps a [world](worlds.md#who-somebody-is) learns a key that is made for it alone, so it can recognise people but not find them on another server. Commands of hosts and helpers are checked by the server, and somebody who keeps sending commands they may not use is thrown out.

Names of players and games arrive without control characters, without characters that nobody can see and with `‹` in place of `<`, so nobody can use a name to draw icons or colours in your user interface. Texts in messages lose control characters and marks that turn the direction of writing, line breaks stay. They can contain [markup](ui.md): show what a player wrote with `ui:plain(text)`. The same goes for the `tags` of a game found with `net.find`.

A client does not trust the server blindly either: it takes at most 65,536 descriptions of new things, and paths in them may not lead out of the folder of the game.

A client says only which buttons are down and where it looks, never where it is, how fast it walks or what it hit. It gets as much time for its inputs as really passes, so a program with a faster clock walks no faster, and it cannot walk faster by pressing two directions. A shot counts for the moment that this player usually sees, up to `rewind` ms ago: nobody can choose a better one for each shot. A program that aims for its player is still possible; in matches the server can [report who stands out](matches.md#who-stands-out). Where a client says its camera stands is believed only near its figure.

Treat values in messages as wishes: check in the script whether the player may do that now. The engine knows the types, not the rules of your game.
