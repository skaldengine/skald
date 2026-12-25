use super::desk::Desk;
use crate::{
    acts,
    dev::{Request, running},
};
use anyhow::Result;
use serde_json::Value;
use skald_core::assets::Folder;
use skald_edit::actions::{ALL, Args, Effect, find};
use skald_editor::toast::Tone;
use std::time::Instant;

impl Desk {
    pub(super) fn obey(&mut self) {
        for r in self.dev.asked() {
            let t = Instant::now();
            let answer = self.act(&r);
            r.answer(answer, t);
        }
    }
    fn act(&mut self, r: &Request) -> Result<Value> {
        let args = {
            let world = self.game.as_ref().map(|s| s.e.game.world.borrow());
            running(world.as_deref(), &r.cmd, Args(r.args.clone()))?
        };
        let ed = &mut self.shell.ed;
        let folder = Folder::open(&self.root, &ed.game)?;
        ed.disk_changed();
        let (was_dirty, scene) = (ed.docs.p.is_dirty(), ed.docs.scene.clone());
        let mut answer = acts::act(&mut ed.docs.p, &folder, Some(&scene), &r.cmd, &args)?;
        if find(ALL, &r.cmd)?.effect == Effect::Changes && !args.yes("dry") {
            let step = answer.undo.clone().unwrap_or_else(|| acts::help::spoken(&r.cmd));
            ed.toasts.add(Tone::Agent, step);
            self.busy = self.busy.max(60);
            if !was_dirty {
                ed.save();
            }
            if ed.docs.p.is_dirty() {
                answer.warnings.push("this is only in the editor so far, the files follow when it saves".into());
            }
        }
        acts::told(&r.cmd, answer)
    }
}
