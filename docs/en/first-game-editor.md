# Your first game in the editor

A small court with brick walls, a figure to walk around with, three coins and a door that opens once all three are collected. You make it with the mouse and in the editor, from the double click to a folder that you can give to somebody. You type a few numbers and names and copy two short scripts. You need to know nothing about game engines.

![The finished game: a figure in a red cape in a court of brick walls, three golden coins turn in front of the closed door, at the top right stands 0 of 3](../media/site/first-end.webp)

It is a 3D game, so your graphics card has to manage 3D, see [requirements](getting-started.md#requirements). If it does not, the editor says so when it opens the game.

## 1. Make a project

[Get Skald](getting-started.md#get-skald) and double click `skald.exe`. If Windows warns, choose *More info*, then *Run anyway*. A window with your projects opens. Under *New project* choose *Empty*, write `court` as its name and press *Create project*.

![The window New project: the kind Empty is chosen and the name is court](../media/site/first-new.webp)

The first start takes longer than later ones, because everything is prepared for your graphics card. If you see a start page with pictures of scenes, click the picture `start`.

## 2. Look around

![The editor with the empty game: the list of objects on the left, the scene with a cube in the middle, the inspector on the right](../media/site/first-editor.webp)

| | |
|---|---|
| Middle, *Scene* | The game itself. Hold the right mouse button and fly with W A S D, Q goes down, E goes up |
| Left, *Hierarchy* | Everything that is in the scene, by name |
| *Inspector* | Everything about the thing that is selected |
| Triangle at the top | Plays the game, and stops it. F5 does the same |

Two keys help all the time: Ctrl+Z takes back what you did last, as often as you like, and Ctrl+S saves.

## 3. A floor and six walls

Click `cube` in the *Hierarchy* and press Delete. The game shall not begin with a cube.

Choose *Object* › *3D object* › *Plane*. It is selected at once. Press F2, write `floor`, press Enter: that is its name now. In the *Inspector* click the first number beside *Position* and type `0`, Tab, `0.01`, Tab, `0`, Enter. These are metres to the right, up and towards you. Click the number beside *Scale*, type `2.1` and press Enter.

Now the first wall. Choose *Object* › *3D object* › *Cube*, press F2 and call it `west`. A wall is not as wide as it is long: click the small chain in front of the numbers of *Scale*, its hint says *Three separate sizes*. Then type these numbers:

| | Position | Scale |
|---|---|---|
| `west` | -5, 0, 0 | 0.4, 2.5, 10.4 |

The other walls are copies, each of the one before. Ctrl+D copies what is selected and selects the copy. Press F2 to name it, then change the numbers that differ:

| | Position | Scale |
|---|---|---|
| `east` | 5, 0, 0 | 0.4, 2.5, 10.4 |
| `south` | 0, 0, 5 | 10.4, 2.5, 0.4 |
| `north_left` | -3.2, 0, -5 | 4, 2.5, 0.4 |
| `north_right` | 3.2, 0, -5 | 4, 2.5, 0.4 |
| `door` | 0, 0, -5 | 2.4, 2.5, 0.2 |

The last one closes the gap between the two walls in the north. It will be the door. Press Ctrl+S.

![The court from above: a floor with walls on four sides, the numbers of the door in the inspector](../media/site/first-walls.webp)

## 4. Bricks

Choose *Object* › *New file* › *New material from stock …*. Write `brick` into the search field, click *brick* and press *Make it*. After a moment the panel *Material* shows it.

In the *Hierarchy* click `west`, then hold Ctrl and click `east`, `south`, `north_left` and `north_right`. Press the bucket of paint below the ball in the panel *Material*, its hint says *Put it on the selection*. The door stays plain, so that it can be seen.

![Brick on five walls, beside them the panel Material with its preview](../media/site/first-bricks.webp)

## 5. Somebody to play

Choose *Object* › *Figure to play*. A figure in a red cape stands in the court. Go back to the tab *Inspector* and set its *Position* to 0, 0, 3.

Press F5. Walk with W A S D, look around with the mouse, run with Shift, jump with Space. The walls stop you, because every simple shape has a component *Collider*. Shift+F1 gives you the mouse back, Shift+F5 stops the game. Then everything stands where it stood before.

![The game runs in the editor: the figure walks through the court, the camera follows it](../media/site/first-figure.webp)

## 6. A coin

Choose *Object* › *3D object* › *Cylinder* and call it `coin`. Click the chain at *Scale* and type:

| Position | Rotation | Scale |
|---|---|---|
| -3, 0.8, 0 | 0, 90, 0 | 0.5, 0.08, 0.5 |

It stands upright now. Make it golden the way you made the bricks: *New material from stock …*, this time `gold_hammered`, then the bucket of paint. Go back to the tab *Inspector*.

The coin shall not stop anybody: press the bin at the right of the section *Collider* in the *Inspector*.

What a thing does is said by its components, and you can write your own. Press *Add component* at the bottom of the *Inspector*, then *New script*, write `coin` and press Enter. The panel *Scripts* opens with an almost empty script. Click into it, press Ctrl+A and put this in its place:

```lua
-- scripts/components/coin.luau
local Coin = component({
    worth = 1,
    reach = slider(1.2, 0.2, 5, "m"),
})

function Coin:start()
    if not world.restored then store.coins = 0 end
    signal("paid", store.coins >= 3)
end

function Coin:tick(dt)
    self.object.local_yaw += 120 * dt
    local hero = world:find("hero")
    if not hero or dist(hero.pos, self.object.pos) > self.reach then return end
    store.coins += self.worth
    if store.coins >= 3 then signal("paid", true) end
    self.object:remove()
end

return Coin
```

Press Ctrl+S. In words:

| | |
|---|---|
| `worth`, `reach` | Two values of the coin. They stand in the *Inspector* now, *Reach* with a slider |
| `store.coins = 0` | A new game begins without coins, only a saved one keeps them |
| `Coin:tick(dt)` | Runs again for every picture. `dt` is the time since the last one, so the coin turns 120 degrees per second on every computer |
| `dist(…) > self.reach` | As long as the hero is too far away, nothing else happens |
| `store.coins` | The number that is collected. `store` keeps what the game has to remember, also in saved games |
| `signal("paid", true)` | Calls out that everything is paid. In a moment the door will listen to it |

![The coin with its component in the inspector, beside it the script](../media/site/first-coin.webp)

## 7. Two more of them

A *prefab* is a thing that you can use again and again. When you change it, all of them change. Right click `coin` in the *Hierarchy*, choose *Make a prefab …* and press Enter to keep the name.

Press Ctrl+D and set the *Position* of the copy to 3, 0.8, 0. Press Ctrl+D again and take 0, 0.8, -3 for the third one. Save with Ctrl+S.

![Three golden coins in the court, the figure stands in front of them](../media/site/first-coins.webp)

## 8. The door

For many things you need no script. Select `door`, press *Add component*, write `door` and press Enter. Three values are enough:

| | |
|---|---|
| *Move*, the second number | `-2.6`: the door sinks into the ground |
| *Needs* | `paid`, the word that the last coin calls out |
| *Stay* | On: it stays open |

![The component door in the inspector: move, needs and stay](../media/site/first-door.webp)

## 9. Show how many

Open *Window* › *Screens*. Click the list *Screen* at the top, choose *Health …* and call it `hud`. It has a heart, a bar for the health and a number of coins. This game has no health: click `health` in the list of blocks and press Delete, then `heart` and Delete. Click `coins` and write `{coins} of 3` as its *text*. What stands in braces is filled in by the game. Press Ctrl+S.

![The panel Screens: the block coins is selected and has the text {coins} of 3, the display in the middle shows it at the top right](../media/site/first-screen.webp)

The scene has to show it. *File* › *Open the script of the scene* opens `scripts/start.luau`. Put this above the line `local function again()`, and save:

```lua
-- scripts/start.luau, above local function again()
local U = require("skald/ui")
function start()
    U.show("hud", U.screen("hud", {
        values = function() return { coins = store.coins or 0 } end,
    }))
end
```

## 10. Evening light

Open *Window* › *Environment* and pull *Sun height* down to about 22. The shadows of the walls become long. Then choose *Object* › *Light* › *Point light* and set its *Position* to 0, 2.2, 0: a warm lamp above the middle.

![The court in the light of a low sun, a lamp in the middle, beside it the panel Environment](../media/site/first-light.webp)

## 11. Play it

F5. Collect the three coins. After the third one the door sinks into the ground and you can walk out. Shift+F5 stops, and the coins are back.

![Two coins are collected, the display says 2 of 3, the last coin turns in front of the door](../media/site/first-play.webp)

## 12. When something is wrong

Everybody makes mistakes in scripts. Make one on purpose, so that you know what it looks like. In the panel *Scripts* click `components/coin` and change `self.object.local_yaw` to `self.objekt.local_yaw`. Save and press F5.

The coins stand still. At the bottom stands *2 errors*, a click on it opens the *Console*. The message names the file and the line, `scripts/components/coin.luau:13`, and what is wrong there. Click it: the cursor stands in that line, and the message above the text.

![The script at the line with the mistake, above it the message, beside it the console with the same error](../media/site/first-error.webp)

Write `object` again and press Ctrl+S. You need not stop the game for that, it takes over the new script at once.

If you would like to know what a script does step by step, [stop it at a line](debugging.md) and look at its values.

## 13. Give it to somebody

Open *Window* › *Build*. *Only check* looks at every file and says *Everything is fine*, or lists what is wrong. *Build the game* then puts the finished game into the folder `dist` of your project, which can take a few minutes the first time. *Open its folder* shows it. This folder is all that others need. They need a graphics card for 3D as you do. [Shipping a game](shipping.md) has the rest, such as an icon.

![The panel Build says that everything is fine](../media/site/first-build.webp)

## Where to go from here

- Pull the slider *Reach* of the prefab `coin`: all three coins can be collected from further away.
- Give the door a *Sound*, or let it open with a key: [the component `door`](building-blocks.md#door).
- Put a barrel or a fence into the court with *Object* › *New model from stock …*, see [models](models.md).
- Build a larger place with hills and water: [your first place](first-place.md).
- Let somebody stand in the way: [your first 3D game](first-3d-game.md) has an opponent.
- Look at one of the [finished small games](kinds-of-games.md) and take it apart.
- Everything the editor can do is in [its manual](editor.md), also inside the editor with F1.
