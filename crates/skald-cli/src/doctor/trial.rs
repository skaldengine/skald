use super::{
    pulse::Pulse,
    shoot::{LOG, Shot},
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_gpu::{CardInfo, EXTRAS, Extra, ExtraInfo, Usual, cards, survey_extras};
use std::{
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(900);
const INTEL: u32 = 0x8086;
const LEFT_OUT: &str = "Without ray_pipeline: Intel's driver for Windows did not come to an end with its program";

pub struct Trial {
    pub name: &'static str,
    pub facts: Value,
    pub shots: Vec<Shot>,
}

struct Plan<'a> {
    root: &'a Workspace,
    to: &'a Path,
    game: &'a str,
    n: usize,
}
pub fn all(root: &Workspace, to: &Path, game: &str, n: usize, layer: bool) -> Result<Vec<Trial>> {
    let names =
        |f: fn(&ExtraInfo) -> bool| EXTRAS.iter().filter(|e| f(e)).map(|e| e.name).collect::<Vec<_>>().join(",");
    let p = Plan { root, to, game, n };
    let mut out = vec![p.trial("normal", false, &[])?];
    out.push(p.trial(
        "without optional features",
        false,
        &[("SKALD_WITHOUT", names(|e| !matches!(e.id, Extra::Mesh | Extra::Rays)))],
    )?);
    let card = cards().unwrap_or_default().into_iter().find(|c| c.used);
    let hangs = card.is_some_and(|c| never_ends(&c));
    let (tried, can) = (tried(hangs), survey_extras());
    if can.as_ref().is_ok_and(|x| tried.iter().any(|e| x.can(e.id))) {
        let names = tried.iter().map(|e| e.name).collect::<Vec<_>>().join(",");
        let mut t = p.trial("with everything", false, &[("SKALD_WITH", names)])?;
        if hangs && can.is_ok_and(|x| x.can(Extra::RayPipeline)) {
            t.facts["left_out"] = LEFT_OUT.into();
        }
        out.push(t);
    }
    if layer {
        out.push(p.trial("with the validation layer", true, &[])?);
    }
    Ok(out)
}
fn never_ends(c: &CardInfo) -> bool {
    c.vendor == INTEL && c.driver.starts_with("Intel Corporation")
}
fn tried(hangs: bool) -> Vec<&'static ExtraInfo> {
    EXTRAS.iter().filter(|e| e.state == Usual::Off && !(hangs && e.id == Extra::RayPipeline)).collect()
}
impl Plan<'_> {
    fn trial(&self, name: &'static str, validate: bool, env: &[(&str, String)]) -> Result<Trial> {
        let Self { root, to, game, n } = *self;
        let dir = to.join(name.replace(' ', "-"));
        std::fs::create_dir_all(&dir)?;
        std::fs::remove_file(dir.join(LOG)).ok();
        let said = dir.join("output.txt");
        let mut c = Command::new(std::env::current_exe()?);
        if cfg!(feature = "dev") {
            c.args(["--game", game]);
            if validate {
                c.arg("--validate");
            }
            c.arg("doctor");
        }
        c.arg("--shoot").arg(&dir).args(["--pictures", &n.to_string()]).envs(env.iter().cloned()).current_dir(root);
        let mut pulse = Pulse::of(&dir, [LOG, "output.txt"]);
        let mut p = c
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(&said)?)
            .spawn()
            .context("the trial could not be started")?;
        let t = Instant::now();
        let end = loop {
            if let Some(s) = p.try_wait()? {
                break if s.success() { "finished".into() } else { format!("stopped with {s}") };
            }
            if pulse.is_still() {
                p.kill().ok();
                break pulse.stuck();
            }
            if t.elapsed() > LIMIT {
                p.kill().ok();
                break format!("took longer than {} minutes and was stopped{}", LIMIT.as_secs() / 60, pulse.busy());
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        let shots = Shot::read(&dir)?;
        let said = std::fs::read_to_string(&said).unwrap_or_default();
        let said: Vec<&str> = said.lines().filter(|l| !l.trim().is_empty()).take(200).collect();
        println!("{name}: {end}, {} pictures, {:.0} s", shots.len(), t.elapsed().as_secs_f32());
        let facts = json!({
            "name": name, "end": end, "seconds": t.elapsed().as_secs(),
            "pictures": shots.iter().map(|s| s.facts.clone()).collect::<Vec<_>>(), "messages": said,
        });
        Ok(Trial { name, facts, shots })
    }
}

#[test]
fn a_run_leaves_out_what_never_ends_on_this_card() {
    let names = |hangs| tried(hangs).iter().map(|e| e.name).collect::<Vec<_>>();
    assert_eq!(names(false), ["ray_pipeline", "async_compute"]);
    assert_eq!(names(true), ["async_compute"]);
}
