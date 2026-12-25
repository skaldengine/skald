use super::desk::Desk;
use crate::{
    acts,
    dev::{Dev, Request, running, seen},
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::{assets::Folder, world::World};
use skald_edit::actions::{ALL, Answer, Args, Effect, find};
use skald_editor::{Cx, Editor, library, naming, toast::Tone};
use std::{cell::RefCell, time::Instant};

impl Desk {
    pub(super) fn obey(&mut self) {
        let world = self.game.as_ref().map(|s| &*s.e.game.world);
        if obey(&mut self.dev, &mut self.shell.ed, world) {
            self.busy = self.busy.max(60);
        }
    }
}
pub(super) fn obey(dev: &mut Dev, ed: &mut Editor, world: Option<&RefCell<World>>) -> bool {
    let all = dev.asked();
    let any = !all.is_empty();
    for r in all {
        let t = Instant::now();
        let answer = act(ed, world, &r);
        r.answer(answer, t);
    }
    any
}
fn act(ed: &mut Editor, world: Option<&RefCell<World>>, r: &Request) -> Result<Value> {
    let args = {
        let world = world.map(|w| w.borrow());
        running(world.as_deref(), &r.cmd, Args(r.args.clone()))?
    };
    let cam = ed.look.view();
    let args = seen(&r.cmd, args, || Some(([cam.pos, cam.pivot()], cam.fov)));
    let action = find(ALL, &r.cmd)?;
    let changes = action.effect == Effect::Changes && !args.yes("dry");
    let walks = changes && action.group() == "edit";
    let mut asked = args;
    if walks {
        asked.0.insert("dry".into(), json!(true));
    }
    let folder = Folder::open(&ed.root, &ed.game)?;
    ed.disk_changed();
    let (was_dirty, scene) = (ed.docs.p.is_dirty(), ed.docs.scene.clone());
    let mut answer = acts::act(&mut ed.docs.p, &folder, Some(&scene), &r.cmd, &asked)?;
    if walks {
        let count = answer.more.get("text").and_then(Value::as_array).map_or(0, Vec::len);
        naming::turn(&mut Cx { ed: &mut *ed, live: None }, r.cmd == "edit.redo", count)?;
    }
    if changes && (action.group() == "file" || action.name == "scene.new") {
        library::followed(&mut Cx { ed: &mut *ed, live: None }, moved(&answer));
    }
    if changes {
        let step = answer.undo.clone().unwrap_or_else(|| acts::help::spoken(&r.cmd));
        ed.toasts.add(Tone::Agent, step);
        if !was_dirty {
            ed.save();
        }
        if ed.docs.p.is_dirty() {
            answer.warnings.push("this is only in the editor so far, the files follow when it saves".into());
        }
    }
    acts::told(&r.cmd, answer)
}
fn moved(answer: &Answer) -> Vec<(String, Option<String>)> {
    let all = answer.more.get("moved").and_then(Value::as_array).into_iter().flatten();
    all.filter_map(|m| Some((m["from"].as_str()?.to_string(), m["to"].as_str().map(String::from)))).collect()
}
