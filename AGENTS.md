# Skald: notes for coding agents who work on the engine

Skald is a game engine whose games are text files. You are in the repository of the engine. A game needs none of this: `skald new` works in any folder and writes a short `AGENTS.md` for the game (`crates/skald-cli/template/AGENTS.md`). Keep that one short and free of anything about the repository.

A game is a folder with a `game.toml`. The one in this repository is `tests/lab/`, new ones go to `games/<name>/`. The program `skald` runs, photographs, tests and packages it. Program output and documentation (`docs/en/`) are English, and so is the code. It has no comments.

## Build

```sh
scripts/setup.sh                 # once: shader compiler to tools/slang. PowerShell: scripts/setup.ps1
cargo build --release            # target/release/skald
cargo test --release --workspace # unit tests, no GPU needed
```

`skald new mygame --kind <kind>` creates a playable game that needs nothing else, see `docs/en/kinds-of-games.md`. The only game in this repository is `lab`, a scene for every feature. It needs models, textures and sounds, see `tests/lab/README.md`. If those are missing, work with a game from `skald new`. The demo games have repositories of their own, see `docs/en/demos.md`. There is no default game: pass `--game NAME`, or stand in the folder of the game.

## The loop

```sh
skald dev --headless &                    # once, keep it running
skald describe                            # what is visible and around, in words; cheaper than a picture
skald inspect                             # what is wrong: floating, stuck, holes, flicker, … with a fix
skald look --at boss --side front         # picture in cache/dev/look.png, view is remembered
# edit a file of the game
skald change                              # waits, then: before/after/difference picture, errors, GPU cost
```

Always look at the picture. `changed_percent` tells you that something changed, not that it is right.

