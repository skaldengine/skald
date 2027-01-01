mod budget;
mod cpu;
mod gpu;
mod larger;
mod parts;
mod record;
pub mod savings;
mod sets;
mod take;
mod trees;

use super::{
    Command,
    args::{Args, Kind::*, may},
};
use crate::{boot, dev::Dev, hitch::list::list, perf::history, record::file, session::Session};
use anyhow::{Result, bail};
use serde_json::Value;

pub const PERF: Command = Command::new(
    "perf",
    "Measure where the time goes. Without a word: GPU time per pass, with memory, resolution and warnings. \
     'cpu': processor time per part of the frame. 'cores': which thread worked on what, on which core and for how \
     long, with a picture of two frames. 'scripts': the lines of the scripts that cost most. \
     'memory': what holds main and graphics memory, and how fine each texture set is loaded. \
     'budget': compare with the limits in budget.toml. \
     'savings': what each shortcut of the renderer is worth, measured without it. \
     'history': earlier measurements as a chart. 'stutters': the frames of the last seconds that took too long, why, \
     and what helps. 'frame 120': everything that happened in one frame. 'record': keep the last frames in a file. \
     'compare --before FILE': what became faster or slower since that recording. 'hitches': frames that took too long \
     while the game ran in a window, 'hitches 3' shows one with every time.",
    &[
        may(
            "what",
            Text,
            "cpu, cores, scripts, memory, savings, budget, history, stutters, frame, record, compare or hitches",
        ),
        may("nr", Num, "Number of the frame or of the hitch"),
        may("frames", Num, "Frames to measure. Default 90 for the GPU, 240 for the processor, 120 for cores"),
        may("out", Text, "record: file for the recording"),
        may("file", Text, "stutters, frame, compare: a recording instead of the running game"),
        may("before", Text, "compare: the older recording"),
        may("without", List, "GPU time without these shortcuts, names from 'perf savings', or all"),
        may(
            "of",
            Text,
            "savings: only those whose names start like this, for example glass. memory: only texture sets with this in \
             their name",
        ),
        may("parts", Bool, "What the large passes consist of, and what each model and material adds to the picture"),
        may("memory", Bool, "List the largest allocations of graphics memory"),
        may("scene", Text, "history: only scenes with this in their name"),
        may("write", Bool, "budget: write limits for this scene, half more than measured now"),
    ],
    perf,
)
.with_view();

pub fn measures(a: &Args) -> bool {
    matches!(a.text("what"), None | Some("cpu" | "cores" | "savings" | "budget" | "record"))
}
fn warned(mut v: Value, why: Option<String>) -> Value {
    let Some(why) = why else { return v };
    if let Some(all) = v.get_mut("warnings").and_then(Value::as_array_mut) {
        all.insert(0, why.into());
    } else if let Some(o) = v.as_object_mut() {
        let more = o.get("warning").and_then(Value::as_str).map_or_else(String::new, |w| format!(". {w}"));
        o.insert("warning".into(), format!("{why}{more}").into());
    }
    v
}
fn perf(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    if !measures(a) {
        return answer(d, s, a);
    }
    s.e.as_played()?;
    let v = answer(d, s, a)?;
    Ok(warned(v, d.outdated()))
}
fn answer(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let frames = |usual: f32| (a.num("frames").unwrap_or(usual) as u32).clamp(8, 20_000);
    match a.text("what") {
        None => savings::without(s, savings::bits(&a.list("without"))?, |s| gpu::gpu(d, s, a, frames(90.0))),
        Some("cpu") => cpu::cpu(s, frames(240.0)),
        Some("cores") => cpu::cores(s, frames(120.0), &d.root),
        Some("scripts") => cpu::scripts(s, frames(900.0)),
        Some("memory") => gpu::memory(s, a.text("of")),
        Some("savings") => savings::savings(d, s, a, frames(120.0)),
        Some("budget") => budget::budget(d, s, frames(240.0), a.yes("write")),
        Some("history") => history::show(&d.root, s.e.a.name(), a.text("scene")),
        Some("record") => record::record(s, a, &d.root),
        Some(w) if file::ANSWERS.contains(&w) => file::answer(w, a, || record::now(s)),
        Some("hitches") => list(&boot::notes_dir(&d.root), a.num("nr").map(|n| n as u32)),
        Some(w) => {
            bail!(
                "perf: unknown '{w}'. Allowed: cpu, cores, scripts, memory, savings, budget, history, stutters, frame, \
                 record, compare, hitches"
            )
        }
    }
}

#[test]
fn a_measurement_of_an_older_state_says_so() {
    use serde_json::json;
    let of = |v: Value| warned(v, Some("old".into()));
    assert_eq!(warned(json!({"ms": 1}), None), json!({"ms": 1}));
    assert_eq!(of(json!({"ms": 1})), json!({"ms": 1, "warning": "old"}));
    assert_eq!(of(json!({"warning": "slow"})), json!({"warning": "old. slow"}));
    assert_eq!(of(json!({"warnings": ["slow"]})), json!({"warnings": ["old", "slow"]}));
}
