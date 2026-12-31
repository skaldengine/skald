use super::{Dev, files::Kind, server::Request};
use crate::{
    commands::{Args, measures},
    engine::measure::r2,
    session::Session,
};
use serde_json::{Map, Value, json};
use skald_render::Awaited;
use std::{
    collections::BTreeSet,
    path::PathBuf,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(45);
const LONG: Duration = Duration::from_secs(90);
const SAVING: Duration = Duration::from_secs(2);
const HEARD: Duration = Duration::from_millis(50);
const NOTICED: f32 = 1.0;

pub(super) struct Hold {
    kinds: BTreeSet<Kind>,
    files: BTreeSet<PathBuf>,
    names: Vec<String>,
    awaited: Awaited,
    told: bool,
    since: Instant,
}
fn looks(k: &Kind) -> bool {
    matches!(k, Kind::Shader | Kind::Materials)
}
fn passes_by(new: &BTreeSet<Kind>, held: &BTreeSet<Kind>) -> bool {
    !new.is_empty() && !new.iter().any(looks) && held.iter().all(|k| *k == Kind::Shader)
}
fn is_early(cmd: &str, args: &Map<String, Value>, age: Duration, [saved, held]: [bool; 2]) -> bool {
    match cmd {
        "change" => held && age < PATIENCE,
        "perf" if measures(&Args(args)) => age < HEARD || (saved || held) && age < LONG,
        "look" => age < HEARD || saved && age < SAVING,
        _ => false,
    }
}

impl Dev {
    pub(super) fn holds(&mut self, s: &mut Session, kinds: &mut BTreeSet<Kind>, files: &mut Vec<PathBuf>) -> bool {
        if self.hold.as_ref().is_some_and(|h| passes_by(kinds, &h.kinds)) {
            return false;
        }
        if kinds.iter().any(looks) {
            if let Err(e) = s.e.look_ahead(kinds.contains(&Kind::Shader)) {
                log::debug!("{e:#}");
            }
        } else if self.hold.is_none() {
            return false;
        }
        let (mut all, mut told, mut since) = (BTreeSet::from_iter(std::mem::take(files)), false, None);
        if let Some(h) = self.hold.take() {
            kinds.extend(h.kinds);
            all.extend(h.files);
            (told, since) = (h.told, Some(h.since));
        }
        let Some(awaited) = s.e.r.awaited() else {
            files.extend(all);
            self.waited = since.map(|t| t.elapsed().as_secs_f32());
            return false;
        };
        if !told && awaited.seconds > NOTICED && !awaited.programs.is_empty() {
            told = true;
            let what = awaited.programs.join(", ");
            log::info!("The game runs on as it was while the graphics driver makes {what}");
            s.note = Some((format!("New shaders are being made: {what}"), Instant::now()));
        }
        let names = self.inside(&all.iter().cloned().collect::<Vec<_>>());
        self.hold = Some(Hold {
            kinds: std::mem::take(kinds),
            files: all,
            names,
            awaited,
            told,
            since: since.unwrap_or_else(Instant::now),
        });
        true
    }
    pub(super) fn comes_later(&self, r: &Request) -> bool {
        is_early(&r.cmd, &r.args, r.since.elapsed(), [!self.files.is_idle(), self.hold.is_some()])
    }
    pub fn being_made(&self) -> Vec<String> {
        let Some(h) = &self.hold else { return vec![] };
        let programs = &h.awaited.programs;
        if programs.is_empty() { h.names.clone() } else { programs.iter().map(|p| p.to_string()).collect() }
    }
    pub fn outdated(&self) -> Option<String> {
        if let Some(h) = &self.hold {
            return Some(format!(
                "This still shows the state before the change of {}, because its shaders are being made. Ask again \
                 when 'skald change' says that it is there",
                h.names.join(", ")
            ));
        }
        let why = self.stale.as_ref()?;
        Some(format!("The changed shader has a mistake, so the one from before is still drawn. Repair it: {why}"))
    }
    pub fn waiting(&self) -> Option<Value> {
        let h = self.hold.as_ref()?;
        Some(json!({
            "files": h.names, "programs": h.awaited.programs, "seconds": r2(h.awaited.seconds),
            "note": "The graphics driver still makes these programs for the files. Until then everything shows the \
                     state before the change. 'skald change' waits for it and says when it is there",
        }))
    }
    pub(super) fn marked(&self, mut answer: Value) -> Value {
        if let (Some(w), Some(o)) = (self.waiting(), answer.as_object_mut()) {
            o.entry("waiting").or_insert(w);
        }
        answer
    }
}

#[test]
fn who_measures_waits_for_what_was_saved_but_not_for_ever() {
    let of = |cmd: &str, what: Option<&str>, seconds: f32, now: [bool; 2]| {
        let args = what.map(|w| ("what".to_string(), json!(w))).into_iter().collect();
        is_early(cmd, &args, Duration::from_secs_f32(seconds), now)
    };
    let (idle, saved, held) = ([false; 2], [true, false], [false, true]);
    for what in [None, Some("cpu"), Some("budget"), Some("record")] {
        assert!(of("perf", what, 0.01, idle), "a file saved just before may not be noticed yet");
        assert!(!of("perf", what, 0.1, idle));
        assert!(of("perf", what, 1.0, saved) && of("perf", what, 60.0, held) && !of("perf", what, 91.0, held));
    }
    assert!(!of("perf", Some("history"), 0.0, held), "that measures nothing now");
    assert!(of("look", None, 1.0, saved) && !of("look", None, 3.0, saved) && !of("look", None, 1.0, held));
    assert!(of("change", None, 44.0, held) && !of("change", None, 46.0, held) && !of("change", None, 1.0, saved));
    assert!(!of("state", None, 0.0, [true; 2]));
}
#[test]
fn only_what_needs_no_new_shader_passes_one_that_is_being_made() {
    use Kind::{Materials, Shader, World};
    let of = |new: &[Kind], held: &[Kind]| passes_by(&new.iter().cloned().collect(), &held.iter().cloned().collect());
    assert!(of(&[World, Kind::Sound], &[Shader]));
    assert!(!of(&[World], &[Shader, Materials]), "the scene may name the material that is not there yet");
    assert!(!of(&[World, Materials], &[Shader]) && !of(&[Shader], &[Shader]) && !of(&[], &[Shader]));
}
