//! Die Textdateien eines Spiels bearbeiten, ohne Kommentare, Reihenfolge und Schreibweise anzutasten. Editor und
//! `skald scene` arbeiten beide hiermit, und beide dürfen es zugleich mit jemandem tun, der die Dateien von Hand ändert.
//!
//! # Überblick
//! Ein [`Project`] hält geöffnete Dateien. Jede besteht aus *Dingen*: ein `[[entity]]`, ein `[[place]]`, `[env]`, das
//! Material `[gold]`, der `[[shot]]` einer Zwischenszene, und die losen Schlüssel ganz oben ([`Kind::Root`]).
//! Jedes Ding hat eine [`ThingId`], die gleich bleibt, solange das Projekt offen ist: über Änderungen, Verschieben,
//! Rückgängig und Neuladen hinweg. Eine Zeile eines `[[place]]` spricht man mit [`Item::row`] an, auch ihre Nummer
//! bleibt gleich. Werte sind [`serde_json::Value`], Wege darin Texte wie `"light.power"` oder `"path.2.0"`.
//!
//! ```no_run
//! # use skald_edit::{Project, json};
//! # fn main() -> anyhow::Result<()> {
//! let mut p = Project::new("mygame");
//! p.open_scene("hoehle")?;                              // alle Dateien der Szene und ihre Prefabs
//! let orun = p.find("hoehle", "orun").unwrap();
//! p.set(orun, "pos", json!([0, 0, -8]))?;               // genau eine Zeile im Text ändert sich
//! p.transact("Move the lamps", |p| {                    // ein Schritt für Rückgängig
//!     for id in p.scene("hoehle") {
//!         if p.info(id).is_some_and(|i| i.group == "lamps") {
//!             p.set(id, "glow", json!(2))?;
//!         }
//!     }
//!     Ok(())
//! })?;
//! p.undo();
//! p.save()?;                                            // nur geänderte Dateien, jede in einem Zug
//! # Ok(()) }
//! ```
//!
//! # Mit der laufenden Welt
//! [`Project::publish`] gibt den ungespeicherten Stand an [`skald_core::assets::Assets`]. Jede Welt, die danach entsteht,
//! zeigt ihn. [`Project::resolve`] findet zu einem Ding der Welt (`Entity::origin`, `Entity::row`) das Ding im Text, auch
//! wenn seitdem weiter bearbeitet wurde.
//!
//! # Wer sonst noch schreibt
//! [`Project::refresh`] liest Dateien neu, die sich auf der Platte geändert haben, und führt beide Stände zusammen. Nur wo
//! beide denselben Schlüssel desselben Dings geändert haben, entsteht ein [`Conflict`].
pub mod actions;
pub mod effect;
mod project;
pub mod schema;
mod text;

pub use project::{
    Changes, Conflict, Foreign, Info, KeyChange, LONG, Merged, Named, ObjectValues, Objects, Project, Refresh, Saved,
    Sort, Split, Spot, Use, Uses, WorldPlace, merge_texts, write,
};
pub use serde_json::{Value, json};
pub use skald_core::scene::{Origin, ThingKind};

use serde::Serialize;

/// Nummer eines Dings, eindeutig im ganzen [`Project`]
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize)]
pub struct ThingId(pub u32);

/// Nummer einer Zeile in einem `[[place]]`, eindeutig in ihm und unabhängig von ihrer Stelle
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize)]
pub struct RowId(pub u32);

/// Was man auswählen kann: ein Ding, oder eine Zeile eines `[[place]]`
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize)]
pub struct Item {
    pub thing: ThingId,
    pub row: Option<RowId>,
}
impl Item {
    pub fn row(thing: ThingId, row: RowId) -> Self {
        Self { thing, row: Some(row) }
    }
}
impl From<ThingId> for Item {
    fn from(thing: ThingId) -> Self {
        Self { thing, row: None }
    }
}

/// Was für ein Ding das ist
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Kind {
    /// Die Schlüssel über der ersten Tabelle: `height`, `script`, `title`, … Jede Datei hat genau eins davon.
    Root,
    /// Etwas in einer Szene oder einem Prefab
    Thing(ThingKind),
    /// Jede andere Tabelle, siehe [`Info::key`]: `[env]`, `[camera]`, `[fire]`, ein Material, ein `[[shot]]`
    Table,
}
