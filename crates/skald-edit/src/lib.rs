pub mod actions;
pub mod arrange;
pub mod begin;
pub mod effect;
pub mod git;
mod project;
pub mod schema;
mod text;

pub use project::{
    Before, Changes, Conflict, Foreign, Guess, Info, KeyChange, LONG, Left, Merged, Named, ObjectValues, Objects, Over,
    Place, Plan, PlayChange, PlayWhat, Played, Project, Refresh, SHELVES, Saved, Seen, Set, Shelf, Sort, Split, Spot,
    Spread, Standing, Turned, Use, Uses, View, What, WorldPlace, clash, left_alone, merge_texts, scene_texts,
    shape_values, write,
};
pub use serde_json::{Value, json};
pub use skald_core::scene::{Origin, ThingKind};
pub use text::without_heading;

use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize)]
pub struct ThingId(pub u32);

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize)]
pub struct RowId(pub u32);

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

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Kind {
    Root,
    Thing(ThingKind),
    Table,
}
