//! Fallende Figuren Bild für Bild: Muskeln anspannen, nach dem Rechenschritt die Haltung ablesen.
use super::{Doll, Fate};
use crate::{
    anim::{Brace, DollPlan, Input, Tumble},
    assets::Height,
    phys::Phys,
    world::{CHAR, Char, Entity, Event, Stir, World},
};
use glam::{Quat, Vec3};

/// So schnell holen die Muskeln eine Abweichung ein, 1/s
const HASTE: f32 = 11.0;
/// So lange dauert es, bis ein getroffenes Glied wieder der Animation folgt
const HEAL: f32 = 0.35;

/// Drehung von `a` nach `b` als Achse mal Winkel, der kürzere Weg
fn way(a: Quat, b: Quat) -> Vec3 {
    let q = b * a.inverse();
    if q.w < 0.0 { -q } else { q }.to_scaled_axis()
}

impl Doll {
    /// Vor dem Rechenschritt: Gelenke zur Animation oder zur Schutzhaltung ziehen
    fn pull(&mut self, c: &Char, scale: f32, phys: &mut Phys, soil: Option<&Height>, dt: f32) {
        self.time += dt;
        let catch = if self.fate == Fate::Down { self.brace(phys, scale, soil, dt) } else { vec![] };
        // Zuerst fängt sie sich ab, am Boden lassen die Muskeln nach
        let calm = Tumble::calm(self.low);
        let strong = c.desc.weight / 80.0 * scale.powi(4);
        let global = &c.anim.global;
        for (k, p) in self.plan.parts.iter().enumerate() {
            let Some(up) = p.parent else { continue };
            let bone = self.plan.parts[up].bone;
            let (Some(a), Some(b), Some(tie)) = (phys.limb(self.limbs[up]), phys.limb(self.limbs[k]), self.ties[k])
            else {
                continue;
            };
            let now = a.at.1.inverse() * b.at.1;
            // Mit steifen Beinen fiele er um wie ein Brett: Nur wer sich mit einem Teil abfängt, spannt es an
            let hold = catch.iter().find(|h| h.part == k);
            let (firm, effort) = hold.map_or((calm, 1.0), |h| (h.firm, h.effort));
            let tone = if self.fate == Fate::Down { self.limp + (self.tone - self.limp) * firm } else { 1.0 };
            let want = match self.fate {
                Fate::Down => match hold {
                    Some(h) => p.socket.brace.slerp(h.to, h.share),
                    None => p.socket.brace,
                },
                _ => global[bone].0.inverse() * global[p.bone].0,
            };
            // Nach einem Treffer kommt die Kraft erst mit der Zeit zurück
            let slack = c.slack.get(k).copied().unwrap_or(0.0);
            let hurt = if self.fate == Fate::Struck {
                0.25 + 0.75 * (1.0 - self.until[k] / 0.5).clamp(0.0, 1.0)
            } else {
                tone
            };
            let power = p.power * strong * hurt * (1.0 - slack) * effort;
            phys.flex(tie, &p.socket, way(now, want) * HASTE, power);
        }
        if self.fate == Fate::Struck {
            let firm = |k: usize| c.slack.get(k).is_none_or(|s| *s <= 0.0);
            let led = |k: usize| self.share[k] <= 0.0 && self.until[k] <= 0.0 && firm(k);
            for (k, p) in self.plan.parts.iter().enumerate().filter(|(k, _)| led(*k)) {
                let (q, at) = global[p.bone];
                phys.lead(self.limbs[k], (at, q));
            }
        }
    }
    /// Wohin Arme und Kopf sollen, solange sie fällt
    fn brace(&mut self, phys: &Phys, scale: f32, soil: Option<&Height>, dt: f32) -> Vec<Brace> {
        let limbs: Vec<_> = self.limbs.iter().filter_map(|h| phys.limb(*h)).collect();
        let Some(arms) = self.plan.arms.filter(|_| limbs.len() == self.plan.parts.len()) else {
            self.low = (self.time - 0.1).max(0.0);
            return vec![];
        };
        let (hips, chest) = (&limbs[0], &limbs[self.plan.parts[arms[0][0]].parent.unwrap_or(0)]);
        // Unten ist, wer liegt oder irgendwo hängen geblieben ist
        let down = chest.at.0.y - self.floor < 0.5 * scale || chest.vel.length() < 0.5 && self.time > 0.6;
        self.low += if down { dt } else { 0.0 };
        if !self.catch || self.low > Tumble::LAST {
            return vec![];
        }
        let at: Vec<_> = limbs.iter().map(|m| (m.at.1, m.at.0)).collect();
        let (floor, x, z) = (self.floor, hips.at.0.x, hips.at.0.z);
        let ground = |a: f32, b: f32| floor + soil.map_or(0.0, |h| (h.at(a, b) - h.at(x, z)).clamp(-0.6, 0.6));
        let gravity = phys.rules.gravity.length();
        let (vel, time, low) = (chest.vel, self.time, self.low);
        self.plan.catch(&Tumble { at: &at, vel, ground: &ground, gravity, scale, time, low })
    }
    /// Haltung aller Teile, Physik und Animation gemischt
    fn read(&self, plan: &DollPlan, anim: &[(Quat, Vec3)], phys: &Phys, scale: f32) -> Vec<(usize, Quat, Vec3)> {
        let mut out: Vec<(usize, Quat, Vec3)> = vec![];
        for (k, p) in plan.parts.iter().enumerate() {
            let real = phys.limb(self.limbs[k]).map_or((anim[p.bone].1, anim[p.bone].0), |m| m.at);
            let s = self.share[k];
            let (q, at) = match p.parent {
                _ if self.fate == Fate::Down => (real.1, real.0),
                None => anim[p.bone],
                Some(up) => {
                    let (b, uq, up_at) = out[up];
                    let rel = anim[b].0.inverse() * anim[p.bone].0;
                    let body = phys.limb(self.limbs[up]).map_or(rel, |m| m.at.1.inverse() * real.1);
                    let q = uq * rel.slerp(body, s);
                    // Am Gelenk zusammenhalten, egal wie gemischt wird
                    (q, up_at + uq * (p.socket.on * scale) - q * (p.socket.at * scale))
                }
            };
            out.push((p.bone, q.normalize(), at));
        }
        out
    }
}

