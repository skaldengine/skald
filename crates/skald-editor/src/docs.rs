//! Geöffnete Dateien der Szene: Liste der Dinge, Speichern, Sicherung, und welches Ding der Welt zu welchem Text gehört.
use crate::inside::Inside;
use anyhow::{Context, Result};
use skald_core::files::Workspace;
use skald_core::{scene::ThingKind, world::World};
use skald_edit::{Info, Item, Kind, Project, RowId, ThingId};
use std::{collections::HashMap, path::PathBuf, sync::Arc, time::Instant};

pub struct Docs {
    pub p: Project,
    pub scene: String,
    list: (u64, Arc<Vec<Info>>),
    /// Geöffnete Landschaft und Strecke, siehe [`crate::beside`]
    pub(crate) near: [String; 2],
    /// Sicherung des Ungespeicherten
    side: PathBuf,
    kept: (u64, Instant),
    pub map: WorldMap,
    /// Dieses Prefab ist an Ort und Stelle offen, siehe [`crate::inside`]
    pub inside: Option<Inside>,
    /// Zählt, wie oft es hinein und heraus ging und wie oft sich auf der Platte etwas getan hat
    turns: u64,
    pub(crate) told: Option<Arc<skald_core::scene::object::Known>>,
}
/// Dinge der Welt und ihr Text
#[derive(Default)]
pub struct WorldMap {
    pub of: HashMap<Item, Vec<u32>>,
    /// Von jedem `[[place]]` die Dinge aller seiner Zeilen
    pub rows: HashMap<ThingId, Vec<u32>>,
    pub item: HashMap<u32, Item>,
    /// Bei Teilen eines Prefabs: der Weg vom Exemplar bis zum Teil, siehe [`Project::part_path`]
    pub part: HashMap<u32, Vec<ThingId>>,
    pub deep: HashMap<u32, Item>,
}

