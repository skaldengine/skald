use super::acts::PLAYS;
use crate::{acts, dev::Request};
use anyhow::{Result, ensure};
use serde_json::json;
use skald_core::assets::Folder;
use skald_edit::actions::{Answer, Args, DELETES, Fate};
use skald_editor::{Cx, Editor, library, review::Proposal, toast::Tone};

pub(super) fn hold(ed: &mut Editor, folder: &Folder, r: &Request, args: &Args) -> Result<Option<Answer>> {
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
    let id = ed.review.proposals.add(Proposal::new(by, &r.cmd, args, label.clone(), changed, large));
    ed.toasts.add(Tone::Agent, format!("{} asks: {label}", r.by.title()));
    answer.undo = None;
    answer.warnings.push(format!("nothing has changed yet, the human decides. skald edit proposal {id} says how"));
    answer.more.insert("review".into(), json!(Fate::Waiting));
    answer.more.insert("proposal".into(), json!(id));
    Ok(Some(answer))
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
    !due.is_empty()
}
fn carry_out(ed: &mut Editor, p: &Proposal) -> Result<()> {
    let carries = p.cmd.starts_with("file.") || p.cmd == "scene.new";
    ensure!(!carries || !ed.play.on(), PLAYS);
    let folder = Folder::open(&ed.root, &ed.game)?;
    ed.disk_changed();
    let (was_dirty, scene, before) = (ed.docs.p.is_dirty(), ed.docs.scene.clone(), ed.docs.p.newest_step());
    let (answer, _) = ed.docs.p.signed(&p.by, |q| {
        acts::act_as(q, &folder, Some(&scene), &p.cmd, &p.args(), |q, args| q.act_without(&p.cmd, args, &p.leave))
    })?;
    if carries {
        library::moved(&mut Cx { ed: &mut *ed, live: None }, answer.more.get("moved"));
    }
    ed.show_others(before);
    if !was_dirty {
        ed.save();
    }
    Ok(())
}
