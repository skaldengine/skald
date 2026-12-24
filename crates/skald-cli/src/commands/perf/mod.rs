//! `perf`: wo die Zeit eines Bildes bleibt, auf Karte und Prozessor, dazu Speicher, Grenzen und Verlauf.
mod budget;
mod cpu;
mod gpu;
pub mod savings;

use super::{
    Command,
    args::{Args, Kind::*, may},
};
use crate::{boot, dev::Dev, hitch::list::list, perf::history, session::Session};
use anyhow::{Result, bail};
use serde_json::Value;

pub const PERF: Command = Command::new(
    "perf",
    "Measure where the time goes. Without a word: GPU time per pass, with memory, resolution and warnings. \
     'cpu': processor time per part of the frame. 'cores': which thread worked on what, on which core and for how \
     long, with a picture of two frames. 'scripts': the lines of the scripts that cost most. \
     'memory': what holds main and graphics memory. 'budget': compare with the limits in budget.toml. \
     'savings': what each shortcut of the renderer is worth, measured without it. \
     'history': earlier measurements as a chart. 'hitches': frames that took too long while the game ran in a \
     window, 'hitches 3' shows one with every time.",
    &[
        may("what", Text, "cpu, cores, scripts, memory, savings, budget, history or hitches"),
        may("nr", Num, "Number of the hitch"),
        may("frames", Num, "Frames to measure. Default 90 for the GPU, 240 for the processor, 120 for cores"),
        may("without", List, "GPU time without these shortcuts, names from 'perf savings', or all"),
        may("of", Text, "savings: only those whose names start like this, for example glass or denoise"),
        may("memory", Bool, "List the largest allocations of graphics memory"),
        may("scene", Text, "history: only scenes with this in their name"),
        may("write", Bool, "budget: write limits for this scene, half more than measured now"),
    ],
    perf,
)
.with_view();

fn perf(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let frames = |usual: f32| (a.num("frames").unwrap_or(usual) as u32).clamp(8, 20_000);
    match a.text("what") {
        None => savings::without(s, savings::bits(&a.list("without"))?, |s| gpu::gpu(d, s, a, frames(90.0))),
        Some("cpu") => cpu::cpu(s, frames(240.0)),
        Some("cores") => cpu::cores(s, frames(120.0), &d.root),
        Some("scripts") => cpu::scripts(s, frames(900.0)),
        Some("memory") => gpu::memory(s),
        Some("savings") => savings::savings(d, s, a, frames(120.0)),
        Some("budget") => budget::budget(d, s, frames(240.0), a.yes("write")),
        Some("history") => history::show(&d.root, s.e.a.name(), a.text("scene")),
        Some("hitches") => list(&boot::notes_dir(&d.root), a.num("nr").map(|n| n as u32)),
        Some(w) => {
            bail!("perf: unknown '{w}'. Allowed: cpu, cores, scripts, memory, savings, budget, history, hitches")
        }
    }
}
