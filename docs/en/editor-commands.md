# Commands of the editor

**This is being built.** The types and tables on this page exist, and their commands work, except for two of the group `editor`: `editor look` and `editor windows` answer *is not built yet*, and neither the command line nor MCP offers them. How to use the rest stands in [editor](editor.md) and [command line](cli.md).

Whatever changes a project is a command. A button, a key, a menu entry, `skald …` in a terminal and an agent over MCP all call the same one. So everything a human can do an agent can do as well, everything can be taken back, and every step has a name on it.

## Nothing is missing by accident

Three tests in `crates/skald-cli/src/acts/gaps.rs` compare the editor, the command line and MCP. They read all three from the code and fail when one of them lacks something without a reason.

| What is new | Where it is written down |
|---|---|
| An entry of a menu, a key, a tool of the editor, a window | `crates/skald-editor/src/actions/ways.rs`: the command that does the same, or that it only shows something, or why it stays with the human |
| A command of the command line | nothing, if its first word is in a topic of `crates/skald-cli/src/mcp/lines.rs`. Otherwise there, as a topic or with a reason |
| A command the editor has no button for | `crates/skald-cli/src/acts/gaps.rs`: the window that does it, or why none does |

`skald editor commands` prints the same table for everybody: every button with its command.

## Four tables

| Table | Where | Runs on | Groups |
|---|---|---|---|
| Project | `crates/skald-edit/src/actions/table.rs` | the files, without a window or a graphics card | `object` `component` `prefab` `data` `scene` `screen` `edit` `file` `git`, later `package` |
| Editor | `crates/skald-editor/src/actions/mod.rs` | the open editor | `editor` |
| World | `crates/skald-cli/src/commands/` | the running game | `look` `press` `query` `eval` … |
| Tools | `crates/skald-cli/src/tools/` | a process of its own | `check` `test` `build` `docs` … |

The first two have the same shape, `Action<C>`, where `C` is what the command works on:

```rust
Action {
    name: "object.rename",
    help: "Rename an object and adapt the keys that name it",
    args: &[WHAT, Arg::must("name", Kind::Text, "The new name without the path")],
    effect: Effect::Changes,
    run: Some(rename),
}
```

`object.rename` is `skald object rename` in a terminal and the tool `object` with `"do": "rename"` over MCP. `--help` and the description for agents come from `help` and `args`. A command without `run` is agreed on but not built.

| `Effect` | Meaning |
|---|---|
| `Reads` | Changes nothing, may run without asking |
| `Changes` | Goes through the history, knows `--dry`, can be taken back |
| `Runs` | Starts, stops or drives something, for example the game |
| `Shows` | Changes only what the human sees |

### The group `git`

