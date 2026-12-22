//! Ein Bild Spielzeit: Bewegung, Animation, Physik, Treffer, Teilchen.
use crate::{
    anim::Input as AnimInput,
    fx::FxDesc,
    input::Input,
    phys::seg_seg,
    world::{AttachTo, Event, Look, World},
};
use glam::{Mat4, Quat, Vec3};
use skald_render::Stamp;

impl World {
    /// Anfang eines Bildes: Zeit und Eingabe festlegen.
    pub fn begin(&mut self, i: Input) {
        self.last_down = self.input.down;
        self.input = i;
        let real = i.dt.clamp(0.0, 0.05);
        let k = if self.hitstop > 0.0 {
            self.hitstop -= real;
            0.04
        } else {
            1.0
        };
        self.dt = real * self.time_scale * k;
        self.time += self.dt;
        self.events.clear();
        self.stamps.clear();
        self.drops.clear();
        self.cut = false;
        self.shake = (self.shake - real * 1.9).max(0.0);
        for e in &mut self.entities {
            e.prev = e.xform();
        }
    }

    /// Bewegung, Animation, Physik und Treffer für ein Bild.
    pub fn step(&mut self) {
        let dt = self.dt;
        let h = self.height.clone();
        let water = self.water.clone();
        let wind = Vec3::new(1.6, 0.0, 0.7) * self.scene.env.wind;
        // ---- Figuren
        let ids: Vec<usize> = (0..self.entities.len()).filter(|i| self.entities[*i].char.is_some()).collect();
        let others: Vec<(u32, Vec3, f32, f32, bool)> = ids
            .iter()
            .map(|i| {
                let e = &self.entities[*i];
                let c = e.char.as_ref().unwrap();
                (e.id, e.pos, c.desc.radius * e.scale.x, c.desc.weight, c.solid && e.visible)
            })
            .collect();
        for &i in &ids {
            let look = match self.entities[i].char.as_ref().unwrap().look {
                Look::None => None,
                Look::At(p) => Some(p),
                Look::Entity(id) => self
                    .get(id)
                    .map(|t| t.char.as_ref().and_then(|c| c.anim.bone_pos("head")).unwrap_or(t.pos + Vec3::Y * 0.2)),
            };
            let e = &mut self.entities[i];
            let s = e.scale.x;
            let c = e.char.as_mut().unwrap();
            if c.frozen {
                c.vel = Vec3::ZERO;
            }
            if c.anim.rig.free.is_some() {
                let first = c.anim.is_fresh();
                c.anim.advance(dt);
                if let Some(p) = c.anim.line.at.first() {
                    let v = (*p - e.pos) / dt.max(1e-4);
                    c.vel = if first { Vec3::ZERO } else { v };
                    e.pos = *p;
                }
                if !c.frozen || first {
                    c.anim.solve_free(
                        &AnimInput {
                            pos: e.pos,
                            yaw: c.yaw,
                            scale: s,
                            vel: c.vel,
                            look: None,
                            wind,
                            airborne: true,
                            second: 0.0,
                        },
                        dt,
                    );
                }
                continue;
            }
            let first = c.anim.is_fresh();
            let adt = if c.frozen && !first { 0.0 } else { dt };
            let root = c.anim.advance(adt) * c.anim.rig.unit() * s * c.root_scale;
            for ev in c.anim.fired.drain(..) {
                self.events.push(Event::Anim { entity: e.id, name: ev.name, value: ev.value });
            }
            if let Some(clip) = c.anim.finished.take() {
                self.events.push(Event::Done { entity: e.id, clip });
            }
            let d = c.want - c.vel;
            c.vel += d.clamp_length_max(c.desc.accel * dt);
            let ry = Quat::from_rotation_y(c.yaw.to_radians());
            let mut lunge = ry * root;
            // Ausfallschritte enden vor dem Gegner, sonst landet die Klinge hinter ihm
            for (oid, op, or, _, solid) in &others {
                let to = Vec3::new(op.x - e.pos.x, 0.0, op.z - e.pos.z);
                let (d, room) = (to.length(), to.length() - c.desc.radius * s - or - c.desc.gap * s);
                if *oid == e.id || !solid || !c.solid || d < 1e-3 || (op.y - e.pos.y).abs() > 3.0 {
                    continue;
                }
                let into = lunge.dot(to / d);
                if into > 0.6 * lunge.length() && into > room {
                    lunge -= to / d * (into - room.max(0.0));
                }
            }
            let mut mv = c.vel * dt + lunge;
            for (oid, op, or, ow, solid) in &others {
                if *oid == e.id || !solid || !c.solid || (op.y - e.pos.y).abs() > 3.0 {
                    continue;
                }
                let d = Vec3::new(e.pos.x - op.x, 0.0, e.pos.z - op.z);
                let gap = c.desc.radius * s + or - d.length();
                if gap > 0.0 {
                    mv += d.normalize_or(Vec3::X) * gap * (ow / (ow + c.desc.weight)) * 0.6;
                }
            }
            mv.y = 0.0;
            let old = e.pos;
            let mut p = if c.solid {
                self.phys.slide(e.id, e.pos, c.desc.radius * s, c.desc.height * s, mv, dt.max(1e-3))
            } else {
                e.pos + mv
            };
            c.vy -= 19.0 * dt;
            p.y = e.pos.y + c.vy * dt;
            let gy = h.as_ref().map_or(0.0, |h| h.at(p.x, p.z));
            // Bergab am Boden bleiben
            if p.y <= gy || (c.grounded && c.vy <= 0.0 && p.y < gy + 0.45) {
                p.y = gy;
                c.vy = 0.0;
                c.grounded = true;
            } else {
                c.grounded = false;
            }
            e.pos = p;
            e.rot = ry;
            let real = if dt > 1e-5 { (p - old) / dt } else { Vec3::ZERO };
            // Gegen eine Wand laufen: Geschwindigkeit geht verloren
            let (want, got) = (Vec3::new(mv.x, 0.0, mv.z).length(), Vec3::new(p.x - old.x, 0.0, p.z - old.z).length());
            if want > 1e-5 && got < want * 0.4 {
                c.vel *= 1.0 - 8.0 * dt;
            }
            if adt > 0.0 {
                let sink = c.desc.print[2] * 0.8 * s;
                let ground =
                    |x: f32, z: f32| h.as_ref().map_or((0.0, Vec3::Y), |h| (h.at(x, z) - sink, h.normal(x, z)));
                let inp = AnimInput {
                    pos: p,
                    yaw: c.yaw,
                    scale: s,
                    vel: Vec3::new(real.x, 0.0, real.z),
                    look,
                    wind,
                    airborne: !c.grounded,
                    second: c.desc.weapon.as_ref().map_or(0.115, |w| w.second),
                };
                c.anim.solve(&inp, adt, &ground);
            }
            // Waten: Wellenringe, solange der Körper den Spiegel durchstößt
            let deep = water.at(p.x, p.z).map_or(0.0, |w| w.y - p.y);
            if e.visible && deep > 0.02 && deep < c.desc.height * s {
                let v = Vec3::new(real.x, 0.0, real.z);
                let r = c.desc.radius * s * 0.8;
                let bob = 0.0015 * (self.time * 3.0 + e.id as f32).sin();
                self.drops.push([p.x + v.x * 0.05, p.z + v.z * 0.05, r, bob + 0.010 * v.length().min(3.0)]);
            }
            let pr = c.desc.print;
            for f in std::mem::take(&mut c.anim.falls) {
                if !e.visible {
                    continue;
                }
                self.events.push(Event::Step { entity: e.id, pos: f.pos, force: f.force });
                if let Some(w) = water.at(f.pos.x, f.pos.z).filter(|w| w.y > f.pos.y + 0.03) {
                    let at = Vec3::new(f.pos.x, w.y, f.pos.z);
                    self.drops.push([at.x, at.z, 0.10 * s, -0.05 * f.force]);
                    let drop = FxDesc {
                        pos: at,
                        vel: Vec3::new(real.x * 0.35, 1.5, real.z * 0.35),
                        spread: 0.9 * s,
                        size: 0.012 * s,
                        grow: 0.8,
                        life: 0.55,
                        drag: 0.4,
                        gravity: 9.0,
                        color: [1.0, 1.0, 1.0, 0.55],
                        ..Default::default()
                    };
                    self.fx.burst(&drop, (22.0 * f.force * s) as u32);
                    continue;
                }
                // print = [0, 0, 0]: fester Boden, keine Spuren
                if pr[2] <= 0.0 {
                    continue;
                }
                let d = Quat::from_rotation_y(f.yaw.to_radians()) * Vec3::NEG_Z;
                self.stamps.push(Stamp {
                    pos: [f.pos.x + d.x * 0.03, f.pos.z + d.z * 0.03],
                    dir: [d.x, d.z],
                    len: pr[0] * s,
                    width: pr[1] * s,
                    depth: pr[2] * s,
                    pack: 0.9,
                });
                let puff = FxDesc {
                    pos: f.pos + Vec3::Y * 0.03,
                    vel: Vec3::new(real.x * 0.12, 0.25, real.z * 0.12),
                    spread: 0.35 * s,
                    size: 0.05 * s,
                    grow: 3.0,
                    life: 0.7,
                    drag: 3.0,
                    color: [0.9, 0.95, 1.0, 0.16 * f.force],
                    wind: 0.3,
                    ..Default::default()
                };
                self.fx.burst(&puff, (3.0 * f.force * s) as u32);
            }
        }
        // ---- Feste Körper ziehen mit ihrem Ding um, lose Teile bewegen sich
        self.place_colliders();
        if !water.list.is_empty() {
            self.phys.float(dt, &|x, z| water.at(x, z), self.time, &mut self.drops);
        }
        let ents = &mut self.entities;
        self.phys.step(dt.max(1e-4), |id, p, q| {
            if let Ok(i) = ents.binary_search_by_key(&id, |e| e.id) {
                (ents[i].pos, ents[i].rot) = (p, q);
            }
        });
        self.follow();
        self.attacks(&ids);
        // ---- Teilchen
        for k in 0..self.fx.emitters.len() {
            if let Some(f) = self.fx.emitters[k].follow
                && let Some(p) = self.get(f).map(|e| e.pos)
            {
                self.fx.emitters[k].desc.pos = p;
            }
        }
        for (id, who) in self.fx.trails() {
            let b = self.blade(who);
            self.fx.sweep(id, b);
        }
        let see = self.water.clone();
        self.fx.step(dt, wind, &|x, z| h.as_ref().map_or(0.0, |h| h.at(x, z)), &|x, z| {
            see.at(x, z).map_or(f32::MIN, |w| w.y)
        });
    }

