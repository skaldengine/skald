# Working with an agent

Everything a coding agent needs is in text files and in a program that answers with text and pictures. This page describes the loop: change a file, see what it did, decide.

`skald new` writes the short version for the agent itself into every new game, as `AGENTS.md`. Whoever works on the engine finds [another one](../../AGENTS.md) in its repository.

## The loop

A new project starts with `skald new mygame`. All commands on this page are called in the folder of the game. The names in the examples come from a game with a hero called `hero` and an opponent called `boss`. Use the names from your scenes.

1. Start the dev mode once and leave it running: `skald dev --headless`.
2. Choose a view: `skald look --at boss --side front`.
3. Change a file of the game.
4. Run `skald change` and look at the comparison picture.
5. Before finishing, run `skald check` and `skald test`.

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
| `warnings` | For example that the change is expensive, or that nothing visible changed because the view points elsewhere |

After a change to a scene or a script, the engine rebuilds the world and replays the recorded inputs up to the same moment. The before and after pictures therefore show the same situation. If the replay would take longer than five seconds, the scene starts again from the beginning.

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
skald strip 0.1,0.2,0.3,0.4 --code "world:find('hero'):play('hieb1')" --at hero --side right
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

`press` and `step` run without waiting for the clock. The game behaves the same every time: same inputs, same result.

Directions in `--move` are relative to the camera. To put a character in a certain place, move it directly:

```sh
skald eval "world:find('hero').pos = v3(2, 0, 5)"
```

For longer sequences, write a [bot](testing.md#bots). It can check the result and stays in the project as a test.

## Asking

| Question | Command |
|---|---|
| Is something broken? | `skald state` |
| What is in the picture, what is around? | `skald describe` |
| Is anything in the scene wrong? | `skald inspect` |
| Where is everything? | `skald query`, `skald query boss` |
| What does this script see? | `skald eval "return store.gewonnen"` |
| Why does this guard do that? | `skald ai who guard`, `skald ai show paths,senses` |
| Why does he move like that? | `skald anim explain hero`, `skald anim slide hero` |
| What costs time? | `skald perf` |
| Is it the texture or the light? | `skald look --at boss --debug 1`, then `--debug 4` |

`print` in a script appears in `state` under `log`.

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

Without `--game` it takes the game in whose folder it is started.

| Tool | |
|---|---|
| `look`, `change`, `variants`, `strip` | Answer with text and a picture |
| `describe`, `inspect`, `place` | Answer with text, with a picture only if `picture` is true |
| `state`, `query`, `eval`, `set`, `perf` | Read and change |
| `press`, `step`, `rewind`, `restart`, `pause`, `resume`, `bot`, `replay`, `quit` | Play and control time |
| `check`, `test`, `docs`, `recipe` | Work without the dev mode and without a graphics card |

Every answer of a live command says how many `tokens` it has, roughly, and how many more its picture costs.

The arguments are those of the [command line](cli.md#live-commands). Two differ in type: positions are arrays of three numbers, and lists are arrays of texts.

The first tool that needs the game starts a dev mode without a window. If one is already running for the project, the server uses that one, so a person can watch in the window while the agent works. That dev mode keeps running when the server ends. The tool `quit` stops it.

Pictures arrive as JPEG in the answer. The full PNG remains in `cache/dev/`.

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
