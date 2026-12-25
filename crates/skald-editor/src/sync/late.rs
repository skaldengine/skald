use crate::editor::{Ask, Editor, Live};

impl Editor {
    pub(super) fn after_drag(&mut self, live: &Live) {
        if self.docs.p.is_open() {
            return;
        }
        if std::mem::take(&mut self.sync.cast) {
            self.ask(Ask::Rebuild);
        }
        if self.sync.road && !self.play.on() {
            self.sync.road = false;
            let road = live.game.world.borrow().scene.road.clone();
            if !road.is_empty() {
                self.ask(Ask::Cook(road));
            }
        }
    }
}
