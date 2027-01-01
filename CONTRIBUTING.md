# Contributing to Skald

Skald is an early version, tested on one computer. The most useful thing you can give it is a report from yours, whether something broke or not. After that come ideas, corrections of the documentation, and code. Before a large change open an issue and say what you plan, so that nobody spends a week on something that does not fit.

Everything happens in the [issues](https://github.com/skaldengine/skald/issues) and pull requests of the [repository](https://github.com/skaldengine/skald). English is the language of both.

| I want to | |
|---|---|
| Report that something is wrong | [Report a bug](#report-a-bug) |
| Say that it works on my graphics card | [Report a graphics card](#report-a-graphics-card) |
| Suggest something | [Suggest something](#suggest-something) |
| Correct or extend a page | [Change the documentation](#change-the-documentation) |
| Change the engine | [Build the engine](#build-the-engine), [Rules for code](#rules-for-code), [Before a pull request](#before-a-pull-request) |

If you want to make a game and not to change the engine, you need none of this. Begin with [Getting started](docs/en/getting-started.md).

## Report a bug

First see whether [Troubleshooting](docs/en/troubleshooting.md) or [Known limitations](docs/en/limitations.md) has it, and whether an issue for it exists.

A report is useful when somebody else can see the same thing. In this order:

1. **What you did, what you expected, what happened instead.** Three sentences are enough. Copy messages word for word as text, not as a picture.
2. **The version.** `skald --version`. If you build from source, the commit: `git rev-parse --short HEAD`.
3. **The smallest game that shows it.** Start with `skald new trial --kind empty` or the [kind](docs/en/kinds-of-games.md) that is closest, add only what is needed, and attach the changed files or paste them. This is worth more than everything else on the list, and it often shows that the mistake was somewhere else.
4. **The report about your computer**, if it has to do with the picture, the speed or a crash:

```sh
cd mygame
skald doctor --report
```

This renders some views several times, which takes a few minutes, and writes `skald-report.html`: graphics card, driver, features and limits, times, ten pictures, the last crash and the last [stutters](docs/en/performance.md#stutters). User name, computer name and the paths that contain them are replaced by `<user>`. **Nothing is sent.** Open the file in a browser, look at what is in it, then attach it. It contains pictures of your game. If you do not want to show those, make the report in a game from `skald new`.

If the program does not even start, the output of `skald doctor` alone is enough.

What else helps, depending on the bug:

| Bug | Attach |
|---|---|
| A crash | `crash.txt` and `last.replay` from the newest folder in `cache/crash/`. [After a crash](docs/en/graphics-cards.md#after-a-crash) says what they contain. Look for your name in `crash.txt` before |
| It crashes without any message | The last 20 lines with `SKALD_LOG=debug` in the environment |
| Something happens only sometimes | `skald replay save trouble.replay` directly afterwards. Say with which version of the game it was recorded |
| The picture is wrong | `skald look --out wrong.png`, and the same with `SKALD_WITHOUT=async_compute,async_loading,ray_pipeline`. Is it still wrong? |
| It is slow | The answer of `skald perf`, and of `skald perf cpu` |
| It stutters | The answer of `skald perf hitches 1` |
| An online game goes apart | `net.toml`, the lines beginning with `net:` from both computers, and whether `skald net sim --players 2` shows it too |
| An import looks wrong | The model, if you may share it, and what `skald import` printed |

A bug that lets somebody break into a computer, for example through a server, a game that is joined or a file that is opened, does not belong into a public issue. Use *Report a vulnerability* under *Security* on the page of the repository if it is offered there. Otherwise open an issue that says only that you found one, without saying how it works.

## Report a graphics card

NVIDIA and AMD cards, Linux, laptops with two cards and cards with 6 to 8 GB are what is missing most. Run `skald doctor --report` in one of the small games and attach the file, also if everything looks right. One sentence is enough: how it felt, and whether something flickered.

## Suggest something

Say what you want to make, not only which function you miss. "In my game the player should paint on walls" leads somewhere else than "add a function for textures", and maybe there is a way already. `skald docs WORD` and `skald recipe` find many of them.

Good to know before:

- Skald is one engine for every kind of game. What only one game needs belongs into that game or into a [package](docs/en/packages.md).
- A game is a folder of text files. The editor writes the same files that people and agents write by hand, so a suggestion for the editor needs an idea of what stands in the file.
- What a game does not use should cost it nothing, neither time nor memory.
- [Limitations](docs/en/limitations.md) lists what is missing on purpose and what is missing because nobody has done it yet.

## Build the engine

| You need | |
|---|---|
| Rust | 1.88 or newer |
| A C++ compiler | On Windows the C++ build tools of Visual Studio, on Linux `build-essential` |
| On Linux also | `pkg-config libasound2-dev libudev-dev` |
| Python 3 | Only for the scripts in `scripts/` |

```sh
git clone https://github.com/skaldengine/skald
cd skald
scripts/setup.sh                 # once: the shader compiler. In PowerShell: scripts/setup.ps1
python scripts/packages.py       # once: the packages that some tests need
cargo build --release            # target/release/skald
cargo test --release --workspace # needs no graphics card
```

[Build from source](docs/en/getting-started.md#build-from-source) says more about each step.

Always build with `--release`. The program finds `shaders/` in the folders above it, so it can be called from anywhere as long as it stays in `target/release`.

The game `lab` in `tests/` needs [files that are not in the repository](docs/en/demos.md#the-laboratory). To try a change you do not need them: `skald new trial --kind thirdperson` makes a game that has everything, and `skald --game trial dev` runs it.

While you work:

| Change in | What to do |
|---|---|
| `shaders/` | Nothing. `skald dev` reads a saved shader again while it runs |
| `crates/skald-core/lua/` | These modules are part of the program. With `SKALD_LUA=crates/skald-core/lua` in the environment, the dev mode reads them from there and reloads them |
| `crates/` | `cargo build --release`, then start the dev mode again |
| `docs/en/` | See [Change the documentation](#change-the-documentation) |

[Architecture](docs/en/architecture.md) explains how the engine works inside, and the table *Where things are* in [AGENTS.md](AGENTS.md) which folder is responsible for what. `AGENTS.md` is written for coding agents, but it is the shortest introduction for people as well.

## Rules for code

Most of them stand in [AGENTS.md](AGENTS.md) too, and the first is checked by a script.

- **One file, one topic.** No source file has more than 300 lines or lines wider than 120 characters: Rust, Slang, Luau, Python, shell. When a file grows past that, split it by topic into a folder of the same name.
- **The engine knows no demo.** Nothing in `crates/` or `shaders/` may ask for the name of a game or a model of one.
- **Files go through `skald-files`.** Never use `std::fs` for something a game reads, because in a finished game it lies in a pack. `root.engine("…")` is a file of the engine, `root.join("cache/…")` one of the user, `root.game(name)` the folder of a game.
- **Units** are metres, seconds and degrees. y is up, forward is −z, right is +x.
- **Numbers belong into TOML, logic into scripts.** Unknown keys are errors.
- **Randomness and time come from the engine** (`rand`, `time.now`, `wait`), so that a recording plays the same again. Nothing in a step of the game may depend on the clock of the computer or on the order of threads.
- **Messages say what is wrong and how to fix it**, in one plain English sentence. A list of what would have been right helps more than the word *invalid*.
- **Everything is English, and the code has no comments.** Say it with names. What the code cannot show, a measured value or a reason, belongs into `docs/en/internals/`. `scripts/check_size.py` checks both.
- **The server stays small.** Below `crates/skald-server` there is no window, no sound and no gamepad.
- **A new thing comes with its page.** Who adds a key, a function or a command describes it in `docs/en/`.
- **A new thing costs nothing while it is not used**, neither time nor memory.

Good first changes are those with a list to extend: a [model](docs/en/models.md), a surface, a [sound](docs/en/making-sounds.md) or an [effect](docs/en/effects.md) in stock, each a function in `src/kinds/` and a line in `src/stock.rs` of its crate, or a [recipe](docs/en/seeing.md#skald-recipe).

## Before a pull request

```sh
cargo fmt --all
cargo test --release --workspace
python scripts/check_size.py     # no file over 300 lines
scripts/check_shaders.sh         # after changes to shaders: translates every entry point
python scripts/check_guides.py   # after changes to a guide or a kind of game: does what the guides say
```

None of these needs a graphics card. GitHub runs all of them, see [Tests on GitHub](#tests-on-github).

Three more, if you have a card and your change is about them:

| Change in | Check |
|---|---|
| The picture | `skald --game trial compare` before the change stores the views, afterwards it shows the differences. Put a picture from before and after into the pull request |
| Speed | `skald perf` before and after, at the same place and with nothing else running |
| The editor | `scripts/check_editor.sh` clicks through it without hands. It needs the game `lab` with its files |

A good pull request does one thing. In its text say what was wrong or missing, what it does now, and how you tried it, with card and system if it is about the picture. If you could not test something, say so.

If a [coding agent](docs/en/agents.md) wrote the change, say so, try it yourself and make sure you can explain what it does. You answer for it like for any other code.

## Tests on GitHub

Whoever may push to the repository can let GitHub build and test, without a computer that is fast enough for it. The name of the branch decides what happens:

| What you do | What runs | Workflow |
|---|---|---|
| Push a branch `ci-<topic>` | **Fast**, on Linux, three jobs side by side: the tests, the shaders, and whether everything a game needs compiles for a browser. The two small ones end at once if your branch does not concern them. The tests are format, sizes of files, the links of the website, a first look of the compiler that ends the run after a few minutes if there is a mistake, the tests of every crate that is changed or depends on a changed one, the tests of the world, the sound and the simulations once more [with a single thread](docs/en/performance.md), and a new 2D game that loads its package from the public list, and that says what to do when there is no network. A new push cancels the run before | `fast.yml` |
| Push a branch `full-<topic>` or open a pull request. For `main`, once an hour if it has changed, and before every nightly | **Full**: every test on Windows and on Linux, all shaders, the [guides](#change-the-documentation) followed to the letter, and on Windows the engine is packed, a game is made, checked and played with it outside of the repository, and published packages are added, updated and removed | `full.yml` |
| Nothing, once a night | **Packages**: the finished engine and the servers for Windows and Linux, each tried out. The programs are [built once](#tests-on-github), side by side with the tests, and what was tried is what is published. If all is green, the full run too, they become the prerelease [`nightly`](https://github.com/skaldengine/skald/releases/tag/nightly). [Two things](#what-may-be-red-in-a-nightly) may be red. Nothing runs if nothing has changed | `packages.yml` |
| Push a branch `lab-<topic>`, and nothing, once a night | **Laboratory**: the bots of `tests/lab` play their scenes without a picture. The models are made on the way, see [The laboratory on GitHub](docs/en/internals/scripts.md#the-laboratory-on-github) | `laboratory.yml` |
| `gh workflow run full.yml --ref BRANCH`, also with `packages.yml` | The same by hand. Only `main` becomes a nightly | |
| `gh workflow run pictures.yml --ref BRANCH` | Pictures of small games, drawn by the processor instead of a graphics card. `-f as=hd620` plays an [old card](docs/en/graphics-cards.md#play-an-old-card), `-f validate=true` lists the messages of the validation layer | `pictures.yml` |
| `gh workflow run site.yml --ref BRANCH` | The website of your branch and the published one, opened in three browsers, see `scripts/site_look.py` in [the scripts](docs/en/internals/scripts.md#building-and-publishing). Also runs for branches named `ci-pages-…` and after every publication | `site.yml` |
| `gh workflow run water.yml --ref BRANCH` | Draws still, running, swelling and open water without a graphics card, and once from below, and computes a shader with fixed tables before and after `pipeline/tables`. Also runs when one of them changes | `water.yml` |
| `gh workflow run card.yml --ref BRANCH` | The small program that [describes a graphics card](docs/en/graphics-cards.md#describe-your-own-card), for somebody without Skald. Also runs when that program changes | `card.yml` |
| `gh workflow run old-games.yml --ref BRANCH` | A published version, by default the last one with the old names, `-f old=RELEASE` takes another, makes a game of every kind, yours takes them over with `skald upgrade`, checks them, lets their bots play and takes everything back. Games that already have the new names have to play without an upgrade too. Also runs when the upgrade changes | `old-games.yml` |
| `gh workflow run far-models.yml --ref BRANCH` | Prepares every model of the three demos with a published version and with yours, and compares how much of each material is left at every distance, without a graphics card. Red when a material keeps less than half of what the older version draws, a tree without its twigs for example. `-f old=RELEASE` takes another version, choose one whose far views are right. Also runs when the preparation of models changes | `far-models.yml` |
| `gh workflow run fresh-linux.yml --ref BRANCH -f new=RELEASE_OR_RUN` | Does on an empty Ubuntu what [On Linux](docs/en/getting-started.md#on-linux) says, word for word, with the published files or those of a run of *Packages*: unpack, install, make, play and build games, open windows with a card that the processor imitates, the Hub, and in short Ubuntu 22.04, Debian, Fedora and Arch | `fresh-linux.yml` |
| `gh workflow run fresh-windows.yml` | A new user of Windows with an umlaut and a space in the name, who has nothing yet: the published Hub, the last version, the nightly beside it, old games taken over and back, a new game built and started, everything removed again. `-f new=v0.3.0` takes another release, `-f old=v0.3.0` begins with a newer one, `-f before=v0.1.1` installs that Hub first and lets it update itself. Uses only published files, so the branch does not matter | `fresh-windows.yml` |
| `gh workflow run web.yml --ref BRANCH` | The way to games in a browser: a small page with scripts, physics and `wgpu` in Chrome, what one core costs the starter games, and which crates compile for a browser | `web.yml` |

Begin with `ci-`. Take `full-` when a change is done, or when it concerns Windows. The fast run compares with the point where your branch left `main`, so it tests the whole branch and not only the last push.

**Read a failure.** Every job ends with the step *Result*. It is the only one that turns red, and it says in a few lines what is wrong: the errors of the compiler, or each failed test with its message and the command that repeats it. The same text stands on the page of the run.

```sh
gh run list --branch ci-mytopic          # the number of the run
gh run watch NUMBER --exit-status --interval 120   # wait for it, not more often: all share 5000 requests an hour
gh run view NUMBER --log-failed          # only what failed
```

If *Format* failed, run `cargo fmt --all`. If only the full run fails, look whether it is the job on Windows: paths, line ends and open files behave differently there.

**Try the engine of a commit.** Every full run keeps the packed engine for Windows for five days, also if a test failed: `gh run download NUMBER --name skald-windows-COMMIT`, or at the bottom of the page of the run. It is a build for tests, not a release: the profile `fast` instead of `dist`, and it names folders of the machine. A run of *Packages* has no such build. It tries the finished engine instead, on Windows with everything that *Engine on Windows* does, and keeps it as `skald-windows-x86_64` and `skald-linux-x86_64`.

**Why it is fast.** After every push to `main` the workflow `cache.yml` compiles all tests and keeps them, and the fast runs of all branches begin with them. The less your branch lags behind `main`, the less is compiled: merge `main` into it now and then. Cargo takes a file for changed when it is newer than the build, and on GitHub every file is new. `scripts/ci/stamp.py` therefore gives each file whose content is still the same an old date, and only changed crates and those that depend on them are compiled again. The kept files also hold what the compiler needs to build only the changed functions of a crate. GitHub keeps 10 GB for the whole repository, and one kept build has about 5. After a changed dependency or a new version Cargo leaves the old build beside the new one, so `scripts/ci/trim.py` removes everything the last build did not name. The profile `fast` in `Cargo.toml` is `release` without debug information. `skald-read` is always among the tested crates: its tests ask a crate of others for more than the engine does, and without it Cargo would build that crate once more. A new version of Rust makes the first run after it slow, and so does a new dependency of a crate that many others need. `scripts/ci/tests.py` runs several test programs at the same time, and the result names the slowest tests. A test that needs the models, textures and sounds of a new game takes them from `skald_start::Once`, which makes each of them once for a whole test program and copies it from then on. If every crate is concerned, compiling takes 14 to 19 minutes and testing 13 to 18, so the job may take up to 60. A new version in `Cargo.toml` concerns every crate until it is in `main`. Machines with an ARM processor run the tests about a minute faster, but on a busy evening jobs waited 11 to 16 minutes for one, and 3 to 6 minutes for an x86 machine. All of GitHub's machines together do at most 20 jobs of the organisation at once, so a branch that is not finished costs others time: push when there is something to test.

**Every program of a release is built once.** *Packages* starts the jobs *Programs for …* and *Server for …* together with the tests. Each calls `scripts/programs.py`, which writes beside its programs a list with the commit, the profile and the checksum of each file. *Engine for …* builds nothing: `pack_engine.py --programs=FOLDER` compares these lists with the commit it packs and stops at a foreign, changed, missing or unknown file, then writes `COMMIT.txt`. Before, it built all four programs one after the other when the servers were done, which took 42 minutes on Linux and 53 to over 85 on Windows, and the run as long as 97 minutes on a good day.

**A red full run gives way.** `main` is not tested after every push but once an hour, so that branches get the machines. `gh workflow run full.yml --ref main` does it at once. GitHub starts what is planned for a certain time late, on the first day about an hour, and may leave it out. Only one full run of `main` runs at a time. As soon as one of its jobs has failed and a newer commit waits, `scripts/ci/give_way.py` stops it.

### What may be red in a nightly

Two things do not stop a nightly, and the text of the release names both:

- The tests in `scripts/ci/slow_on_windows.txt`, if nothing else is red in the tests on Windows. They fail there because the machines of GitHub are slow. Each line is a test program and the name of the test. This counts only inside of `Packages`: **Full** by itself stays red. Take a line out as soon as its test is repaired.
- The player for browsers. If it cannot be built, the engine is packed without it.

Everything else has to be green, for exactly the commit that is published: either the full run inside of `Packages`, where *Engine for windows-x86_64* does the work of *Engine on Windows*, or an earlier one of the same commit in which all three jobs were green.

The text is `scripts/ci/nightly.md`. What is new stands in `scripts/ci/nightly_new.md`, one line that begins with `- ` for each thing. Add a line with your change. A nightly shows only the lines that the last one did not have, so nothing is told twice, and old lines may go whenever you like. If there is no new line, it lists the names of what was merged since then, and if there is nothing at all, it leaves the section out.

## Change the documentation

The pages are Markdown files in `docs/en/`. The program carries them inside for `skald docs`, and the website is made from them. A correction of a sentence needs no building at all: change the file on GitHub and send it.

How the pages are written:

- Plain direct sentences in the present tense. No praise. A reader wants to know what it does, not how good it is.
- Every sentence is true for the code as it is. Look into the source for names, defaults, units and ranges, and write only what you found there.
- Begin with what it is for and when to use something else. Then the smallest example that runs, with file names. Then the rest.
- Keys and functions go into tables with default and unit, ideas into sentences.
- Messages are copied word for word.
- Numbers about speed name the graphics card they were measured on. Without a measurement there is no number.
- Existing headings keep their names, because other pages link to them.
- Blocks of code name their language: `toml`, `lua`, `sh`, `json`, `c`, `console`.

A new page needs three things: the file in `docs/en/`, its name in `DOCS` in `crates/skald-cli/src/tools/docs.rs`, and its name in `NAV` in `scripts/site.py`.

```sh
python scripts/site.py           # builds the website into site/dist and names every broken link
python scripts/site.py --serve   # the same, and shows it at http://127.0.0.1:8000/
```

Needs only Python. It stops if a link, an anchor or a page in the list is wrong.

The pictures of the landing page and of the guides are in `docs/media/site`. A guide shows one with `![what is to be seen](../media/site/NAME.webp)` on a line of its own. `skald docs` and the manual in the editor leave that line out, the website opens the picture in full size on a click. The words in the brackets are what a screen reader says: name what matters in the picture. On the landing page `NAME-small` is for narrow windows and `NAME-phone`, a cutout, for phones.

The pictures of the editor come from [`scripts/editor_pages.sh`](docs/en/internals/scripts.md). Take them again when the editor looks different, and never touch them up. What only the nightly build has is called so in the text.

The films are too large for Git: they come from `site-films-2.zip` beside release v0.0.1 and belong into `docs/media/films`. Without them the page shows the pictures. The list of downloads on the landing page, with versions, dates and sizes, comes from the newest releases while the page is built. Without a network the page links to the releases and names no numbers.

The guides, *Your first 3D game* and its neighbours, are followed to the letter by `scripts/check_guides.py`. The first line of every block of code there says into which file it belongs. If you change one, run the script.

Some sentences are waiting to be replaced at the next release: links to the download, the number of the version, notes that something is only in the nightly. `scripts/next_release.toml` lists them, and `python scripts/next_release.py` puts all of them in at once. The automatic build stops if one of them has changed, then change it there as well. It also stops if a line that is not in the list names the last version or says that something waits for the next one. Either it gets a `[[text]]`, or a `[[stays]]` if it is true after the release too.

## Licence

Skald is under the [Apache License 2.0](LICENSE). What you send in on purpose to become part of it is under the same licence, without further conditions, as its section 5 says. There is nothing to sign, and you keep the rights to your work.

Send only what is yours to give. For code, models, textures, sounds or fonts of somebody else, name the author, the source and the licence in the pull request. Games made with Skald may be sold, so think of whether that licence allows it.
