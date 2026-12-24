//! Für Testspieler: Käme diese Figur zu Fuß von hier nach dort? Gerechnet mit genau den Regeln, nach denen sie auch geht.
use super::step::Mover;
use crate::world::{Stance, World};
use glam::Vec3;

/// In so kurzen Stücken wird nach Löchern im Boden gesehen, Meter
const PIECE: f32 = 0.25;
/// Tiefer als so viele Meter wird nach einem Loch nicht gesucht
const DEEP: f32 = 200.0;

impl World {
    /// Ein Stück geradeaus, höchstens ein paar Meter. Gibt zurück, wo die Füße landen, auch wenn sie dabei hinunterfallen,
    /// `None`: dort ist etwas im Weg.
    pub fn stride(&self, id: u32, from: Vec3, to: Vec3) -> Option<Vec3> {
        let e = self.get(id)?;
        let (c, s) = (e.char.as_ref()?, e.scale.x);
        let way = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
        let (wide, tall) = (way.length() + c.desc.radius * s + 1.0, c.desc.height * s);
        let mut foot = self.phys.footing(self.height.as_deref(), id);
        if c.solid || !c.sinks {
            let (lo, hi) = (Vec3::new(wide, DEEP, wide), Vec3::new(wide, tall + wide, wide));
            foot = foot.within(from - lo, from + hi);
        }
        let mut m = Mover::new(&self.phys, foot, c.build(id, s), c, s);
        m.walk_only(c, s);
        let mut st = Stance { rope: from, last: from, ..Default::default() };
        let mut p = from;
        let n = (way.length() / PIECE).ceil().max(1.0);
        for _ in 0..n as usize {
            p = m.go(&mut st, true, p, way / n);
            let g = m.foot.top(p.x, p.z, p.y + 0.05, DEEP);
            if g.y < p.y - m.snap {
                // Ein Loch: dort liegt er jetzt, weiter geht es erst von unten
                return Some(Vec3::new(p.x, g.y, p.z));
            }
        }
        let off = Vec3::new(to.x - p.x, 0.0, to.z - p.z).length();
        (off < (way.length() * 0.4).max(0.12)).then_some(p)
    }
}
