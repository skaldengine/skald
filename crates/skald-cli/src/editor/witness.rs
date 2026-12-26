use super::agents;
use crate::{acts::witness::Told, dev::Request};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_edit::actions::Answer;
use skald_editor::{
    Editor,
    review::{How, Touched},
    toast::Tone,
};

pub(super) fn witness(ed: &mut Editor, r: &Request) -> Result<Value> {
    let told: Told =
        serde_json::from_value(Value::Object(r.args.clone())).context("this skald and the open editor differ")?;
    agents::answered(ed, r, told.begins && !told.accepted, |ed| {
        if told.begins {
            ed.hold_disk();
            return Ok(json!({}));
        }
        let by = ed.docs.p.with_task(&r.by);
        ed.take_in(&by, &told.label, &told.texts, !told.accepted)?;
        if told.accepted || told.texts.is_empty() && told.others.is_empty() {
            return Ok(json!({}));
        }
        let new = told.texts.into_iter().filter(|(_, was)| was.is_none()).map(|(file, _)| (file, How::New));
        ed.review.add_files(&by, &told.label, new.chain(told.others).collect());
        ed.toasts.add(Tone::Agent, format!("{}: {}", by.title(), told.label));
        Ok(json!({"review": ed.review.ways.fate()}))
    })
}
pub(super) fn carried(ed: &mut Editor, r: &Request, answer: &Answer) {
    let by = ed.docs.p.with_task(&r.by);
    let all = |word: &str| answer.more.get(word).and_then(Value::as_array).cloned().unwrap_or_default();
    let text = |m: &Value, end: &str| m[end].as_str().map(String::from);
    let moved = all("moved").into_iter().filter_map(|m| {
        let how = text(&m, "to").map_or(How::Gone, How::Moved);
        Some((text(&m, "from")?, how))
    });
    let copied = all("copied").into_iter().filter_map(|m| Some((text(&m, "to")?, How::New)));
    let files: Vec<Touched> = moved.chain(copied).collect();
    ed.review.add_files(&by, answer.undo.as_deref().unwrap_or("Files"), files);
}
