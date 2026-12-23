//! Eine Stadt auf dem Land: Wo Straßen, Höfe und Häuser liegen, macht der Bewuchs Platz und kommt wieder, wenn sie gehen.
use super::Plants;
use crate::Plan;

impl Plants {
    /// Nur die Stücke um etwas Neues werden neu hingestellt
    pub(super) fn give_way(&mut self, plan: Option<&Plan>) {
        let now = plan.map_or((0, 0), |p| (p.id, p.version));
        if now == self.open {
            return;
        }
        match plan.filter(|p| p.id == self.open.0).and_then(|p| p.opened(self.open.1)) {
            Some(all) => {
                let near = |c: &&mut super::Cell| all.iter().any(|a| c.meets(a.0, a.1));
                self.have.values_mut().filter(near).for_each(|c| c.renew());
            }
            None => self.mark += 1,
        }
        self.open = now;
    }
}
