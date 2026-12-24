//! `breakables.toml` und `fabrics.toml`: welche Modelle brechen können und welche Stoff sind. Wer ein zerbrechliches
//! Modell braucht, braucht auch seine Bruchstücke.
use super::{
    Assets,
    cooker::{fabrics, shard_name, whole},
};
use crate::files;
use anyhow::{Context, Result, ensure};
use skald_asset::{
    apart,
    shatter::{BreakDesc, Shards},
    weave::Weave,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

impl Assets {
    /// Aus `breakables.toml` und allen Dateien in `breakables/`, beides ist freiwillig
    pub fn breakables(&self) -> Result<BTreeMap<String, BreakDesc>> {
        let mut all: BTreeMap<String, BreakDesc> = BTreeMap::new();
        let more = self.list("breakables", "toml").into_iter().map(|f| format!("breakables/{f}.toml"));
        let one = Some("breakables.toml".to_string()).filter(|f| files::exists(self.game.join(f)));
        for f in one.into_iter().chain(more) {
            for (n, d) in self.toml::<BTreeMap<String, BreakDesc>>(&f)? {
                d.check(&n).with_context(|| f.clone())?;
                ensure!(self.cook.has_mesh(&n), "{f}: there is no model '{n}'");
                ensure!(all.insert(n.clone(), d).is_none(), "{f}: '{n}' already exists in another file");
            }
        }
        Ok(all)
    }
    /// Zu den Modellen, die brechen können, die Namen ihrer Bruchstücke
    pub(super) fn add_shards(&self, models: &mut BTreeSet<String>) -> Result<()> {
        let all = self.breakables()?;
        let here: Vec<_> = all.iter().filter(|(n, _)| models.contains(*n)).collect();
        let count = |(n, d): &(&String, &BreakDesc)| -> Result<(String, usize)> {
            Ok((n.to_string(), self.cook.shards(n, d)?.pieces.len()))
        };
        for (n, count) in apart(&here, count)? {
            models.extend((0..count).map(|k| shard_name(&n, k)));
        }
        Ok(())
    }
    /// Bruchstücke aller geladenen Modelle
    pub fn shards(&self) -> Result<BTreeMap<String, Arc<Shards>>> {
        let here = |n: &String| self.models.contains_key(&shard_name(n, 0));
        let all = self.breakables()?.into_iter().filter(|(n, _)| here(n));
        all.map(|(n, d)| self.cook.shards(&n, &d).map(|s| (n, Arc::new(s)))).collect()
    }
    /// Nach [`Self::needs`]: Sind Bruchstücke seit dem Laden neu entstanden, heißen sie wie die alten. Deren Maße gelten
    /// nicht mehr. Rückgabe: ihre Namen, auch auf der Karte liegen noch die alten
    pub fn recut(&mut self) -> Vec<String> {
        let old: Vec<String> =
            self.pieces.iter().filter(|(n, from)| self.cook.cut_from(n) != **from).map(|(n, _)| n.clone()).collect();
        old.iter().for_each(|n| drop(self.pieces.remove(n)));
        let own = |m: &String| whole(m).is_some_and(|w| old.iter().any(|n| n == w));
        let gone: Vec<String> = self.models.keys().filter(|m| own(m)).cloned().collect();
        gone.iter().for_each(|m| drop(self.models.remove(m)));
        gone
    }
    /// Modelle, die Stoff sind
    pub fn fabric_names(&self) -> Result<BTreeSet<String>> {
        Ok(fabrics(&self.game)?.into_keys().collect())
    }
    /// Gewebe aller geladenen Modelle, die Stoff haben
    pub fn fabrics_loaded(&self) -> Result<BTreeMap<String, Arc<Weave>>> {
        let all = fabrics(&self.game)?;
        if let Some(n) = all.keys().find(|n| !self.cook.has_mesh(n)) {
            anyhow::bail!("fabrics.toml: there is no model '{n}'");
        }
        let here = all.into_iter().filter(|(n, _)| self.models.contains_key(n));
        here.map(|(n, d)| self.cook.weave(&n, &d).map(|w| (n, Arc::new(w)))).collect()
    }
}
