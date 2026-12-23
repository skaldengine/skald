//! Befehle, die die Szene ändern: rückgängig, kopieren, löschen, ordnen, speichern.
use crate::{
    action::Action,
    editor::{Ask, Cx, Editor},
    pose,
    prompt::Prompt,
    theme::icons,
    toast::Tone,
};
use anyhow::Result;
use glam::Vec3;
use skald_edit::{Item, Kind, Project, ThingId, ThingKind};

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
        copy(cx.ed);
        delete(cx.ed);
    })
    .when(some)
    .gap(),
    edit("edit.copy", "Copy", "Ctrl+C", icons::COPY, |cx| copy(cx.ed)).when(some),
    edit("edit.paste", "Paste", "Ctrl+V", icons::CLIPBOARD, |cx| paste(cx.ed)).when(|cx| !cx.ed.clip.is_empty()),
    edit("edit.twice", "Duplicate", "Ctrl+D", icons::COPY_SIMPLE, |cx| {
        let items = cx.ed.select.items().to_vec();
        if let Some(new) = cx.ed.edit("Duplicate", |p| p.duplicate(&items)) {
            cx.ed.select.set(new);
        }
    })
    .when(some),
    edit("edit.delete", "Delete", "Delete", icons::TRASH, |cx| delete(cx.ed)).when(some),
    edit("edit.rename", "Rename …", "F2", icons::TEXTBOX, |cx| {
        let Some(i) = cx.ed.select.primary().and_then(|i| cx.ed.docs.p.info(i.thing)) else { return };
        cx.ed.prompt = Some(Prompt::new("Rename", "Unique in the scene, scripts find it by this", &i.name, rename));
    })
    .when(some),
    edit("edit.group", "Put into a group …", "Ctrl+G", icons::FOLDER_PLUS, |cx| {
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
    .when(|cx| cx.ed.select.things().iter().any(|t| is(&cx.ed.docs.p, *t, ThingKind::Prefab))),
    edit("edit.ground", "Set down on the surface below", "End", icons::ARROW_LINE_DOWN, settle)
        .when(|cx| some(cx) && !cx.ed.play.on())
        .gap(),
    edit("edit.all", "Select all", "Ctrl+A", icons::SELECTION_ALL, |cx| {
        let l = cx.ed.docs.list();
        let all = l.iter().filter(|i| matches!(i.kind, Kind::Thing(_)) && !cx.ed.select.locked.contains(&i.id));
        let all: Vec<Item> = all.map(|i| i.id.into()).collect();
        cx.ed.select.set(all);
    })
    .gap(),
    edit("edit.none", "Select nothing", "Escape", icons::SELECTION_SLASH, |cx| cx.ed.select.clear()).when(some),
    edit("edit.hide", "Hide in the editor", "H", icons::EYE_SLASH, |cx| {
        let t = cx.ed.select.things();
        let all = t.iter().all(|t| cx.ed.select.hidden.contains(t));
        t.into_iter().for_each(|t| flip(&mut cx.ed.select.hidden, t, !all));
    })
    .when(some),
    edit("edit.isolate", "Show only the selection", "Shift+H", icons::EYEGLASSES, |cx| {
        let keep = cx.ed.select.things();
        let all = cx.ed.docs.list();
        let rest = all.iter().filter(|i| matches!(i.kind, Kind::Thing(_)) && !keep.contains(&i.id)).map(|i| i.id);
        // Noch einmal gedrückt: alles wieder da
        let rest: std::collections::HashSet<ThingId> = rest.collect();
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
fn flip(s: &mut std::collections::HashSet<ThingId>, t: ThingId, on: bool) {
    if on {
        s.insert(t)
    } else {
        s.remove(&t)
    };
}
fn is(p: &Project, t: ThingId, k: ThingKind) -> bool {
    p.info(t).is_some_and(|i| i.kind == Kind::Thing(k))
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
                for c in &s.blocked {
                    let t = format!("{} was changed here and on disk. Decide in the history panel", c.file);
                    self.toasts.add(Tone::Bad, t);
                }
                if !s.files.is_empty() {
                    self.toasts.add(Tone::Good, format!("Saved {}", s.files.join(", ")));
                    log::info!("Saved {}", s.files.join(", "));
                }
                self.docs.keep_now();
            }
            Err(e) => {
                log::error!("{e:#}");
                self.toasts.add(Tone::Bad, format!("{e:#}"));
            }
        }
    }
}
fn back(cx: &mut Cx, forward: bool) {
    let p = &mut cx.ed.docs.p;
    let r = if forward { p.redo() } else { p.undo() };
    let verb = if forward { "Redone" } else { "Undone" };
    match r {
        Some(n) => cx.ed.toasts.add(Tone::Info, format!("{verb}: {n}")),
        None => cx.ed.toasts.add(Tone::Info, format!("Nothing to {}", if forward { "redo" } else { "undo" })),
    }
}
/// In die Zwischenablage kommt lesbarer Text, wie er auch in der Datei steht
fn copy(ed: &mut Editor) {
    let one = |t: &ThingId| {
        // Einzelne Zeilen eines `[[place]]`: nur sie, nicht alle
        let rows = ed.select.items().iter().filter(|i| i.thing == *t).map(|i| i.row).collect::<Option<Vec<_>>>();
        rows.map_or_else(|| ed.docs.p.source(*t), |r| ed.docs.p.source_rows(*t, &r))
    };
    let all: Vec<String> = ed.select.things().iter().filter_map(one).collect();
    ed.clip = all.iter().map(|t| t.trim_end()).collect::<Vec<_>>().join("\n\n") + "\n";
    ed.copied = Some(ed.clip.clone());
    ed.toasts.add(Tone::Info, format!("Copied {}", count(ed.select.len())));
}
fn paste(ed: &mut Editor) {
    let (file, after) = ed.docs.target(ed.select.primary());
    let parts = pieces(&ed.clip);
    let new = ed.edit("Paste", |p| {
        let mut at = after;
        let mut new = vec![];
        for t in &parts {
            let id = p.insert(&file, at, t)?;
            if let Some(n) = p.info(id).map(|i| i.name).filter(|n| !n.is_empty()) {
                let used = p.things(&file).iter().filter(|t| p.info(**t).is_some_and(|i| i.name == n)).count();
                if used > 1 {
                    let free = p.free_name(&file, &n);
                    p.set(id, "name", free.into())?;
                }
            }
            at = Some(id);
            new.push(Item::from(id));
        }
        Ok(new)
    });
    if let Some(new) = new {
        ed.select.set(new);
    }
}
/// Text in seine Dinge zerlegen: Jedes `[[…]]` am Zeilenanfang beginnt ein neues, Kommentare darüber gehören dazu
fn pieces(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut head = String::new();
    let mut inside = false;
    for l in text.lines() {
        // In mehrzeiligen Texten steht nie ein neues Ding
        let quotes = l.matches("\"\"\"").count();
        // `[[a.b]]` ist eine Liste in dem Ding, das schon begonnen hat
        let own = l.strip_prefix("[[").is_some_and(|h| !h.split(']').next().unwrap_or(h).contains('.'));
        let lone = !inside && (l.trim().is_empty() || l.starts_with('#'));
        if !inside && own {
            out.push(std::mem::take(&mut head));
        } else if let (false, Some(o)) = (lone, out.last_mut()) {
            // Der Kommentar stand mitten im Ding
            o.push_str(&std::mem::take(&mut head));
        }
        let to = if lone || out.is_empty() { &mut head } else { out.last_mut().unwrap() };
        to.push_str(l);
        to.push('\n');
        inside ^= quotes % 2 == 1;
    }
    out.last_mut().into_iter().for_each(|o| o.push_str(head.trim_end()));
    out
}
fn delete(ed: &mut Editor) {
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
    let ids = cx.ed.select.things();
    let new = cx.ed.edit(&format!("Make the prefab {text}"), |p| p.make_prefab(&ids, text.trim(), None));
    if let Some(id) = new {
        cx.ed.select.only(id);
    }
}
/// Senkrecht nach unten, bis es aufsetzt
fn settle(cx: &mut Cx) {
    let items = cx.ed.select.items().to_vec();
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pasted_text_falls_into_its_things() {
        let t = "# one\n[[entity]]\nmodel = \"a\"\n\n[[place]]\nrows = \"\"\"\n[[1 2 3\n\"\"\"\n";
        let p = pieces(t);
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p[0].starts_with("# one\n[[entity]]") && p[1].contains("[[1 2 3"));
        let t = "[[entity]]\nmodel = \"a\"\n# why\npos = [1, 2, 3]\n[[entity.list]]\nn = 1\n\n# two\n[[entity]]\n";
        let p = pieces(t);
        assert_eq!((p.len(), p.concat().as_str()), (2, t));
        assert!(p[0].contains("# why\npos") && p[1].starts_with("\n# two\n[[entity]]"), "{p:?}");
    }
}
