# Working with an agent

Everything a coding agent needs is in text files and in a program that answers with text and pictures. This page describes the loop: change a file, see what it did, decide.

It is written for people who let an agent work on their game and for the agent itself. Any agent that can edit files and call programs is enough. If it speaks the Model Context Protocol, the [MCP server](#mcp-server) spares it the shell and hands it the pictures directly. Whoever works by hand can use the same commands: all of them are in [Commands](cli.md).

## Five minutes to begin

```sh
skald new mygame --kind thirdperson
cd mygame
```

Open the agent in this folder. It finds `AGENTS.md` there, which explains the loop, the files and what to do before finishing. Many agents read a file of this name by themselves. If yours looks for another one, tell it once: "Read AGENTS.md first."

Then give it something with an end that can be seen:

```text
Put three lanterns beside the way to the gate. They light up when the hero comes near.
Check with skald check and skald test, and show me a picture of it at night.
```

What makes such a task go well:

- **Say what the player should see or feel**, and leave the way to the agent.
- **Say how it is checked.** A bot that passes, a picture from a certain place, a frame time.
- **One thing at a time.** After each one the game still works, and `git commit` keeps it.
- **Watch while it works.** Start `skald dev` with a window yourself before the agent begins. Its commands go to that window, and you see every change.
- **Look at the picture yourself.** An agent finds a floating stone with `inspect`. Whether the place is beautiful, you decide.

`skald new` writes the short version for the agent itself into every new game, as `AGENTS.md`. Whoever works on the engine finds [another one](../../AGENTS.md) in its repository.

## The loop

A new project starts with `skald new mygame`. All commands on this page are called in the folder of the game. The names in the examples come from a game with a hero called `hero` and an opponent called `boss`. Use the names from your scenes.

1. Start the dev mode once and leave it running: `skald dev --headless`.
2. Choose a view: `skald look --at boss --side front`.
3. Change a file of the game.
4. Run `skald change` and look at the comparison picture.
5. Before finishing, run `skald check` and `skald test`.

On a computer without a graphics card, for example in the cloud, steps 1, 3 and 5 are the same. `skald describe` and `skald inspect` take the place of `look`, and `change` still reports errors: [Without a graphics card](cli.md#without-a-graphics-card).

`change` waits until the file has loaded, so there is nothing to time. It answers with the difference, not only with the new state:

```console
$ skald look --at hero:head
$ sed -i 's/^fog = .*/fog = 0.03/' scenes/start.toml
$ skald change
```

| Field | |
|---|---|
| `images` | First a sheet with before, after and difference, then the new picture at full size |
| `changed_percent`, `difference` | How much of the picture changed visibly, how strongly, where and probably why. See [Comparing pictures as the eye does](seeing.md#comparing-pictures-as-the-eye-does). |
| `errors` | File, line and reason. The last working state keeps running. |
| `gpu_ms`, `vram_mb` | Before and after |
| `shaders_s` | How long the graphics driver worked on new shaders before the change could go in. The game ran on meanwhile |
| `warnings` | For example that the change is expensive, or that nothing visible changed because the view points elsewhere |

After a change to a scene or a script, the engine rebuilds the world and replays the recorded inputs up to the same moment. Simple values, such as the hour or the place and color of a thing that no script uses, go straight into the running world, see [Hot reload](architecture.md#hot-reload). The before and after pictures therefore show the same situation. If the replay would take longer than five seconds, the scene starts again from the beginning.

A new or changed shader can keep the graphics driver busy for minutes. The game runs on as it was, and `look`, `state` and all other commands answer, with `waiting` in the answer as long as they show the state before the change. Only `skald perf` waits up to 90 seconds before it [measures](performance.md#reading-skald-perf). If the shader has a mistake, `look` and `perf` say in a warning that the one from before is still drawn. If `skald change` has waited for 45 seconds, it answers with nothing but `waiting`: the files, the programs that are still missing and the seconds so far. Run it again until `id` is there.

The shape of the answer:

```json
{
  "id": 4,
  "files": ["scenes/start.toml"],
  "errors": [],
  "ms": 180,
  "changed_percent": 34.1,
  "difference": { "…": "how strongly, where and probably why" },
  "gpu_ms": { "before": 11.8, "after": 12.1 },
  "vram_mb": { "before": 3120, "after": 3120 },
  "warnings": [],
  "images": ["…/cache/dev/compare.png", "…/cache/dev/after.png"]
}
```

The numbers are made up. `id` counts the changes since the start, `ms` is how long the loading took, without the pictures. They are made when `skald change` asks for them, so `cache/dev/change.json` has the comparison only after that. A file that cannot be seen, such as a sound, answers without a comparison. Two warnings belong to this command alone: `This change costs … ms more per frame (… → …)` when it is more than 12 percent and more than 0.4 ms, and `Nothing visible has changed in the picture. Is it the right view? 'skald look --at <entity>' sets it`.

## Before you look

A picture costs about 1500 tokens. Often an answer in words is enough and more exact:

```sh
skald describe                 # what is visible, how bright, what hides it, where one can walk
skald inspect                  # what is wrong: floating, stuck, holes, flicker, coarse textures, …
```

Run `inspect` after building something and once more before finishing. [Seeing, measured](seeing.md) explains both, and `place`, which finds a spot for a thing from relations such as "beside the altar".

## Finding the right value

Try several values at once instead of editing the file for each one:

```sh
skald variants env.fog 0.004,0.01,0.02,0.04
skald variants material.gold.a.rough 0.2,0.35,0.5 --at schwert
skald variants hero.tint "1;1;1;0,1;0.6;0.4;0.5" --at hero
```

The answer is one sheet with labelled pictures. The old value is restored afterwards. Write the chosen one into the file.

For a value that is hard to name, `skald set KEY` shows the current one, and a wrong key gets a list of those that exist.

## Judging movement

A single picture does not show a movement. `strip` photographs several moments and rewinds:

```sh
skald strip 0.1,0.2,0.3,0.4 --code "world:find('hero'):play('slash')" --at hero --side right
```

`skald strip --auto --at hero --code "…"` picks the moments itself and draws a time line, and `--versus` puts a second movement below the first. See [Judging a movement](seeing.md#judging-a-movement).

`--at` follows neither the character nor the camera: the view is fixed at the start. Use `--dist 1.5` if something leaves the picture.

## Playing

```sh
skald press --move "0;1" --frames 60           # walk forward for one second
skald press attack --frames 2 --after 40       # strike and watch it end
skald step --seconds 2                         # let two seconds pass
skald look                                     # what does the player see now?
skald rewind 3                                 # and again
```

`press` says in `keys` who took each key, or why nobody did: too far away, not looked at, switched off, in the air. `press` and `step` run without waiting for the clock. The game behaves the same every time: same inputs, same result.

Directions in `--move` are relative to the camera. To put a character in a certain place, move it directly:

```sh
skald eval "world:find('hero').pos = v3(2, 0, 5)"
```

For longer sequences, write a [bot](testing.md#bots). It can check the result and stays in the project as a test.

### Is it fun?

An agent cannot answer that, but it can find what is certainly not. `skald playtest --runs 8` lets [made-up players](playtest.md) loose and names holes, dead ends and places where everybody dies. A good order is: first the made-up players, then the agent looks with `replay load`, `look` and `describe` at each finding, then it repairs the cause, not the finding.

## Asking

| Question | Command |
|---|---|
| Is something broken? | `skald state` |
| What is in the picture, what is around? | `skald describe` |
| Is anything in the scene wrong? | `skald inspect` |
| Where is everything? | `skald query`, `skald query boss` |
| What does this script see? | `skald eval "return store.gewonnen"` |
| Why does this guard do that? | `skald ai why guard`, `skald ai show paths,senses` |
| Why does he move like that? | `skald anim explain hero`, `skald anim slide hero` |
| What costs time? | `skald perf` |
| How does it look without what stands in front of it? | `skald look --only boss` |
| Is it the texture or the light? | `skald look --at boss --debug 1`, then `--debug 4` |

`print` in a script appears in `state` under `log`.

What a certain table, function or command does, stands in the program itself. An agent does not have to guess from its memory, which most likely knows an older version or none:

```sh
skald docs topics                    # the list of pages
skald docs lights                    # one page
skald docs "contact shadow"          # every line with these words
skald docs commands                  # all live commands with their arguments
skald recipe door                    # small examples that run
```

## When something is wrong

| Symptom | Next step |
|---|---|
| Script error | `state` and `change` show file and line. The game stands still until the file is corrected. |
| `changed_percent` is 0 | The view does not show the change. Set it with `look --at`. |
| The difference picture shows changes everywhere | Snow, particles or the camera moved. Compare a view with `--at`. |
| A test bot fails | `skald replay load cache/tests/<bot>.replay`, then `rewind`, `step` and `look` around the last moment |
| The dev mode does not answer | Another process may still be calculating. The log of a dev mode started by the MCP server is in `cache/dev/log.txt`. |

## MCP server

`skald mcp` speaks the Model Context Protocol over standard input and output. A client configuration:

```json
{
  "mcpServers": {
    "skald": {
      "command": "/path/to/skald",
      "args": ["--game", "/path/to/mygame", "mcp"]
    }
  }
}
```

Without `--game` it takes the game in whose folder it is started. Where there is none it starts as well: the tool `project` begins a game with `new` or goes to one with `open`, and all tools work on that one from then on.

[A small game only with commands](game-by-commands.md) shows the way from an empty folder to a finished game.

| Tool | |
|---|---|
| `look`, `change`, `variants`, `strip` | Answer with text and a picture |
| `describe`, `inspect`, `place` | Answer with text, with a picture only if `picture` is true |
| `match` | Adjusts `[env]` to a photo, answers with values and a picture |
| `state`, `query`, `eval`, `set`, `perf` | Read and change |
| `ai`, `anim`, `net`, `sim`, `sound`, `story` | Ask one part of the running game: why somebody does something, what is sent, what is heard, which facts hold |
| `settings`, `save` | Options of the player, saved games |
| `press`, `step`, `rewind`, `restart`, `pause`, `resume`, `bot`, `replay`, `quit` | Play and control time |
| `object`, `component`, `prefab`, `edit` | Change scenes made of objects, the same commands as [on the command line](cli.md#skald-object-component-prefab-data-edit-git-editor): `do` names the command, `dry` only says what would change. They work without the dev mode, `edit` takes steps back while it runs |
| `data` | Reads and writes every other text file of the game: project settings, keys, sounds, quests, the camera and light of a scene, scripts. `do` is `get`, `set`, `unset`, `add`, `write` or `new` |
| `scene` | Edits a scene file of the older form thing by thing and keeps comments: `do` is `list`, `new`, `get`, `set`, `add`, `move`, `delete`, `copy`, `prefab`, `unpack`, `split` or `format` |
| `file` | Who names a file, and moving, copying and deleting files with every place that names them, the same as [on the command line](cli.md#skald-file) |
| `editor` | What the human has selected and did last in the open editor, and showing them an object or a file, and playing the game there: `play`, `pause`, `step`, `stop`, then `changes`, `keep` or `discard`. `commands` names the command for every button |
| `assets` | [Free models, surfaces and skies](free-assets.md) of Poly Haven: `do` is `search`, `add` or `list`. `search` with `picture` returns a picture of what it found |
| `git` | Keeps versions of the whole game, shows what changed and goes back, see [Versions](editor.md#versions). Going back keeps what is there first, nothing is uploaded |
| `land` | Landscapes: `do` is `describe`, `map`, `at`, `section`, `flat`, `sketch` or `add` |
| `moves`, `cutscene` | Rename a state of a movement graph with every way to it, write the view of the last `look` into a cutscene, the same as [on the command line](cli.md#skald-moves-cutscene) |
| `project` | The game as a whole: `new`, `open`, `package …`, `text …`, `build`, `pack …`, `upgrade` |
| `stock` | Models, materials, effects and sounds made from rules, `import` for files of your own, `voice` |
| `measure` | `shot`, `film`, `compare`, `calm`, `balance`, `car …`, `track …`, `break`, `net …` and more |
| `simulate` | Lets a simulation from `sims/` run without the game: `do` is `run`, `balance` or `bench` |
| `check`, `test`, `docs`, `recipe` | Work without the dev mode and without a graphics card |
| `playtest` | The same, with `runs`, `time`, `seed`, `scene`, `styles` and `vary`. Uses the graphics card for the pictures of the findings |

`project`, `stock` and `measure` hold many commands of the [command line](cli.md) each. `command` names one, `args` are the words behind it, and `help` shows its arguments instead of running it:

```json
{"command": "model new", "args": ["box", "--like", "crate"]}
```

So the list of tools stays short, and nobody pays for the arguments of a command that is not needed. In the list of commands `[internet]` marks what loads something, `[deletes]` what takes something away, `[writes]` what writes into the game and `[asks the human]` what waits for a yes while the editor is open. No command publishes anything. Where the human wants to be asked first, `[writes]` waits as well, and the answer says `"review": "waiting"`. A build can take minutes, and the answer comes when it is done.

What stays in the shell of a human is little: `play`, `dev` and `edit` open windows, `host`, `net relay` and `directory` run until somebody ends them, `blender` and `vscode` change other programs.

Every answer of a live command says how many `tokens` it has, roughly, and how many more its picture costs.

The arguments are those of the [command line](cli.md#live-commands). Two differ in type: positions are arrays of three numbers, and lists are arrays of texts.

The first tool that needs the game starts a dev mode without a window. If one is already running for the project, the server uses that one, so a person can watch in the window while the agent works. That dev mode keeps running when the server ends. The tool `quit` stops it.

An error is an answer, too: it comes as text with `isError` and says what is wrong and what would be right. An unknown argument is refused by name. If the dev mode does not get ready within 60 seconds, the answer is `The dev mode did not start: …` with the last lines of its log, the whole of which is in `cache/dev/log.txt`.

Pictures arrive as JPEG in the answer. The full PNG remains in `cache/dev/`.

## Who did it

If the [editor](editor.md) is open, its history says who changed something, and *Review* shows it to you.

![The panel Review beside the scene: Claude changed a lamp and a market stall, Codex moved a cart, each change has the old and the new value and buttons to accept or reject it](../media/site/editor-review.webp)

Over MCP the agent gives its name by itself. On the command line it says so with every command, or once for all of them:

```sh
skald --as Claude object set lamp light.power 9
export SKALD_AGENT=Claude
```

A command typed into a terminal without a name is yours. One that a program calls without a name is from *An agent*.

An agent that does something larger says so first. The human then sees one task instead of many changes, and accepts or rejects it as a whole:

```sh
skald edit begin "Make the market warmer"
skald object set "market/*" light.power=9
skald edit end
```

The answer to a change says in `review` what becomes of it. `open`: it counts, and the human will look at it. `none`: it counts, and nobody looks through a list. `waiting`: nothing has happened yet, the human is asked first, and `skald edit proposal p7` says later how it was decided. Such a command ends with exit code 3, so `skald build && ./upload.sh` uploads nothing that was not built. Over MCP the same answer is no error: do not repeat the call, look at the proposal. Packages, versions and `skald build` wait like this in every open editor, unless its human switched the questions off. An agent goes on meanwhile, its next command builds on what waits. So an agent does not ask for a review where there is none.

*Ask first* holds for every command that changes the game: objects, old scenes, files, `place --apply`, `perf budget --write`, a new model, a landscape, a file written with `-o` into the folder of the game. Three kinds go without a question:

| | Why |
|---|---|
| Commands that only read | Nothing changes |
| `set`, `eval`, `settings`, `press`, `rewind` and what else counts in the running game only | No file knows about it, and what `set` changed in the scene is gone after a reload. Whoever wants to keep such a value writes it into the file, and that asks |
| What goes into `cache/`, such as pictures and reports | It is not part of the game |

With *Review afterwards* all of this stands in the list, also files that a command made, changed or took away. *Reject* brings the files back as they were.

While the editor is open, an answer also has `news`: what the human or another agent did since the last command, for example `human: market/campfire light.power 6 → 9`. So nobody works on an old state. If the human changed a value the agent has not seen yet, its command changes nothing and says `changed_meanwhile` with both values. The agent reads again and decides, or repeats the command with `--over`. *This one* is easy to say, too: the human selects a thing, and `skald object get selected` reads it. See [Working beside others](editor.md#working-beside-others).

## A whole session

The task: the boss should be easier to see in the fog.

```sh
skald dev --headless &
skald look --at boss --dist 2.5             # how does it look now?
skald variants env.fog 0.002,0.004,0.006    # is it the fog?
skald set env.fog                           # what is the value in use?
# edit scenes/start.toml: fog = 0.004
skald change                                # compare, check errors and cost
skald check
skald test
skald compare                               # did any other view change?
skald compare --accept                      # only if the change is wanted there too
```

## Conventions that help

- Give entities names. Only named ones appear in `query` and can be used with `--at`.
- Put numbers into the TOML files and logic into the scripts. TOML values can be tried with `variants`, constants in a script cannot.
- Keep one bot per path through the game, and call `pass` and `fail` with a reason.
- Add a view to `pictures.toml` for everything that took effort to get right.
- Before you write a system of your own, `skald package search`. An answer with `ask` is a question for the user: what comes from somebody else is loaded only when they agree. See [Packages](packages.md#taking-a-package-from-somebody-else).
- Before you make a chair or a wall yourself, `skald assets search old chair`: [free for every use](free-assets.md), and one command brings it into the game.
- Keep `README.md` and `AGENTS.md` of the game true. The next session knows only what stands in files.
- Keep files short. `skald check` gives a hint from 500 lines of a scene on, and `skald scene split` divides it.
- Let the agent commit after every finished step, so that a bad idea costs one step. The folder `cache/` stays out of git.

## What is not worth trying

- **Restarting the dev mode after an error.** It waits for the repaired file. A restart loses the moment and costs the loading time.
- **A second dev mode.** Commands go to the one that runs, a second is refused.
- **Judging a movement by one picture.** Use `strip`.
- **Many pictures from far away.** One from close by, with `--at` and `--dist`, shows more and costs the same.
- **`compare --accept` to make a failure go away.** It declares the present picture to be right.
- **Guessing a key.** Unknown keys are errors, and the message lists those that exist.
- **Values with `set` as a result.** They are gone when the file is read again. Write them down.
