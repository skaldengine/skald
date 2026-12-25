//! Verbindung zur laufenden Welt: ihr den ungespeicherten Stand zeigen und zu ihren Dingen den Text finden.
use super::{Project, file::Blocks};
use crate::{Item, ThingId, text::Block};
use skald_core::{
    assets::Assets,
    scene::{Origin, ThingKind},
    world::Entity,
};
use std::{collections::BTreeMap, sync::Arc};

/// Alle Dateien, wie sie beim letzten [`Project::publish`] waren
pub type Shown = BTreeMap<String, Blocks>;

impl Project {
    /// Der Engine den Stand dieses Projekts geben. Jede Welt, die danach aus `a` oder einer Kopie davon entsteht, zeigt
    /// ihn. Danach die Welt neu aufbauen: [`Self::resolve`] rechnet damit.
    pub fn publish(&mut self, a: &Assets) {
        a.unsaved.replace(self.unsaved());
        self.shown = self.files.iter().map(|(n, f)| (n.clone(), f.blocks.clone())).collect();
    }
    /// Texte aller Dateien, die anders sind als auf der Platte
    pub fn unsaved(&self) -> BTreeMap<String, Arc<str>> {
        let dirty = self.files.iter().filter(|(_, f)| f.dirty() && !(f.is_gone() && f.disk.is_none()));
        dirty.map(|(n, f)| (n.clone(), f.text().into())).collect()
    }
    /// Das Ding im Text zu einer Herkunft aus der Welt, auch wenn es seither bewegt wurde. `row` ist `Entity::row`.
    pub fn resolve(&self, o: &Origin, row: Option<u32>) -> Option<Item> {
        let now = self.shown.get(&*o.file).or_else(|| self.files.get(&*o.file).map(|f| &f.blocks))?;
        let (at, b) = now.iter().enumerate().filter(|(_, b)| b.list && b.key == o.kind.key()).nth(o.nr as usize)?;
        let row = match row {
            Some(r) => Some(b.rows()?.rows().nth(r as usize)?.id),
            // Ein Prefab je Zeile: Welche es war, sagt die Zeile in der Datei
            None if o.kind == ThingKind::Prefab => b.rows().and_then(|r| {
                let first = now[..at].iter().map(|b| b.lines()).sum::<usize>() + b.above_rows() + 1;
                r.rows().find(|l| r.index(l.id).is_some_and(|i| first + i == o.line as usize)).map(|l| l.id)
            }),
            None => None,
        };
        let i = Item { thing: b.id, row };
        self.exists(i).then_some(i)
    }
    /// Was man auswählt, wenn man dieses Ding der Welt anklickt: das Ding in der Szene (bei Teilen eines Prefabs den
    /// `[[prefab]]`), und dazu das Teil in der Datei des Prefabs
    pub fn hit(&self, e: &Entity) -> Option<(Item, Option<Item>)> {
        let o = e.origin.as_ref()?;
        let part = self.resolve(o, e.row);
        if o.within.is_none() { Some((part?, None)) } else { Some((self.resolve(o.root(), None)?, part)) }
    }
    /// Herkunft und Zeile, wie die Engine sie beim nächsten Laden vergeben wird
    pub fn origin(&self, i: impl Into<Item>) -> Option<(Origin, Option<u32>)> {
        let i = i.into();
        let (file, at) = self.at(i.thing)?;
        let b = &self.files[file].blocks;
        let kind = ThingKind::from_key(&b[at].key).filter(|_| b[at].list)?;
        let nr = b[..at].iter().filter(|x: &&Arc<Block>| x.list && x.key == b[at].key).count() as u32;
        let row = match i.row {
            Some(r) => Some(b[at].rows()?.rows().position(|l| l.id == r)? as u32),
            None => None,
        };
        Some((Origin { file: file.into(), kind, nr, line: self.line(i.thing)?, within: None }, row))
    }
    /// Alle Exemplare eines Prefabs in geöffneten Dateien
    pub fn instances(&self, prefab: &str) -> Vec<ThingId> {
        let all = self.files.values().flat_map(|f| &f.blocks).filter(|b| b.list && b.key == "prefab");
        all.filter(|b| super::query::text(b, "prefab") == prefab).map(|b| b.id).collect()
    }
}
