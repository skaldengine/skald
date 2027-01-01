# Scripts of the repository

All are called from the folder of the repository. They need Python 3.11 and nothing else unless the table says so.

## Checks

| Program | |
|---|---|
| `python scripts/check_size.py [FOLDER …]` | No source file over 300 lines, no line over 120 characters. Exit code 1 with findings |
| `scripts/check_shaders.sh` | Compiles all entry points at once, also the steps with a shader and a sticker of a game built in, which `compare_shaders.py --write` puts together, and refuses those that share more than the 16384 bytes in a group that Vulkan promises. `JOBS`: how many at a time, `SKALD_SLANGC`: another compiler |
| `python scripts/check_guides.py [FOLDER]` | Makes a new game for each guide of `docs/en`, follows it to the letter, runs `skald check` and `skald test`. `--only NAME`, `--keep`, `--skald PROGRAM`. No graphics card |
| `scripts/check_editor.sh [NAME …]` | Operates the editor without a window after the steps in `crates/skald-cli/tests/editor/`. Pictures land in `cache/editor/test/` |
| `scripts/editor_yard.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs the editor with a small yard made of objects: tree, inspector, prefab, dragging, handles, objects of a script. The scene and the steps are in `crates/skald-cli/tests/editor/yard/`, the same steps run without a graphics card in `cargo test`. On GitHub: `gh workflow run pictures.yml --ref BRANCH -f editor=yard -f kinds=none` |
| `scripts/editor_create.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs how an invisible wall, a lamp and a block are made in the empty scene of a new game, and a lit crystal of the example `puzzle`, which it loads. The steps are in `crates/skald-cli/tests/editor/create/`, the same steps run without a graphics card in `cargo test`. On GitHub: `gh workflow run pictures.yml --ref BRANCH -f editor=create -f kinds=none` |
| `scripts/editor_first.sh SKALD FOLDER OUT 1366x768 1` | Makes the game of [Your first game in the editor](../first-game-editor.md) by clicks, from the window with the projects to the last check, and photographs each step for the guide (`first_*.png`). The steps are in `crates/skald-cli/tests/elements/first_game.json`, `cargo test` runs them without a graphics card and compares the scripts they type with those of the page |
| `scripts/editor_half.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs a game whose upgrade to objects stopped halfway, so that it does not load: the note with `--undo` and the button, and the game after the click. The steps are in `crates/skald-cli/tests/editor/half/` |
| `scripts/editor_plain.sh SKALD FOLDER OUT 1366x768 1` | Plays a new 2D game in the editor as on an Intel UHD, once with each of the [four ways of menus](../graphics-cards.md#menus-in-a-simple-way) |
| `scripts/editor_small.sh SKALD FOLDER OUT 1366x768 1` | Opens a new 3D and a new 2D game as on an Intel UHD: the editor begins with *low*, says it once, and a quality chosen in the settings counts at once, also while the game runs |
| `scripts/editor_watched.sh SKALD FOLDER OUT 1366x768 1` | Plays the same game for a minute in the editor with the validation layer: once it watches the order of the steps, once the card itself checks every address and texture, both with the plain and the usual menus. Any message is a failure, except that the layer adjusts its own settings |
| `scripts/editor_ladder.sh SKALD FOLDER OUT 1366x768 1` | Opens the real editor on a desktop that nobody sees, presses Play and lets a [stand-in](drivers.md#finding-a-crash-of-the-driver) lose the card: the message, the editor that opens again, Play in the next way of menus. Windows only |
| `scripts/editor_built.sh SKALD FOLDER OUT 1366x768 1` | Makes the same game with a graphics card, builds it from the menu *File* and waits for the finished program (`first_built.json`, 12 minutes of compiling), checks its pack, takes three pictures of the finished game (`game_*.jpg`) and lets it run for 15 seconds on a desktop nobody sees. Windows only |
| `scripts/stays.py PROGRAM …` | Starts a program and is content if it still runs after 15 seconds |
| `scripts/editor_finished.sh SKALD FOLDER OUT 1366x768 1` | Builds a new 2D game with `skald build`, puts it into a ZIP file with its SHA-256, unpacks it and loses the card of the finished game in several ways: what the message says, what is noted, that it runs afterwards. Windows only |
| `scripts/hidden.py PROGRAM …` | Starts a program on a Windows desktop of its own, so that its windows appear on no screen. `scripts/lost.py` runs in it, reads the message boxes and closes them |
| `scripts/pack_game.py dist/TITLE FILE.zip FOLDER` | Puts a finished game into a ZIP file with the licences of the engine, and refuses if a file names a folder of this computer |
| `scripts/editor_playing.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs playing in the editor with a new 3D and a new 2D game: *Scene* and *Game* side by side, the frame, *Play changes*. The steps are in `crates/skald-cli/tests/editor/playing/`. `SKALD_AS=uhd` shows it as on a small card, the memory in use stands at the bottom right |
| `scripts/editor_cost.sh SKALD FOLDER OUT 1366x768 1` | What a picture of the editor costs with a new `thirdperson` and a new `survival`, three times each, once while editing and once while playing: the mean and the longest of 120 frames for the interface, the processor and each step of the card. The third picture shows the list of these steps under *GPU*. `SKALD_AS=uhd` takes the way of a small card, but the times stay those of the card that is really there |
| `scripts/editor_screens.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs the window *Screens* at each size and scale, with the screens in `crates/skald-screen/tests/screens/` and one that the steps in `crates/skald-cli/tests/editor/screens/all.json` build |
| `scripts/editor_flat.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs the editor with a new 2D game: a figure with the squares for its body and lamp, a platform while it is moved, the pictures of the prefabs. The steps are in `crates/skald-cli/tests/editor/grove/`. It needs the package `platformer` |
| `scripts/editor_together.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs the editor while two agents work in the same yard: the list to review, the button with news, a change that waits, its preview before and after, and a build that asks. The agents are commands with `--as`, the clicks are in `yard/together.json`. It keeps settings of its own in `cache/own` of the game |
| `scripts/editor_menus.sh SKALD FOLDER OUT 1366x768 1 …` | Gives a new 2D game a first menu, a pause and two ends, only by clicks in the editor, then plays through all of them and photographs each. The steps are those of the test `crates/skald-cli/tests/elements/menus.json`, which runs without a card |
| `scripts/editor_halt.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs a stopped script in the editor: a breakpoint, one with a condition, the values beside the lines, going back in time while the game is stopped, going on. The game and the steps are in `crates/skald-cli/tests/editor/halt/`. Only with a graphics card, without one the editor cannot go back in time |
| `scripts/editor_words.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs the completion of words in the panel *Scripts*: the engine, a call, own fields, a module, names of the script. The component and the steps are in `crates/skald-cli/tests/editor/words/` |
| `scripts/editor_pages.sh SKALD FOLDER OUT 1600x900 1` | Takes the pictures of the editor for the website and the guides, all in one size: `editor_together.sh`, `editor_halt.sh`, `editor_yard.sh`, `editor_flat.sh`, then a new 3D game and its menus. The steps of the last two are in `crates/skald-cli/tests/editor/pages/`. What happens to them then says [CONTRIBUTING.md](../../../CONTRIBUTING.md#change-the-documentation) |
| `scripts/editor_look.sh SKALD FOLDER OUT` | Opens the editor with a real window and a new game, and takes the pictures of `skald editor look`: once as it opens, once after an agent put a cube into the scene and waits with a build. `windows.txt` is the answer of `skald editor windows`. The window stands on the screen for about 20 seconds, without sound |
| `scripts/editor_windows.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs the windows *Versions*, *Build*, *Project settings* and *Packages* in a new game, at each size and scale. The steps are in `crates/skald-cli/tests/editor/windows/`. *Packages* also asks the public list |
| `scripts/editor_old.sh SKALD FOLDER OUT 1366x768 1 …` | Photographs a 2D game from 0.2 whose package is missing: the button that adds it when the game does not start and when it stops while running, and the game after the click. The steps are in `crates/skald-cli/tests/editor/old/`. Needs the internet |
| `python scripts/shader_numbers.py` | Lets slangc translate functions of the shaders to C++, runs them on the processor (`shader_host.py`) and checks what comes out: covers on paint, a river behind houses, distant grass on the ground, light through leaves, both sides of cards that keep their normals, the disc of the sun, the width of tar over cracks, where a mirror image was in the last picture, how smooth its edges are and which image they follow (`shader_mirrors.py`), whether the picture of a distant tree is cut off at its edge, mist along a ray, what counts as a roof below a tree, how long coloured sunlight stays behind moving glass and how calm it is behind a still pane, the normals of things that are scaled unevenly (`shader_normals.py`), and whether gaps in the high clouds end in single fibres (`shader_veil.py`). A new check is a file in `scripts/numbers/` and a function in the script. Needs a C++ compiler, no graphics card |
| `python scripts/test_inspect.py [PROGRAM]` | `skald inspect` has to find every mistake that was put into a scene on purpose, and nothing else |
| `python scripts/try_engine.py FOLDER_OR_ARCHIVE` | Shows that a packed engine needs nothing else: it makes, checks, plays, builds and starts a game in a fresh folder. `--no-gpu`, `--keep` |
| `python scripts/try_packages.py FOLDER` | Windows only, with a packed engine and the public list: adds, updates, copies and removes published packages, with spaces and umlauts, with paths over 260 characters, while other programs hold files, with the editor open and in three games at once, and begins a game with a published example, the second time without a network. *Full* runs it |
| `python scripts/ci/old_games.py lift PROGRAM GAMES.tar.gz OUT` | Takes games of an older Skald through `skald upgrade`, with packages and with objects, plays them and compares every byte after `--undo`. A game that already has the new names has to play as it is first, and the upgrade may only touch its `game.toml`. `make` packs such games with the published program, only on Windows. `old-games.yml` runs both |
| `python scripts/ci/far_models.py measure PROGRAM GAME OUT.tsv` | Writes for every material of every model of a game how many square metres are left where an error of 0.005 to 0.32 m is no longer seen. PROGRAM is `cargo build --release -p skald-asset --example far`. `compare OLD.tsv NEW.tsv` names what keeps less than half of what the older version draws. Fewer than 20 lost pixels are only listed: the last steps of detail begin a little earlier or later with every change. The limit was 100 once, and a trunk that lost 42 and nine lanterns that lost 29 went through. In 0.3.2 two twigs that touch made a whole birch lose its twigs, and no check without a card saw it. What an older version drew larger than the model is, such as leaves that grew too wide far away, counts only up to the size of the model: getting that right is no loss. `far-models.yml` runs all of it |
| `bash scripts/ci/fresh_linux/start.sh` | The story of `fresh-linux.yml`, needs Docker and `gh`. Its commands come out of the section *On Linux* of the guide, so a changed guide is tried as it stands. The user lives in an empty container, because GitHub's Ubuntu brings libraries that others lack. Only the imitated screen (`Xvfb`) runs outside |
| `scripts/ci/fresh/start.ps1` | Only for a machine that is thrown away: makes the Windows user *Zoë Müller* and lets this user walk from the first download to the last uninstaller. `story.py` lists the parts, each is a function in a file beside it. The result `report.md` knows four words: `good`, `wrong`, `note`, and `no card` for what cannot be shown without a graphics card. `fresh-windows.yml` runs it. A good notice of the editor stays for 3.5 seconds, so `press.ps1 -Then` presses and looks for the answer in one go. Two calls one after the other missed it once. |
| `python scripts/play_examples.py --skald PROGRAM` | Makes a new game from every [example](https://github.com/skaldengine/packages/tree/main/examples), checks it and lets its bots play. For the branch `ci-new-doors` it takes the examples of the branch `new-doors`, if there is one, else those of `main`. *Full* runs it on Linux |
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

### The laboratory on GitHub

The models of `tests/lab` are not in the repository, so its bots cannot play from a fresh copy. `laboratory.yml` makes what it can and puts stand-ins in the place of the rest.

| Program | |
|---|---|
| `python scripts/ci/lab_make.py --skald PROGRAM [NAME …]` | Runs the programs in `[make]` of `scripts/ci/lab.toml` at the same time. They make the models whose real shape counts, and the height maps. `after`: what has to be finished before. Needs numpy, scipy, Pillow and numba. Some end with an error because a scan is missing. What they made before counts |
| `python scripts/ci/lab_test.py --skald PROGRAM --out FILE.json [BOT …]` | Fills the gaps with stand-ins, lets every bot play and says which failed. It takes files out of `tests/lab` and therefore only runs with `CI=1` |
| `python scripts/ci/lab_measure.py FOLDER NAME … [--hull NAME …]` | Measures real models and writes them into `scripts/ci/lab_stand_ins.json`. Needed when a model that cannot be made is new or has changed |

- Without a picture only the size, the bones and how thick a figure is around each bone count. A stand-in has exactly these. It is a box, so it is no use where somebody touches the real triangles: a bot whose scene has a stand-in with the collider `mesh`, or one that breaks, is left out instead of being green for the wrong reason.
- `[characters]` names figures that move with recordings. These exist only as a download. The scenes with those in `without` are left out, because their bots look at the recordings themselves. Those in `computed` lose the line `moves`, so the engine works out how they walk, and stand still instead of playing a recorded clip. That is enough where a bot looks at rules, as in the arena.
- `[shapes]` names models whose box is as good as their real shape, for example a car that only stands in the way.
- `[known]` names bots that fail at the moment. They play, but do not turn the run red. When one passes again, the run says so.
- `lab_make.py` lets all machines calculate with AVX2 only. On one and the same machine a fifth of the models of `climbing` came out as other files with AVX-512 than without, so a bot could pass on one machine and fail on the next. The noise and `sin` of numpy are not the reason, they give the same numbers on both.
- Every program gets a folder of its own for what numba compiles. With a common one they read each other's half-written files.

### How fast the machines of GitHub are

Two machines of the same name differ a lot. On 26 December 2026 two of them compiled the same commits side by side, and one needed about 1.4 times as long for `rapier3d`, `read-fonts`, `skald-cli` and `skald-editor`, which were set up the same on both. So one run before and one after a change prove nothing. Compare steps that the change does not touch, and take their ratio off first.

This is how one idea fell: `[profile.fast]` takes over from `release` that a few crates (`skald-sound`, `skald-nav`, `skald-body`, `skald-sim`, `skald-land`, `skald-net`, `skald-files`, `skald-asset`) are compiled without small steps. Compiling them with `incremental = true` and 256 parts looked a quarter faster, 613 s became 463 s after a large merge. The ratio of the machines explains it, so the profile stayed as it is.

## Building and publishing

| Program | |
|---|---|
| `scripts/setup.sh`, `scripts/setup.ps1` | Fetches the shader compiler to `tools/slang`. No Vulkan SDK is needed |
| `scripts/upscalers.sh`, `scripts/upscalers.ps1` | Says which upscalers of others are here and where the missing ones are. Downloads nothing and agrees to no licence, both is for a human |
| `python scripts/build_times.py [CRATE …]` | Time and memory per crate, the slowest first. With names it changes a line there, builds and takes it back. `--sizes`: only sizes. `--env NAME=VALUE` tries another profile, everything after `--` goes to cargo |
| `python scripts/imports.py FOLDER_OR_FILE` | Reads which libraries the Windows programs in it need, and stops if a fresh Windows lacks one of them. Starts nothing, works on Linux too. `pack_engine.py` calls it at the end |
| `python scripts/pack_engine.py [OUT]` | Packs the engine for people who build games. `--zip`, `--servers=FOLDER`, `--no-build`, `--draft` (a test, contains folders of this computer). `--programs=FOLDER` packs what `programs.py` built, also on other machines, and stops if a file is not from this commit |
| `python scripts/programs.py OUT PROGRAM …` | Builds the programs of the engine for a release, any of `skald`, `player`, `server` and `try`, and writes a list with the commit and the checksums beside them. *Packages* builds them at the same time on several machines, `scripts/ci/programs_test.py` shows what is refused |
| `docker build -f scripts/server/Dockerfile --output player .` | Compiles `skald-server` for Linux, also on Windows. `--platform linux/arm64` for ARM |
| `python scripts/licences.py` | Licence texts of all Rust crates. A crate without a file of its licence gets the usual text of it |
| `python scripts/web/play.py OLD NEW BUILT` | Makes the next state of the repository `skaldengine/play`: OLD is a checkout, NEW the folder to write, BUILT a folder with a page of `skald build --web` for every game in the table at the top of the script. Adds the keys and the page with all games, and prints what changes. The files of the pages that are online stay for one more round: for ten minutes a browser may still show the old `index.html`, and that one names them. A branch named `ci-web-more…` does all of it and plays the result in Chrome: `tests/web/online.py` after the page that is online, so that saved games stay, `tests/web/games.py` on a computer and `tests/web/phone.py` with fingers. It publishes nothing. The folder and the `id` of a game must never change, its saved games hang on both. They hang on the address too, `play.skaldengine.dev`. GitHub reads it from the file `CNAME` in `skaldengine/play`, which the script takes over from OLD like everything else that is not a game |
| `python scripts/next_release.py [LIST] [--check]` | Puts texts that were written ahead into README, documentation and website |
| `python scripts/site.py [--serve [PORT]]` | Builds the website into `site/dist`. `--media DIR`, `--out DIR`. `site_search.py` beside it makes what search engines and shared links read: titles with *Skald Engine*, because other programs are called Skald too, one description for every page, the picture for shared links, the facts about the program as JSON-LD, `sitemap.xml` and `robots.txt`. A description comes from the first paragraph of the guide. Where that does not say what the page is about, the text is in `OWN`. Two pages with the same title or description stop the build. The sitemap names no dates, because the checkout on GitHub does not know them. The browser games are not in it, because a sitemap may only name pages of its own address. The address `skaldengine.dev` is a setting of the repository under *Pages*. A website that a workflow publishes keeps it without a file `CNAME`, GitHub would not read one. The old address `skaldengine.github.io/skald/` leads to the new one. `skaldengine.github.io/packages/` has to stay as it is, because every Skald that was given away loads the list of packages from there. `CONFIRM` is the place for the value of the Google Search Console. `site_release.py` asks GitHub for the newest releases of Skald and the Hub and makes the list of downloads from them: version, day, sizes, links. With `GH_TOKEN` in the environment it may ask more often. If GitHub does not answer, the page links to the releases, names no version and the build says so with a warning. After a release of Skald `pages.yml` starts itself once more on `main`, because only `main` may publish. A release of the Hub does not do that: `gh workflow run pages.yml` |
| `python scripts/site_look.py [ADDRESS or FOLDER]` | Opens every page of the website in Chromium, Firefox and WebKit, light and dark, on a computer and at the width of a phone: pictures that do not show, requests that fail, errors of scripts, texts that are hard to read, pages wider than the window, films that stand still, the search, a page that jumps while it loads, links to other sites. It clicks through every row of tabs and measures the texts again. The start page is always light and says so in `color-scheme`, so it is not asked for a dark look. Chromium also says how long a page takes. Needs `pip install playwright` and `playwright install`. GitHub does it for branches named `ci-pages-…` and after every publication, pictures of the pages are in the artifact. WebKit there is the core of Safari, but not Safari on a phone. WebKit cancels films that still load when a page closes and does not always call them media, so a cancelled film is no fault. A missing one answers 404, and one that does not play is found on the start page. |

## Pictures and fonts

| Program | |
|---|---|
| `python scripts/kind_pictures.py [KIND …]` | Takes the pictures for the window "New project". Needs a graphics card. `SKALD`: the program |
| `python scripts/font.py FONT.ttf GAME [--weight 500]` | Writes `font.png` (distance field) and `font.json` into the game. Needs numpy, scipy, Pillow |
| `python scripts/sheet.py OUT.png COLUMNS WIDTH PICTURE …` | Puts pictures beside each other |
| `scripts/flat_art/cave.py`, `glade.py`, `vale.py`, `depths.py`, `knight.py`, `tallow_game.py`, `field.py` with a game folder | Paint the pictures of the 2D games. The other files there are their tools. Rows and columns are `[row, column]`, row 0 is at the top |
| `python scripts/flat_art/preview.py OUT.png PICTURE …` | The same pictures enlarged |

## Measuring agents

`python scripts/eyes/run.py` measures what the seeing commands are worth to an agent: twenty tasks, each once with and once without them. `list`, `prepare TASK [--without]`, `check TASK`, `verify` (is each task wrong first and can be solved?), `run --agent "…"`, `report`. `run` gives the order on the standard input and expects JSON with `usage` at the end. Results are in `cache/eyes/results.jsonl`.

## No comments, only English names

`scripts/plain/` keeps comments and German names out of the code.

| Program | |
|---|---|
| `python scripts/plain/guard.py` | Names every comment and every German word in a name. Runs with `check_size.py`. Exceptions are in `keep.toml` |
