use super::{agents, desk::Desk, glance::Glances, held, older, permit, witness};
use crate::{
    acts,
    dev::{Dev, Request, running, seen},
    tools,
};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::{assets::Folder, world::World};
use skald_edit::{
    Turned,
    actions::{Args, Effect, Who, over},
    clash, left_alone,
};
use skald_editor::{Cx, Editor, library, naming, toast::Tone};
use std::{cell::RefCell, time::Instant};

pub(super) const PLAYS: &str = "The game is running in the editor. Stop it, then files can move";

const LIVE: [(&str, &str); 3] = [("pause", "editor.pause"), ("resume", "editor.play"), ("step", "editor.step")];

impl Desk {
    pub(super) fn obey(&mut self) {
        let world = self.game.as_ref().map(|s| &*s.e.game.world);
        self.views.stir(obey(&mut self.dev, &mut self.shell.ed, world, &mut self.glances));
    }
}
pub(super) fn obey(dev: &mut Dev, ed: &mut Editor, world: Option<&RefCell<World>>, glances: &mut Glances) -> u32 {
    let mut all = dev.asked();
    all.extend(dev.asked_live(&LIVE.map(|l| l.0)));
    let mut frames = if held::carry_on(ed) { 60 } else { 0 };
    glances.give_up();
    for mut r in all {
        if Glances::is_one(&r.cmd) {
            glances.add(r);
            continue;
        }
        if let Some((_, own)) = LIVE.iter().find(|l| l.0 == r.cmd) {
            r.cmd = own.to_string();
        }
        frames = frames.max(frames_after(&r.cmd));
        let t = Instant::now();
        let answer = match r.cmd.as_str() {
            acts::permit::NAME => permit::permit(ed, &r),
            acts::witness::NAME => witness::witness(ed, &r),
            tools::scene::NAME => older::older(ed, &r),
            _ => agents::answer(ed, &r, |ed| act(ed, world, &r)),
        };
        r.answer(answer, t);
    }
    if glances.waits() { frames.max(2) } else { frames }
}
fn frames_after(cmd: &str) -> u32 {
    if acts::find(cmd).is_ok_and(|a| a.effect == Effect::Reads) { 2 } else { 60 }
}
fn act(ed: &mut Editor, world: Option<&RefCell<World>>, r: &Request) -> Result<Value> {
    let args = {
        let world = world.map(|w| w.borrow());
        running(world.as_deref(), &r.cmd, Args(r.args.clone()))?
    };
    let cam = ed.look.view();
    let args = seen(&r.cmd, args, || Some(([cam.pos, cam.pivot()], cam.fov)));
    let action = acts::find(&r.cmd)?;
    let args = agents::selected(ed, action, args)?;
    if acts::is_shown(&r.cmd) {
        return agents::shows(ed, &r.cmd, &args);
    }
    if r.cmd == "edit.proposal" {
        action.check(&args)?;
        return ed.review.proposals.tell(args.text("id").unwrap_or_default());
    }
    if r.cmd == "edit.list" {
        action.check(&args)?;
        return Ok(agents::list(ed, r, &args));
    }
    let changes = action.effect == Effect::Changes && !args.yes("dry");
    let walks = changes && action.group() == "edit";
    let carries = changes && held::carries(action.name);
    ensure!(!carries || !ed.play.on(), PLAYS);
    let mut asked = args;
    if walks {
        asked.0.insert("dry".into(), json!(true));
    }
    let folder = Folder::open(&ed.root, &ed.game)?;
    ed.disk_changed();
    if (changes || held::is_of_git(action)) && r.by.kind == Who::Agent {
        ensure!(
            !walks || !ed.review.ways.asks(),
            "here the human looks at every change first, so nothing needs undoing"
        );
        agents::meanwhile(ed, &folder, r, &asked)?;
        if let Some(answer) = held::hold(ed, &folder, r, &asked)? {
            return acts::told(&r.cmd, answer);
        }
    }
    let (was_dirty, scene, before) = (ed.docs.p.is_dirty(), ed.docs.scene.clone(), ed.docs.p.newest_step());
    let mut answer = ed.docs.p.signed(&r.by, |p| acts::act(p, &folder, Some(&scene), &r.cmd, &asked))?;
    if walks {
        let count = answer.more.get("text").and_then(Value::as_array).map_or(0, Vec::len);
        for _ in 0..count {
            let mut cx = Cx { ed: &mut *ed, live: None };
            match naming::turn_of(&mut cx, &r.by, r.cmd == "edit.redo", over(&asked))? {
                Turned::Nothing => break,
                Turned::Done { left, .. } => answer.warnings.extend(left_alone(&left)),
                Turned::Clash { left, .. } => bail!("{}", clash(&left)),
            }
        }
    }
    if carries && r.by.kind == Who::Agent {
        witness::carried(ed, r, &answer);
    }
    if carries {
        library::moved(&mut Cx { ed: &mut *ed, live: None }, answer.more.get("moved"));
    }
    if changes && !walks {
        ed.heed_others(before);
        if r.by.kind == Who::Agent {
            answer.more.insert("review".into(), json!(ed.review.ways.fate()));
        }
    }
    if let Some(task) = answer.more.get("task").and_then(Value::as_str).filter(|_| r.cmd == "edit.begin") {
        ed.toasts.add(Tone::Agent, format!("{}: {task}", r.by.title()));
    }
    if changes {
        let step = answer.undo.clone().unwrap_or_else(|| acts::help::spoken(&r.cmd));
        let (tone, step) = match (r.by.kind, r.by.name.as_str()) {
            (Who::Human, _) => (Tone::Info, step),
            (_, "") => (Tone::Agent, step),
            (_, name) => (Tone::Agent, format!("{name}: {step}")),
        };
        ed.toasts.add(tone, step);
        if !was_dirty {
            ed.save();
        }
        if ed.docs.p.is_trial() {
            answer.warnings.push("the game runs: this is in Play changes, and one chooses there after stopping".into());
        } else if ed.docs.p.is_dirty() {
            answer.warnings.push("this is only in the editor so far, the files follow when it saves".into());
        }
    }
    acts::told(&r.cmd, answer)
}

#[cfg(test)]
mod tests {
    use super::frames_after;
    #[test]
    fn whoever_only_reads_does_not_keep_the_picture_busy() {
        assert_eq!(["edit.proposal", "object.get", "edit.list"].map(frames_after), [2; 3]);
        assert_eq!(["object.set", "edit.begin"].map(frames_after), [60; 2]);
    }
}
