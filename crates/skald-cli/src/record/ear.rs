use skald_core::script::{Game, Hot, Search, listen, searched};
use skald_profile::{Frame, Garbage, Group, Line, shares};

#[derive(Default)]
pub struct Ear {
    hot: Vec<Hot>,
    found: Vec<Search>,
    used: usize,
    changes: Option<u32>,
}
impl Ear {
    pub fn note(&mut self, g: &Game, f: &mut Frame) {
        let s = &g.script;
        s.watch.listen(true);
        listen(true);
        let scripts = shares(&f.sections)[Group::Scripts as usize].1;
        s.watch.heard(&mut self.hot);
        let line = |h: Hot| Line { at: h.at, function: h.function, ms: h.share * scripts };
        f.lines.extend(self.hot.drain(..).map(line));
        searched(&mut self.found);
        let search =
            |s: Search| skald_profile::Search { at: s.at, call: s.call, calls: s.calls, things: s.things, ms: s.ms };
        f.searches.extend(self.found.drain(..).map(search));
        let used = s.lua.used_memory();
        if self.changes == Some(g.changes) {
            let (made, freed) = (used.saturating_sub(self.used), self.used.saturating_sub(used));
            f.garbage = Garbage { made: made as u64, freed: freed as u64 };
        }
        (self.used, self.changes) = (used, Some(g.changes));
        f.memory.scripts = used as u64;
        let w = g.world.borrow();
        (f.scene, f.time) = (skald_work::name(&w.scene_name), w.time as f32);
    }
}
