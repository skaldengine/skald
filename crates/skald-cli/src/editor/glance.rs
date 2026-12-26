use super::agents;
use crate::dev::Request;
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_editor::{Shell, elements::Elements};
use std::time::{Duration, Instant};

pub const LOOK: &str = "editor.look";
pub const WINDOWS: &str = "editor.windows";
const FRAMES: u32 = 3;
const LONGEST: Duration = Duration::from_secs(2);
const PATIENCE: Duration = Duration::from_secs(8);

struct Glance {
    r: Request,
    since: Instant,
    frames: u32,
}
#[derive(Default)]
pub struct Glances(Vec<Glance>);

impl Glances {
    pub fn is_one(name: &str) -> bool {
        [LOOK, WINDOWS].contains(&name)
    }
    pub fn add(&mut self, r: Request) {
        self.0.push(Glance { r, since: Instant::now(), frames: 0 });
    }
    pub fn waits(&self) -> bool {
        !self.0.is_empty()
    }
    pub fn reads(&self) -> bool {
        self.0.iter().any(|g| g.r.cmd == WINDOWS)
    }
    pub fn give_up(&mut self) {
        let late = |g: &mut Glance| g.since.elapsed() > PATIENCE;
        for g in self.0.extract_if(.., late) {
            let e = anyhow::anyhow!("the window of the editor shows nothing now, it may be minimised. Ask the human");
            g.r.answer(Err(e), g.since);
        }
    }
    pub fn seen(&mut self, shell: &mut Shell, calm: bool, picture: impl Fn() -> Result<Value>) {
        self.0.iter_mut().for_each(|g| g.frames += 1);
        let due = |g: &mut Glance| g.frames >= FRAMES && (calm || g.since.elapsed() > LONGEST);
        for g in self.0.extract_if(.., due) {
            let inside = g.r.args.get("inside").and_then(Value::as_str);
            let answer = match g.r.cmd.as_str() {
                WINDOWS => {
                    shell.ed.review.news.greet(&g.r.by);
                    words(&shell.elements(), inside)
                }
                _ => agents::answered(&mut shell.ed, &g.r, false, |_| picture()),
            };
            g.r.answer(answer, g.since);
        }
    }
}
fn words(all: &Elements, inside: Option<&str>) -> Result<Value> {
    let Some(name) = inside else { return Ok(json!(all.to_string())) };
    let part = all.part(name);
    let known = || {
        let panels = all.0.iter().filter(|e| ["panel", "bar"].contains(&e.kind) && !e.name.is_empty());
        panels.map(|e| e.name.as_str()).collect::<Vec<_>>().join(", ")
    };
    ensure!(
        !part.0.is_empty(),
        "the editor shows no '{name}' now, only: {}. 'skald editor run window.…' opens one",
        known()
    );
    Ok(json!(part.to_string()))
}
