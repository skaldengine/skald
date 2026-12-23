//! Wege für Massen: Ein Feld sagt in jeder Zelle, in welche Richtung es zum Ziel geht. Ob einer oder hunderttausend
//! ihm folgen, kostet beim Bau dasselbe.
mod field;
mod walk;

pub use field::{Field, open};
pub use walk::{Mover, age, walk};

use crate::{ground::Ground, table::Column, table::Type};
use glam::Vec2;
use serde::Deserialize;
use std::sync::Arc;

/// Spalten von allem, was sich bewegt
pub const GO: [&str; 2] = ["go_x", "go_z"];

/// `[goal.<name>]`
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GoalDesc {
    pub r#where: Option<crate::rule::Formula>,
    pub pos: Option<[f32; 3]>,
    /// Sekunden bis zum nächsten Nachsehen, 0 = nur einmal
    pub every: f32,
}
/// Ein Feld, das vielleicht gerade neu entsteht
#[derive(Clone, Debug, Default)]
pub struct Flow {
    pub field: Arc<Field>,
}
impl Flow {
    /// Richtung an dieser Stelle, 0 am Ziel und wo kein Weg hinführt
    #[inline]
    pub fn at(&self, p: Vec2) -> Vec2 {
        self.field.dir(p)
    }
}
/// Zusätzliche Spalten einer Art mit `speed`, in dieser Reihenfolge ab [`crate::table::OWN`]
pub fn columns() -> [Column; 6] {
    let n = |n: &str| Column::new(n, Type::Number).fixed();
    [n(GO[0]), n(GO[1]), n("was_x"), n("was_z"), n("pace"), Column::new("order", Type::Whole).fixed()]
}
pub const GO_X: usize = crate::table::OWN;
pub const GO_Z: usize = GO_X + 1;
/// Ort im Schritt davor
pub const WAS_X: usize = GO_X + 2;
pub const WAS_Z: usize = GO_X + 3;
/// Gelaufene Meter, für die Füße
pub const PACE: usize = GO_X + 4;
/// Nummer des Befehls + 1, 0 = keiner
pub const ORDER: usize = GO_X + 5;

/// Ein Befehl: alle diese gehen dorthin
#[derive(Clone, Debug)]
pub struct Order {
    pub to: Vec2,
    pub field: Arc<Field>,
    /// So viele folgen ihm noch. Danach richtet sich, wie weit sie um das Ziel herum stehen
    pub many: u32,
}
/// Der Grund darf sich geändert haben, seit das Feld entstand
pub fn fits(f: &Field, g: &Ground) -> bool {
    f.ground == Some(*g)
}