impl Docs {
    pub fn new(root: &Workspace, game: &str) -> Self {
        Self {
            p: Project::new(root.game(game)),
            scene: String::new(),
            list: (u64::MAX, Default::default()),
            near: Default::default(),
            side: root.join("cache/editor").join(game).join("unsaved.json"),
            kept: (0, Instant::now()),
            map: WorldMap::default(),
            inside: None,
            turns: 0,
            told: None,
        }
    }
    /// Für Skripte und Tests: Ihre Sicherung darf die des Benutzers nicht überschreiben
    pub fn apart(&mut self) {
        self.side.set_file_name("unsaved_script.json");
    }
    pub fn open(&mut self, scene: &str) -> Result<()> {
        self.p.open_scene(scene)?;
        self.set_inside(None);
        self.scene = scene.into();
        self.list.0 = u64::MAX;
        Ok(())
    }
    pub(crate) fn set_inside(&mut self, i: Option<Inside>) {
        self.inside = i;
        self.turns += 1;
        self.list.0 = u64::MAX;
    }
    /// Der Dateiwächter hat etwas gemeldet. Ist die Datei hier nicht offen, merkt der Text davon nichts
    pub(crate) fn touched(&mut self) {
        self.turns += 1;
    }
    /// Ändert sich mit dem Text, mit jeder Datei auf der Platte und damit, ob ein Prefab offen ist: Dann gilt eine andere
    /// Liste
    pub fn stamp(&self) -> u64 {
        self.p.revision() ^ self.turns << 44
    }
    /// Alle Dinge der Szene und die Tabellen ihrer Landschaft und Strecke, einmal je Änderung gelesen. In einem offenen
    /// Prefab nur dessen Dinge
    pub fn list(&mut self) -> Arc<Vec<Info>> {
        let r = self.p.revision();
        if self.list.0 != r {
            if let Some(i) = &self.inside {
                let all = self.p.list(&i.file).into_iter().filter(|i| i.kind != Kind::Root).collect();
                self.list = (r, Arc::new(all));
                return self.list.1.clone();
            }
            self.open_beside();
            let files = self.p.scene_files(&self.scene);
            let mut all: Vec<Info> = files.iter().flat_map(|f| self.p.list(f)).collect();
            all.extend(self.list_beside());
            self.list = (r, Arc::new(all));
        }
        self.list.1.clone()
    }
    /// Hauptdatei der Szene: Dort stehen `[env]` und die Kamera
    pub fn main(&self) -> String {
        format!("scenes/{}.toml", self.scene)
    }
    /// Datei, in die Neues kommt: die des zuletzt gewählten Dings, sonst die Hauptdatei oder die des offenen Prefabs
    pub fn target(&self, near: Option<Item>) -> (String, Option<ThingId>) {
        if let Some(i) = &self.inside {
            let at = near.and_then(|n| self.p.info(n.thing)).filter(|x| x.file == i.file).map(|x| x.id);
            return (i.file.clone(), at);
        }
        let own = |f: &String| self.p.scene_files(&self.scene).contains(f);
        let at = near.and_then(|i| self.p.info(i.thing)).filter(|i| own(&i.file) && matches!(i.kind, Kind::Thing(_)));
        at.map_or_else(|| (self.main(), None), |i| (i.file, Some(i.id)))
    }
    /// Das Ding im Text zu einem Ding der Welt. Bei Bewuchs das `[[scatter]]`, aus dem es kommt
    pub fn item_of(&self, id: u32, w: &World) -> Option<Item> {
        if let Some(i) = self.map.item.get(&id) {
            return Some(*i);
        }
        // Was nicht zum offenen Prefab gehört, ist nur Umgebung
        if self.inside.is_some() {
            return None;
        }
        if w.garage.as_ref().is_some_and(|g| g.road == id) {
            return self.p.root(&self.beside("track")?).map(Item::from);
        }
        let nr = w.grown.iter().position(|(a, b, _)| (*a..*b).contains(&id))?;
        let files = self.p.scene_files(&self.scene);
        let all = files.iter().flat_map(|f| self.p.list(f)).filter(|i| i.kind == Kind::Thing(ThingKind::Scatter));
        all.map(|i| i.id.into()).nth(nr)
    }
    /// Sicherung schreiben, wenn seit der letzten genug Zeit vergangen ist. Misslingt es, folgt bald der nächste
    /// Versuch
    pub fn keep(&mut self, every: f32) -> Result<()> {
        if self.kept.0 == self.p.revision() || self.kept.1.elapsed().as_secs_f32() < every {
            return Ok(());
        }
        self.kept.1 = Instant::now();
        self.keep_now()
    }
    /// Nach dem Speichern: Die Sicherung ist überflüssig oder ganz neu
    pub fn keep_now(&mut self) -> Result<()> {
        self.p.autosave(&self.side).context("The unsaved work could not be backed up")?;
        self.kept.0 = self.p.revision();
        Ok(())
    }
    /// Beim Start: Was beim letzten Mal verloren ging, kommt beiseite. Die nächste Sicherung überschriebe es sonst,
    /// bevor jemand geantwortet hat
    pub fn set_aside(&self) {
        let free = (0..).map(|n| self.lost(n)).find(|p| !p.exists());
        if let Some(p) = free.filter(|_| self.side.is_file()) {
            let _ = std::fs::rename(&self.side, p);
        }
    }
    fn lost(&self, n: u32) -> PathBuf {
        self.side.with_file_name(if n == 0 { "lost.json".into() } else { format!("lost{n}.json") })
    }
    /// Die jüngste Sicherung, über die noch niemand entschieden hat
    pub fn rescued(&self) -> Option<PathBuf> {
        (0..).map(|n| self.lost(n)).take_while(|p| p.is_file()).last()
    }
    /// Geht es schief, bleibt die Sicherung für den nächsten Start liegen
    pub fn recover(&mut self) -> Result<Vec<String>> {
        let from = self.rescued().context("There is no backup")?;
        let files = self.p.restore(&from)?;
        self.keep_now()?;
        self.forget_lost();
        Ok(files)
    }
    pub fn forget_lost(&self) {
        self.rescued().into_iter().for_each(|p| drop(std::fs::remove_file(p)));
    }
    /// Ungespeichertes soll wirklich weg, auch wenn vor dem Ende noch einmal gesichert wird
    pub fn forget_unsaved(&mut self) {
        let _ = std::fs::remove_file(&self.side);
        self.kept.0 = self.p.revision();
    }
    /// Kurzer Name für Listen und Meldungen
    pub fn name(&self, i: Item) -> String {
        if let Some((all, at)) = self.p.object_at(i) {
            return crate::edits::objects::title(&all, at);
        }
        let Some(x) = self.p.info(i.thing) else { return "?".into() };
        match i.row {
            None => x.label,
            Some(r) => {
                let nr = self.p.rows(i.thing).iter().position(|o| *o == r).unwrap_or(0) + 1;
                let model = self.p.get(i, "model").and_then(|m| m.as_str().map(String::from));
                format!("{} {nr}", model.unwrap_or(x.label))
            }
        }
    }
}

