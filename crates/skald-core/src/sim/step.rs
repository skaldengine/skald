//! Ein Bild der Simulation: rechnen, Häuser und Wege der Welt nachziehen, melden, was geschah.
use super::{Living, code};
use crate::world::{Event, World};
use glam::{Vec2, Vec3};
use skald_sim::Happening;

impl World {
    /// Ein Bild Spielzeit
    pub(crate) fn step_sim(&mut self) {
        let Some(mut l) = self.sim.take() else { return };
        let wind = self.wind();
        l.sim.blow(Vec2::new(wind.x, wind.z) * 0.25);
        let before = l.sim.clock.tick as f32 + l.sim.clock.part();
        let follows = l.follows(self);
        l.share.advance(&mut l.sim, follows, self.dt);
        if l.share.broke() {
            l.anew(self);
        }
        l.moved = (l.sim.clock.tick as f32 + l.sim.clock.part() - before).max(0.0);
        l.bridges.fit(&l.sim, self);
        l.settle(self);
        let new = l.paint.as_mut().map_or(vec![], |p| p.fit(&l.sim));
        self.clear_plants(&mut l, &new);
        l.recolor(self.time as f32);
        l.smoke(self);
        l.part_crowd(self);
        let all: Vec<Happening> = l.sim.events.drain(..).collect();
        l.share.note(&all);
        for e in all {
            self.events.push(Event::Sim {
                kind: l.sim.stage.tables[e.table].name.clone(),
                id: code(e.table, e.id),
                pos: Vec3::new(e.x, self.ground(e.x, e.z), e.z),
                name: e.name,
                count: e.count as u32,
            });
        }
        self.events.extend(l.share.refused());
        self.sim = Some(l);
    }
}
impl Living {
    /// Eine andere Simulation als eben: Alles, was an der alten hing, gilt nicht mehr
    pub(super) fn anew(&mut self, w: &mut World) {
        self.bridges = Default::default();
        self.far = Default::default();
        self.plant = super::factory::Plant::new(&self.sim);
        self.paint = super::paint::Paint::new(&self.sim);
        self.cleared = Default::default();
        self.bridges.fit(&self.sim, w);
        self.solid.clear(w);
        self.settle(w);
    }
}
