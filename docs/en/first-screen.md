# Your first screen

A menu, a shop, a health bar: in Skald a screen is a small text file, and the editor has a window to click it together. This page builds a stall that sells bread, in five steps and about ten minutes. Below each step stand the same steps as commands, for those who like the keyboard better, and for agents.

All that a screen can do is in [Screens as files](screens.md).

## 1. A game and an empty screen

```sh
skald new market --kind empty
cd market
skald edit
```

*Create → New screen …*, name it `stall`, Enter. The window *Screens* opens: on the left the blocks, in the middle the picture, on the right the keys of what is chosen. There is a panel already, with a title in it. As a command:

```sh
skald screen new stall
```

Nobody has to begin with an empty one. The list at the top left of the window also offers a first menu, a pause, a counter, a health bar with coins and a dialogue: `skald screen new title --like menu`.

## 2. Words and buttons

Click the title in the picture and write *The stall* behind `text` on the right. Then click the panel beside it and choose *Block → Text*, *Block → Button* and once more *Block → Button*. A double click on a block in the list gives it a name: `coins`, `buy`, `leave`. The name is what the script and the keyboard know it by.

Write the words behind `text`. `{coins}` is a place for a value that the script gives. `on` is the name of the function a button runs, `close` closes the screen and needs no function. `grow` behind `w` makes a button as wide as the panel.

```sh
skald object set stall/title text "The stall" --in stall
skald object add kind=text --name coins text="Coins: {coins}" --in stall
skald object add kind=button --name buy text="Buy bread for 2" on=buy w=grow --in stall
skald object add kind=button --name leave text="Leave" on=close w=grow --in stall
```

Is something in the wrong place? Drag it. `Ctrl+Z` takes every step back.

## 3. Values to look at

A button that nobody can pay for is grey: choose the button `buy`, click the braces behind `disabled` and write `{poor}`. Then click *Screen* at the top of the list. *Sample values* on the right shows `coins` and `poor`. Write 5 behind `coins`. The game never shows these values, they are there for the picture and for tests.

```sh
skald object set stall/buy "disabled={poor}" --in stall
skald object set / preview.coins=5 preview.poor=false --in stall
```

## 4. Try it

The hand at the top lets the buttons react: move the mouse over them, use the arrow keys, click. In the corner stands which function would run now. Tick `poor`, and the button cannot be chosen any more.

Then look at it the way others will see it. The list with the sizes has a phone and a small laptop, the button beside it the languages of the game, every text twice as long, from right to left, and larger letters. What does not fit stands below the picture, a click on it chooses the block.

## 5. Into the game

`Ctrl+S` saves. The button with the brackets at the top copies the lines that open the screen, `skald screen script stall` prints them. Put them into the script and fill in what the button does:

```lua
-- scripts/start.luau, above function tick(dt)
local U = require("skald/ui")
function start()
    store.coins, store.bread = 5, 0
    U.show("stall", U.screen("stall", {
        values = function() return { coins = store.coins, poor = store.coins < 2 } end,
        buy = function()
            store.coins -= 2
            store.bread += 1
        end,
    }))
end
```

Press *Play*. The stall is open, and after two loaves the button is grey.

A bot buys a loaf from now on whenever you run `skald test`:

```lua
-- bots/stall.luau
-- scene: start
-- time: 6
local frames = 0
return function()
    frames += 1
    if frames == 60 then return { menu_ok = true } end
    if frames == 120 then
        if store.bread ~= 1 then fail("no bread was bought") end
        pass("a loaf was bought")
    end
    return {}
end
```

```sh
skald check
skald test
```

## What next

| You want | Read |
|---|---|
| a display that needs no script | [A display without a script](screens.md#a-display-without-a-script) |
| a first menu, a pause and an end, without a script | [Menus without a script](screens.md#menus-without-a-script) |
| a list of things, a picture, values for small screens | [Screens as files](screens.md) |
| colors, letters and boxes of your own for all screens | [Interface](ui.md#text), `ui.toml` |
| the screen in several languages | [Texts and languages](texts.md) |
| a block anywhere on the screen, outside of its row | [Blocks that stand free](screens.md#blocks-that-stand-free) |
| all the handles of the window | [Editor](editor.md#menus-and-displays) |
| blocks that a script computes | [Interface](ui.md) |
