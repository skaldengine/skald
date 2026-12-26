use super::proposals::Proposal;
use crate::{editor::Cx, job::Job, toast::Tone};
use anyhow::{Result, ensure};
use egui::Context;
use serde::{Deserialize, Serialize};
use skald_edit::Value;
use std::path::PathBuf;

pub const ASKED: &str = "SKALD_ASKED";

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Errand {
    pub words: Vec<String>,
    pub at: PathBuf,
}

pub(super) fn step(ctx: &Context, cx: &mut Cx) {
    if let Some((nr, job)) = &mut cx.ed.review.running {
        let Some((good, out)) = job.done() else { return };
        let (nr, err) = (*nr, std::mem::take(&mut job.err));
        cx.ed.review.running = None;
        ended(cx, nr, if good { Ok(answer(&out)) } else { Err(reason(&err)) });
    }
    let Some(p) = cx.ed.review.proposals.errand().cloned() else { return };
    match begun(ctx, cx, &p) {
        Ok(job) => {
            cx.ed.toasts.add(Tone::Info, format!("Begun: {}", p.label));
            cx.ed.review.running = Some((p.nr, job));
        }
        Err(e) => ended(cx, p.nr, Err(format!("{e:#}"))),
    }
}
fn begun(ctx: &Context, cx: &mut Cx, p: &Proposal) -> Result<Job> {
    if cx.ed.docs.p.is_dirty() {
        cx.ed.save();
    }
    ensure!(!cx.ed.docs.p.is_dirty() && !cx.ed.docs.p.is_open(), "not everything could be saved, so nothing began");
    let errand = p.errand.clone().unwrap_or_default();
    Job::errand(&errand.at, &errand.words, &p.by.name, ctx)
}
fn ended(cx: &mut Cx, nr: u32, how: Result<Value, String>) {
    cx.ed.disk_changed();
    cx.ed.projects.packages.again();
    let all = &mut cx.ed.review.proposals;
    let label = all.label(nr);
    let (tone, text) = match how {
        Ok(said) => {
            all.said(nr, said);
            all.done(nr);
            (Tone::Good, format!("Done: {label}"))
        }
        Err(why) => {
            all.fails(nr, why.clone());
            (Tone::Bad, format!("{label}: {why}"))
        }
    };
    cx.ed.toasts.add(tone, text);
}
fn answer(out: &str) -> Value {
    let json = out.find('{').and_then(|at| serde_json::from_str(&out[at..]).ok());
    json.unwrap_or_else(|| Value::from(out.trim()))
}
fn reason(err: &str) -> String {
    let why = err.rfind("Error: ").map_or(err, |at| &err[at + 7..]).trim();
    if why.is_empty() { "it ended without a reason".into() } else { why.into() }
}

#[test]
fn the_last_error_is_the_reason() {
    assert_eq!(reason("warning\nError: there is no package 'x'\n"), "there is no package 'x'");
    assert_eq!(reason(""), "it ended without a reason");
    assert_eq!(answer("Loading\n{\"changed\": []}\n")["changed"], skald_edit::json!([]));
    assert_eq!(answer("Built\n"), "Built");
}
