//! Eine Datei mit Dingen lesen: die Szene selbst, einen Teil aus ihrem Ordner oder ein Prefab. Jedes Ding merkt sich,
//! aus welcher Zeile es stammt, und Fehler nennen Datei und Zeile.
use super::{EntityDesc, Origin, PlaceDesc, SceneDesc, ThingKind, prefab::Prefabs};
use anyhow::{Result, anyhow, bail, ensure};
use serde::de::DeserializeOwned;
use std::{collections::BTreeMap, sync::Arc};
use toml::{
    Spanned,
    de::{DeTable, DeValue, ValueDeserializer},
};

/// Schlüssel, die nur der Ordnung dienen. Die Welt kennt sie nicht.
const GROUP: &str = "group";

/// Änderungen an Dingen eines Prefabs, nach Namen
#[derive(Default)]
pub(super) struct Changes<'t> {
    pub set: BTreeMap<String, DeTable<'t>>,
    pub without: Vec<String>,
}
impl Changes<'_> {
    pub fn is_empty(&self) -> bool {
        self.set.is_empty() && self.without.is_empty()
    }
}

/// Text einer Datei, mit Namen für Meldungen
pub(super) struct File<'t> {
    pub name: Arc<str>,
    text: &'t str,
    /// Anfang jeder Zeile
    starts: Vec<usize>,
}
impl<'t> File<'t> {
    pub fn new(name: &str, text: &'t str) -> Self {
        let ends = text.bytes().enumerate().filter(|b| b.1 == b'\n').map(|b| b.0 + 1);
        Self { name: name.into(), text, starts: std::iter::once(0).chain(ends).collect() }
    }
    pub fn line(&self, at: usize) -> u32 {
        self.starts.partition_point(|s| *s <= at) as u32
    }
    pub fn first_row(&self, start: usize) -> u32 {
        let raw = self.text.get(start..).unwrap_or_default();
        let skip = ["\"\"\"\n", "\"\"\"\r\n", "'''\n", "'''\r\n"].iter().any(|q| raw.starts_with(q));
        self.line(start) + skip as u32
    }
    pub fn error(&self, mut e: toml::de::Error) -> anyhow::Error {
        e.set_input(Some(self.text));
        anyhow!("{e}").context(format!("error in {}", self.name))
    }
    pub fn table(&self) -> Result<DeTable<'t>> {
        DeTable::parse(self.text).map(|t| t.into_inner()).map_err(|e| self.error(e))
    }
    /// Rest der Datei, nachdem alle Dinge herausgenommen sind
    pub fn rest<T: DeserializeOwned>(&self, t: DeTable<'t>) -> Result<T> {
        self.typed(Spanned::new(0..0, DeValue::Table(t)))
    }
    fn typed<T: DeserializeOwned>(&self, v: Spanned<DeValue<'_>>) -> Result<T> {
        T::deserialize(ValueDeserializer::from(v)).map_err(|e| self.error(e))
    }
}

/// Ein Ding, wie es in der Datei steht
struct Item<'t> {
    at: std::ops::Range<usize>,
    table: DeTable<'t>,
    /// Nur zum Finden, für Arten ohne eigenen Namen
    name: String,
    origin: Origin,
    /// Hat ein `[[prefab]]` etwas daran geändert? Dann passt die Stelle eines Fehlers nicht zur Datei
    changed: bool,
}
impl<'t> Item<'t> {
    fn text(&mut self, key: &str) -> Result<Option<String>> {
        let Some(v) = self.table.remove(key) else { return Ok(None) };
        let s = v.get_ref().as_str().map(String::from);
        s.map(Some).ok_or_else(|| anyhow!("{}: {key} has to be a text", self.origin))
    }
    /// Der Text von `rows` und die Zeile der Datei, in der er beginnt
    fn rows(&mut self, f: &File) -> Result<Option<(String, u32)>> {
        let start = self.table.get("rows").map_or(0, |r| r.span().start);
        Ok(self.text("rows")?.map(|t| (t, f.first_row(start))))
    }
    fn typed<T: DeserializeOwned>(self, f: &File) -> Result<T> {
        let v = Spanned::new(self.at, DeValue::Table(self.table));
        if !self.changed {
            return f.typed(v);
        }
        T::deserialize(ValueDeserializer::from(v)).map_err(|e| {
            anyhow!(
                "{} [[{}]] '{}', with the changes of the prefab's instance: {}",
                self.origin,
                self.origin.kind.key(),
                self.name,
                e.message()
            )
        })
    }
}

