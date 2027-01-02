use super::{
    Dev,
    cook::Cooked,
    files::Kind,
    photos::{Before, When, when},
    took::Took,
};
use crate::{engine::measure::r2, session::Session, unseen};
use anyhow::Result;
use serde_json::json;
use skald_work::{Steps, free};
use std::{collections::BTreeSet, time::Instant};

impl Dev {
    pub(super) fn apply(
        &mut self,
        s: &mut Session,
        kinds: BTreeSet<Kind>,
        cooked: Vec<Cooked>,
        files: Vec<String>,
    ) -> Result<()> {
        let took = Took::begin(&s.e);
        (self.steps, self.anew, self.former, self.photo) = (Steps::new(), None, None, None);
        let (blind, online) = (s.e.gpu.is_paper(), s.e.game.is_online());
        let visual = !self.light && !blind && (!cooked.is_empty() || kinds.iter().any(|k| *k != Kind::Sound));
        let way = match when(&kinds, !cooked.is_empty(), &self.saved, free()) {
            When::Materials if s.e.a.materials().is_ok_and(|m| s.e.r.res.own.shelf.suits(&m)) => When::Materials,
            When::World if !online => When::World,
            _ => When::First,
        };
        self.keeps = visual && way == When::World;
        let memory = if visual { s.e.gpu.memory().0 } else { 0 };
        let mut before = match way {
            When::First if visual => self.first_photo(s)?,
            When::Materials if visual => Some(Before::Materials(self.mats.clone())),
            _ => None,
        };
        self.steps.done("picture before");
        let mut errors = self.install(s, &kinds, cooked);
        self.steps.done("rest");
        if way == When::World || way == When::Materials && !errors.is_empty() {
            before = self.former.take().or(Some(Before::Same));
        }
        s.banner = (!errors.is_empty()).then(|| errors.join("\n"));
        errors.extend(s.e.game.script.faults());
        self.id += 1;
        let mut rep = json!({"id": self.id, "files": files, "errors": errors, "ms": took.ms().round()});
        if let Some(s) = self.waited.take() {
            rep["shaders_s"] = json!(r2(s));
        }
        if blind {
            rep["picture"] = json!(unseen::none());
        }
        let text = files.join(", ");
        let told = took.spent(&s.e).told(self.files.rested, &self.steps, self.anew.as_deref());
        log::info!("{}: {text} {told}", if errors.is_empty() { "Reloaded" } else { "Reloaded with a mistake" });
        errors.iter().for_each(|e| log::error!("{e}"));
        std::fs::write(self.dir.join("change.json"), serde_json::to_vec_pretty(&rep)?)?;
        s.note = Some((text, Instant::now()));
        self.last = Some(rep);
        if visual {
            self.photo = Some(self.photo_of(s, before, memory));
        }
        if online { self.develop(s) } else { Ok(()) }
    }
}
