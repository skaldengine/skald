//! Befehle, die die Szene ändern: rückgängig, kopieren, löschen, ordnen, speichern.
mod clip;
pub mod objects;

use crate::{
    action::Action,
    editor::{Ask, Cx, Editor},
    inside, pose,
    prompt::Prompt,
    theme::icons,
    toast::Tone,
};
use anyhow::Result;
use clip::{copy, paste};
use glam::Vec3;
use skald_edit::{Info, Item, Kind, Project, ThingId, ThingKind};
use std::collections::HashSet;

const fn edit(
    id: &'static str,
    title: &'static str,
    keys: &'static str,
    icon: &'static str,
    run: fn(&mut Cx),
) -> Action {
    Action::new(id, title, keys, run).icon(icon).menu("Edit")
}
fn some(cx: &Cx) -> bool {
    !cx.ed.select.is_empty()
}

pub const FILE: &[Action] = &[
    Action::new("file.save", "Save", "Ctrl+S", |cx| cx.ed.save())
        .icon(icons::FLOPPY_DISK)
        .menu("File")
        .when(|cx| cx.ed.docs.p.is_dirty()),
    Action::new("file.rebuild", "Rebuild the scene", "Ctrl+R", |cx| cx.ed.ask(Ask::Rebuild))
        .icon(icons::ARROW_CLOCKWISE)
        .menu("File")
        .when(|cx| !cx.ed.play.on()),
    Action::new("file.scene", "New scene …", "Ctrl+N", |cx| {
        cx.ed.prompt = Some(Prompt::new("New scene", "Name, e.g. harbour", "", crate::scenes::create));
    })
    .icon(icons::FILE_PLUS)
    .menu("File"),
];
pub const EDIT: &[Action] = &[
    edit("edit.undo", "Undo", "Ctrl+Z", icons::ARROW_U_UP_LEFT, |cx| back(cx, false)),
    edit("edit.redo", "Redo", "Ctrl+Y", icons::ARROW_U_UP_RIGHT, |cx| back(cx, true)),
    edit("edit.cut", "Cut", "Ctrl+X", icons::SCISSORS, |cx| {
        if copy(cx.ed) {
            delete(cx.ed);
        }
    })
    .when(some)
    .gap(),
    edit("edit.copy", "Copy", "Ctrl+C", icons::COPY, |cx| drop(copy(cx.ed))).when(some),
    edit("edit.paste", "Paste", "Ctrl+V", icons::CLIPBOARD, |cx| paste(cx.ed)).when(|cx| !cx.ed.clip.is_empty()),
    edit("edit.twice", "Duplicate", "Ctrl+D", icons::COPY_SIMPLE, |cx| {
        if on_objects(cx.ed) {
            return objects::twice(cx.ed);
        }
        let items = cx.ed.select.items().to_vec();
        if let Some(new) = cx.ed.edit("Duplicate", |p| p.duplicate(&items)) {
            cx.ed.select.set(new);
        }
    })
    .when(some),
    edit("edit.delete", "Delete", "Delete", icons::TRASH, |cx| delete(cx.ed)).when(some),
    edit("edit.rename", "Rename …", "F2", icons::TEXTBOX, |cx| {
        if let Some(name) = objects::own_name(cx.ed) {
            let hint = "Unique among its brothers. What names it in the scene is changed along with it";
            cx.ed.prompt = Some(Prompt::new("Rename", hint, &name, |cx, text| objects::rename(cx.ed, text)));
            return;
        }
        let Some(i) = cx.ed.select.primary().and_then(|i| cx.ed.docs.p.info(i.thing)) else { return };
        cx.ed.prompt = Some(Prompt::new("Rename", "Unique in the scene, scripts find it by this", &i.name, rename));
    })
    .when(some),
    edit("edit.group", "Put into a group …", "Ctrl+G", icons::FOLDER_PLUS, |cx| {
        if on_objects(cx.ed) {
            return objects::group(cx.ed);
        }
        let old = cx.ed.select.primary().and_then(|i| cx.ed.docs.p.info(i.thing)).map(|i| i.group);
        let hint = "Folder in the outline, levels with /, empty for none";
        cx.ed.prompt = Some(Prompt::new("Put into a group", hint, &old.unwrap_or_default(), group));
    })
    .when(some)
    .gap(),
    edit("edit.prefab", "Make a prefab …", "", icons::PACKAGE, |cx| {
        let hint = "File in prefabs/, usable in every scene";
        cx.ed.prompt = Some(Prompt::new("Make a prefab of the selection", hint, "", prefab));
    })
    .when(some),
    edit("edit.unpack", "Unpack the prefab", "", icons::ARROWS_OUT, |cx| {
        let all: Vec<ThingId> = cx.ed.select.things();
        if on_objects(cx.ed) {
            return objects::unpack(cx.ed);
        }
        let r = cx.ed.edit("Unpack the prefab", |p| {
            let mut new = vec![];
            let all: Vec<_> = all.into_iter().filter(|t| is(p, *t, ThingKind::Prefab)).collect();
            for t in all {
                new.extend(p.unpack(t)?);
            }
            Ok(new)
        });
        if let Some(new) = r {
            cx.ed.select.set(new.into_iter().map(Item::from));
        }
    })
    .when(|cx| match on_objects(cx.ed) {
        true => objects::is_copy(cx.ed),
        false => cx.ed.select.things().iter().any(|t| is(&cx.ed.docs.p, *t, ThingKind::Prefab)),
    }),
    edit("edit.ground", "Set down on the surface below", "End", icons::ARROW_LINE_DOWN, settle)
        .when(|cx| some(cx) && !cx.ed.play.on())
        .gap(),
    edit("edit.all", "Select all", "Ctrl+A", icons::SELECTION_ALL, |cx| {
        if cx.ed.has_objects() {
            return objects::select_all(cx.ed);
        }
        let l = cx.ed.docs.list();
        let all = l.iter().filter(|i| matches!(i.kind, Kind::Thing(_)) && !cx.ed.select.locked.contains(&i.id));
        let all: Vec<Item> = all.map(|i| i.id.into()).collect();
        cx.ed.select.set(all);
    })
    .gap(),
    edit("edit.none", "Select nothing, then leave the prefab", "Escape", icons::SELECTION_SLASH, |cx| {
        if cx.ed.select.is_empty() {
            inside::leave(cx);
        } else {
            cx.ed.select.clear();
        }
    })
    .when(|cx| some(cx) || cx.ed.docs.inside.is_some()),
    edit("edit.hide", "Hide in the editor", "H", icons::EYE_SLASH, |cx| {
        let t = cx.ed.select.things();
        let all = t.iter().all(|t| cx.ed.select.hidden.contains(t));
        t.into_iter().for_each(|t| flip(&mut cx.ed.select.hidden, t, !all));
    })
    .when(some),
    edit("edit.isolate", "Show only the selection", "Shift+H", icons::EYEGLASSES, |cx| {
        let keep: HashSet<ThingId> = cx.ed.select.things().into_iter().collect();
        let ours = on_objects(cx.ed);
        let other = |i: &&Info| match i.kind {
            Kind::Thing(ThingKind::Object) => !ours && !keep.contains(&i.id),
            Kind::Thing(_) => !keep.contains(&i.id),
            _ => false,
        };
        let mut rest: HashSet<ThingId> = cx.ed.docs.list().iter().filter(other).map(|i| i.id).collect();
        if ours {
            rest.extend(objects::others(cx.ed));
        }
        cx.ed.select.hidden = if cx.ed.select.hidden == rest { Default::default() } else { rest };
    })
    .when(some),
    edit("edit.show", "Show everything again", "Ctrl+H", icons::EYE, |cx| cx.ed.select.hidden.clear()),
    edit("edit.lock", "Lock against clicks", "Ctrl+L", icons::LOCK_SIMPLE, |cx| {
        let t = cx.ed.select.things();
        let all = t.iter().all(|t| cx.ed.select.locked.contains(t));
        t.into_iter().for_each(|t| flip(&mut cx.ed.select.locked, t, !all));
    })
    .when(some),
];
fn on_objects(ed: &Editor) -> bool {
    ed.select.primary().is_some_and(|i| objects::is_object(&ed.docs.p, i))
}
fn flip(s: &mut HashSet<ThingId>, t: ThingId, on: bool) {
    if on {
        s.insert(t)
    } else {
        s.remove(&t)
    };
}
fn is(p: &Project, t: ThingId, k: ThingKind) -> bool {
    p.sort(t).is_some_and(|i| i.kind == Kind::Thing(k))
}