| To | Use |
|---|---|
| try several values at once | `skald variants env.fog 0.004,0.01,0.02` |
| try one value without a file | `skald set material.gold.a.rough 0.4` |
| put something somewhere | `skald place lantern --beside altar:left --facing altar`, then `--apply 1` |
| put a cube, sphere, cylinder, capsule, plane or ramp with a collider into a scene | `skald object shape cube pos=0;0;4 scale=2;1;3` |
| find an example of a feature | `skald recipe`, `skald recipe water` |
| see one thing without what stands in front of it | `skald look --only boss` |
| see a movement | `skald strip --auto --code "…" --at hero`, or `skald strip 0.1,0.2,0.3 --code "world:find('hero'):play('slash')" --at hero` |
| change objects of a scene (`[[object]]`) | `skald object`, `skald object set car/lamp light.power=90`, `skald component list light`, `skald edit undo` |
| make a menu, a health bar | `skald screen new pause`, `skald object add kind=button --in pause`, `skald object set pause/button text "Go on" --in pause`, `skald docs screens` |
| know what the human has selected in the editor, show them something | `skald editor state`, `skald object get selected`, `skald editor show car`, `skald editor windows`, `skald editor look` |
| let floating objects stand on what is below them | `skald object ground crate barrel` |
| change project settings, keys, quests, the light of a scene, write a script | `skald data set game.toml title Mill`, `skald data new quest mill`, `skald data write scripts/start.luau …` |
| build a whole game only with commands, find the command for a button | `skald docs game-by-commands`, `skald editor commands --find align` |
| play in the open editor, keep what was changed there | `skald editor play`, `skald editor changes`, `skald editor keep 1` |
| edit a scene from the command line, older form | `skald scene list tag:rock`, `skald scene set lamp light.power 12` |
| play | `skald press attack --frames 6 --after 40`, `skald press --move "0;1" --frames 60` |
| go back | `skald rewind 3`, `skald restart` |
| let time pass | `skald step --seconds 2` |
| change what the player can set | `skald settings graphics.preset low`, `skald settings picture` |
| read state | `skald state`, `skald query boss`, `skald eval "return store"` |
| ask a character why | `skald ai why guard`, `skald ai squads`, `skald ai show paths,senses` |
| ask why it moves like that | `skald anim explain hero`, `skald anim slide hero` |
| stop a script at a line and look at its values | `skald debug on`, `skald debug break scripts/start.luau:12`, `skald debug vars`, `skald debug over`, `skald docs debugging`. For people: `skald vscode`, then F5 |
| let an editor complete scripts and explain the engine | `skald types`, `skald docs completion`. For people: `skald vscode` |
| see and change the story | `skald story`, `skald eval "facts.gate.open = true"`, `skald save load slot1` |
| try the game with several players | `skald net sim --players 4 --loss 5 --delay 80`, `skald net stats`, `skald docs networking` |
| keep the world of a server and everybody in it | `skald host --world FOLDER`, `skald docs worlds` |
| let others in over the internet without setting up a router | `skald net relay`, `skald host --room --relay ADDRESS` |
| put a server onto a rented computer | `skald build --server linux`, `skald docs your-own-server` |
| show open games to players and browsers | `skald directory --web 8080`, `net.find` |
| translate | `skald text export`, `skald text check` |
| let a town or a swarm run without graphics, try values | `skald sim run --days 10`, `skald sim balance --try KEY=a,b,c` |
| find what goes wrong when people play | `skald playtest --runs 10`, then open `cache/playtest/<game>/report.html` |
| find what flickers in motion | `skald calm`, `skald calm --without all`, `skald docs calm` |
| find what costs time | `skald perf`, `skald perf --parts` for programs, models and materials |
| find why the game stutters, and what helps | `skald perf stutters`, `skald perf frame 120`, `skald perf record --out before.json`, `skald perf compare --before before.json` |
| get a sound or music without a download | `skald sound list`, `skald --game mygame sound new step --like steps`, `skald sound new theme --like dark` |
| make a landscape | `skald land sketch "river from the north, village on the plateau"`, `skald land add river -200,40 200,-30`, `skald land describe`, `skald land map` |
| get a surface without a download | `skald material list`, `skald --game mygame material new wall --like brick` |
| get a model without a download | `skald model list`, `skald --game mygame model new box --like crate --wear 0.7` |
| get an explosion, fire, dust | `skald effect list fire`, `skald --game mygame effect new cold_blast --like explosion --color 0.1,0.3,1` |
| get a free model, surface or sky from Poly Haven | `skald assets search old chair --picture`, `skald assets add ArmChair_01`, `skald docs free-assets` |
| bring in a model, a folder of them or a whole scene | `skald --game mygame import chair.glb`, `skald import downloads/pack`, `skald import village.glb --scene winter` |
| play a film, an intro | `skald video intro.mp4`, `skald recipe video`, `skald docs ui films` |
| import again on every save, also straight from Blender | `skald import chair.glb --watch`, `skald blender` |
| draw something the engine cannot | a shader of the game in `shaders/`: `skald docs first-shader`, `skald docs shaders`, ready ones with `skald recipe hologram --save` |
| drive a car, lay out a race track | `skald car test gt`, `skald track show ring`, `skald track check ring` |
| let a house come down | `skald break house`, `skald recipe collapse`, `skald docs buildings` |
| open the editor, or click through it without hands | `skald edit`, `skald edit --script steps.json --shot out.png` |
| build the finished game | `skald build`, a server alone with `skald build --server`, then `skald pack check dist/<title>` |
| rename, copy or delete a file or a scene, see who names it | `skald file uses model:rock`, `skald file move scene:mill barn`, `skald file delete model:rock --instead fir`, `skald scene new harbour` |
| play a 2D game in the browser | `skald play --web`, `skald build --web`, `skald docs browser` |
| find, add and update a package | `skald package search racing`, `skald package add racing`, `skald package why cars`, `skald docs packages` |
| look something up | `skald docs topics`, `skald docs scene-format`, `skald docs fog density` |
| choose the shots of a cutscene by looking | `skald look …`, then `skald cutscene key opening --at 3` |
| render a film | `skald film --to 10 -o cache/film.mp4` |
| take a picture without dev mode | `skald shot --scene start --cam 0,2,6 --target 0,1,0 -o out.png` |

Every command answers with JSON and exits with 1 on errors. `skald <command> --help` lists arguments. `skald --game <name or folder> …` selects the game, in its folder that is not needed. The same commands are available as MCP tools through `skald mcp`.

## Before you finish

```sh
skald check       # all files, all scenes for 3 seconds, no GPU
skald test        # bots play the game, no GPU
skald compare     # fixed views against reference pictures
scripts/check_shaders.sh   # after shader changes
python scripts/shader_numbers.py   # after changes to paint and what covers it: runs the shader on the processor
python scripts/compare_shaders.py  # after moving shader code: does it still compile to the same?
cargo fmt --all            # after Rust changes
python scripts/check_size.py  # no file over 300 lines
python scripts/check_guides.py  # after changes to a guide in docs/en or a kind of game: does what the guides say, no GPU
```

Use `skald compare --accept` only after looking at the pictures in `cache/compare/` and only if the difference is intended.

Without a computer of your own: push a branch named `ci-<topic>`, GitHub then tests what your change concerns. `full-<topic>` tests everything on Windows and Linux. A failure in short: `gh run view RUN --log-failed`. See *Tests on GitHub* in `CONTRIBUTING.md`.

## Where things are

