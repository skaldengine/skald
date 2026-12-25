mod chord;
mod profile;

pub use chord::Chord;
pub use profile::{Profile, is_built_in};

use crate::{
    action::Action,
    buttons::{Context, Target, targets},
};
use anyhow::Result;
use egui::Key;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Copy)]
struct Bind {
    context: Context,
    chord: Chord,
    target: Target,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Stored {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    profile: String,
    #[serde(flatten)]
    own: BTreeMap<String, String>,
}

pub struct Keys {
    file: PathBuf,
    folder: PathBuf,
    stored: Stored,
    profile: Profile,
    binds: Vec<Bind>,
    pub waiting: Option<&'static str>,
    pub quiet: bool,
    pub context: Context,
    pub window: String,
}
impl Keys {
    pub fn load(file: PathBuf, folder: PathBuf) -> Self {
        let stored: Stored = crate::files::read_toml(&file).0;
        let mut keys = Self {
            file,
            folder,
            stored,
            profile: Profile::default(),
            binds: vec![],
            waiting: None,
            quiet: false,
            context: Context::default(),
            window: String::new(),
        };
        keys.take_profile();
        keys
    }
    fn take_profile(&mut self) {
        let id = self.profile_id().to_string();
        self.profile = profile::load(&self.folder, &id).unwrap_or_else(|e| {
            log::warn!("The usual shortcuts count, because {e:#}");
            self.stored.profile.clear();
            profile::load(&self.folder, profile::USUAL).unwrap_or_default()
        });
        self.bind();
    }
    fn bind(&mut self) {
        self.binds = bind(&self.profile, &self.stored.own);
    }
    pub fn focus(&mut self, panel: &str) {
        if self.window != panel {
            self.window = panel.into();
            self.context = Context::of(panel);
        }
    }
    pub fn profile_id(&self) -> &str {
        if self.stored.profile.is_empty() { profile::USUAL } else { &self.stored.profile }
    }
    pub fn profile_title(&self) -> &str {
        &self.profile.title
    }
    pub fn profiles(&self) -> Vec<(String, String)> {
        profile::list(&self.folder)
    }
    pub fn choose(&mut self, id: &str) {
        self.stored.profile = id.into();
        self.take_profile();
        self.save();
    }
    pub fn save_as(&mut self, title: &str) -> Result<()> {
        let mut all: BTreeMap<(Context, &str), Vec<Chord>> = BTreeMap::new();
        for t in targets() {
            all.insert((Context::Global, t.id()), vec![]);
        }
        for b in &self.binds {
            all.entry((b.context, b.target.id())).or_default().push(b.chord);
        }
        let bound: Vec<&str> = self.binds.iter().map(|b| b.target.id()).collect();
        let kept = all.into_iter().filter(|((_, id), chords)| !chords.is_empty() || !bound.contains(id));
        let id = profile::save(&self.folder, title, kept.map(|((w, id), c)| (w, id.to_string(), c)).collect())?;
        self.stored.own.clear();
        self.choose(&id);
        Ok(())
    }
    pub fn chords(&self, id: &str) -> impl Iterator<Item = (Context, Chord)> {
        self.binds.iter().filter(move |b| b.target.id() == id).map(|b| (b.context, b.chord))
    }
    pub fn text(&self, a: &Action) -> String {
        self.text_of(a.id)
    }
    pub fn text_of(&self, id: &str) -> String {
        self.chords(id).next().map(|(_, c)| c.name()).unwrap_or_default()
    }
    pub fn is_own(&self, id: &str) -> bool {
        self.stored.own.contains_key(id)
    }
    pub fn set(&mut self, id: &str, chord: Option<Chord>) {
        match chord {
            Some(c) => {
                let home = homes(&self.profile, id);
                let meets = |b: &&Bind| b.target.id() != id && b.chord.same(&c) && home.contains(&b.context);
                let losers: Vec<&str> = self.binds.iter().filter(meets).map(|b| b.target.id()).collect();
                for other in losers {
                    let mut left: Vec<String> =
                        self.chords(other).filter(|(_, o)| !o.same(&c)).map(|(_, o)| o.name()).collect();
                    left.dedup();
                    self.stored.own.insert(other.into(), left.join(", "));
                }
                self.stored.own.insert(id.into(), c.name());
            }
            None => drop(self.stored.own.remove(id)),
        }
        self.bind();
        self.save();
    }
    pub fn reset(&mut self) {
        self.stored.own.clear();
        self.bind();
        self.save();
    }
    fn save(&self) {
        let text = toml::to_string(&self.stored).unwrap_or_default();
        if let Err(e) = crate::files::write(&self.file, text.as_bytes()) {
            log::warn!("The shortcuts could not be saved: {e:#}");
        }
    }
    pub fn find(&self, chord: &Chord) -> Option<Target> {
        self.context
            .order()
            .find_map(|w| self.binds.iter().find(|b| b.context == w && b.chord.same(chord)))
            .map(|b| b.target)
    }
    pub fn pressed(&mut self, ctx: &egui::Context, typing: bool, inside: bool) -> Vec<Target> {
        if std::mem::take(&mut self.quiet) {
            return vec![];
        }
        if let Some(id) = self.waiting {
            if let Some(c) = Chord::caught(ctx) {
                self.waiting = None;
                if c.key != Key::Escape {
                    self.set(id, Some(c));
                }
            }
            return vec![];
        }
        let free = |c: &Chord| !(typing && c.is_text() || inside && c.key == Key::Escape);
        let here = self.context.order().flat_map(|w| self.binds.iter().filter(move |b| b.context == w));
        here.filter(|b| free(&b.chord) && b.chord.hit(ctx)).map(|b| b.target).collect()
    }
}

fn homes(profile: &Profile, id: &str) -> Vec<Context> {
    let mut out: Vec<Context> = profile.keys.iter().filter(|(_, i, _)| i == id).map(|k| k.0).collect();
    if out.is_empty() {
        out = targets().filter(|t| t.id() == id).flat_map(|t| t.usual()).map(|(w, _)| w).collect();
    }
    if out.is_empty() { vec![Context::Global] } else { out }
}
fn bind(profile: &Profile, own: &BTreeMap<String, String>) -> Vec<Bind> {
    let mut out: Vec<Bind> = vec![];
    let mut add = |context: Context, chord: Chord, target: Target| {
        if !out.iter().any(|b| b.context == context && b.chord.same(&chord)) {
            out.push(Bind { context, chord, target });
        }
    };
    let all: BTreeMap<&str, Target> = targets().map(|t| (t.id(), t)).collect();
    for (id, text) in own {
        let Some(target) = all.get(id.as_str()) else { continue };
        for chord in text.split(", ").filter_map(Chord::parse) {
            homes(profile, id).into_iter().for_each(|w| add(w, chord, *target));
        }
    }
    for (context, id, chords) in profile.keys.iter().filter(|(_, id, _)| !own.contains_key(id)) {
        if let Some(target) = all.get(id.as_str()) {
            chords.iter().for_each(|c| add(*context, *c, *target));
        }
    }
    let listed = |id: &str| own.contains_key(id) || profile.keys.iter().any(|(_, i, _)| i == id);
    for target in targets().filter(|t| !listed(t.id())) {
        target.usual().into_iter().for_each(|(w, c)| add(w, c, target));
    }
    out
}
pub fn faults(profile: &Profile) -> Vec<String> {
    let mut out = vec![];
    let mut taken: Vec<(Context, Chord, &str)> = vec![];
    let known: Vec<&str> = targets().map(|t| t.id()).collect();
    for (context, id, chords) in &profile.keys {
        if !known.contains(&id.as_str()) {
            out.push(format!("There is no command '{id}'"));
        }
        for c in chords {
            if let Some((_, _, other)) = taken.iter().find(|(w, o, _)| w == context && o.same(c)) {
                out.push(format!("'{other}' and '{id}' share {} in {}", c.name(), context.title()));
            }
            taken.push((*context, *c, id.as_str()));
        }
    }
    let listed = |id: &str| profile.keys.iter().any(|(_, i, _)| i == id);
    for t in targets().filter(|t| !listed(t.id())) {
        for (context, c) in t.usual() {
            if let Some((_, _, other)) = taken.iter().find(|(w, o, _)| *w == context && o.same(&c)) {
                out.push(format!("'{}' loses {} to '{other}', write down what it gets instead", t.id(), c.name()));
            }
            taken.push((context, c, t.id()));
        }
    }
    out
}

#[cfg(test)]
mod tests;
