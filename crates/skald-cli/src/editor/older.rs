use super::agents;
use crate::{
    dev::Request,
    tools::scene::{Order, read},
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_edit::actions::Who;
use skald_editor::{Editor, toast::Tone};

pub(super) fn older(ed: &mut Editor, r: &Request) -> Result<Value> {
    let order = read(&r.args)?;
    agents::answered(ed, r, order.changes() && !order.accepted, |ed| {
        ed.disk_changed();
        if order.changes() && r.by.kind == Who::Agent {
            let dry = Order { dry: true, ..read(&r.args)? };
            let (root, game) = (ed.root.clone(), ed.game.clone());
            order.may_delete(&dry.on(&mut ed.docs.p, &root, &game)?)?;
        }
        let (was_dirty, before) = (ed.docs.p.is_dirty(), ed.docs.p.newest_step());
        let (root, game) = (ed.root.clone(), ed.game.clone());
        let mut answer = ed.docs.p.signed(&r.by, |p| order.on(p, &root, &game))?;
        if !order.changes() {
            return order.told(answer);
        }
        if order.accepted {
            ed.show_others(before);
        } else {
            ed.heed_others(before);
        }
        if r.by.kind == Who::Agent && !order.accepted {
            answer.more.insert("review".into(), json!(ed.review.ways.fate()));
        }
        if let Some(step) = &answer.undo {
            let agent = r.by.kind == Who::Agent;
            let text = if agent { format!("{}: {step}", r.by.title()) } else { step.clone() };
            ed.toasts.add(if agent { Tone::Agent } else { Tone::Info }, text);
        }
        if !was_dirty {
            ed.save();
        }
        order.told(answer)
    })
}