| Path | |
|---|---|
| `tests/lab/` | A game with a scene for every feature: `game.toml`, `materials.toml`, `scenes/`, `scripts/`, `characters/`, `anims/`, `cutscenes/`, `bots/`, `pictures.toml`, optional `minds/`, `effects/`, `lands/`, `biomes/`, `sims/`, `dialogue/`, `quests/`, `texts/`, `screens/`, `facts.toml`, `ui.toml`, `settings.toml`, `input.toml`, `playtest.toml`, `calm.toml` |
| `shaders/` | Slang shaders, reloaded while running |
| `crates/skald-core/lua/` | Luau modules: building blocks for any game (`skald/player`, `move`, `view`, `parts`, `health`, `spawn`, `phase`, `score`, `grid`, `players`, … see `docs/en/building-blocks.md`), then `skald/combat`, `camera`, `story`, `crowd`, `creature`, `beast`, `pack`, `mount`, `menu`, `glyphs`, `traverse`, `ai`, `fly`, `overview`, `builder`, `charts`, for 2D `topdown` |
| `crates/skald-2d/`, `crates/skald-core/src/flat/`, `skald-render/src/frame/flat/` | 2D scenes (`[canvas]`): data and rules, world side, frame. `docs/en/2d.md`. Their pictures come from `scripts/flat_art/` |
| `crates/skald-nav/`, `crates/skald-core/src/ai/` | Navigation mesh and avoidance; walking, senses, doors |
| `crates/skald-drive/`, `crates/skald-core/src/cars/` | Physics of cars, tracks, drivers without the engine; cars in the world. The package `cars` switches them on |
| `crates/skald-sim/`, `crates/skald-core/src/sim/` | Simulations of masses, `docs/en/simulation.md`. The crate computes, the folder in the core draws and connects |
| `crates/skald-core/src/script/` | Everything a script can call, one file per topic (`camera.rs`, `sound.rs`, …) |
| `crates/skald-core/lua/types/` | What every function, value and event of a script means, for completion. The names come from the code, `docs/en/internals/completion.md` |
| `crates/skald-land/` | Landscapes from `lands/<name>.toml`: shape, erosion, rivers, splines, plants, tiles. Knows nothing of the engine, tests in seconds. `crates/skald-core/src/land/` and `world/scape/` bring it into a scene |
| `crates/skald-ui/src/` | Fonts, texts, dialogues, input, settings, and `Folder`: `game.toml` with the texts of a game. From outside `skald_core::text`, `skald_core::input`, … |
| `crates/skald-ui/src/settings/` | Options of the player (`options/*.toml`), key bindings, `settings.toml`. What a quality means is in `skald-render/src/quality/` |
| `crates/skald-scene/src/` | All scene keys and their defaults, one file per topic. `[env]` and `[[water]]` are in `skald-render` |
| `crates/skald-screen/` | Menus and displays as files, `docs/en/screens.md`: reading, checking, changing, arranging without a window |
| `crates/skald-edit/` | Editing scene and other TOML files without losing comments. `src/lib.rs` explains it |
| `crates/skald-editor/` | The editor: panels, viewport, inspector. `docs/en/editor.md` explains how to add a panel |
| `crates/skald-wheel/`, `crates/skald-ui/src/steering/` | Steering wheels: devices, calibration, force and its limits, and the made-up one of a bot. Read `docs/en/internals/steering-wheels.md` first, the limits protect hands |
| `crates/skald-net/`, `crates/skald-core/src/net/` | Connections, snapshots, rollback; what is shared, prediction. `net.toml` of a game, module `skald/net` |
| `crates/skald-server/` | `skald host`, relay, list of open games, also as a program without window, sound and gamepad. Keep it that way: no `winit`, `cpal`, `gilrs` below it. `service/` is what a finished server for Linux brings along |
| `crates/skald-files/` | Reading files, loose or from the packs of a finished game. Never use `std::fs` for something a game reads. `workspace.rs`: where the engine is and where the user works, never build such a path yourself |
| `crates/skald-cli/src/commands/` | All live commands, one file each, listed in `mod.rs` |
| `crates/skald-profile/`, `crates/skald-cli/src/record/` | The last 600 frames with everything that happened in them, what made one of them slow, files of recordings. The crate knows no game, `record/` fills it. A new reason is a function in `src/cause.rs` with its help in `src/help.rs` |
| `crates/skald-props/`, `crates/skald-matter/` | Models and surfaces from rules, without the engine: `skald model`, `skald material`. A new kind is a function in `src/kinds/` and a line in `src/stock.rs`. `docs/en/models.md` |
| `crates/skald-start/`, `crates/skald-cli/src/import/` | `skald new` (`games/<kind>/` are the text files and `kind.toml`, `src/models`, `src/textures`, `src/art` the generators) and `skald import` |
| `crates/skald-tones/` | Sounds and music from rules, without the engine: `skald sound new`. A new kind is a function in `src/kinds/` and a line in `src/stock.rs`, pieces are in `src/song/`. `docs/en/making-sounds.md` |
| `crates/skald-video/`, `crates/skald-core/src/world/films.rs`, `audio/film.rs` | Films for `ui:video`: file and decoding, time and picture, sound. `docs/en/internals/host.md`, *Films* |
| `crates/skald-read/` | Files of other programs: glTF, FBX, USD, OBJ, pictures. Everything comes out as `gltf::Doc`, `skald import` and *Import models* in the editor (`skald-editor/src/import/`) do the rest |
| `crates/skald-render/src/frame/draw/` | The frame, pass by pass. What comes before is in `frame/prepare.rs` |
| `crates/skald-render/src/paper/`, `crates/skald-render/tests/frames/` | Runs the renderer without a card and compares the list of its commands, *The list of a frame* in `docs/en/architecture.md` |
| `crates/skald-packages/`, `crates/skald-cli/src/tools/package/` | Packages: `packages/<name>/`, versions, `skald package`, all commands in `table.rs`. The forms of `package.toml`, `packages.lock` and the list are in `manifest.rs`, `lock.rs`, `index.rs`, examples of each in `tests/files/` |
| `crates/skald-fetch/src/free/`, `crates/skald-cli/src/tools/assets/`, `crates/skald-editor/src/assets/` | Free assets of Poly Haven: list, files and checksums; the commands and `assets.toml`; the window |
| `crates/skald-draw/`, `crates/skald-gpu/src/steps/`, `crates/skald-wgpu/` | Passes of the light way to draw as data, checked against the limits of browsers and old cards, and the machines that carry them out, with Vulkan and in a browser. `docs/en/architecture.md`, *Describing a pass* |
| `crates/skald-render/src/own/`, `shaders/own_*.slang` | Shaders of a game in 3D: reading, checking, generated text, values. `docs/en/shaders.md` |
| `addons/blender/` | The add-on that `skald blender` writes, built into the program. `where.py` needs no Blender: `python addons/blender/test_where.py` |
| `docs/en/internals/` | Why the code is the way it is: bugs of drivers, measured values, failed attempts, usage of the scripts. Read the page of an area before you change it, and write there what you found out. Not part of `skald docs` |
| `docs/en/` | Reference, embedded in `skald docs`, source of the website (`python scripts/site.py`) |
| `cache/` | Generated, not in the repository |

