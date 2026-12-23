# Editor

`skald edit` opens an editor around the running game: the picture in full graphics in the middle, the outline of the scene, an inspector, a library with rendered previews, the environment, a console and the history around it.

```sh
skald edit                          # game and scene of last time
skald --game mygame edit --scene harbour
```

It reads and writes the same text files as everybody else. Comments, order and spelling of the files stay as they are. An agent or a text editor may change the same scene at the same time: the change appears in the picture, glows violet for a moment and is a step in the history like any other. If both sides changed the same key of the same thing, the history panel asks which one to keep. Everything else is merged.

All live commands work against a running editor, too (`skald look`, `change`, `scene set`, `eval`, …), see [agents](agents.md).

## Working in the picture

| Do | With |
|---|---|
| fly | hold the right mouse button, then W A S D, Q and E for down and up, Shift is faster, the wheel changes the speed |
| orbit, pan, zoom | Alt + left mouse button, middle mouse button, wheel |
| look at the selection | F |
| views from the side | Alt+J top, Alt+H front, Alt+K right, Alt+G back to perspective |
| remember a camera, return to it | Ctrl+1 to 4, 1 to 4 |
| select | click, Ctrl + click adds, drag a frame for several |
| select, move, rotate, scale | Q, W, E, R. X changes between world and local axes |
| snap | G, or hold Ctrl for the opposite. Hold V while moving to snap corner to corner |
| slide along surfaces | drag the dot in the middle of the arrows. With Shift, the thing leans with the slope |
| copy | hold Alt when you grab a handle |
| set down on the ground | End |
| hide, lock, group | H, Ctrl+L, Ctrl+G |
| find any command | Ctrl+P |

The menu above the picture switches between the finished picture, lighting only, base colour, normals, roughness, occlusion, distance and clusters.

Drag a model, prefab or character from the library into the picture: it already stands there while you drag, on the surface under the mouse. Hold Shift to align it with the slope. A material goes onto the thing under the mouse.

### 2D scenes

A [2D scene](2d.md) is shown straight from the front, with a grid of 1 m and 10 m over the picture. The right or middle mouse button moves the view, the wheel zooms. Click a picture to select it: a line shows its edge, a green one its body, a circle the reach of its lamp. Moving, rotating, scaling, snapping, copying and the inspector work as in 3D, and prefabs can be dragged in from the library. Tiles are edited as text, there is no brush for them yet.

## Play

F5 plays the scene inside the picture, Alt+F5 starts at the camera. F6 pauses, F7 goes one frame ahead, Shift+F5 stops and brings back exactly the state from before. A click into the picture gives mouse and keyboard to the game, Shift+F1 takes them back.

The panels work while playing. What you change is in the running game at once. After stopping, a bar below asks whether to keep these changes.

Scripts, shaders and textures reload as in `skald dev`.

## Saving

Ctrl+S writes the files. Until then, the game in the editor uses the unsaved texts. Every 20 seconds they are also written to `cache/editor/<game>/unsaved.json`. If the editor crashes, it offers them at the next start.

`cache/editor/` also holds the arrangement of the windows (`layout.json`), preferences (`prefs.toml`), your shortcuts (`keys.toml`), previews and the cameras of each scene. Nothing of it belongs into the repository.

## Windows

Drag a tab to dock its panel somewhere else. Right click a tab to open it in a window of its own, for example on a second monitor. Close that window and its panels return. *Window → Default layout* starts over.

## Without hands

`skald edit --script steps.json` runs the editor without a window, performs the steps and exits with an error if one fails. `--shot out.png` saves a picture of the whole editor at the end. `--size 1920x1080` and `--scale 1.5` set the size and the scale of the interface.

```json
[
  { "click": "lamp" },
  { "see": "Light" },
  { "drag": { "from": { "world": [0, 1, 0] }, "to": { "view": [0.7, 0.5] } } },
  { "key": "Ctrl+Z" },
  { "eval": { "code": "return world:find('lamp').pos.x", "is": 2 } },
  { "shot": "cache/editor/lamp.png" }
]
```

| Step | |
|---|---|
| `click`, `double`, `menu`, `hover` | left, twice, right mouse button, only move there |
| `drag` | `from`, `to`, optional `button` (`left`, `right`, `middle`), `keys` (`Alt`, `Ctrl+Shift`), `steps` |
| `scroll` | `at`, `by` |
| `key`, `type` | `Ctrl+P`, text into the focused field |
| `run` | id of a command, for example `edit.undo` |
| `camera` | `pos`, `target` |
| `wait` | frames, 60 per second |
| `settle` | wait until everything is loaded and every preview is drawn, at most this many seconds |
| `see`, `miss` | this text must be visible, must not be visible |
| `eval` | Luau in the world that is visible, `is` is the expected result |
| `shot` | picture of the whole editor |

A place is a visible text, `[x, y]` in points, `{"view": [0.5, 0.5]}` as a share of the picture of the game, or `{"world": [x, y, z]}`.

## A new panel

