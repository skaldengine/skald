//! Was sich in einer Fabrik bewegt: Waren auf Bändern, Arme, Wagen. Nahes ist in jedem Bild ein Ding, fernes rechnet
//! die Karte zwischen zwei Schritten der Simulation selbst.
use super::*;
use crate::sim::draw::{tilt, turn};
use glam::{Mat4, Quat, Vec2};
use skald_sim::{
    Factory,
    factory::{Spot, ahead, yaw_of},
    table::{X, Z},
};

type Ids<'a> = &'a [Option<u32>];

fn stand(pos: Vec3, yaw: f32) -> Mat4 {
    Mat4::from_rotation_translation(Quat::from_rotation_y(yaw.to_radians()), pos)
}
/// In Ruhe vor einem Rand kleiner werden, statt auf einmal weg zu sein
fn left(d: f32) -> f32 {
    ((1.0 - d / GONE) * 8.0).clamp(0.0, 1.0)
}
impl Living {
    pub(super) fn moving(&self, w: &World, f: &Factory, ids: Ids, part: f32, out: &mut Vec<Instance>) {
        let rows = |v: &[bool]| v.iter().enumerate().filter(|b| *b.1).map(|b| b.0).collect::<Vec<usize>>();
        let belts = rows(&self.plant.belts);
        out.append(&mut gather(belts.len(), GRAIN / 8, |some, out| {
            some.for_each(|k| self.goods_on(w, f, ids, (belts[k], part), out));
        }));
        let arms = rows(&self.plant.arms);
        out.append(&mut gather(arms.len(), GRAIN / 4, |some, out| {
            some.for_each(|k| self.arm(w, f, ids, (arms[k], part), out));
        }));
        for r in self.sim.stage.tables[WAGONS].each() {
            self.wagon(w, f, ids, (r, part), out);
        }
    }
    fn good_at(&self, w: &World, at: Vec2, dir: Vec2, height: f32) -> (Vec3, f32) {
        (Vec3::new(at.x, w.ground(at.x, at.y) + height, at.y), turn(dir))
    }
    /// Jede Ware auf diesem Band als eigenes Ding
    fn goods_on(&self, w: &World, f: &Factory, ids: Ids, (r, part): (usize, f32), out: &mut Vec<Instance>) {
        let s = &self.sim.stage;
        if !s.tables[BELTS].is_live(r) {
            return;
        }
        let height = f.part(s, BELTS, r).desc.height;
        let look = |x: &Spot| -> Option<(u32, Mat4)> {
            let mesh = ids[self.plant.goods.get(x.good).copied().flatten()? as usize]?;
            let (pos, yaw) = self.good_at(w, x.at, x.dir, height);
            Some((mesh, stand(pos, yaw)))
        };
        let mut k = out.len();
        f.items(s, r, part, |slot, x| {
            out.extend(look(&x).map(|(mesh, at)| {
                let mut i = Instance::new(mesh, at);
                i.variation = Self::shade(luck(r * 4 + slot as usize));
                i
            }));
        });
        // Beide Male liegen dieselben Waren auf denselben Plätzen
        f.items(s, r, part - self.moved, |_, x| {
            if let Some((_, at)) = look(&x)
                && let Some(i) = out.get_mut(k)
            {
                i.prev = at;
                k += 1;
            }
        });
    }
    fn arm(&self, w: &World, f: &Factory, ids: Ids, (r, part): (usize, f32), out: &mut Vec<Instance>) {
        let (s, t) = (&self.sim.stage, &self.sim.stage.tables[ARMS]);
        if !t.is_live(r) {
            return;
        }
        let kind = t.u(KIND)[r] as usize;
        let get = |m: Option<u16>| m.and_then(|m| ids[m as usize]);
        let Some(mesh) = get(self.plant.parts[kind][2]) else { return };
        let ((now, good), (was, _)) = (f.arm(s, r, part), f.arm(s, r, part - self.moved));
        let (x, z) = (t.f(X)[r], t.f(Z)[r]);
        let (pos, yaw) = (Vec3::new(x, w.ground(x, z), z), yaw_of(t.u(TURN)[r]));
        let mut i = Instance::new(mesh, stand(pos, yaw + now));
        i.prev = stand(pos, yaw + was);
        self.accent(&mut i, ARMS, r);
        out.push(i);
        let Some(mesh) = good.and_then(|g| get(self.plant.goods.get(g).copied().flatten())) else { return };
        let d = &f.list.parts[kind].desc;
        let reach = d.far() as f32 * f.grid.g.cell;
        let held = |angle: f32| {
            let m = stand(pos, yaw + angle);
            m * Mat4::from_translation(Vec3::new(0.0, d.height, -reach))
        };
        let mut i = Instance::new(mesh, held(now));
        i.prev = held(was);
        out.push(i);
    }
    fn wagon(&self, w: &World, f: &Factory, ids: Ids, (r, part): (usize, f32), out: &mut Vec<Instance>) {
        let (s, t) = (&self.sim.stage, &self.sim.stage.tables[WAGONS]);
        let kind = t.u(KIND)[r] as usize;
        let get = |m: Option<u16>| m.and_then(|m| ids[m as usize]);
        let at = |part: f32| {
            let (p, d) = f.wagon(s, r, part);
            let (pos, yaw) = self.good_at(w, p, d, 0.0);
            tilt(w, stand(pos, yaw), p, d)
        };
        let (now, was) = (at(part), at(part - self.moved));
        let far = w.eye_near(now.w_axis.truncate()).distance(now.w_axis.truncate());
        if let Some(mesh) = get(self.plant.parts[kind][0]) {
            let mut i = Instance::new(mesh, now);
            (i.prev, i.rt) = (was, far < SHADE * 2.0);
            self.accent(&mut i, WAGONS, r);
            out.push(i);
        }
        let good = (t.u(GOOD)[r] as usize).checked_sub(1).filter(|_| t.u(AMOUNT)[r] > 0 && far < GONE);
        let Some(mesh) = good.and_then(|g| get(self.plant.goods.get(g).copied().flatten())) else { return };
        // Eins vorn, eins hinten und eins in der Mitte, je nachdem, wie voll er ist
        let d = &f.list.parts[kind].desc;
        let n = (t.u(AMOUNT)[r] * 3).div_ceil(d.holds.max(1)).clamp(1, 3);
        for k in 0..n {
            let z = [0.0, -0.3, 0.3][k as usize] * f.grid.g.cell;
            let up = Mat4::from_translation(Vec3::new(0.0, d.height, z));
            let mut i = Instance::new(mesh, now * up);
            (i.prev, i.rt) = (was * up, far < SHADE);
            out.push(i);
        }
    }
    /// Ferne Waren und Arme als Zeilen für die Karte
    pub(in crate::sim) fn far_goods(&self, w: &World, gait: usize, out: &mut Vec<Walker>) {
        let (Some(f), s) = (&self.sim.factory, &self.sim.stage) else { return };
        let p = &self.plant;
        let t = &s.tables[BELTS];
        let belt = |r: usize, out: &mut Vec<Walker>| {
            if !t.is_live(r) || t.u(LOAD)[r] == 0 || p.belts.get(r) == Some(&true) {
                return;
            }
            let (x, z) = (t.f(X)[r], t.f(Z)[r]);
            let mid = Vec3::new(x, w.ground(x, z), z);
            let size = left(w.eye_near(mid).distance(mid));
            if size <= 0.0 {
                return;
            }
            let height = f.part(s, BELTS, r).desc.height;
            let mut ends = [None; 4];
            f.items(s, r, 0.0, |slot, x| ends[slot as usize] = Some(x));
            f.items(s, r, 1.0, |slot, b| {
                let look = p.goods.get(b.good).copied().flatten();
                if let (Some(a), Some(m)) = (ends[slot as usize], look) {
                    let (a, b) = (self.good_at(w, a.at, a.dir, height), self.good_at(w, b.at, b.dir, height));
                    let walker = Walker::new(a, b, size, gait + m as usize, (0.0, 0.0));
                    out.push(walker.looks(Self::shade(luck(r * 4 + slot as usize)), None));
                }
            });
        };
        let mut all = gather(t.rows(), GRAIN, |rows, out| rows.for_each(|r| belt(r, out)));
        let a = &s.tables[ARMS];
        let arm = |r: usize| {
            let m = p.parts[a.u(KIND)[r] as usize][2]?;
            if !a.is_live(r) || p.arms.get(r) == Some(&true) {
                return None;
            }
            let (x, z) = (a.f(X)[r], a.f(Z)[r]);
            let (pos, yaw) = (Vec3::new(x, w.ground(x, z), z), yaw_of(a.u(TURN)[r]));
            let end = |part: f32| (pos, yaw + f.arm(s, r, part).0);
            let walker = Walker::new(end(0.0), end(1.0), 1.0, gait + m as usize, (0.0, 0.0));
            Some(walker.looks(Self::shade(luck(r)), self.part_tone(ARMS, r)))
        };
        all.append(&mut gather(a.rows(), GRAIN, |rows, out| out.extend(rows.filter_map(arm))));
        // Was nicht mehr hineinpasst, fehlt lieber als alles andere
        all.truncate(skald_render::MOST_WALKERS.saturating_sub(out.len()));
        out.append(&mut all);
    }
    /// Was man gerade bauen will, durchsichtig
    pub(super) fn plant_ghosts(&self, w: &World, f: &Factory, ids: Ids, out: &mut Vec<Instance>) {
        for g in &self.ghosts {
            // Nach einem Neuladen kann es diese Art nicht mehr geben
            let Some(looks) = self.plant.parts.get(g.kind).filter(|_| g.kind < f.list.parts.len()) else { continue };
            let pos = Vec3::new(g.at.x, w.ground(g.at.x, g.at.y), g.at.y);
            for m in [looks[0], looks[2]].into_iter().flatten().filter_map(|m| ids[m as usize]) {
                let mut i = Instance::new(m, stand(pos, g.yaw));
                i.tint = if g.ok { [0.35, 0.9, 0.4, 0.7] } else { [1.0, 0.25, 0.15, 0.8] };
                (i.dissolve, i.rt) = (0.35, false);
                out.push(i);
            }
            // Ein Pfeil vor dem Teil zeigt, wohin es geht, siehe `tone.rs`
        }
    }
}
/// Einen Schritt nach vorn auf dem Boden
pub(super) fn before(at: Vec2, turn: u32, much: f32) -> Vec2 {
    at + ahead(turn) * much
}
