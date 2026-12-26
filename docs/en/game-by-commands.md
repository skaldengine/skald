# A small game only with commands

What the [editor](editor.md) can do has a command, `skald …` in a terminal or a tool over [MCP](agents.md#mcp-server), except for a few things that stay with the human. `skald editor commands` names both. This page builds a small game that way, from the empty folder to a bot that wins it, and opens no file by hand. A stone with a steering component wakes three lanterns.

It is written for agents, and for everybody who wants to see how the commands fit together. A test of the engine types every line up to *See it* and plays the result, without a graphics card, so what stands here works.

## Begin

```sh
skald new lanterns --kind empty
cd lanterns
skald scene new garden
skald data set game.toml title "Three lanterns"
skald data set game.toml start garden
```

`skald new --list` shows the other kinds of games, most of them begin with much more. `data` reads and changes every text file that has no command of its own, and `game.toml` holds the settings of the project. From now on a command without `--scene` means the start scene, and that is the garden.

## Things from stock

```sh
skald model new stone --like pedestal
skald sound new chime --like click
```

`skald model list`, `skald material list`, `skald sound list` and `skald effect list` say what there is. Files of your own come in with `skald import`, free ones from the internet with `skald assets`, whole parts of a game with `skald package`.

## Two components

A component is a script that belongs to an object. The first one moves its object with the keys, the second one lights up when the hero comes near:

```sh
skald data write scripts/components/steer.luau "local Steer = component({ speed = slider(4, 0, 20, 'm/s') })

function Steer:tick(dt)
    self.object.pos += v3(input.x, 0, -input.y) * self.speed * dt
end

return Steer"
skald data write scripts/components/wakes.luau "local Wakes = component({ near = slider(1.5, 0, 5, 'm') })

function Wakes:tick()
    if self.lit or dist(world:find('hero').pos, self.object.pos) > self.near then return end
    self.lit = true
    local flame = self.object:find('flame')
    flame.glow, flame:get('light').power = 4, 12
    audio:play('chime', { pos = flame.pos })
    emit('lit')
end

return Wakes"
```

`skald component list` shows what an object can have, also the two new ones with their keys.

## Objects

```sh
skald object add --name ground model=plain
skald object add --name hero model=cube scale=0.4 "pos=0;0;4" steer.speed=4
skald object add --name lantern_a model=stone "pos=-3;0;0" wakes.near=1.5
skald object add --parent lantern_a --name flame model=cube scale=0.2 "pos=0;1.3;0" light.power=0 light.range=8
```

`--parent` hangs an object below another one, `object move` does it later. A lantern is needed three times, so it becomes a prefab: one file, and every change of it reaches all three.

```sh
skald prefab make lantern_a lantern
skald object add --prefab lantern --name lantern_b "pos=0;0;-3"
skald object add --prefab lantern --name lantern_c "pos=3;0;0"
skald object set / wakes.near 1.8 --scene prefabs/lantern
skald data set scenes/garden.toml "camera.pos=0;8;9" "camera.target=0;0;0"
skald data set scenes/garden.toml env.fog 0.01
```

`object rename`, `object copy`, `object delete`, `component add` and `component remove` do what their names say. `--dry` in front of any of them shows what would change.

## Rules and a menu

```sh
skald data write scripts/garden.luau "local board = require('skald/board')
local menu = require('skald/menu')
local lit = 0

on('lit', function()
    lit += 1
    if lit < 3 then return end
    board.banner('All of them burn', 3)
    emit('won')
end)

function tick()
    if input:pressed('pause') then menu.pause({ restart = function() world:load('garden') end }) end
end"
```

A menu or a display of your own begins with `skald screen new`, and `skald object … --in` changes its blocks, see [your first menu](first-screen.md).

## A bot that plays

```sh
skald data write bots/round.luau "-- scene: garden
-- time: 30
local hero = world:find('hero')
on('won', function() pass('three lanterns burn') end)

return function()
    for _, lantern in world:components('wakes') do
        if lantern.lit then continue end
        local way = lantern.object.pos - hero.pos
        local far = math.max(vector.magnitude(way), 0.01)
        return { x = way.x / far, y = -way.z / far }
    end
    return {}
end"
skald check
skald test
```

`check` reads every file and starts every scene, `test` lets the bot play. Both need no graphics card.

## See it

This needs a graphics card. The first `look` starts the game without a window, and every change from above then shows at once:

```sh
skald look
skald press --move "0;1" --frames 60
skald change
```

If a human has the project open in the editor, the same commands arrive there. The human sees every change with a name on it, takes it back with Ctrl+Z, or is asked first if they want that. An agent can use their window, too:

```sh
skald editor play
skald editor state
skald editor pause
skald editor step --seconds 1
skald editor stop
skald editor changes
skald editor keep 1
```

`editor changes` lists what was changed while the game ran, `editor keep` takes it over. While the game plays, files cannot move.

`skald edit undo` takes back the last step, `skald edit redo` does it again. Both need the editor or `skald dev`, because nobody else remembers the steps.

## Finish it

```sh
skald data set game.toml version 0.1.0
skald build
skald pack check "dist/Three lanterns"
```

## What the editor does and which command does it

```sh
skald editor commands
skald editor commands --find align
```

Every entry of a menu, every key and every window stands there with its command. A few have none, and the list says why: whether agents are asked first, for example, only the human decides.
