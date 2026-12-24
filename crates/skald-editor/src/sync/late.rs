//! Was erst geschieht, wenn niemand mehr zieht: Es dauert zu lange für jedes Bild.
use crate::editor::{Ask, Editor, Live};

impl Editor {
    /// Vor allem anderen in [`Self::sync`]
    pub(super) fn after_drag(&mut self, live: &Live) {
        if self.docs.p.is_open() {
            return;
        }
        // Eine Figur kann überall in der Szene stehen
        if std::mem::take(&mut self.sync.cast) {
            self.ask(Ask::Rebuild);
        }
        if self.sync.road && !self.play.on() {
            self.sync.road = false;
            // Leer: Es gibt keine, oder sie liegt auf der Straße eines Landes und hat kein eigenes Modell
            let road = live.game.world.borrow().scene.road.clone();
            if !road.is_empty() {
                self.ask(Ask::Cook(road));
            }
        }
    }
}
