use super::{Play, Reel, Speed};

pub struct Mark {
    at: f32,
    end: f32,
    run: f32,
    speed: Speed,
    hide: Vec<u32>,
}
impl Reel {
    pub fn mark(&self) -> Option<Mark> {
        self.show.as_ref().map(|p| Mark {
            at: p.at,
            end: p.end,
            run: p.run,
            speed: p.speed.clone(),
            hide: p.hide.clone(),
        })
    }
    pub fn go_back(&mut self, t: f32, m: Option<&Mark>) {
        for q in self.figs.values_mut() {
            while q.back().is_some_and(|f| f.0 > t) {
                q.pop_back();
            }
        }
        self.figs.retain(|_, q| !q.is_empty());
        self.things.retain(|_, k| {
            k.keys.undo(t);
            k.gone = k.gone.filter(|g| *g <= t);
            k.since <= t && !k.keys.is_empty()
        });
        self.ruins.undo(t);
        self.cracks.undo(t);
        self.hidden = None;
        self.sheets.undo(t);
        while self.notes.back().is_some_and(|n| n.t > t) {
            self.notes.pop_back();
        }
        self.last = self.last.min(t);
        let Some(m) = m else {
            self.show = None;
            return;
        };
        let p = self.show.get_or_insert_with(|| Play::new(m.at, 0.0, m.speed.clone(), m.hide.clone()));
        (p.at, p.end, p.run) = (m.at, m.end, m.run);
        (p.speed, p.hide) = (m.speed.clone(), m.hide.clone());
    }
}