    /// Angehängtes folgt seinem Träger.
    pub fn follow(&mut self) {
        for i in 0..self.entities.len() {
            let Some(a) = self.entities[i].attach.clone() else { continue };
            let Some(p) = self.get(a.parent) else { continue };
            let s = Mat4::from_scale(Vec3::splat(p.scale.x));
            let base = match (&p.char, a.to) {
                (Some(c), AttachTo::Hand(k)) => c.anim.weapon[k] * s,
                (Some(c), AttachTo::Bone(b)) => {
                    Mat4::from_rotation_translation(c.anim.global[b].0, c.anim.global[b].1) * s
                }
                _ => p.xform(),
            };
            let (sc, q, t) = (base * a.local).to_scale_rotation_translation();
            let e = &mut self.entities[i];
            (e.scale, e.rot, e.pos) = (sc, q, t);
        }
    }

    /// Klingen zwischen zwei Bildern als überstrichene Fläche prüfen, damit schnelle Hiebe nichts überspringen.
    fn attacks(&mut self, ids: &[usize]) {
        for &i in ids {
            let e = &self.entities[i];
            let c = e.char.as_ref().unwrap();
            let Some(a) = &c.attack else { continue };
            let seg = match a.bone {
                Some(b) => {
                    let p = c.anim.global[b].1;
                    (p, p + c.anim.global[b].0 * Vec3::new(0.0, -0.05, 0.0))
                }
                None => {
                    let m = c.anim.weapon[1] * Mat4::from_scale(e.scale);
                    (m.transform_point3(a.from), m.transform_point3(a.to))
                }
            };
            let last = a.last.unwrap_or(seg);
            let n = ((last.1.distance(seg.1) / a.radius.max(0.05)).ceil() as usize).clamp(1, 16);
            let mut hits = vec![];
            for &j in ids {
                let t = &self.entities[j];
                let tc = t.char.as_ref().unwrap();
                if a.done.contains(&t.id) || !tc.hurtable || !t.visible {
                    continue;
                }
                'found: for k in 1..=n {
                    let u = k as f32 / n as f32;
                    let (p, q) = (last.0.lerp(seg.0, u), last.1.lerp(seg.1, u));
                    for (x, y, r) in &tc.hurt {
                        let (d, at) = seg_seg(p, q, tc.anim.global[*x].1, tc.anim.global[*y].1);
                        if d < a.radius + r * t.scale.x {
                            let tip = at + (p.lerp(q, 0.7) - at).normalize_or_zero() * r * t.scale.x;
                            let dir = (seg.1 - last.1).normalize_or((t.pos - e.pos).normalize_or(Vec3::Y));
                            hits.push((t.id, tip, dir));
                            break 'found;
                        }
                    }
                }
            }
            let (id, key) = (e.id, a.key);
            let a = self.entities[i].char.as_mut().unwrap().attack.as_mut().unwrap();
            a.last = Some(seg);
            for (t, pos, dir) in hits {
                a.done.push(t);
                self.events.push(Event::Hit { entity: id, target: t, key, pos, dir });
            }
        }
    }
}
