mod ai;
mod anim;
mod args;
mod bot;
mod change;
pub mod cost;
pub mod debug;
mod describe;
mod ears;
mod eval;
mod help;
mod inspect;
mod look;
mod matching;
mod net;
mod only;
mod pause;
mod perf;
mod place;
mod press;
mod query;
mod quit;
mod replay;
mod restart;
mod rewind;
mod save;
mod set;
mod settings;
mod sim;
mod sound;
mod state;
mod step;
mod story;
mod strip;
mod variants;
mod view;

pub use args::{Arg, Args, Kind};
pub use help::help;
pub use perf::{measures, savings};
pub use set::parse;

use crate::{dev::Dev, session::Session, unseen};
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

pub const COMMANDS: &[Command] = &[
    look::LOOK,
    describe::DESCRIBE,
    inspect::INSPECT,
    change::CHANGE,
    variants::VARIANTS,
    matching::MATCH,
    set::SET,
    settings::SETTINGS,
    query::QUERY,
    eval::EVAL,
    debug::DEBUG,
    ai::AI,
    anim::ANIM,
    net::NET,
    state::STATE,
    story::STORY,
    save::SAVE,
    sim::SIM,
    perf::PERF,
    sound::SOUND,
    press::PRESS,
    step::STEP,
    strip::STRIP,
    place::PLACE,
    rewind::REWIND,
    restart::RESTART,
    pause::PAUSE,
    pause::RESUME,
    bot::BOT,
    replay::REPLAY,
    quit::QUIT,
];

const CALM: [&str; 7] = ["debug", "describe", "look", "query", "quit", "restart", "state"];

type Run = fn(&mut Dev, &mut Session, &Args) -> Result<Value>;

pub struct Command {
    pub name: &'static str,
    pub help: &'static str,
    own: &'static [Arg],
    view: bool,
    run: Run,
}
impl Command {
    const fn new(name: &'static str, help: &'static str, own: &'static [Arg], run: Run) -> Self {
        Self { name, help, own, view: false, run }
    }
    const fn with_view(self) -> Self {
        Self { view: true, ..self }
    }
    pub fn args(&self) -> impl Iterator<Item = &'static Arg> + use<> {
        self.own.iter().chain(if self.view { view::VIEW } else { &[] })
    }
    fn verify(&self, a: &Args) -> Result<()> {
        let name = self.name;
        for k in a.0.keys() {
            anyhow::ensure!(
                self.args().any(|x| x.name == k),
                "{name}: unknown option '{k}'. Allowed: {}",
                self.args().map(|x| x.name).collect::<Vec<_>>().join(", ")
            );
        }
        for x in self.args().filter(|x| x.need) {
            anyhow::ensure!(a.get(x.name).is_some(), "{name}: '{}' is missing ({})", x.name, x.help);
        }
        Ok(())
    }
}

pub fn find(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.name == name)
}
pub fn run(d: &mut Dev, s: &mut Session, name: &str, a: &Map<String, Value>) -> Result<Value> {
    let c = find(name).with_context(|| {
        let all: Vec<_> = COMMANDS.iter().map(|c| c.name).collect();
        format!("Unknown command '{name}'. Available: {}", all.join(", "))
    })?;
    let a = Args(a);
    c.verify(&a)?;
    if s.e.is_stopped() && !CALM.contains(&name) {
        bail!("{name}: {}. Let it go on first: skald debug go", stopped().unwrap_or_default());
    }
    if s.e.gpu.is_paper() {
        unseen::allows(name, &a)?;
    }
    let mut v = (c.run)(d, s, &a).map(cost::noted)?;
    if let (Some(at), Some(v)) = (stopped().filter(|_| s.e.is_stopped() && name != "debug"), v.as_object_mut()) {
        v.insert("stopped".into(), json!(at));
    }
    Ok(v)
}
fn stopped() -> Option<String> {
    let s = skald_core::script::debug::stopped()?;
    Some(format!("the script is stopped at {}:{}", s.file, s.line))
}
fn moment(s: &Session) -> Result<Value> {
    if let Some(e) = &s.error {
        bail!("{e}");
    }
    let w = s.e.game.world.borrow();
    Ok(json!({"scene": w.scene_name, "time": w.seconds(), "frames": s.e.game.replay.frames.len(), "paused": s.paused}))
}
