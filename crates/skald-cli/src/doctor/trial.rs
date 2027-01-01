use super::{
    pulse::Pulse,
    shoot::{LOG, Shot},
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_gpu::{EXTRAS, Extra, ExtraInfo, Usual, survey_extras};
use std::{
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(900);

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
    if survey_extras().is_ok_and(|x| EXTRAS.iter().any(|e| is_off(e) && x.can(e.id))) {
        out.push(p.trial("with everything", false, &[("SKALD_WITH", names(is_off))])?);
    }
    if layer {
        out.push(p.trial("with the validation layer", true, &[])?);
    }
    Ok(out)
}
fn is_off(e: &ExtraInfo) -> bool {
    e.state == Usual::Off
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
fn the_run_with_everything_turns_on_what_is_off_by_default() {
    let names: Vec<_> = EXTRAS.iter().filter(|e| is_off(e)).map(|e| e.name).collect();
    assert_eq!(names, ["ray_pipeline", "async_compute"]);
}
