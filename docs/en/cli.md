# Command line

One program does everything:

```sh
skald [--game NAME] [--validate] COMMAND
```

| Option | Default | Meaning |
|---|---|---|
| `--game NAME` | `winterwacht` | Folder under `games/`. Goes before the command. |
| `--validate` | off | Vulkan validation layer. Slow, finds mistakes in the renderer. |

The program's own output is German. This page and the [agent guide](agents.md) translate what matters.

From source, replace `skald` with `cargo run --release -p skald-cli --`, or call `target/release/skald` directly after building.

## Commands that work on their own

### `skald play`

Play as players see it. No reloading, no developer keys except the overlay.

| Option | Default | |
|---|---|---|
| `--scene NAME` | start scene | |
| `--size WxH` | `1920x1080` | Window size |
| `--fullscreen` | off | |
| `--no-vsync` | off | |

### `skald dev`

The same options, plus `--headless`. Every saved file appears in the running game at once. While it runs, it accepts the [live commands](#live-commands) below.

With `--headless` there is no window. The engine starts paused, draws only when a command or a changed file asks for it, and keeps the resolution fixed. Only one dev mode can run per project.

| Key | |
|---|---|
| F1 | Overlay: off, frame rate, times per pass |
| F2 | Pause |
| F11 | Full screen |
| Esc | Release the mouse |

### `skald shot`

Renders one picture, or a sheet of several, without a window and without a running dev mode.

| Option | Default | |
|---|---|---|
| `--scene` | start scene | |
| `--cam x,y,z`, `--target x,y,z`, `--fov` | game camera | |
| `--size` | `1920x1080` | |
| `--at SECS` | 0 | Run the game this long before the picture |
| `--frames N` | 48 | Frames for light and anti-aliasing to settle |
| `--eval LUAU` | – | Run code before the first frame. May be repeated. |
| `--strip 0.1,0.2,0.3` | – | Several moments on one sheet |
| `--cols`, `--shrink` | 4, 2 | Columns and reduction factor of the sheet |
| `--debug N` | 0 | [Debug view](#views) |
| `--scale` | 0.67 | Internal resolution |
| `--memory` | off | List graphics memory |
| `-o`, `--out` | `cache/shot.png` | |

### `skald check`

Checks all files and starts every scene. No graphics card needed. See [Testing](testing.md#skald-check).

### `skald test [bot]`

Runs the bots in `bots/`. No graphics card needed. See [Bots](testing.md#bots).

### `skald compare [name] [--accept]`

Compares fixed views with stored pictures. See [Comparing pictures](testing.md#comparing-pictures).

### `skald build [--out DIR]`

Runs `check`, builds the engine without its dev tools and puts the game into `dist/<title>/`. All `.toml` and `.luau` files of the game folder come along, subfolders included, except `bots/`, `pictures/` and `pictures.toml`. This needs Cargo and a graphics card, because the assets are cooked in the process. The finished executable starts in full screen, or in a window with `--window`.

### `skald docs [topic]`

Prints the built-in German manual. Topics: `start`, `skripte`, `formate`, `grafik`, `befehle`.

### `skald mcp`

Offers all commands to an agent over the Model Context Protocol. See [MCP server](agents.md#mcp-server).

## Live commands

These talk to a running `skald dev`. If none is running, they fail and say so. The answer is JSON, with one line per entry. The exit code is 1 if the command failed or the answer contains errors.

```sh
skald look --at boss --side front
skald set env.fog 0.02
skald set key=env.fog value=0.02
```

Arguments go by name (`--name value`, `--name=value`, `name=value`) or in order, starting with the required ones. A yes/no option alone means yes. `skald <command> --help` lists the arguments.

### Views

`look`, `variants`, `perf` and `strip` accept the same view options:

| Option | Meaning |
|---|---|
| `--at NAME` | Frame this entity. `NAME:bone` frames the area around a bone, such as `held:head`. |
| `--side` | `drei` (oblique, default), `front`, `back`, `left`, `right`, `top` or an angle in degrees |
| `--dist` | Distance as a multiple of the size, default 1 |
| `--cam x,y,z`, `--target x,y,z` | A free camera |
| `--fov` | Field of view, 32 with `--at` |
| `--debug` | 1 colour, 2 normals, 3 roughness/metal/snow as red/green/blue, 4 light without colour, 5 occlusion, 6 distance, 7 clusters |

### Seeing

| Command | Options | |
|---|---|---|
| `look` | view, `--out`, `--ui`, `--reset`, `--frames` (32) | Picture of this moment, in `cache/dev/look.png`. The view stays active for `change`. `--reset` returns to the game camera. |
| `change` | | Waits until saved files have loaded and reports the last change: before and after side by side, changed area in percent, errors with line numbers, GPU time and memory before and after |
| `variants KEY VALUES` | view, `--cols`, `--out` | Tries several values for one key and shows them on one labelled sheet, then restores the old value |
| `strip TIMES` | view, `--code`, `--cols` (4), `--keep`, `--out` | Photographs the next moments, such as `0.1,0.2,0.3`, on one sheet, then rewinds. `--code` runs first. `--keep` does not rewind. |

### Reading and changing

| Command | |
|---|---|
| `state` | Scene, time, pause, errors, frame rate, warnings, last `print` output |
| `query [FILTER]` | Named entities with place, animation and speed, plus camera, counts and store. Filters by name, model or tag. |
| `eval CODE` | Runs Luau in the game and returns the result |
| `set KEY [VALUE]` | Changes a value. Without a value, shows it. |
| `perf` | Measures GPU time per pass. View options, `--frames` (90), `--memory`. See [Performance](performance.md#reading-skald-perf). |

Keys for `set` and `variants`:

| Key | |
|---|---|
| `env.<value>` | [Environment](scene-format.md#env-light-weather-look) |
| `material.<name>.<path>` | For example `material.gold.a.rough` |
| `<entity>.<value>` | `pos`, `yaw`, `scale`, `tint`, `glow`, `snow`, `visible`, `dissolve` |
| `quality.<value>` | `scale`, `gi`, `lod`, `sharpen` |
| `time.scale` | |

Vectors and colours use semicolons: `1;0.8;0.5`. The fourth value of an entity's `tint` is its strength, which is 0 unless the scene sets it. With three values it stays as it is. In `variants`, commas separate the values: `1;0.8;0.5,1;1;1`. A value set this way lasts until the file it came from loads again. Write it into the file to keep it.

### Playing and time

| Command | |
|---|---|
| `press [KEYS]` | Holds actions and runs the game on. `--move x;y` (forward is `0;1`), `--turn x;y` in degrees per frame, `--frames` (6), `--after` frames without input (0) |
| `step` | Pauses and runs `--frames` (1) or `--seconds` further |
| `rewind [SECONDS]` | Back in time, 3 seconds by default |
| `restart [SCENE]` | Starts the scene again with an empty store. `--keep` keeps it. |
| `pause`, `resume` | |
| `bot NAME` | Lets a bot play, `off` stops it |
| `replay save FILE`, `replay load FILE` | [Recordings](testing.md#rewind-and-replay) |
| `quit` | Ends the dev mode |

`press` and `step` calculate at once instead of waiting for the clock: ten seconds of game time take only as long as the computer needs.

Actions: `attack`, `heavy`, `dodge`, `jump`, `lock`, `use`, `heal`, `sprint`, `pause`, `skip`, `block`, `left`, `right`, `up`, `down`, `walk`.

## Talking to the dev mode directly

`cache/dev.json` contains `port` and `token` while the dev mode runs. It listens on `127.0.0.1` only. A request is one line of JSON, and so is the answer:

```json
{"token": "…", "cmd": "look", "args": {"at": "boss", "side": "front"}}
```

The answer is `{"ok": …}` or `{"error": "…"}`.

## Where things go

| Path | |
|---|---|
| `cache/dev/` | Pictures and reports of the dev mode |
| `cache/tests/`, `cache/compare/` | Failed bots and pictures |
| `cache/cooked/`, `cache/shaders/` | Converted assets and shaders. Rebuilt when needed. |
| `cache/save-<game>.json` | Save file in dev mode |
| `%APPDATA%/<game>/spielstand.json` | Save file in `play` and in finished games |
