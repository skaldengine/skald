//! Menschen einer Stadt im Bild: wer unterwegs ist, und wer an einem Haus draußen steht.
use super::{Figure, GRAIN, Mesh, Pose, SHADE, Stand, turn};
use crate::{
    sim::{Living, code, look::Look},
    world::World,
};
use glam::{Mat4, Vec2, Vec3};
use skald_render::Instance;
use skald_sim::{
    table::{HEADING, X, Z},
    town::{TURNS, Town, col::*},
};
use skald_work::gather;

/// So weit kann die Tür oder der Platz vor einem Haus von seiner Mitte weg sein
const AROUND: f32 = 60.0;
/// So weit sieht man, wer vor einem Haus steht
const OUTSIDE: f32 = 300.0;

impl Living {
    pub(super) fn people(&self, w: &World, t: &Town, mesh: Mesh, part: f32, out: &mut Vec<Instance>) {
        if self.looks.people.is_empty() {
            return;
        }
        let poses: Vec<Pose> =
            self.looks.people.iter().chain(&self.looks.children).map(|l| Pose::new(l, mesh)).collect();
        let (stage, eye) = (&self.sim.stage, Vec2::new(w.cam.pos.x, w.cam.pos.z));
        let p = &stage.tables[PEOPLE];
        let far_off = self.far.holds(PEOPLE);
        let far = |l: &Look| if l.desc.far > 0.0 { l.desc.far } else { 1e9 };
        // Die Orte in der Tabelle sind ein paar Schritte alt, dafür kosten sie nichts: Wer danach schon viel zu weit weg
        // ist, für den rechnet niemand den Weg nach
        let fast = t.roads.kinds.iter().map(|k| k.speed).fold(1.0, f32::max) * t.people.walk;
        let seen = poses.iter().map(|p| far(p.look)).fold(0.0, f32::max) + TURNS as f32 * t.now.dt * fast + AROUND;
        let (x, z) = (p.f(X), p.f(Z));
        let walks = |r: usize| -> Option<Instance> {
            let edge = p.u(EDGE)[r];
            if !p.is_live(r) || edge == 0 || far_off.get(r) == Some(&true) {
                return None;
            }
            if Vec2::new(x[r], z[r]).distance_squared(eye) > seen * seen {
                return None;
            }
            let f = self.figure(p, r);
            let pose = &poses[f.look];
            let (a, d, way) = t.walker(stage, r, part)?;
            let left = pose.look.left(a.distance(eye));
            if left <= 0.0 {
                return None;
            }
            let (b, e, _) = t.walker(stage, r, part - self.moved)?;
            let m = pose.at(Some(way + f.lag()), 0.0, p.u(DOING)[r] == SHOPS)?;
            let high = |p: Vec2| {
                let y = self.bridges.under(&self.sim, edge, p).unwrap_or_else(|| w.ground(p.x, p.y));
                Vec3::new(p.x, y, p.y)
            };
            let (now, was) = ((high(a), turn(d)), (high(b), turn(e)));
            let (id, near) = (code(PEOPLE, p.id(r)), now.0.distance_squared(w.cam.pos) < SHADE * SHADE);
            Some(self.put(pose.look, Stand { mesh: m, id, now, was, size: f.size * left, luck: f.luck, near }))
        };
        out.append(&mut gather(p.rows(), GRAIN, |r, out| out.extend(r.filter_map(walks))));
        // Wer irgendwo ist und draußen steht
        let h = &stage.tables[HOUSES];
        let outside = |k: usize| -> Vec<Instance> {
            let mut v = vec![];
            let desc = &t.works(stage, k).desc;
            let mid = Vec2::new(h.f(X)[k], h.f(Z)[k]);
            // Vor ihrer Grenze werden sie kleiner, statt auf einmal zu gehen
            let left = ((OUTSIDE - mid.distance(eye)) / 40.0).min(1.0);
            if desc.spots.is_empty() || left <= 0.0 {
                return v;
            }
            let q = Mat4::from_rotation_y(h.f(HEADING)[k].to_radians());
            let there = t.inside[k].iter().filter(|r| ![AT_HOME, SLEEPS, ILL].contains(&p.u(DOING)[**r as usize]));
            for (s, r) in desc.spots.iter().zip(there) {
                let Figure { look, luck, size } = self.figure(p, *r as usize);
                let size = size * left;
                let pose = &poses[look];
                let o = q.transform_vector3(Vec3::new(s[0], 0.0, s[1]));
                let at = Vec3::new(mid.x + o.x, w.ground(mid.x + o.x, mid.y + o.z), mid.y + o.z);
                let yaw = h.f(HEADING)[k] + s[2] + ((luck >> 6 & 31) as f32 - 15.0);
                let Some(m) = pose.at(None, w.time as f32 + (luck >> 10 & 255) as f32 * 0.1, false) else { continue };
                let id = code(PEOPLE, p.id(*r as usize));
                let near = at.distance_squared(w.cam.pos) < SHADE * SHADE;
                v.push(self.put(pose.look, Stand { mesh: m, id, now: (at, yaw), was: (at, yaw), size, luck, near }));
            }
            v
        };
        let live = |k: &usize| h.is_live(*k);
        out.append(&mut gather(h.rows(), GRAIN / 8, |r, out| out.extend(r.filter(live).flat_map(outside))));
    }
}
