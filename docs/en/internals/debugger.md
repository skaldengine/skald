# Stopping scripts

`crates/skald-core/src/script/debug/`, feature `debug` of `skald-core`, on in the program for developers, off in a finished game (`nodebug.rs` is the empty stand-in). [Stopping a script](../debugging.md) describes the use.

## How a game stands still in the middle of a script

A script is called by `Game::tick`, deep inside the world step. To stop there and still draw the window, the whole tick runs on a stack of its own (`fiber.rs`, crate `corosensei`, 16 MB, kept for the next tick). It takes at most 1024 bytes in and out, so the `Game` travels in a `Box`. A stop suspends that stack and returns to the main loop. The real `Game` lies on the suspended stack. In its place the engine holds an echo: the same world and the same script state, without permission to run anything (`Script::awake`). It is enough for drawing, `skald describe`, `skald query` and the editor.

- Only a tick that `debug::turn` started can stop. A replay, `skald eval` and the tools call `Game::tick` directly.
- `Session::step` uses `Engine::play`, which can stop. `Engine::tick` cannot. A command that needs a tick to be over when it returns uses `Engine::tick`.
- While somebody holds the world or the network mutably (`Probe::is_free`) no stop is possible, because the main loop would run into the same `RefCell`.
- A held tick that nobody needs any more is run to its end without stops, never thrown away: Lua and Rust frames alternate on its stack and cannot be unwound from outside.

## In the window Scripts

`crates/skald-editor/src/debug/` calls the core directly, because the editor and its game run on the same thread. `Editor::arm` runs before a game is made: only with a breakpoint or with *Stop where a script goes wrong* does it attach the debugger, everybody else plays at full speed. `Editor::halts` runs after each tick and says when the game began or ended to stand still. The window then shows the game as paused, so mouse, redraw and pace need no rule of their own. The held tick lies in `Engine` (with a graphics card) or in `editor/halt.rs` (`skald edit --no-gpu`).

- A breakpoint belongs to a line of the text you see. The game may still play an older text. `marks::moved` translates between the two by what is equal at the beginning and at the end of both.
- `debug::open` keeps every value it hands out until the script goes on. The window therefore asks once per stop and value (`Seen`), not once per frame.
- The line of a stop is shown without giving the text the keyboard: whoever still holds W while the game stops would otherwise write into the script.
- Going back in time while a script stands still first runs the held tick to its end, then winds back and leaves the game paused. The world then says `cut`, so that the picture forgets what it has gathered. Only a tick takes that word back, and a paused game has none: every picture started from nothing and stayed grainy. Everything that moved in the last tick also went on moving for the renderer, which smeared its surface. So `Session::seen` tells the engine once a picture is drawn that the world rests (`Engine::rests`), and the next pictures of the same moment show neither. The world itself is not touched, because the rest of a held tick still reads it. Whatever changes the moment (a tick, another game, winding) ends the rest.
- The values stand beside the text. Below it they need a window that is high for its width, otherwise neither of the two has room.
- `cache/editor/<game>/breaks.json` keeps the breakpoints. Editors that a script steers neither read nor write it.

## The way to an editor

`skald debug` (`crates/skald-cli/src/dap/`) translates between the Debug Adapter Protocol and the live command `debug` of the running game, which it asks 20 times a second. It holds no state of its own except which stop it has told about. `tests.rs` plays the whole conversation against a bare `Game`, without a window and without a graphics card.

`addons/vscode/skald/` is the extension, plain JavaScript without a build step. So far it was only tested through the protocol, never by a test in a running VS Code. VS Code only knows a debugger that an extension names, so a `launch.json` alone would not be enough. `skald vscode` packs it as a `.vsix` and hands it to the program `code`. A folder that is only copied to `~/.vscode/extensions` is not reliably found, because VS Code keeps a list beside it.

## Luau

- Values of a stopped function are only complete with debug level 2 and optimisation 0: from 1 on, `local speed = 5` is no value and no line any more, it is written into every place that reads it. Native code calls no hooks. So a script state that began without the debugger cannot be debugged. Turning it on builds the world again and replays the input up to the same moment.
- `lua_singlestep` is only read on entry into the interpreter. It is therefore always on in such a state, and stepping only hangs the callback `debugstep` in and out. That takes effect with the next instruction.
- `lua_breakpoint` writes into the prototype of a function and answers with the line it really took. A breakpoint keeps the line that was asked for, and each load of the file finds the real one again (`Probe::learn`).
- `debugprotectederror` does not come for errors on the main thread. Errors are caught by the handler of an `xpcall` around everything the engine calls (`shim.luau`, `kit.guard`) and by `_fault` in the prelude. Inside the handler the stack of the mistake still exists.
- Components catch their mistakes themselves, so `skald/component/life` calls `_fault` in its own handler before it switches one off. The components of a scene start in the first tick too, right before the file of the scene.
- `getfenv` in the shim would switch off the fast access to globals for the whole state. The table of globals is handed over from Rust instead.
- The file of a scene and its `start` run in the first tick instead of in `Game::new` when the debugger is on. Otherwise no stop would be possible there.
