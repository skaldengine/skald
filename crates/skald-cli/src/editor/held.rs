use super::{acts::PLAYS, permit};
use crate::{acts, dev::Request};
use anyhow::{Result, ensure};
use serde_json::json;
use skald_core::assets::Folder;
use skald_edit::{
    Project, Seen,
    actions::{Action, Answer, Args, DELETES, Effect, Fate},
};
use skald_editor::{Cx, Editor, library, review::Proposal, toast::Tone};

pub(super) fn hold(ed: &mut Editor, folder: &Folder, r: &Request, args: &Args) -> Result<Option<Answer>> {
    if is_of_git(acts::find(&r.cmd)?) {
        return permit::of_git(ed, folder, r, args);
    }
    ed.review.look_again();
    let (asks, agents) = (ed.review.ways.asks(), ed.review.ways.now.clone());
    if !asks && !(agents.ask_before_large_delete && DELETES.contains(&r.cmd.as_str())) {
        return Ok(None);
    }
    let (scene, before) = (ed.docs.scene.clone(), ed.review.proposals.before());
    let rehearsed = ed.docs.p.signed(&r.by, |p| {
        acts::act_as(p, folder, Some(&scene), &r.cmd, args, |p, args| p.rehearse(&before, &r.cmd, args))
    });
    let (mut answer, args) = rehearsed?;
    let by = ed.docs.p.with_task(&r.by);
    let (objects, files) = (answer.deleted(), usize::from(r.cmd == "file.delete"));
    let deletes = objects + files > 0;
    let large = deletes && agents.is_large(objects + ed.review.deleted(&by), files);
    if !asks && !large {
        return Ok(None);
    }
    let label = answer.undo.clone().unwrap_or_else(|| acts::help::spoken(&r.cmd));
    let changed = answer.changed.clone();
    let waits = wait(ed, Proposal::new(by, &r.cmd, args, label, changed, large), answer.warnings);
    (answer.undo, answer.warnings) = (None, waits.warnings);
    answer.more.extend(waits.more);
    Ok(Some(answer))
}
pub(super) fn carries(name: &str) -> bool {
    name.starts_with("file.") || ["scene.new", "data.new"].contains(&name)
}
pub(super) fn is_of_git(action: &Action) -> bool {
    action.group() == "git" && action.effect == Effect::Runs
}
pub(super) fn wait(ed: &mut Editor, p: Proposal, warnings: Vec<String>) -> Answer {
    let text = format!("{} asks: {}", p.by.title(), p.label);
    let id = ed.review.proposals.add(p);
    ed.toasts.add(Tone::Agent, text);
    let mut answer = Answer { warnings, ..Answer::default() };
    answer.warnings.push(format!("nothing has happened yet, the human is asked first: {}", look(&id)));
    answer.more.insert("review".into(), json!(Fate::Waiting));
    answer.more.insert("proposal".into(), json!(id));
    answer
}
pub(super) fn look(id: &str) -> String {
    format!("skald edit proposal {id} says whether it was allowed")
}
pub(super) fn carry_on(ed: &mut Editor) -> bool {
    let due = ed.review.proposals.due();
    for p in &due {
        match carry_out(ed, p) {
            Ok(()) => ed.review.proposals.done(p.nr),
            Err(e) => {
                let why = format!("{e:#}");
                ed.toasts.add(Tone::Bad, format!("{}: {why}", p.label));
                ed.review.proposals.fails(p.nr, why);
            }
        }
    }
    let look = ed.to_look_at();
    let looks = look.is_some();
    if let Some(all) = look {
        let seen = seen(ed, &all);
        ed.looked_at(seen);
    }
    looks || !due.is_empty()
}
fn seen(ed: &mut Editor, all: &[Proposal]) -> Result<Seen> {
    let folder = Folder::open(&ed.root, &ed.game)?;
    let scene = ed.docs.scene.clone();
    let mut ready = vec![];
    for p in all {
        acts::act_as(&mut ed.docs.p, &folder, Some(&scene), &p.cmd, &p.args(), |q, args| {
            ready.push((args.clone(), q.sizes.clone()));
            Ok(Answer::default())
        })?;
    }
    ed.docs.p.seen_after(|q| {
        for (p, (args, sizes)) in all.iter().zip(ready) {
            q.sizes = sizes;
            q.act_without(&p.cmd, &args, &p.leave)?;
        }
        Ok(Answer::default())
    })
}
fn act_as_asked(q: &mut Project, folder: &Folder, scene: &str, p: &Proposal) -> Result<Answer> {
    let run = |q: &mut Project, args: &Args| q.act_without(&p.cmd, args, &p.leave);
    acts::act_as(q, folder, Some(scene), &p.cmd, &p.args(), run).map(|done| done.0)
}
fn carry_out(ed: &mut Editor, p: &Proposal) -> Result<()> {
    let carries = carries(&p.cmd);
    ensure!(!carries || !ed.play.on(), PLAYS);
    let folder = Folder::open(&ed.root, &ed.game)?;
    ed.disk_changed();
    let (was_dirty, scene, before) = (ed.docs.p.is_dirty(), ed.docs.scene.clone(), ed.docs.p.newest_step());
    let answer = ed.docs.p.signed(&p.by, |q| act_as_asked(q, &folder, &scene, p))?;
    if carries {
        library::moved(&mut Cx { ed: &mut *ed, live: None }, answer.more.get("moved"));
    }
    ed.show_others(before);
    if !was_dirty {
        ed.save();
    }
    Ok(())
}
