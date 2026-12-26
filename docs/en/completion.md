# Completion in your editor

Type `world:` and see everything the world can do, with a sentence about each. Point at a name and read what it means. That works in VS Code, and in other editors with the same helper.

## Switching it on

1. Install [VS Code](https://code.visualstudio.com) and call this once:

   ```sh
   skald vscode
   ```

2. Open the folder of your game in VS Code, the one with `game.toml`.
3. VS Code asks whether it shall complete the scripts of this game. Say *Yes*.

It then installs the extension *Luau Language Server* and writes a few lines into `.vscode/settings.json`. Did the question not come? Press Ctrl+Shift+P and choose *Skald: Set up completion for this game*.

Try it: open `scripts/start.luau`, go to an empty line and type

```lua
world:
```

A list opens. The arrow keys choose, Enter takes one. Ctrl+Space opens the list again.

## What it knows

| Type this | And see |
|---|---|
| `world:`, `cam.`, `ui:`, `audio:` | Everything the engine offers there, with an explanation |
| `on("` | All events there are |
| `on("hit", function(e)` and then `e.` | What this event tells: `who`, `target`, `pos` |
| `car:get("driver").` | The fields of your own component `driver` |
| `self.` in a component | Its fields, with the comments you wrote behind them |
| `require("skald/health")` and then its name | The functions of this module. The same for your own scripts and for [packages](packages.md) |

### Red lines for mistakes

A script gets no red lines for a wrong name or a wrong type, because many would be wrong themselves. Do you want them for one script? Write this into its first line:

```lua
--!strict
```

Then `world:spwan()` and a text where a number belongs are underlined, and so is a `require` that leads nowhere. Some lines will be red although they are right, for example when `world:find` could find nothing. The game does not care about any of this: it runs, and says itself what is wrong.

New components and packages arrive by themselves while [`skald dev`](cli.md) runs. Otherwise call `skald types`.

## Saying what something is

Some things the editor cannot know, for example what `enemy` is in a function of yours. Tell it with a colon:

```lua
function hurt(enemy: Object, amount: number)
    enemy:flinch(v3(0, 0, 2))
end
```

The most useful words: `number`, `string`, `boolean`, `vector`, `Object`, `{ Object }` for a list of objects, and the names of your components with a capital letter, such as `Driver` for `driver.luau`. A `?` behind it means that it may be `nil`. The game ignores all of them, they are only for you and your editor.

## Other editors

`skald types` writes the files and answers with the settings that [luau-lsp](https://github.com/JohnnyMorganz/luau-lsp) needs. It is the helper behind the extension and works with every editor that speaks the Language Server Protocol, for example Neovim, Zed or Helix.

| File | What it is |
|---|---|
| `types/skald.d.luau` | Every name of the engine and every component of the game |
| `.luaurc` | Where `require` finds the modules of the engine and the packages. If you have written your own, it stays as it is, and `skald types` does not touch it |
| `cache/types/` | The modules of the engine to read, and a small helper for the language server |

Do not change these files, they are written again. The ones in `cache/` do not belong into git: after a fresh copy of the game `skald dev` or `skald types` makes them.

## When something is missing

- **No list opens.** Look at the lower right corner: the language must be *Luau*. Then press Ctrl+Shift+P and choose *Developer: Reload Window*.
- **The names of the engine are unknown.** Is the folder of the game open, or one above it? Choose *Skald: Set up completion for this game* again.
- **Facts, `world.env`, `world.sky` and `net.state`** are not listed one by one. What they hold is written in the files of your game. For those of the picture see [The picture](picture.md).
- **An old kind of part** (`scripts/parts/`) does not know its `self`. A component does.
