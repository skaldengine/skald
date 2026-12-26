# Scripts of the repository

All are called from the folder of the repository. They need Python 3.11 and nothing else unless the table says so.

## Checks

| Program | |
|---|---|
| `python scripts/check_size.py [FOLDER …]` | No source file over 300 lines, no line over 120 characters. Exit code 1 with findings |
| `scripts/check_shaders.sh` | Compiles all entry points at once. `JOBS`: how many at a time, `SKALD_SLANGC`: another compiler |
| `python scripts/check_guides.py [FOLDER]` | Makes a new game for each guide of `docs/en`, follows it to the letter, runs `skald check` and `skald test`. `--only NAME`, `--keep`, `--skald PROGRAM`. No graphics card |
| `scripts/check_editor.sh [NAME …]` | Operates the editor without a window after the steps in `crates/skald-cli/tests/editor/`. Pictures land in `cache/editor/test/` |
| `python scripts/test_inspect.py [PROGRAM]` | `skald inspect` has to find every mistake that was put into a scene on purpose, and nothing else |
| `python scripts/try_engine.py FOLDER_OR_ARCHIVE` | Shows that a packed engine needs nothing else: it makes, checks, plays, builds and starts a game in a fresh folder. `--no-gpu`, `--keep` |
| `scripts/server/try.sh FOLDER` | Installs a built server as a service and in a container, updates it, takes it away again. Changes the computer, needs sudo, systemd and docker. Only for CI |

### Blocks of code in a guide

`check_guides.py` reads the first line of a block. It is a comment that says where the block belongs: `#` in TOML and shell, `--` in Luau, `//` in Slang. Without it a block is an error.

```
# game.toml                                       the whole file
# materials.toml, add at the end
# materials.toml, instead of the section [cube]
# scenes/start.toml, change this line             the line with the same text before its =
-- scripts/start.luau, above function tick(dt)
-- scripts/start.luau, directly below function tick(dt)
```

## Building and publishing

| Program | |
|---|---|
| `scripts/setup.sh`, `scripts/setup.ps1` | Fetches the shader compiler to `tools/slang`. No Vulkan SDK is needed |
| `scripts/upscalers.sh`, `scripts/upscalers.ps1` | Says which upscalers of others are here and where the missing ones are. Downloads nothing and agrees to no licence, both is for a human |
| `python scripts/build_times.py [CRATE …]` | Time and memory per crate, the slowest first. With names it changes a line there, builds and takes it back. `--sizes`: only sizes. `--env NAME=VALUE` tries another profile, everything after `--` goes to cargo |
| `python scripts/pack_engine.py [OUT]` | Packs the engine for people who build games. `--zip`, `--servers=FOLDER`, `--no-build`, `--draft` (a test, contains folders of this computer) |
| `docker build -f scripts/server/Dockerfile --output player .` | Compiles `skald-server` for Linux, also on Windows. `--platform linux/arm64` for ARM |
| `python scripts/licences.py` | Licence texts of all Rust crates |
| `python scripts/next_release.py [LIST] [--check]` | Puts texts that were written ahead into README, documentation and website |
| `python scripts/site.py [--serve [PORT]]` | Builds the website into `site/dist`. `--media DIR`, `--out DIR` |

## Pictures and fonts

| Program | |
|---|---|
| `python scripts/kind_pictures.py [KIND …]` | Takes the pictures for the window "New project". Needs a graphics card. `SKALD`: the program |
| `python scripts/font.py FONT.ttf GAME [--weight 500]` | Writes `font.png` (distance field) and `font.json` into the game. Needs numpy, scipy, Pillow |
| `python scripts/sheet.py OUT.png COLUMNS WIDTH PICTURE …` | Puts pictures beside each other |
| `scripts/flat_art/cave.py`, `glade.py`, `vale.py`, `depths.py`, `knight.py`, `tallow_game.py` with a game folder | Paint the pictures of the 2D games. The other files there are their tools. Rows and columns are `[row, column]`, row 0 is at the top |
| `python scripts/flat_art/preview.py OUT.png PICTURE …` | The same pictures enlarged |

## Measuring agents

`python scripts/eyes/run.py` measures what the seeing commands are worth to an agent: twenty tasks, each once with and once without them. `list`, `prepare TASK [--without]`, `check TASK`, `verify` (is each task wrong first and can be solved?), `run --agent "…"`, `report`. `run` gives the order on the standard input and expects JSON with `usage` at the end. Results are in `cache/eyes/results.jsonl`.

## No comments, only English names

`scripts/plain/` keeps comments and German names out of the code.

| Program | |
|---|---|
| `python scripts/plain/guard.py` | Names every comment and every German word in a name. Runs with `check_size.py`. Exceptions are in `keep.toml` |
| `python scripts/plain/games.py FOLDER` | Gives a game from before 0.3.0 the new names of `games.toml`, in its files and in the names of its files |
| `python scripts/plain/run.py` | The one time run that took both out of the engine |

## Calling back into Luau from Rust

A component may do anything in `disable`, also switch off or move another object. So a function of `Ent` that ends in Luau code can be called while the same function is still running. `mlua` 0.12 forbids that in two places:

- `add_method` holds a borrow of the userdata during the call. Everything that may run a component is an `add_function` with `Ent` as its first argument.
- `add_field_method_set` and `add_field_function_set` take an `FnMut` and refuse a second call from inside with *mutable callback called recursively*. `e.active = …` and `e.parent = …` are therefore set in `__newindex` (`nested` in `script/object/fields.rs`), which `mlua` asks for every name that has no setter. `NESTED` tells `skald types` that both can be written.