impl Editor {
    /// Ein Schritt für Rückgängig. Geht etwas schief, bleibt alles, wie es war, und der Benutzer erfährt den Grund
    pub fn edit<T>(&mut self, label: &str, f: impl FnOnce(&mut Project) -> Result<T>) -> Option<T> {
        match self.docs.p.transact(label, f) {
            Ok(v) => Some(v),
            Err(e) => {
                self.toasts.add(Tone::Bad, format!("{e:#}"));
                None
            }
        }
    }
    pub fn save(&mut self) {
        match self.docs.p.save() {
            Ok(s) => {
                if !s.blocked.is_empty() {
                    self.show.push("history".into());
                }
                for c in &s.blocked {
                    let t = format!("{} was changed here and on disk. Decide in the history panel", c.file);
                    self.toasts.add(Tone::Bad, t);
                }
                if !s.files.is_empty() {
                    self.toasts.add(Tone::Good, format!("Saved {}", s.files.join(", ")));
                    log::info!("Saved {}", s.files.join(", "));
                }
            }
            Err(e) => {
                log::error!("{e:#}");
                self.toasts.add(Tone::Bad, format!("{e:#}. What is not saved is still open here"));
            }
        }
        let r = self.docs.keep_now();
        self.kept(r);
    }
    /// Einmal je Bild: das Ungespeicherte neben die Dateien sichern, wenn es Zeit ist
    pub fn back_up(&mut self) {
        let r = self.docs.keep(self.prefs.autosave);
        self.kept(r);
    }
    fn kept(&mut self, r: Result<()>) {
        if let Err(e) = r {
            log::warn!("{e:#}");
            self.toasts.add(Tone::Bad, format!("{e:#}"));
        }
    }
}
fn back(cx: &mut Cx, forward: bool) {
    let r = crate::naming::turn(cx, forward, 1);
    let verb = if forward { "Redone" } else { "Undone" };
    match r {
        Some(n) => cx.ed.toasts.add(Tone::Info, format!("{verb}: {n}")),
        None => cx.ed.toasts.add(Tone::Info, format!("Nothing to {}", if forward { "redo" } else { "undo" })),
    }
}
fn delete(ed: &mut Editor) {
    if on_objects(ed) {
        return objects::delete(ed);
    }
    let items = ed.select.items().to_vec();
    if ed.edit(&format!("Delete {}", count(items.len())), |p| p.delete(&items)).is_some() {
        ed.select.clear();
    }
}
pub fn count(n: usize) -> String {
    if n == 1 { "1 thing".into() } else { format!("{n} things") }
}
fn rename(cx: &mut Cx, text: &str) {
    let Some(i) = cx.ed.select.primary() else { return };
    let text = text.trim().to_string();
    cx.ed.edit("Rename", |p| p.set(i.thing, "name", text.into()));
}
fn group(cx: &mut Cx, text: &str) {
    let ids = cx.ed.select.things();
    cx.ed.edit("Put into a group", |p| p.set_group(&ids, text.trim()));
}
fn prefab(cx: &mut Cx, text: &str) {
    if on_objects(cx.ed) {
        return objects::prefab(cx.ed, text);
    }
    let ids = cx.ed.select.things();
    let new = cx.ed.edit(&format!("Make the prefab {text}"), |p| p.make_prefab(&ids, text.trim(), None));
    if let Some(id) = new {
        cx.ed.select.only(id);
    }
}
/// Senkrecht nach unten, bis es aufsetzt
fn settle(cx: &mut Cx) {
    let items = cx.ed.select.items().to_vec();
    if on_objects(cx.ed) {
        return objects::settle(cx, &items);
    }
    let mut moves = vec![];
    for i in items {
        let own = cx.ed.docs.map.ids(i).into_iter().collect();
        let Some(w) = crate::viewport::place_of(cx, i) else { continue };
        if let Some(h) = crate::viewport::below(cx, w.pos + Vec3::Y * 0.5, &own) {
            moves.push((i, h.y - w.pos.y));
        }
    }
    let n = moves.len();
    cx.ed.edit(&format!("Set down {}", count(n)), |p| {
        for (i, dy) in moves {
            if let Some(old) = p.value(i, "pos").as_ref().and_then(pose::vec3) {
                p.set(i, "pos", pose::round(old + Vec3::Y * dy, 1000.0))?;
            }
        }
        Ok(())
    });
}