/// Alle Dinge aus `t` nehmen und an `out` anhängen. Was übrig bleibt, gehört nicht zu ihnen.
pub(super) fn things<'t>(
    f: &File<'t>,
    t: &mut DeTable<'t>,
    out: &mut SceneDesc,
    mut change: Changes<'t>,
    pre: &mut Prefabs,
) -> Result<()> {
    let mut names = vec![];
    for kind in ThingKind::ALL {
        let Some(list) = t.remove(kind.key()) else { continue };
        let at = list.span();
        let DeValue::Array(list) = list.into_inner() else {
            bail!(
                "{}:{}: write [[{k}]] with two brackets, there can be several",
                f.name,
                f.line(at.start),
                k = kind.key()
            );
        };
        for (nr, v) in list.into_iter().enumerate() {
            let at = v.span();
            let line = f.line(at.start);
            let DeValue::Table(table) = v.into_inner() else {
                bail!("{}:{line}: every {} has to be a table", f.name, kind.key());
            };
            let origin = Origin { file: f.name.clone(), kind, nr: nr as u32, line, within: None };
            let mut i = Item { at, table, name: String::new(), origin, changed: false };
            i.text(GROUP)?;
            i.name = i.table.get("name").and_then(|n| n.get_ref().as_str()).unwrap_or_default().into();
            if !i.name.is_empty() {
                if change.without.contains(&i.name) {
                    names.push(i.name);
                    continue;
                }
                if let Some(c) = change.set.remove(&i.name) {
                    merge(&mut i.table, c);
                    i.changed = true;
                }
                names.push(i.name.clone());
            }
            take(f, i, out, pre)?;
        }
    }
    let missing = change.set.keys().chain(&change.without).find(|n| !names.contains(n));
    match missing {
        Some(n) => bail!("'{n}' does not exist in {}. Named there: {names:?}", f.name),
        None => Ok(()),
    }
}
/// Ein Ding verstehen
fn take(f: &File, mut i: Item, out: &mut SceneDesc, pre: &mut Prefabs) -> Result<()> {
    match i.origin.kind {
        ThingKind::Object => bail!("{}: [[object]] cannot stand beside the old form", i.origin),
        ThingKind::Entity => {
            let origin = i.origin.clone();
            out.entity.push(EntityDesc { origin: Some(Arc::new(origin)), ..i.typed(f)? });
        }
        ThingKind::Place => {
            let columns = i.text("columns")?;
            let (rows, first) = i.rows(f)?.unwrap_or_default();
            i.table.remove("name");
            let origin = i.origin.clone();
            let (name, at) = (f.name.clone(), i.origin.line);
            let base = EntityDesc { origin: Some(Arc::new(origin)), ..i.typed(f)? };
            out.place.push(
                PlaceDesc::new(base, columns.as_deref(), &rows, first)
                    .map_err(|e| anyhow!("{name}:{at}: [[place]] {e}"))?,
            );
        }
        ThingKind::Prefab => {
            let (at, set) = (i.origin.clone(), i.table.remove("set"));
            let without = i.table.remove("without");
            let c = changes(&at, set, without)?;
            let (columns, rows) = (i.text("columns")?, i.rows(f)?);
            match rows {
                None => ensure!(columns.is_none(), "{at}: columns only make sense together with rows"),
                Some(_) => ensure!(!i.table.contains_key("pos"), "{at}: either pos or rows, not both"),
            }
            match rows {
                None => pre.put(i.typed(f)?, at, c, out)?,
                Some((rows, first)) => pre.put_rows(i.typed(f)?, at, c, (columns.as_deref(), &rows, first), out)?,
            }
        }
        ThingKind::Water => out.water.push(i.typed(f)?),
        ThingKind::Joint => out.joint.push(i.typed(f)?),
        ThingKind::Rope => {
            let origin = Some(Arc::new(i.origin.clone()));
            out.rope.push(crate::ChainDesc { origin, ..i.typed(f)? });
        }
        ThingKind::Cloth => {
            let origin = Some(Arc::new(i.origin.clone()));
            out.cloth.push(crate::ClothDesc { origin, ..i.typed(f)? });
        }
        ThingKind::Volume => out.volume.push(i.typed(f)?),
        ThingKind::Vehicle => {
            let origin = Some(Arc::new(i.origin.clone()));
            out.vehicle.push(crate::VehicleDesc { origin, ..i.typed(f)? });
        }
        ThingKind::Zone => {
            i.table.remove("name");
            out.zone.push(i.typed(f)?);
        }
        kind => {
            i.table.remove("name");
            match kind {
                ThingKind::Scatter => out.scatter.push(i.typed(f)?),
                ThingKind::Light => out.light.push(i.typed(f)?),
                ThingKind::Decal => out.decal.push(i.typed(f)?),
                ThingKind::Indoor => out.indoor.push(i.typed(f)?),
                _ => out.mist.push(i.typed(f)?),
            }
        }
    }
    Ok(())
}
/// `set.lamp.light.power = 3` und `without = ["chimney"]`
fn changes<'t>(
    at: &Origin,
    set: Option<Spanned<DeValue<'t>>>,
    without: Option<Spanned<DeValue<'t>>>,
) -> Result<Changes<'t>> {
    let mut c = Changes::default();
    match set.map(|s| s.into_inner()) {
        Some(DeValue::Table(t)) => {
            for (n, v) in t {
                let n = n.into_inner().into_owned();
                let DeValue::Table(v) = v.into_inner() else {
                    bail!("{at}: set.{n} needs a key: set.{n}.pos = [0, 1, 0]");
                };
                c.set.insert(n, v);
            }
        }
        Some(_) => bail!("{at}: set needs the name of a thing and a key: set.lamp.glow = 2"),
        None => {}
    }
    if let Some(w) = without {
        let list = w.get_ref().as_array().map(|a| a.iter().map(|v| v.get_ref().as_str().map(String::from)).collect());
        c.without = list.flatten().ok_or_else(|| anyhow!("{at}: without has to be a list of names"))?;
    }
    ensure!(!c.set.contains_key(""), "{at}: set needs the name of a thing");
    Ok(c)
}
/// Werte darüberlegen, Tabellen Schlüssel für Schlüssel
fn merge<'t>(to: &mut DeTable<'t>, from: DeTable<'t>) {
    for (k, v) in from {
        let same = to.get_mut(k.get_ref().as_ref());
        match (same.map(|s| s.get_mut()), v) {
            (Some(DeValue::Table(a)), v) if v.get_ref().is_table() => {
                let DeValue::Table(b) = v.into_inner() else { unreachable!() };
                merge(a, b);
            }
            (_, v) => drop(to.insert(k, v)),
        }
    }
}
