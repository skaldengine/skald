//! Wie Figuren sich zurechtfinden: das Netz ihrer Wege (`nav`), Gehen und Ausweichen (`walk`), Sehen und Hören
//! (`sense`), gute Plätze (`seek`). Was sie wollen, entscheidet Luau, siehe `lua/ai`.
mod air;
mod bake;
mod cover;
mod door;
mod far;
mod flaws;
mod keep;
mod nav;
mod places;
mod roam;
mod seek;
mod sense;
mod show;
mod tend;
mod walk;

pub use cover::{Cover, Guard, Hide};
pub use door::Door;
pub(crate) use keep::Mark;
pub use nav::{Nav, Net};
pub use places::{Doubt, Place};
pub use seek::{Found, Seek, Test};
pub use sense::{Heard, Noise, Profile, SenseDesc, Senses, Track, sight_clear};
pub use show::Show;
pub use walk::{Goal, Mover, Order, Phase, Walk};

use crate::world::World;

/// Alles, was Figuren wissen und vorhaben. Leer kostet es nichts.
#[derive(Default)]
pub struct Ai {
    pub nav: Option<Box<Nav>>,
    pub walk: Walk,
    pub senses: Senses,
    pub show: Show,
    /// Bilder seit Beginn der Szene. Danach richtet sich, wer wann an der Reihe ist
    pub frame: u32,
}
impl World {
    /// Vor dem Laufen: Wege, Ausweichen, Türen. Setzt die gewünschte Geschwindigkeit der Figuren.
    pub(crate) fn walk_ai(&mut self) {
        let mut ai = std::mem::take(&mut self.ai);
        ai.frame += 1;
        if let Some(nav) = &mut ai.nav {
            nav.doors(self, ai.frame);
            ai.walk.step(nav, self, ai.frame);
        }
        self.ai = ai;
    }
    /// Nach dem Laufen: sehen, hören, das Netz nachziehen
    pub(crate) fn sense_ai(&mut self) {
        let mut ai = std::mem::take(&mut self.ai);
        ai.senses.step(ai.nav.as_deref_mut(), self, ai.frame);
        if let Some(nav) = &mut ai.nav {
            nav.tend(self, false);
        }
        self.ai = ai;
    }
    /// Alles sofort fertig bauen, etwa weil die Kamera gesprungen ist
    pub(crate) fn settle_nav(&mut self) {
        let mut ai = std::mem::take(&mut self.ai);
        if let Some(nav) = &mut ai.nav {
            nav.tend(self, true);
        }
        self.ai = ai;
    }
}
