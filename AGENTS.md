# Skald: notes for coding agents

Skald is a game engine without an editor. A game is a folder of text files in `games/<name>/`. The program `skald` runs, photographs, tests and packages it. Program output and source comments are German, public documentation is English (`docs/en/`).

## Build

```sh
cargo build --release            # target/release/skald
cargo test --release             # unit tests, no GPU needed
```

`slangc` must be at `tools/slang/bin/slangc.exe`. Models, textures and sounds must be in `cache/art`; the scripts in `art/` generate most of them. See `docs/en/getting-started.md`.

## The loop

```sh
skald dev --headless &                    # once, keep it running
skald look --at boss --side front         # picture in cache/dev/look.png, view is remembered
# edit a file in games/<name>/
skald change                              # waits, then: before/after/difference picture, errors, GPU cost
```

Always look at the picture. `changed_percent` tells you that something changed, not that it is right.

| To | Use |
|---|---|
| try several values at once | `skald variants env.fog 0.004,0.01,0.02` |
| try one value without a file | `skald set material.gold.a.rough 0.4` |
| see a movement | `skald strip 0.1,0.2,0.3 --code "world:find('held'):play('hieb1')" --at held` |
| play | `skald press attack --frames 6 --after 40`, `skald press --move "0;1" --frames 60` |
| go back | `skald rewind 3`, `skald restart` |
| let time pass | `skald step --seconds 2` |
| read state | `skald state`, `skald query boss`, `skald eval "return store"` |
| find what costs time | `skald perf` |
| take a picture without dev mode | `skald shot --scene winterwacht --cam 0,2,6 --target 0,1,0 -o out.png` |

Every command answers with JSON and exits with 1 on errors. `skald <command> --help` lists arguments. `skald --game <name> …` selects the game, default `winterwacht`. The same commands are available as MCP tools through `skald mcp`.

## Before you finish

```sh
skald check       # all files, all scenes for 3 seconds, no GPU
skald test        # bots play the game, no GPU
skald compare     # fixed views against reference pictures
scripts/check_shaders.sh   # after shader changes
```

Use `skald compare --accept` only after looking at the pictures in `cache/compare/` and only if the difference is intended.

## Where things are

| Path | |
|---|---|
| `games/<name>/` | `game.toml`, `materials.toml`, `scenes/`, `scripts/`, `characters/`, `anims/`, `cutscenes/`, `bots/`, `pictures.toml` |
| `shaders/` | Slang shaders, reloaded while running |
| `crates/skald-core/lua/` | Luau modules `skald/combat`, `camera`, `story`, `crowd`, `creature` |
| `crates/skald-core/src/script.rs` | Everything a script can call |
| `crates/skald-core/src/scene.rs` | All scene keys and their defaults |
| `crates/skald-cli/src/commands.rs` | All live commands |
| `crates/skald-render/src/frame.rs` | The frame, pass by pass |
| `docs/en/` | Reference. `docs/*.md` in German is embedded in `skald docs`. |
| `cache/` | Generated, not in the repository |

## Conventions

- Metres, seconds, degrees. y is up, forward is −z, right is +x.
- Numbers belong in TOML, logic in scripts. Unknown TOML keys are errors.
- Randomness and time come from the engine (`rand`, `time.now`, `wait`), so that recordings stay valid.
- `scripts/<scene>.luau` belongs to the scene of the same name.
- When you add a key, function or command, update `docs/en/` and the German file behind `skald docs`.

## Pitfalls

- Do not start a second dev mode, and do not restart it after an error. Fix the file; the last working state keeps running.
- Values changed with `set` are gone after the file reloads. Write them into the file.
- Vectors in scripts are real vectors: `v3(1, 2, 3)`, not `{1, 2, 3}`. On the command line, use semicolons: `1;2;3`.
- A bot's button counts when it goes down. Holding `attack = true` strikes once.
- Moving an entity from a script does not move its fixed collider.
- Characters walk on the terrain only, not on top of colliders.
- Models that only a script creates must be listed under `preload` in `game.toml`.
- German names you will meet: `weich`, `rein`, `raus`, `halt` (easing), `an`, `aus`, `frei` (combat markers), `held` (hero), `szene`, `zeit`. Glossary in `docs/en/getting-started.md`.