impl World {
    /// Vor dem Rechenschritt
    pub fn pull_dolls(&mut self) {
        let mut k = 0;
        while let Some(i) = self.entities.next(k, CHAR) {
            k = i + 1;
            if !self.tree.is_active(self.entities[i].id)
                || self.entities[i].char.as_ref().is_none_or(|c| c.doll.is_none()) && !self.go_slack(i)
            {
                continue;
            }
            let Self { entities, phys, height, dt, .. } = self;
            let e = &mut entities[i];
            let scale = e.scale.x;
            let Some(c) = &mut e.char else { continue };
            let Some(mut d) = c.doll.take() else { continue };
            if matches!(d.fate, Fate::Down | Fate::Struck) && !d.asleep {
                d.pull(c, scale, phys, height.as_deref(), *dt);
            }
            c.doll = Some(d);
        }
    }
    /// Nach dem Rechenschritt
    pub fn read_dolls(&mut self) {
        let mut k = 0;
        while let Some(i) = self.entities.next(k, CHAR) {
            k = i + 1;
            let fate = self.entities[i].char.as_ref().and_then(|c| c.doll.as_ref()).map(|d| d.fate);
            match fate {
                Some(Fate::Down) => self.lie(i),
                Some(Fate::Struck) => self.heal(i),
                Some(Fate::Rising | Fate::Back) => self.rise_on(i),
                None => {}
            }
        }
    }
    fn lie(&mut self, i: usize) {
        let dt = self.dt;
        let Self { entities, phys, .. } = self;
        let e = &mut entities[i];
        let (id, scale) = (e.id, e.scale.x);
        let c = e.char.as_mut().unwrap();
        let d = c.doll.as_mut().unwrap();
        let (mut any, mut sleeps) = (false, true);
        for m in d.limbs.iter().filter_map(|h| phys.limb(*h)) {
            any = true;
            sleeps &= m.asleep;
        }
        if !any {
            // Jemand hat ihr alle Glieder genommen, dann führt die Animation wieder
            return self.end_doll(i);
        }
        // Wer schläft, liegt schon richtig
        if !(sleeps && d.asleep) {
            let moves: Vec<_> = d.limbs.iter().filter_map(|h| phys.limb(*h)).collect();
            d.asleep = sleeps;
            let quick = moves.iter().take(4).map(|m| m.vel.length() + 0.2 * m.spin.length()).fold(0.0, f32::max);
            d.still = if quick < 0.3 * scale.max(0.5) || sleeps { d.still + dt } else { 0.0 };
            let plan = d.plan.clone();
            let parts = d.read(&plan, &c.anim.global, phys, scale);
            let base = std::mem::take(&mut d.base);
            let hips = parts[0].2;
            c.vel = moves[0].vel;
            c.anim.remember();
            self.settle_root(i, hips);
            self.wear(i, &parts, &base);
            let c = self.entities[i].char.as_mut().unwrap();
            c.doll.as_mut().unwrap().base = base;
        } else {
            d.still += dt;
        }
        let Self { entities, events, .. } = self;
        let d = entities[i].char.as_mut().unwrap().doll.as_mut().unwrap();
        if d.still > 0.4 && !d.told {
            d.told = true;
            events.push(Event::Stir(Stir::Rest { who: id }));
        }
        if d.rise.is_some_and(|r| d.still > r.max(0.2)) {
            self.get_up(id);
        }
    }
    /// Der Ort der Figur: unter der Hüfte am Boden, im Flug eine Beinlänge tiefer
    fn settle_root(&mut self, i: usize, hips: Vec3) {
        let e = &self.entities[i];
        let c = e.char.as_ref().unwrap();
        let g = self.phys.footing(self.height.as_deref(), e.id).top(hips.x, hips.z, hips.y + 0.1, 3.0);
        let y = g.y.max(hips.y - c.desc.height * e.scale.y * 0.53);
        let e = &mut self.entities[i];
        e.pos = Vec3::new(hips.x, y, hips.z);
        let c = e.char.as_mut().unwrap();
        c.stance.last = e.pos;
        c.stance.rope = e.pos;
        if let Some(d) = &mut c.doll {
            d.floor = g.y;
        }
        c.vy = 0.0;
        c.grounded = hips.y - g.y < 0.6 * e.scale.y;
        e.rot = Quat::from_rotation_y(c.yaw.to_radians());
    }
    fn heal(&mut self, i: usize) {
        let dt = self.dt;
        let Self { entities, phys, .. } = self;
        let scale = entities[i].scale.x;
        let c = entities[i].char.as_mut().unwrap();
        let d = c.doll.as_mut().unwrap();
        for k in 0..d.limbs.len() {
            let soft = d.until[k] > 0.0 || c.slack.get(k).is_some_and(|s| *s > 0.0);
            d.until[k] -= dt;
            d.share[k] = if soft { 1.0 } else { (d.share[k] - dt / HEAL).max(0.0) };
            if !soft && d.share[k] <= 0.0 {
                phys.let_go(d.limbs[k], false);
            }
        }
        if d.share.iter().all(|s| *s <= 0.0) {
            // Diese Haltung ist schon die der Animation
            let at: Vec<_> =
                d.plan.parts.iter().map(|p| (p.bone, c.anim.global[p.bone].0, c.anim.global[p.bone].1)).collect();
            let base = c.anim.global.clone();
            self.wear(i, &at, &base);
            return self.end_doll(i);
        }
        let plan = d.plan.clone();
        let base = c.anim.global.clone();
        let parts = d.read(&plan, &base, phys, scale);
        self.wear(i, &parts, &base);
    }
    /// Haltung anziehen, samt Umhang und Haut
    pub(super) fn wear(&mut self, i: usize, parts: &[(usize, Quat, Vec3)], base: &[(Quat, Vec3)]) {
        let wind = self.wind_at(self.entities[i].pos);
        let (dt, bare, coarse) = (self.dt, self.blind && !self.seen, self.coarse(i));
        let Self { entities, height, .. } = self;
        let Entity { pos, scale, char, .. } = &mut entities[i];
        let c = char.as_mut().unwrap();
        let input = Input {
            pos: *pos,
            yaw: c.yaw,
            scale: scale.x,
            vel: c.vel,
            look: None,
            wind,
            airborne: true,
            second: 0.0,
            on: 0,
            go: Default::default(),
            hold: None,
            afloat: 0.0,
            flies: false,
            narrow: 0.0,
            bare,
            coarse,
        };
        let h = height.as_deref();
        // Unter dem Umhang zählt die Ebene, auf der sie liegt
        let ground = |x: f32, z: f32| {
            let (y, n) = h.map_or((0.0, Vec3::Y), |h| (h.at(x, z), h.normal(x, z)));
            if c.stance.on != 0 || pos.y > y + 0.05 { (pos.y.max(y), Vec3::Y) } else { (y, n) }
        };
        c.anim.wear(parts, base, &input, dt, &ground);
    }
}
