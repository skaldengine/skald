//! Was rund um ein Ohr gemessen ist. Auf einem geteilten Bildschirm hat jeder Spieler seinen eigenen Raum, aber alle
//! teilen sich die Lautsprecher und damit einen Hall.
use super::{Acoustics, Room, echo::Walls, trace::Chain};
use glam::Vec3;

pub struct Near {
    pub(super) chains: Vec<Chain>,
    pub(super) next: usize,
    pub room: Room,
    pub(super) echo: Walls,
    pub(super) ear: Vec3,
}
impl Default for Near {
    fn default() -> Self {
        Self { chains: vec![], next: 0, room: Room::default(), echo: Walls::default(), ear: Vec3::INFINITY }
    }
}
impl Acoustics {
    /// Um das Ohr dieses Spielers, ab 0. Wer noch nicht gemessen ist, hört wie der erste
    pub fn near(&self, who: usize) -> &Near {
        who.checked_sub(1).and_then(|k| self.more.get(k)).unwrap_or(&self.here)
    }
    /// Der gemeinsame Hall ist so stark wie der stärkste. So viel davon bekommt, was dieser Spieler hört
    pub fn share(&self, who: usize) -> f32 {
        if self.more.is_empty() {
            return 1.0;
        }
        let most = self.more.iter().fold(self.here.room.level, |a, n| a.max(n.room.level));
        self.near(who).room.level / most.max(1e-4)
    }
    /// Wer am freiesten steht: Was überall draußen klingt, hört er am besten
    pub fn freest(&self) -> usize {
        let open = |k: usize| self.near(k).room.open;
        (1..=self.more.len()).fold(0, |a, k| if open(k) > open(a) { k } else { a })
    }
}