## Conventions

- The engine knows no demo. `root.engine("…")` is a file of the engine (read only), `root.join("cache/…")` one of the user, `root.game(name)` the folder of a game. Never `root.join("games")`.
- One file, one topic. No source file has more than 300 lines or lines wider than 120 characters (Rust, Slang, Luau, Python, shell). When a file grows past that, split it by topic into a folder of the same name.
- Metres, seconds, degrees. y is up, forward is −z, right is +x.
- Numbers belong in TOML, logic in scripts. Unknown TOML keys are errors.
- Randomness and time come from the engine (`rand`, `time.now`, `wait`), so that recordings stay valid.
- `scripts/<scene>.luau` belongs to the scene of the same name and has to exist.
- A long scene is spread over `scenes/<name>/*.toml`. Anything that stands around three times or more goes into rows of a `[[place]]`, a group that appears more than once into `prefabs/`.
- Models, textures and sounds are looked up in the game folder first, then in `cache/art`.
- When you add a key, function or command, update `docs/en/`. A new page also has to be added to `DOCS` in `crates/skald-cli/src/tools/docs.rs` and to `scripts/site.py`.
- Messages say what is wrong and how to fix it, in one plain English sentence.

## Pitfalls

- Do not start a second dev mode, and do not restart it after an error. Fix the file; the last working state keeps running.
- Values changed with `set` are gone after the file reloads. Write them into the file.
- Vectors in scripts are real vectors: `v3(1, 2, 3)`, not `{1, 2, 3}`. On the command line, use semicolons: `1;2;3`.
- A bot's button counts when it goes down. Holding `attack = true` strikes once.
- Characters walk on colliders, not on models: a thing without `collider` is air, and a box larger than its model makes them float.
- Models that only a script creates must be listed under `preload` in `game.toml`.
- The modules in `crates/skald-core/lua/` are part of the program. With `SKALD_LUA=crates/skald-core/lua` in the environment the dev mode reads them from there and reloads them while running.
- A game from before 0.3.0 uses German words such as `ease = "weich"`. `skald upgrade` brings it up to date, `docs/en/changed-names.md` has the new ones.
