# Known limitations

Skald 0.0.1 is the first public version. Formats, script functions and commands can still change without notice.

## Hardware

- Tested on one machine: Intel Arc A750, Windows 11. NVIDIA and AMD cards are untested.
- Required: Vulkan 1.3 with mesh shaders, ray queries and acceleration structures. There is no fallback for older cards.
- Linux is untested. The command that compiles shaders looks for `slangc.exe`.

## Language

- The program's output, its built-in manual, many file values and the names of render passes are German. So are the source comments.
- Keys in the files and functions in scripts are mostly English. The remaining German names are listed under [German words you will meet](getting-started.md#german-words-you-will-meet).

## World

- One terrain per game. Everything is loaded at the start: there is no streaming of large worlds.
- Characters stand on the terrain only. They cannot climb onto colliders, stairs or platforms.
- Loose bodies collide with the terrain only within about 60 m of the origin.
- Moving an entity from a script does not move its fixed collider.
- At most 16,384 instances per frame. The rest is not drawn.
- No water, no sky textures, no spot lights.
- In fog, only the sun casts visible shafts.

## Game code

- Sixteen fixed actions. Keys cannot be rebound.
- One font. Interface text is drawn in small capitals.
- No networking.
- No graphics settings for players, and none that a game could set. Only the resolution adapts by itself.
- Camera obstruction tests do not include characters.
- Sounds must be `wav` or `ogg`.

## Tools

- No graphical editor. That is intentional.
- `skald check` does not verify that hooks called by cutscenes exist.
- A replay file contains inputs only. Commands from `eval` and an existing save are missing from it.
- `skald build` copies the files directly inside `scenes/`, `scripts/`, `characters/`, `anims/` and `cutscenes/`, plus the `.toml` files at the top of the game folder. Subfolders and other data files are left out, so a game that reads them with `data()` works in development but not after building.
- Only one dev mode per project at a time.

## Assets

- The generator scripts in `art/` are part of the repository. Their results and some source files are too large for it. See [Getting started](getting-started.md#assets).
