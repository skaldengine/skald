//! Ein Bild mit Knochenbewegungen: Grundbewegung, Aktionen, Ebenen, Übergang, Blick, Füße, Hände, Stoff.
use super::{
    super::{
        animator::{Animator, Frame, Ground, Input},
        clip::{Clip, EventDesc},
        legs::Foot,
        math::damp,
        torso::reach,
        tread::Probe,
    },
    PoseSource, Single,
    mixer::Motion,
    source::{Drive, Limb, SoleState},
};
use crate::scene::quat_deg;
use glam::{Quat, Vec3};
use skald_asset::motion::{Human as H, Spot};

/// Woher die Beine in diesem Bild kommen
enum Legs {
    /// Füße sind schon hingestellt
    Keys([Foot; 2]),
    Soles([SoleState; 2]),
    /// Kein Boden
    Free,
}

impl Animator {
    /// Wie `solve`, wenn die Figur Knochenbewegungen hat
    pub(in super::super) fn solve_bones(&mut self, i: &Input, dt: f32, ground: Ground, probe: Option<Probe>) {
        let Some(mut m) = self.motion.take() else { return };
        let rig = self.rig.clone();
        let u = rig.unit() * i.scale;
        let busy = self.layers.iter().any(|l| l.clip.bones.as_ref().map_or(!l.clip.upper, |b| b.mask.legs()));
        let place = Spot { pos: i.pos, yaw: i.yaw.to_radians() };
        let face = i.go.face.map_or(0.0, |f| super::mixer::wrap_rad((f - i.yaw).to_radians()));
        let d = Drive {
            dt,
            vel: i.vel,
            want: i.go.want,
            accel: i.go.accel / u,
            face,
            grounded: !i.airborne,
            up: i.go.up / u,
            aim: self.aims,
            ..Drive::default()
        };
        m.drive(place, d, u, busy, self.fresh);
        self.tell(&mut m);
        let key = self.alike(&m, i, u, ground);
        if key.is_some_and(|k| self.mimic(&k, &mut m, i, u)) {
            self.motion = Some(m);
            return;
        }
        self.return_to_self();
        let settled = !self.fresh;
        // Ab hier steht die Figur, wo man sie sieht
        let mut i = Input { pos: i.pos + m.drift.pos, yaw: i.yaw + m.drift.yaw.to_degrees(), ..i.clone() };
        let ry = Quat::from_rotation_y(i.yaw.to_radians());
        // Aus der Ferne sieht niemand, wohin sie schaut, und andere schauen woandershin
        let look = i.look.take().filter(|_| key.is_none());
        let f = Frame { rig: &rig, i: &i, dt, ground, probe, u, ry };
        self.notice(&f);
        self.sight(&f);
        let legs = self.compose(&f, &mut m, dt);
        let cut = m.take_cut();
        let mut now = std::mem::take(&mut m.now);
        m.inertia.smooth(&mut now, if self.fresh { None } else { cut }, dt);
        self.add_life(&f, &mut now, look);
        if m.led() {
            m.body.tilt(&mut now, dt, !f.i.airborne);
        }
        m.map.write(&f, &now, &mut self.global);
        let feet = match legs {
            Legs::Keys(f) => Some(f),
            Legs::Soles(s) if !f.i.airborne => Some(self.plant(&f, &m.map, &mut m.plants, &s, cut, &m.body)),
            _ => None,
        };
        if let Some(feet) = &feet {
            if !m.keyed {
                let hip = self.global[rig.spine[0]];
                let up = self.on_toes(&f, &m.map, &m.plants, feet, false).map(|r| r.0);
                let low = self.ease_sink(&f, reach(&f, hip.0, hip.1, &up));
                now.root.y += low / u;
                m.map.write(&f, &now, &mut self.global);
                let feet = self.on_toes(&f, &m.map, &m.plants, feet, true);
                self.fit_legs(&f, &m.map, &feet);
            } else {
                self.fit_legs(&f, &m.map, &feet.map(|f| (f, Quat::IDENTITY)));
            }
        }
        let planted = feet.is_some() && !m.keyed;
        self.note_feet(&f, &mut m, planted);
        m.measure(&self.global, planted, dt);
        m.now = now;
        self.take_aim(&f, &m.map);
        self.guide_hands(&f, &mut m, dt);
        self.hold_weapons(&f);
        if !self.worn {
            self.cloth(&f);
        }
        self.fresh = false;
        self.air = f.i.airborne;
        self.read_fists(&m);
        self.hang_rest(&f);
        if let Some(k) = key {
            self.give(k, &m, f.i, settled);
        }
        if !self.worn && !self.mixes() {
            self.write_skin(f.i.scale);
        }
        self.motion = Some(m);
    }
    /// Marken der Grundbewegung melden, wie die der Animationen
    fn tell(&mut self, m: &mut Motion) {
        let Some(b) = &mut m.base else { return };
        let mut names = vec![];
        b.fired(&mut names);
        self.fired.extend(names.into_iter().map(|name| EventDesc { t: 0.0, name, value: 0.0 }));
    }
    /// Alle Ebenen übereinander. Ergebnis in `m.now`
    fn compose(&mut self, f: &Frame, m: &mut Motion, dt: f32) -> Legs {
        let mut legs = Legs::Free;
        let mut now = std::mem::take(&mut m.now);
        let led = m.led();
        if let Some(b) = m.base.as_ref().filter(|_| led) {
            b.pose(&mut now);
            m.map.fit(&mut now);
            legs = b.feet().map_or(Legs::Free, Legs::Soles);
        }
        let keys = !led || self.layers.iter().any(|l| l.clip.bones.is_none());
        let lead = !led || self.layers.iter().any(|l| l.clip.bones.is_none() && !l.clip.upper);
        if keys {
            let kept = (!lead).then(|| (self.treads.clone(), self.feet, self.falls.len()));
            let feet = self.solve_keys(f, m);
            self.write_fists(m);
            if let Some((t, s, n)) = kept {
                (self.treads, self.feet) = (t, s);
                self.falls.truncate(n);
            }
            if !led {
                now.copy(&m.key);
            }
            if lead {
                legs = Legs::Keys(feet);
            }
        }
        if let Some(b) = &m.base {
            b.over(&mut now, &mut m.spare);
        }
        let parent = m.map.skel.parent.clone();
        let mut two = m.base.as_ref().filter(|_| led).map_or(0.0, |b| b.grip());
        let upper = super::Mask::upper();
        for l in &self.layers {
            let Some(b) = &l.clip.bones else {
                if led {
                    if l.clip.upper { upper.lay(&mut now, &m.key, 1.0, &parent) } else { now.copy(&m.key) }
                }
                continue;
            };
            b.sample(l.t, &mut m.spare);
            two = if b.base.is_none() { b.two } else { two };
            if b.base.is_some() {
                now.add(&m.spare, 1.0, (parent.len() == H::COUNT).then_some(&b.mask.0[..]));
                continue;
            }
            m.map.fit(&mut m.spare);
            b.mask.lay(&mut now, &m.spare, 1.0, &parent);
            if b.mask.legs() {
                legs = if b.plant { Legs::Soles(b.soles(l.t)) } else { Legs::Free };
            }
        }
        m.step_overlays(dt);
        for o in &m.overlays {
            let w = super::super::math::smooth(o.w);
            let b = &o.clip;
            b.sample(if o.looped { o.t.rem_euclid(b.len()) } else { o.t }, &mut m.spare);
            if b.base.is_some() {
                now.add(&m.spare, w, (parent.len() == H::COUNT).then_some(&b.mask.0[..]));
            } else {
                m.map.fit(&mut m.spare);
                b.mask.lay(&mut now, &m.spare, w, &parent);
            }
        }
        m.two.x.x += (two - m.two.x.x) * damp(14.0, dt);
        m.keyed = matches!(legs, Legs::Keys(_));
        m.now = now;
        legs
    }
    /// Treffer, Blick: was auf jeder Haltung liegt
    fn add_life(&mut self, f: &Frame, p: &mut skald_asset::motion::BonePose, look: Option<Vec3>) {
        if p.rot.len() != H::COUNT || f.rig.free.is_some() {
            return;
        }
        let h = self.shake_off(f);
        if h.length_squared() > 1e-8 {
            p.rot[H::SPINE] = quat_deg([h.x * 40.0, h.z * 60.0, -h.x * 50.0]) * p.rot[H::SPINE];
            p.rot[H::HEAD] = quat_deg([0.0, h.z * -50.0, h.x * 30.0]) * p.rot[H::HEAD];
        }
        if let Some(b) = self.breathe(f) {
            let all = [(H::SPINE, b.spine), (H::CHEST, b.chest), (H::HEAD, b.head)];
            let clav = [(H::CLAV[0], b.clav[0]), (H::CLAV[1], b.clav[1])];
            all.into_iter().chain(clav).for_each(|(k, q)| p.rot[k] = (q * p.rot[k]).normalize());
        }
        // Brust in der Welt: von ihr aus wird geblickt
        let chest = f.ry * p.rot[H::HIPS] * p.rot[H::SPINE] * p.rot[H::CHEST];
        let i = Input { look, ..f.i.clone() };
        let g = Frame { rig: f.rig, i: &i, dt: f.dt, ground: f.ground, probe: None, u: f.u, ry: f.ry };
        self.turn_look(&g, chest);
        if self.look.length_squared() > 1e-4 {
            // Wohin der Kopf ohnehin schon schaut, muss er sich nicht noch einmal drehen
            let own = p.rot[H::NECK] * p.rot[H::HEAD] * Vec3::NEG_Z;
            let has = Vec3::new((-own.x).atan2(-own.z).to_degrees(), own.y.asin().to_degrees(), 0.0);
            let share = (self.look.length() / 12.0).min(1.0);
            let need = self.look - has * share * if look.is_some() { 1.0 } else { 0.0 };
            let half = quat_deg([need.x * 0.5, need.y * 0.5, 0.0]);
            p.rot[H::NECK] = half * p.rot[H::NECK];
            p.rot[H::HEAD] = half * p.rot[H::HEAD];
        }
    }
    /// Merken, wo die Füße sind, wenn nicht `plant` sie geführt hat
    fn note_feet(&mut self, f: &Frame, m: &mut Motion, planted: bool) {
        if planted || f.rig.free.is_some() {
            return;
        }
        for k in 0..2 {
            let (Some(c), Some(t)) = (m.map.bone[H::FOOT[k]], m.map.bone[H::TOE[k]].or(m.map.bone[H::FOOT[k]])) else {
                continue;
            };
            let (at, ahead) = (self.global[t].1, self.global[c].0 * Vec3::NEG_Z);
            let high = (at.y - f.i.pos.y - 0.03 * f.u).clamp(0.0, 0.5 * f.u);
            m.plants[k].note(at.with_y(high), (-ahead.x).atan2(-ahead.z).to_degrees());
        }
    }
    fn guide_hands(&mut self, f: &Frame, m: &mut Motion, dt: f32) {
        if f.rig.free.is_some() {
            return;
        }
        if m.two.x.x > 0.01 {
            self.grip_both(f, &m.map, m.two.x.x);
        }
        let mut stock = m.stock;
        self.hold_stock(f, &m.map, &mut stock, dt);
        m.stock = stock;
        let goals = m.base.as_ref().map_or(vec![], |b| b.goals().to_vec());
        for (limb, r) in goals {
            match limb {
                Limb::Hand(k) => self.reach_hand(f, &m.map, k, &r),
                Limb::Foot(k) => self.reach_foot(f, &m.map, k, &r),
            }
        }
        for k in 0..2 {
            self.lead_hand(f, m, k, dt);
        }
    }
    /// Knochen in der Welt von außen vorgeben, etwa aus einem Sturz der Physik. Die nächste Bewegung geht von hier weiter.
    pub fn adopt(&mut self, bones: &[(Quat, Vec3)], i: &Input) {
        self.global.copy_from_slice(bones);
        let rig = self.rig.clone();
        let ry = Quat::from_rotation_y(i.yaw.to_radians());
        let f =
            Frame { rig: &rig, i, dt: 0.0, ground: &|_, _| (0.0, Vec3::Y), probe: None, u: rig.unit() * i.scale, ry };
        if let Some(mut m) = self.motion.take() {
            m.map.read(&f, &self.global, &mut m.spare);
            m.inertia.adopt(&m.spare);
            self.note_feet(&f, &mut m, false);
            self.motion = Some(m);
        }
        self.write_skin(i.scale);
    }
    /// Zustand der Knochenbewegungen, beim ersten Mal angelegt
    pub fn motion(&mut self) -> &mut Motion {
        let rig = &self.rig;
        self.motion.get_or_insert_with(|| Box::new(Motion::new(super::RigMap::human(rig))))
    }
    pub fn set_source(&mut self, s: Option<Box<dyn PoseSource>>, fade: f32) {
        self.motion().set_base(s, fade);
    }
    /// Aufnahme als Grundhaltung, `false`: mit Schlüsseln geht es wie immer. Einen Zustandsautomaten ersetzt sie nicht.
    pub fn rest_on(&mut self, c: &Clip, fade: f32) -> bool {
        let bones = c.bones.as_ref().filter(|_| c.keys.is_empty());
        if self.motion.as_ref().is_some_and(|m| m.base.is_some() && !m.plain) {
            return bones.is_some();
        }
        if let Some(b) = bones {
            self.set_source(Some(Box::new(Single::new(b.clone(), c.looped))), fade);
            self.motion().plain = true;
        } else if let Some(m) = self.motion.as_mut().filter(|m| m.plain) {
            m.set_base(None, fade);
        }
        bones.is_some()
    }
}
