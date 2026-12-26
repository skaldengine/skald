use super::{
    cards::{Card, Spot},
    index::Index,
    sheet::Sheet,
};
use skald_edit::Item;

pub type Moves = Vec<(String, Option<String>)>;

#[derive(Default)]
pub struct Desk {
    pub index: Index,
    pub go: Option<Spot>,
    pub here: String,
    pub picked: Vec<Card>,
    pub sheet: Option<Sheet>,
    pub(super) done: Vec<(u64, Moves)>,
    pub variant_of: Option<String>,
    pub(super) making: Option<(Vec<Item>, String)>,
}
impl Desk {
    pub fn paths(&self) -> Vec<String> {
        self.picked.iter().filter_map(|c| c.path.clone()).collect()
    }
    pub fn has(&self, c: &Card) -> bool {
        self.picked.iter().any(|p| p.key() == c.key())
    }
}