/// Ein Block und seine Zeilen
type Things = (ThingId, Vec<RowId>);
impl WorldMap {
    /// Nach jedem Neuaufbau: Herkunft jedes Dings der Welt nachschlagen.
    /// `open`: Weg zu dem Prefab, das gerade offen ist. Dann zählen dessen Dinge und sonst keine
    pub fn build(p: &Project, w: &World, open: &[ThingId]) -> Self {
        let mut files: HashMap<String, HashMap<ThingKind, Vec<Things>>> = HashMap::new();
        for f in p.files() {
            let own = files.entry(f.into()).or_default();
            for i in p.list(f) {
                if let Kind::Thing(k) = i.kind {
                    let rows = if k == ThingKind::Place { p.rows(i.id) } else { vec![] };
                    own.entry(k).or_default().push((i.id, rows));
                }
            }
        }
        let find = |o: &skald_edit::Origin, row: Option<u32>| {
            let (id, rows) = files.get(&*o.file)?.get(&o.kind)?.get(o.nr as usize)?;
            Some(match row {
                Some(r) => Item::row(*id, *rows.get(r as usize)?),
                None => Item::from(*id),
            })
        };
        let mut m = Self::default();
        for e in &w.entities {
            let Some(o) = &e.origin else { continue };
            let root = o.root();
            if root.kind == ThingKind::Object {
                continue;
            }
            let Some(i) = find(root, if o.within.is_some() { None } else { e.row }) else { continue };
            let mut chain: Vec<ThingId> = vec![];
            if o.within.is_some() {
                let up = std::iter::successors(Some(&**o), |o| o.within.as_deref()).filter(|o| o.within.is_some());
                chain.extend(up.filter_map(|o| Some(find(o, None)?.thing)));
                chain.reverse();
            }
            let i = if let Some((of, deep)) = open.split_first() {
                if i.thing != *of || chain.len() <= deep.len() || !chain.starts_with(deep) {
                    continue;
                }
                let rest = chain.split_off(deep.len() + 1);
                let own = chain.last().map(|t| Item::from(*t));
                chain = rest;
                // Steht es unmittelbar in der offenen Datei, zählt seine Zeile
                let own = if chain.is_empty() { find(o, e.row).or(own) } else { own };
                let Some(own) = own else { continue };
                own
            } else {
                i
            };
            m.of.entry(i).or_default().push(e.id);
            if i.row.is_some() {
                m.rows.entry(i.thing).or_default().push(e.id);
            }
            m.item.insert(e.id, i);
            if !chain.is_empty() {
                m.part.insert(e.id, chain);
            }
        }
        m
    }
    /// Alle Dinge der Welt zu einer Auswahl. Ein ganzes `[[place]]` meint alle seine Zeilen
    pub fn ids(&self, i: Item) -> Vec<u32> {
        let whole = || self.rows.get(&i.thing).filter(|_| i.row.is_none());
        self.of.get(&i).or_else(whole).cloned().unwrap_or_default()
    }
}
