//! Aus Teilen werden Modelle: gerade oder gebogen, mit Stutzen zu den Nachbarn, Leitungen von Mast zu Mast.
use super::*;
use glam::{Mat4, Quat, Vec2};
use skald_sim::{
    Factory,
    desc::PartIs,
    factory::{LEFT, RIGHT, ahead, wide},
    table::{HEADING, X, Z},
};

/// Ein Modell, das steht
pub(super) struct Bit {
    pub model: u16,
    pub table: u8,
    pub row: u32,
    pub at: Mat4,
    /// Wirft es Schatten?
    pub shade: bool,
}
/// Dasselbe, bevor feststeht, wer es zeichnet
struct Piece {
    model: u16,
    row: u32,
    pos: Vec3,
    yaw: f32,
    /// Größer als ein Feld: Das sieht man von weiter weg
    large: bool,
}
impl Plant {
    /// Wer ist nah, wer fern?
    pub(super) fn sort_out(&mut self, l: &Living, w: &World, gait: Option<usize>) {
        let Some(f) = &l.sim.factory else { return };
        let tables = &l.sim.stage.tables;
        (self.near, self.far, self.closest) = (vec![], vec![], vec![]);
        let mut best: Vec<(f32, Vec3, f32)> = vec![(f32::MAX, Vec3::ZERO, 0.0); self.models.len()];
        for table in [BELTS, ARMS, MACHINES, LINKS] {
            let t = &tables[table];
            let all = gather(t.rows(), GRAIN, |rows, out: &mut Vec<Piece>| {
                rows.filter(|r| t.is_live(*r)).for_each(|r| self.pieces(l, w, f, (table, r), out));
            });
            for p in all {
                let d = w.eye_near(p.pos).distance(p.pos);
                let b = &mut best[p.model as usize];
                if d < b.0 {
                    *b = (d, p.pos, p.yaw);
                }
                let r = p.row as usize;
                let edge = STEP + if p.large { SHADE } else { NEAR };
                match gait.filter(|_| d > edge && !l.is_marked(code(table, t.id(r)))) {
                    Some(g) if self.far.len() < skald_render::MOST_WALKERS => {
                        let at = (p.pos, p.yaw);
                        let walker = Walker::new(at, at, 1.0, g + p.model as usize, (0.0, 0.0));
                        self.far.push(walker.looks(Living::shade(luck(r)), l.part_tone(table, r)));
                    }
                    _ => self.near.push(Bit {
                        model: p.model,
                        table: table as u8,
                        row: p.row,
                        at: Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw.to_radians()), p.pos),
                        shade: d < SHADE + STEP,
                    }),
                }
            }
        }
        let close = |table: usize, far: f32| -> Vec<bool> {
            let t = &tables[table];
            let one = |r: usize| {
                let p = Vec3::new(t.f(X)[r], w.ground(t.f(X)[r], t.f(Z)[r]), t.f(Z)[r]);
                t.is_live(r) && w.eye_near(p).distance_squared(p) < (far + STEP).powi(2)
            };
            gather(t.rows(), GRAIN, |rows, out| out.extend(rows.map(one)))
        };
        self.belts = close(BELTS, if gait.is_some() { ITEMS } else { ITEMS_ALONE });
        self.arms = close(ARMS, if gait.is_some() { NEAR } else { f32::MAX.sqrt() * 0.5 });
        self.wires(l, w, f);
        // Waren und Arme sind dort, wo die Bänder sind
        let belt = closest_belt(l, w, f);
        for (k, b) in best.iter().enumerate() {
            let near = (b.0 < f32::MAX).then_some((b.1, b.2)).or(belt.map(|p| (p, 0.0)));
            self.closest.extend(near.map(|(p, yaw)| (k as u16, p, yaw)));
        }
    }
    fn pieces(&self, l: &Living, w: &World, f: &Factory, (table, r): (usize, usize), out: &mut Vec<Piece>) {
        let t = &l.sim.stage.tables[table];
        let kind = t.u(KIND)[r] as usize;
        let p = &f.list.parts[kind];
        let [model, curve, arm, _] = self.parts[kind];
        let (x, z, yaw) = (t.f(X)[r], t.f(Z)[r], t.f(HEADING)[r]);
        let pos = Vec3::new(x, w.ground(x, z), z);
        let large = p.size[0].max(p.size[1]) > 1;
        let mut put = |m: Option<u16>, pos: Vec3, yaw: f32| {
            out.extend(m.map(|model| Piece { model, row: r as u32, pos, yaw, large }));
        };
        match p.is {
            PartIs::Belt | PartIs::Rail => {
                let from = if table == BELTS { t.u(FROM)[r] } else { t.u(JOINS)[r] };
                match Factory::bend(from) {
                    LEFT if curve.is_some() => put(curve, pos, yaw),
                    // Dieselbe Biegung, nur anders herum durchfahren
                    RIGHT if curve.is_some() => put(curve, pos, yaw - 90.0),
                    _ => put(model, pos, yaw),
                }
            }
            // Der Ausgang ist ein Eingang von der anderen Seite
            PartIs::Tunnel => put(model, pos, if t.u(PAIR)[r] & 1 == 1 { yaw + 180.0 } else { yaw }),
            PartIs::Pipe => {
                put(model, pos, yaw);
                let [a, b] = wide(p.size, t.u(TURN)[r]);
                for d in (0..4).filter(|d| t.u(JOINS)[r] >> d & 1 == 1) {
                    let side = if d & 1 == 0 { b } else { a };
                    let o = ahead(d) * (side as f32 - 1.0) * 0.5 * f.grid.g.cell;
                    put(arm, pos + Vec3::new(o.x, 0.0, o.y), d as f32 * 90.0);
                }
            }
            _ => put(model, pos, yaw),
        }
    }
    /// Leitungen: ein Modell von einem Meter nach vorn, so lang gezogen, wie es sein muss. Nur in der Nähe zu sehen
    fn wires(&mut self, l: &Living, w: &World, f: &Factory) {
        let t = &l.sim.stage.tables[LINKS];
        let top = |r: usize| top(l, w, f, LINKS, r);
        for (a, b) in f.wires() {
            let (r, o) = (*a as usize, *b as usize);
            let (true, true, Some(model)) = (t.is_live(r), t.is_live(o), self.parts[t.u(KIND)[r] as usize][3]) else {
                continue;
            };
            let (a, b) = (top(r), top(o));
            let (d, mid) = (b - a, (a + b) * 0.5);
            if w.eye_near(mid).distance(mid) > SHADE + STEP {
                continue;
            }
            let yaw = super::super::draw::turn(Vec2::new(d.x, d.z)).to_radians();
            let up = d.y.atan2(Vec2::new(d.x, d.z).length());
            let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(up);
            let at = Mat4::from_scale_rotation_translation(Vec3::new(1.0, 1.0, d.length()), turn, a);
            self.near.push(Bit { model, table: LINKS as u8, row: r as u32, at, shade: false });
        }
    }
}
/// Ort eines Teils in der Höhe, in der Waren liegen oder Leitungen hängen
fn top(l: &Living, w: &World, f: &Factory, table: usize, r: usize) -> Vec3 {
    let t = &l.sim.stage.tables[table];
    let (x, z) = (t.f(X)[r], t.f(Z)[r]);
    Vec3::new(x, w.ground(x, z) + f.list.parts[t.u(KIND)[r] as usize].desc.height, z)
}
fn closest_belt(l: &Living, w: &World, f: &Factory) -> Option<Vec3> {
    let far = |p: &Vec3| w.eye_near(*p).distance_squared(*p);
    let all = l.sim.stage.tables[BELTS].each().map(|r| top(l, w, f, BELTS, r));
    all.min_by(|a, b| far(a).total_cmp(&far(b)))
}
