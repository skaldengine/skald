use super::{Dev, files::Kind, server::Request};
use crate::{engine::measure::r2, session::Session};
use serde_json::{Value, json};
use skald_render::Awaited;
use std::{
    collections::BTreeSet,
    path::PathBuf,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(45);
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
        r.cmd == "change" && self.hold.is_some() && r.since.elapsed() < PATIENCE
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
fn only_what_needs_no_new_shader_passes_one_that_is_being_made() {
    use Kind::{Materials, Shader, World};
    let of = |new: &[Kind], held: &[Kind]| passes_by(&new.iter().cloned().collect(), &held.iter().cloned().collect());
    assert!(of(&[World, Kind::Sound], &[Shader]));
    assert!(!of(&[World], &[Shader, Materials]), "the scene may name the material that is not there yet");
    assert!(!of(&[World, Materials], &[Shader]) && !of(&[Shader], &[Shader]) && !of(&[], &[Shader]));
}
