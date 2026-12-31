use super::instances::GRAIN;
use crate::{Camera, Instance, Still, res::Resources};

const PLAIN: u8 = 128;

#[derive(Default)]
pub(crate) struct Steady {
    at: Option<(u32, u64, u128)>,
    still: Still,
    pub notes: Vec<u8>,
}
pub struct Before {
    same: bool,
    old: Still,
}
impl Steady {
    pub fn turn(&mut self, res: &Resources, c: &Camera, (still, strange): (&Still, u128), things: usize) -> Before {
        let clear = c.see_through <= 0.0 && c.see_plants <= 0.0;
        let at = clear.then(|| (res.looks(), res.moves(), strange));
        let same = at.is_some() && self.at == at;
        self.at = at;
        self.notes.resize(things.div_ceil(GRAIN), 0);
        Before { same, old: std::mem::replace(&mut self.still, still.clone()) }
    }
}
impl Before {
    pub fn stays(&self, new: &Still, c: usize, rows: usize, note: u8) -> bool {
        self.same && note & PLAIN != 0 && (c * GRAIN..c * GRAIN + rows).all(|k| new.is_same(&self.old, k))
    }
}
pub fn plain(all: &[Instance]) -> u8 {
    let bare = |i: &Instance| i.paint.is_none() && i.shade.is_none() && i.decals.is_none() && i.skinned.is_none();
    if all.iter().all(bare) { PLAIN } else { 0 }
}
