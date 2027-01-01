# Internals: what the code does not say

The code of the engine has no comments. What a reader could not find out from the code alone stands here: bugs of drivers, measured values, reasons for an order, things that were tried and did not work.

[Architecture](../architecture.md) explains how the parts fit together. These pages are for somebody who is about to change a file and wants to know why it is the way it is.

| Page | About |
|---|---|
| [Drivers and the GPU layer](drivers.md) | Compiler bugs, cost of pipelines, barriers, memory. `skald-gpu` and rules for every shader |
| [The frame](frame.md) | Levels of detail, rays, light, glass, hair, water, upscaling. `skald-render`, `shaders/` |
| [Meshes, textures, motion](assets.md) | What cooking has to keep. `skald-asset`, `skald-files` |
| [The same result everywhere](determinism.md) | What rewind, rollback and replays forbid. `skald-core`, `skald-sim`, `skald-land` |
| [Luau and the engine](luau.md) | What a script pays for. `skald-core/src/script` |
| [Physics and figures](physics.md) | Rapier, breaking, water, feet, hands |
| [Networking and worlds](network.md) | What a server believes, what is saved in which order. `skald-net`, `skald-core/src/net` |
| [The program for browsers](browser.md) | What keeps it small, what was tried. `skald-core` with `flat`, `tests/web` |
| [Processor, window, tools](host.md) | Threads, frame pacing, Windows and Linux, crash reports, saving files |
| [Stopping scripts](debugger.md) | A tick on a stack of its own, breakpoints and errors in Luau. `skald-core/src/script/debug` |
| [Steering wheels](steering-wheels.md) | DirectInput beside gilrs, axes, force, who steers. `skald-wheel`, `skald-cli/src/keys/wheel.rs` |
| [Completion of scripts](completion.md) | Where the names and their help come from, what luau-lsp wants. `skald-core/src/script/types` |
| [Components and Luau](components.md) | Calls that come back into Luau, handles, removing, types for the editor. `skald-core/src/script` |
| [Scripts of the repository](scripts.md) | What each program in `scripts/` does and how to call it |

## Rules for these pages

- A line belongs here when it would cost somebody hours to find out again. What a good name can say belongs into the code.
- Name the file. Whoever changes the file changes the line here in the same commit.
- A measured value names the card or the computer. Without one it was the Intel Arc A750 with driver 101.9150, the only card the engine was developed on.
