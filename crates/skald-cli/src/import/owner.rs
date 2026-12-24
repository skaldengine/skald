//! Zwei Importe überschreiben sich nicht still: Vor dem Schreiben steht fest, welches Modell von welchem kam.
use super::{Job, Opts, record};
use anyhow::{Result, bail};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Default)]
pub struct Owners {
    /// Modell eines anderen Imports → dessen Name und Datei
    others: BTreeMap<String, (String, String)>,
    /// Unter diesem Namen kam noch nichts
    fresh: bool,
    /// Was dieser Import geschrieben hat
    made: RefCell<BTreeSet<String>>,
}
fn there(dir: &Path, model: &str) -> bool {
    dir.join("models").join(format!("{model}.skraw")).exists()
}
impl Owners {
    /// Ein Fehler, wenn unter `name` schon etwas aus einer anderen Datei kam
    pub fn read(dir: &Path, name: &str, o: &Opts) -> Result<Self> {
        let all = record::load(dir)?;
        let own = all.get(name);
        if let Some(r) = own.filter(|r| !o.replace && !r.is_from(dir, &o.file)) {
            bail!(
                "'{name}' is already there and came from another file, {}. Keep both with --name and a name of its \
                 own, or replace it with --replace",
                r.whence()
            );
        }
        let mut others = BTreeMap::new();
        let of = |k: &String, r: &record::Record| (k.clone(), r.whence());
        for (k, r) in all.iter().filter(|(k, _)| k.as_str() != name) {
            // Ältere Einträge nennen ihre Modelle nicht. Dann gehört ihnen, was so heißt wie sie
            others.entry(k.clone()).or_insert_with(|| of(k, r));
        }
        for (k, r) in all.iter().filter(|(k, _)| k.as_str() != name) {
            others.extend(r.models.iter().map(|m| (m.clone(), of(k, r))));
        }
        others.retain(|m, _| there(dir, m) && !own.is_some_and(|r| r.models.contains(m)));
        Ok(Self { others, fresh: own.is_none(), made: RefCell::default() })
    }
    /// Darf dieser Import das Modell schreiben?
    pub fn check(&self, model: &str, o: &Opts) -> Result<()> {
        match self.others.get(model) {
            Some((name, file)) if !o.replace => bail!(
                "models/{model}.skraw is already there and belongs to '{name}', which came from {file}. Keep both with \
                 --name and a name of its own, or replace it with --replace"
            ),
            _ => Ok(()),
        }
    }
    /// Am Ende: in `imports.toml` steht, welche Modelle von hier sind
    pub fn note(&self, dir: &Path, name: &str) -> Result<()> {
        let made = self.made.take();
        if made.is_empty() {
            return Ok(());
        }
        let mut all = record::load(dir)?;
        for (k, r) in &mut all {
            if k.as_str() != name {
                r.models.retain(|m| !made.contains(m));
            }
        }
        // Brach der Import früh ab, gibt es ihn dort noch nicht
        let Some(own) = all.get_mut(name) else { return Ok(()) };
        own.models.retain(|m| there(dir, m));
        own.models.extend(made);
        record::save(dir, &all)
    }
}
impl Job<'_> {
    /// Gleich wird `models/<model>.skraw` geschrieben
    pub fn own(&self, model: &str) -> Result<()> {
        let whole = self.whole();
        let w = &whole.owners;
        w.check(model, whole.o)?;
        let new = w.made.borrow_mut().insert(model.into());
        if new && w.fresh && !w.others.contains_key(model) && there(&self.dir, model) {
            println!("  Note: models/{model}.skraw was in the game before, from no import, and is replaced");
        }
        Ok(())
    }
}