A panel is a type that implements `Panel`, and one line in the list `PANELS` in `crates/skald-editor/src/panel.rs`. It gets everything it needs from `Cx`. This is a complete one, `crates/skald-editor/src/census/mod.rs`:

```rust
//! Counts the models of the scene. A click selects all things with this model.
use crate::{
    action::Action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    theme::{icons, widgets},
};
use egui::{ScrollArea, Ui};
use skald_edit::Item;
use std::collections::BTreeMap;

pub const PANEL: PanelInfo = PanelInfo {
    id: "census",                                  // in saved layouts, never changes
    title: "Census",
    icon: icons::RULER,
    help: "How often each model stands in the scene",
    home: Home::Right,                             // where it opens the first time
    actions: &[
        Action::new("census.clear", "Take all tints away", "", |cx| {
            let all: Vec<Item> = cx.ed.docs.list().iter().map(|i| i.id.into()).collect();
            cx.ed.edit("Take all tints away", |p| all.iter().try_for_each(|i| p.unset(*i, "tint")));
        })
        .menu("Edit"),
    ],
    make: || Box::new(Census::default()),
};
#[derive(Default)]
struct Census {
    search: String,
}
impl Panel for Census {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        widgets::search(ui, &mut self.search, "Search the models");
        let mut models: BTreeMap<String, Vec<Item>> = BTreeMap::new();
        for i in cx.ed.docs.list().iter() {
            let model = cx.ed.docs.p.get(i.id, "model").and_then(|m| m.as_str().map(String::from));
            model.into_iter().for_each(|m| models.entry(m).or_default().push(i.id.into()));
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (name, items) in models.iter().filter(|m| m.0.contains(&self.search)) {
                if ui.selectable_label(false, format!("{}  {name}", items.len())).clicked() {
                    cx.ed.select.set(items.clone());
                }
            }
        });
    }
}
```

Add `pub mod census;` to `lib.rs` and `&crate::census::PANEL` to `PANELS`. Its commands appear in the menu, in the search and in the list of shortcuts by themselves.

### What is in `Cx`

| | |
|---|---|
| `cx.ed.docs` | the open scene. `docs.list()` all things, `docs.p` the project of [`skald-edit`](../../crates/skald-edit/src/lib.rs): `get`, `value` (with default), `set`, `add`, `delete`, `make_prefab` … |
| `cx.ed.edit(label, \|p\| …)` | the way to change files: one step for undo, all or nothing, errors become a message |
| `cx.ed.step(ctx, label, \|p\| …)` | the same for sliders: everything until the mouse button goes up is one step |
| `cx.ed.select` | selection: `items()`, `primary()`, `set`, `add`, `click`, `hidden`, `locked` |
| `cx.ed.look` | camera, tool and view of the picture. `look.proj()` converts between world and window |
| `cx.ed.library` | everything the game has. `names(kind)`, `has(kind, name)`, `thumbs.get(ctx, entry)` |
| `cx.ed.ask(Ask::…)` | jobs for after the interface: open a scene, play, rebuild |
| `cx.ed.run("edit.undo")` | run a command |
| `cx.ed.toasts`, `cx.ed.prefs`, `cx.ed.keys`, `cx.ed.play` | short messages, preferences, shortcuts, state of playing |
| `cx.live` | the running engine, `None` while the game loads: `a` files, `r` renderer, `game.world` |

You never have to move a change into the picture yourself. The editor compares the texts with the world after every frame and updates what differs.

### Building blocks

* `inspector::form::show(ui, cx, &items, fields, filter)` shows fields for any things, with reset, editing of several at once and undo. `inspector::schema::fields(kind, key)` derives them from the Rust types of the scene. How a key looks (range, unit, colour, choice) is one line in `inspector/hints.rs`, its explanation comes from [scene format](scene-format.md).
* `preview::ui(ui, cx, &asset, rect)` shows a model, material, prefab or character in full graphics, the mouse turns it. It follows unsaved changes.
* `Asset` is what hangs at the mouse while dragging from the library: `resp.dnd_set_drag_payload(asset)`, `DragAndDrop::payload::<Asset>(ctx)`.
* `theme` has all colours, `theme::icons` all symbols, `theme::widgets` search fields, sections, tool buttons and the look of an empty panel. Panels do not invent colours of their own.
* `prompt::Prompt` asks for a word, `question::Question` for a decision.
* `Panel::state` and `restore` keep what belongs to the arrangement of the windows, `Panel::bar` draws buttons next to the tabs.

Work that takes longer than a millisecond belongs on a thread. Ask with `ui.ctx().request_repaint()` for the next frame while something is moving, otherwise the editor rests.

### How it draws

`Shell::frame` computes one window with egui, `paint::Painter` draws the triangles with our own renderer into one image per window. The picture of the game is the texture `paint::PICTURE`, that of the studio for previews `paint::PREVIEW`, `paint::bindless(image.tex)` shows any other image of the renderer. Selection outline, grid and picking by pixel are passes in `crates/skald-render/src/frame/editor.rs`. They exist only with the feature `editor` and only while `View::edit` is set. `skald build` leaves the whole editor out.
