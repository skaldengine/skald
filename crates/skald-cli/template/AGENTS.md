# Notes for coding agents

This folder is a game made with the engine Skald. It consists of text files. The program `skald` runs, photographs, tests and packages it. Run it inside this folder. If the shell does not know `skald`, call it with its full path: it is in the folder where Skald was unpacked.

## The loop

```sh
skald dev --headless &                    # once, keep it running
skald describe                            # what is visible and around, in words; cheaper than a picture
skald inspect                             # what is wrong: floating, stuck, holes, flicker, … with a fix
skald look --at NAME --side front         # picture in cache/dev/look.png, view is remembered
# edit a file
skald change                              # waits, then: before/after/difference picture, errors, GPU cost
```

In PowerShell the first line is `Start-Process skald "dev --headless" -WindowStyle Hidden`.

Always look at the picture. `changed_percent` tells you that something changed, not that it is right. `NAME` is the name of a thing in the scene.

Commands for the running dev mode answer with JSON, all commands exit with 1 on errors. `skald <command> --help` lists arguments. `skald mcp` offers the same commands as MCP tools.

| To | Use |
|---|---|
| look something up | `skald docs topics`, `skald docs scene-format`, `skald docs fog density` |
| find an example of a feature | `skald recipe`, `skald recipe water` |
| try several values at once | `skald variants env.fog 0.004,0.01,0.02` |
| try one value without a file | `skald set env.fog 0.01` |
| put something somewhere | `skald place MODEL --beside NAME:left`, the same again with `--apply 1` writes it into the scene |
| add, change, group and copy objects, make prefabs | `skald object`, `skald component list`, `skald prefab` |
| change settings, keys, light, quests; write a script | `skald data set game.toml title Mill`, `skald data new quest mill` |
| build a whole game only with commands | `skald docs game-by-commands` |
| play | `skald press --move "0;1" --frames 60`, `skald press ACTION`, with one of `input.toml` or a built-in one such as `jump` |
| see a movement | `skald strip --auto --code "…" --at NAME`, `skald strip 0.1,0.2,0.3 --at NAME` |
| go back | `skald rewind 3`, `skald restart` |
| read state | `skald state`, `skald query NAME`, `skald eval "return store"` |
| find what goes wrong when people play | `skald playtest --runs 10` |
| find what costs time | `skald perf` |
| find why the game stutters | `skald perf stutters` |
| get a whole system from somebody else, such as racing or dialogue | `skald package search racing`, `skald package show racing`, `skald package add racing`, then read the file named in `read` |
| get a surface or a model | `skald material list`, `skald material new wall --like brick`, `skald model list`, `skald model new box --like crate`, `skald import chair.glb` |
| get a free chair, wall or sky from the internet, CC0 | `skald assets search old chair --picture`, `skald assets add ArmChair_01` |
| get an effect: explosions, fire, dust, slashes and spells with the package `effects` | `skald effect list`, `skald effect new cold_blast --like explosion --color 0.1,0.3,1` |
| get a sound or music | `skald sound list`, `skald sound new step --like steps`, `skald sound new theme --like calm` |
| take a picture without dev mode | `skald shot --cam 0,2,6 --target 0,1,0 -o out.png` |
| build the finished game | `skald build`, then `skald pack check "dist/<title>"` |

## Before you finish

```sh
skald check       # all files, all scenes for 3 seconds, no GPU
skald test        # bots play the game, no GPU
skald compare     # fixed views against pictures/. The first run stores them there
```

Use `skald compare --accept` only after looking at the pictures in `cache/compare/` and only if the difference is intended.

## Files

| Path | |
|---|---|
| `README.md` | The keys, and what to change first. Keep it true |
| `game.toml` | Title, start scene, what to load |
| `materials.toml` | Surfaces |
| `scenes/*.toml` | What stands where, light, weather, camera. A long scene is spread over `scenes/<name>/*.toml` |
| `scripts/*.luau` | Rules. `scripts/<scene>.luau` belongs to the scene of the same name and has to exist. Building blocks: `skald docs building-blocks` |
| `input.toml` | Actions and their keys: `skald docs settings` |
| other `*.toml` | Numbers, levels and words of the game. A script reads `balance.toml` with `data("balance")` |
| `characters/`, `anims/` | Figures and their movements |
| `bots/`, `pictures.toml` | Test players, fixed views |
| `models/`, `textures/`, `sounds/` | Assets |
| `packages/`, `packages.lock` | Folders from others, named under `[packages]` in `game.toml`, and their exact versions. Only Skald writes `packages.lock` |
| `cache/`, `dist/` | Made by Skald, not in version control |

## Conventions and pitfalls

- Before you write a system of your own, `skald package search`. If an answer has `ask`, show it to the user and call again with `--yes` only when they agree.
- Metres, seconds, degrees. y is up, forward is −z, right is +x.
- Numbers belong in TOML, logic in scripts. Unknown TOML keys are errors.
- Randomness and time come from the engine (`rand`, `time.now`, `wait`), so that recordings stay valid.
- Do not start a second dev mode, and do not restart it after an error. Fix the file; the last working state keeps running.
- Values changed with `set` are gone after the file reloads. Write them into the file.
- Vectors in scripts are real vectors: `v3(1, 2, 3)`, not `{1, 2, 3}`. On the command line, use semicolons: `1;2;3`.
- A bot's button counts when it goes down. Holding `attack = true` strikes once.
- Characters walk on colliders, not on models: a thing without `collider` is air, and a box larger than its model makes them float.
- Models that only a script creates must be listed under `preload` in `game.toml`.