Versions of the game, as in the panel [Versions](editor.md#versions). They are `skald git …` in a terminal and the tool `git` over MCP, and work while the game is open in the editor, too.

| Command | |
|---|---|
| `git state` | Whether the game keeps versions, how many files changed since the last one, and in `hindered` what is in the way of the next |
| `git changes` | What changed since the last version. `git changes 1a2b3c4` says what that version changed, with `--now` what differs between it and today. `--file scenes/start.toml` shows one file with its values and lines |
| `git history` | The versions, the newest first |
| `git start` | Begins, and keeps the first version |
| `git keep "The lamps are warmer"` | Keeps the game as it is now |
| `git back 1a2b3c4` | Brings the game back to a version, with `--file` one file. What is not kept yet is kept first |
| `git name "Mira"` | Whose versions these are, for this game only |

They are no steps of the history: undo does not reach into a version, `git back` does. That is why they are `Runs` and know no `--dry`. Nothing is uploaded, no branch is switched, and no version is ever deleted.

### The group `editor`

It answers only while the editor is open.

| Command | |
|---|---|
| `editor state` | Scene, `selected` as addresses, window with the focus, whether the game plays, camera, size of the picture, files that are not saved, how many changes wait for a review, how changes of agents are treated, whether agents are paused, and the last five steps of the human |
| `editor look` | The picture the human sees right now. Not built yet |
| `editor select WHAT` | Selects objects for the human |
| `editor show WHAT` | Selects objects and moves the view to them |
| `editor open PLACE` | Opens a file of the game in the window made for it, also at a line: `scripts/start.luau:12`. A scene becomes the open one |
| `editor windows` | What the windows show, as [elements](#elements). Not built yet |
| `editor commands` | Every entry of a menu, every key and every window with the command that does the same. `--find align` shows only some. Works without the open editor, too |
| `editor run ID` | Presses a button that only shows something: `view.top`, `prefab.open`, `window.console`. A button that changes something is refused, and the answer names its command |
| `editor play` | Plays the open scene, or goes on after a pause. `--from camera` puts the hero where the view is |
| `editor pause`, `editor step`, `editor stop` | Hold the game, let it go on by `--frames` or `--seconds`, end it |
| `editor changes` | What was changed while the game ran, numbered, with old and new value |
| `editor keep`, `editor discard` | Take that over, all of it or `editor keep 1,3`, or drop it. One step of the history |

`selected` is an address wherever an address is allowed, as long as the editor is open: `skald object get selected`. An object with this name is `/selected`.

The game belongs to whoever started it. While the human plays, `play`, `pause`, `step` and `stop` of an agent are refused, and when an agent plays, the mouse stays with the human. `skald pause`, `resume` and `step` do the same as these commands while the editor is open. Where the human looks at every change first, they also choose what stays after playing, so `keep` and `discard` are refused there.

An agent never disturbs somebody who types or drags. Then `editor select`, `show` and `open` only leave a note, *Claude wants to show you: campfire*, and the answer says so with `noted`. `actions/run.rs` in the editor holds these commands. A new one needs a line in `actions/mod.rs` with `run`, and the command line and MCP offer it by themselves.

### The group `data`

Objects, files and landscapes have commands of their own. Everything else that stands in a text file of the game is `data`: the settings of the project in `game.toml`, keys, options, sounds, quests, facts, sprites, tiles, and in a scene its camera, light, water, mist, zones and joints.

| Command | |
|---|---|
| `data get FILE KEY` | The whole file, a table or one value. Of several `[[action]]` one is meant by its name or its number: `action.jump.keys`, `step.0` |
| `data set FILE KEY VALUE` | Writes one value and leaves order and comments as they are. Several at once: `camera.fov=40 env.fog=0.01`. A table that is missing is made |
| `data unset FILE KEY` | Takes a value, a table or one of several out |
| `data add FILE KEY` | A new table: `data add scenes/start.toml mist "pos=0;1;0"`, `data add quests/mill.toml step id=second`. `--list` makes the first of several |
| `data write FILE TEXT` | The whole text of a file, for scripts, shaders, conversations and menus |
| `data new KIND NAME` | Begins something that already works, with the same text as *New …* in the editor: a `script`, `part`, `bot`, `talk`, `quest`, `fact`, `moves`, `anims`, `sprite`, `tiles`, `shader`, `action`, `option`, `bus` or `file` |

A value that `game.toml` does not know or that has the wrong type changes nothing. In other files `skald check` finds it. The code is in `crates/skald-edit/src/actions/data/` and `project/tables.rs`, the first texts in `crates/skald-edit/src/begin/`, which the buttons of the editor use as well.

### The group `file`

Paths are seen from the folder of the game, with `/` between folders. A name does as well, with what it is in front: `scene:mill`, `model:rock`, `prefab:yard/cart`, `sound:wind`, `material:moss`. The new name then needs neither folder nor ending: `file move scene:mill barn`. A material stands inside a file, so it only has a name; with a file as the goal it moves there: `file move material:moss materials/plants.toml`.

| Command | |
|---|---|
| `file list` | The files below a folder |
| `file uses` | Every place that names a file |
| `file move` | Moves or renames files and folders (there is no `file rename`, the error says so), and changes every place that names them |
| `file copy` | Copies files and folders with what belongs to them. A copied scene brings its parts and its script, and the copy names itself |
| `file delete` | Moves files to the trash, `trash` in the answer says where. `--instead NAME` puts something else in their place |
| `file folder` | Makes a folder |

`scene new NAME` belongs to the group `scene`: it makes the file of a scene with a camera and a light, and its script. A script that is there already stays as it is.

`--dry` answers with what would change and does nothing. `warnings` names every place the command leaves alone: the same word that may mean something else, and scripts that put a name together. After deleting, the first one says how many places still name what is gone. Of a material the trash keeps the text. A material that a model carries inside its file can be copied, but neither renamed nor deleted. Either everything changes or nothing, as one step of the history. A name stays inside the folder where the engine looks for it, and what belongs together moves together, see [Files](editor.md#files).

## Who did it

Every step of the history has an author:

```rust
pub struct Author { pub kind: Who, pub name: String, pub task: Option<String> }
pub enum Who { Human, Agent, File, Game }
```

| `Who` | The name comes from |
|---|---|
| `Human` | nobody has to say it: whoever works in the editor, and whoever types a command into a terminal |
| `Agent` | over MCP `clientInfo` at the start of the connection. On the command line `--as NAME`, or once `SKALD_AGENT` in the environment. A command that no terminal listens to and that names nobody is *An agent* |
| `File` | a change that came without a command, from a text editor for example |
| `Game` | the running game |

`--as` counts before `SKALD_AGENT`, and that before `clientInfo`. `Project::signed(&author, |p| …)` signs all steps made inside, `Project::authors` lists the authors beside `Project::steps`, and `Project::foreign_since(step)` says what others changed after a step, thing by thing. `task` bundles the steps of one piece of work: *Make the market warmer*. As text it is `{"kind": "agent", "name": "Claude", "task": "Make the market warmer"}`, and what is not known is left out.

### Changes of agents

There are three ways to work with agents. The human chooses one, it holds for all agents and all projects, and is kept in `agents.toml` in the folder of the user, never in the project:

```toml
review = "after"
ask_before_large_delete = true
large_delete = 20
```

| `review` | | A change counts | An answer says |
|---|---|---|---|
| `"after"` | *Review afterwards*, the default | at once, and stands in a list | `"review": "open"` |
| `"ask"` | *Ask first* | after *Accept* | `"review": "waiting"` |
| `"off"` | *Off* | at once, without a list. The history still says who did it | `"review": "none"` |

Without an open editor nobody can look at a list, so the answer says `"none"`. A human gets no `review` in the answer. No command changes the setting, only the human does, in the panel *Review*.

With `ask_before_large_delete` a task that deletes more than `large_delete` objects, or any file, waits in all three ways.

These wait with `"after"` and `"ask"`, because they reach beyond the scenes: `git keep`, `git back`, `git start` and `git name`, `package add`, `remove`, `update`, `own` and `fetch` if they would change something, and `build`. What only reads or tries, such as `git changes`, `package check` or anything with `--dry`, never waits.

What waits has a number: the answer carries `"proposal": "p7"` beside `"review": "waiting"`, and `changed` says what would change. `edit proposal p7` answers with `state`: `waiting`, `running`, `accepted` or `rejected`, with `left_out` for the values the human did not want, and with `error` if it was accepted and did not work. A later command is tried out on top of everything that still waits, so an agent can add a car and move it before anybody has answered. On the command line all these answers end with exit code 3, over MCP they are ordinary answers. A command about files is the exception: it is tried out against the files as they are. While *Ask first* is on, an agent has no `edit undo`.

Packages and builds run in a process of their own, so the editor starts the same command line again once the human allows it. Until it ends, `edit proposal p7` says `"state": "running"`, and afterwards `answer` has what the command said. The same command from the same folder does not wait twice: the second call gets the number of the first.

If no editor is open, there is nobody to ask. `object.delete` and `file.delete` then refuse a large deletion of an agent and name `--yes`, which does it. A human is never asked.

`actions/waiting.rs` in `skald-edit` tries a command out (`Project::rehearse`) and carries it out without some of its values (`Project::act_without`). `review/proposals.rs` in the editor keeps what waits, `editor/held.rs` in `skald-cli` decides what has to wait and carries out what was accepted.

The preview changes nothing in the project. `Project::seen_after` tries the commands out, keeps the texts that come of it and takes everything back, `Project::pretend` lets `publish` hand these texts to the world instead of the real ones, until `pretend(None)`. So whoever asks the project for a value always gets the real one. `review/look.rs` holds which proposals are looked at.

`acts/permit.rs` asks the open editor with the internal command `permit` before a package or a build begins, `editor/permit.rs` answers. `review/errand.rs` starts what was allowed, with `SKALD_ASKED` in the environment, so that nothing the editor starts asks again.

`edit begin TITLE` and `edit end` bundle what an agent does into one task. Whoever does not call them gets a bundle that ends after a minute of silence. `review/pending.rs` in the editor holds the list, `Project::take_back(&foreign, key)` takes back a thing or one key of it and answers which keys it left alone, because they were changed again since. `Project::foreign_where` finds the changes of single steps for the history.

### News

Every answer to an agent has `rev`, a number that counts what happens in the editor. If somebody else did something since the last answer to this agent, `news` says it, five lines at most:

```json
{"changed": [], "rev": 412, "news": ["human: market/campfire light.power 6 → 9", "human: selected market/sled"]}
```

If there was more, the last line is *and 12 more, see edit list --since 398*. `edit list --since NUMBER` lists all of it, also what the agent did itself, and without a number the last 40 lines. Changes of values, steps taken back, what the human selects, accepts and refuses, and another way of treating agents are news. A file changed without a command is news from `file`.

An agent does not overwrite what it has not seen. If somebody changed the same key of the same object since the last answer to this agent, or the agent deletes an object that was changed, nothing happens and the error begins with `changed_meanwhile`: it names key, object, the value of now, who changed it and what the agent wanted. Any command that works counts as having looked, since its answer carries the news. `--over` changes it anyway. The same holds between two agents, as long as both have a name. Two nameless ones count as one.

The human can pause all agents: reading goes on, every change is refused. *End the connection* refuses everything under this name until the human lets it in again. Both hold until the editor closes. They stop the commands on this page, not somebody who writes the files.

`review/news.rs` keeps the list and what each agent has seen, `review/happened.rs` finds out what happened since the last look, `editor/agents.rs` in `skald-cli` adds it to the answers. `review/happened.rs` has the test with two who change values at random for 1,000 rounds: nothing is lost unseen, and every conflict is said.

### Own undo

The history is one list, and every author has an own way back through it. `Project::undo_of(&author, Over::Ask)` looks for the last step of this author, moves it behind everything that came later and takes it back there. Moving is the merge of `merge.rs`: what the later steps would have been without this one. So their steps stay whole, Ctrl+Y works as ever, and a value both changed comes out as `Turned::Clash` with thing, key and author, before anything has happened. `Over::Leave` keeps the later value, `Over::Take` the one from before the step.

A step of somebody else no longer empties what a human can do again, it is woven in the same way. Only a new step of the human does that. A step that moved files or made and deleted whole files is not moved past another one that touches the same file, and a step whose loss would leave a broken scene stays too, for example an object something was hung below: both say why. `Project::undo` is the plain step back for the list of the history. `tests/own.rs` in `skald-edit` lets two authors work at random for 1,000 rounds and compares every value.

## Buttons

A button is no command of its own. It says how a command looks and which values it gets:

```rust
Button::new("object.delete", "Delete")
    .icon(icons::TRASH)
    .menu("Edit")
    .keys(&[(Context::Scene, "Delete"), (Context::Hierarchy, "Delete")])
    .fill(chosen)
```

- `fill` turns the selection into arguments. `None` means that the button is grey.
- `.id("make.empty")` gives a button a name of its own. It needs one if two buttons call the same command, or if a [profile](#profiles) has a key for it. Otherwise it is called like its command.
- `.gap()` draws a line above it in the menu, `.toggle(f)` shows a check mark.
- `run` may also name one of the older actions of the editor (`crates/skald-editor/src/action.rs`), such as `play.start`, as long as those exist. A button with the name of such an action gives it keys that count in one window only.
- A module lists its buttons as `BUTTONS`, and `LISTS` in `crates/skald-editor/src/buttons/mod.rs` names the modules. A test finds buttons whose command does not exist and keys that are taken twice.

### Contexts

The window with the focus is asked first whether a key means something to it, then what holds everywhere. The same key may mean two things in two contexts, never in one.

| `Context` | Windows |
|---|---|
| `global` | everywhere, and all windows not named here |
| `scene` | the picture of the scene |
| `hierarchy` | the tree of objects |
| `files` | *Files* |
| `scripts` | *Scripts* and *Shaders* |
| `sequence` | *Sequence* and *Animation* |
| `menus` | the editor for [screens](screens.md) |
| `game` | the picture of the running game |

`cx.ed.keys.context` is the context of the window with the focus.

### Profiles

A profile says which keys count. `crates/skald-editor/src/keys/unity.toml` is the usual one. Your own are in the folder `keys` beside your other settings of Skald, one file each:

```toml
title = "My keys"

[keys.global]
"palette" = "Ctrl+K"
"play.start" = ["Ctrl+P", "F5"]
"tool.select" = ""

[keys.scene]
"edit.like_view" = "Ctrl+Shift+F"
```

Below `keys.<context>` stands the id of a button or command and its keys: one, several or none. What a profile does not name keeps the keys it has in the code. A test finds names that do not exist, keys used twice in one context, and commands that lose their key to another without getting a new one.

| File | |
|---|---|
| `cache/editor/keys.toml` | the profile chosen and what was changed on top of it, in this project |
| `cache/editor/windows.json` | how the windows stand right now |
| `editor/layouts/<name>.json` in the game | layouts for everybody who works on it |

## Windows

A module lists its windows as `PANELS`, `crates/skald-editor/src/panel.rs` puts them together. An empty list is no window. [A new panel](editor.md#a-new-panel) shows how to write one.

What hangs on the mouse while dragging is one type for all windows, `drag::Load`: files, things from the library, objects, a component, a colour or a text.

## Elements

The editor can say what it shows as a tree of elements, the one a screen reader gets. Tests compare it, and it is the answer of `editor windows`:

```text
panel "Hierarchy"
  row "market" open
    row "campfire" level 1 on by agent
panel "Inspector"
  text "Power" by agent was "6"
  number "Power" = "9"
  button "Accept"
  button "Reject" disabled
```

One line is one element, two spaces deeper means inside. In this order, and only if there is something to say:

1. the kind: `panel` `bar` `window` `menu` `hint` `group` `list` hold others. `button` `checkbox` `switch` `radio` `text` `heading` `link` `field` `page` `number` `slider` `choice` `color` `image` `picture` `row` `tile` `mark` `tab` `section` `progress` `item` `message` `area` do not
2. the name in quotes
3. `= "value"`
4. `level N` in a tree, from 1
5. `on`, or `off` for what can be ticked
6. `open` or `closed`
7. `disabled`
8. `hidden`: it is there but outside of what can be seen
9. `by agent`, `by file` or `by game`: who changed it, until it has been reviewed. In *History* it stays
10. `was "value"`: the value before that change

In the inspector the last two stand at the title of a field.

Places and colours are not in it, so a new font or theme breaks no test.
