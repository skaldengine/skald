//! Ein Bild Fortbewegung in der Welt: die Figur herausnehmen, sie entscheiden lassen, das Ergebnis zurückschreiben.
use super::{
    Frame, Travel,
    check::Report,
    clips,
    ctx::{Ctx, Me, damp, level},
};
use crate::{
    anim::{Hold, Input},
    phys::Touch,
    world::{CLIMB, Char, Event, World},
};
use glam::{Quat, Vec3};

/// Was eine Figur von ihrer Fortbewegung behält, auch zwischen zwei Bildern
#[derive(Clone, Default)]
pub struct Marks {
    last: [Option<Vec3>; 4],
    pub report: Report,
    /// Gemessen wird nur, wenn jemand fragt
    pub asked: bool,
    /// Hände, die Halt haben, während die Füße gehen
    pub(crate) hands: Option<Hold>,
    /// Lage des Leibs gegenüber dem aufrechten Stand in ihrer Blickrichtung, solange sie hängt, klettert oder schwimmt.
    /// Bei einem Mitspieler kommt sie vom Server
    pub(crate) lean: Option<Quat>,
}
/// Drehpunkt eines Leibs, der nicht steht: die Hüfte, in Metern bei Größe 1
const HIP: f32 = 0.96;
/// Halt einer Figur, von der nur die Lage bekannt ist, dazu, wie sehr Wasser sie trägt. `clip`: ihre Animation
pub(crate) fn afar(lean: Quat, yaw: f32, clip: Option<&str>) -> (Hold, f32) {
    let afloat = clip.map_or(0.0, clips::afloat);
    let point = if afloat > 0.0 { 62.0 } else { 25.0 };
    let body = Quat::from_rotation_y(yaw.to_radians()) * lean;
    let (hand, foot, rock) = Default::default();
    (Hold { hand, foot, body, point, floor: f32::MIN, rock, walks: false }, afloat)
}
/// So weit verschiebt es die Füße, wenn sich der Leib um die Hüfte dreht
pub(crate) fn pivot(body: Quat, s: f32) -> Vec3 {
    let hip = Vec3::Y * HIP * s;
    hip - body * hip
}

impl Char {
    /// Alles loslassen, etwa weil sie umfällt, einsteigt oder an einen anderen Ort kommt. Ihre Haltung dafür endet mit
    /// `glide`: Die neue schließt sich weich an. Nicht, wenn erst ihr Körper fällt
    pub(crate) fn unhand(&mut self, glide: bool) {
        let Some(t) = &mut self.travel else { return };
        if self.anim.current().is_some_and(|a| a.0 == t.clip) {
            self.anim.stop(0.22);
            t.clip.clear();
        }
        if t.release() {
            self.marks.lean = None;
            if glide {
                self.anim.glide();
            }
        }
    }
}
impl World {
    /// `true`: Die Figur hängt, klettert oder schwimmt, hier ist alles schon getan. Sonst geht sie auf eigenen Füßen.
    pub(crate) fn traverse(&mut self, i: usize, look: Option<Vec3>, wind: Vec3) -> bool {
        let e = &mut self.entities[i];
        // Ein Skript hat sie versetzt: Was sie dort hielt, holt sie nicht zurück
        if let Some(c) = &mut e.char
            && c.travel.as_ref().is_some_and(|t| t.attached() && !t.afloat())
            && c.stance.last.distance_squared(e.pos) > 1.0
        {
            c.unhand(true);
        }
        let Some(mut t) = e.char.as_mut().and_then(|c| c.travel.take()) else { return false };
        let mut me = Me::read(&self.entities[i]);
        let cx = Ctx::new(self, &me);
        let was = t.attached();
        let f = t.run(&mut me, &cx);
        let after = me.clone();
        if let Some((id, load)) = f.pull {
            self.haul(id, load, wind);
        }
        let on = t.attached();
        let c = self.entities[i].char.as_mut().unwrap();
        c.marks.lean = None;
        if on != was || f.cut {
            c.anim.glide();
            c.stance.ease = 0.0;
        }
        t.pose(c, &f);
        c.stow += (f32::from(on) - c.stow).clamp(-self.dt * 4.0, self.dt * 5.0);
        if t.told.iter().any(|m| m.what == "land" && m.speed > 7.0) && !on && c.anim.current().is_none() {
            t.crouch(c);
        }
        for m in t.told.drain(..) {
            self.events.push(Event::Traverse { entity: after.id, what: m.what, value: m.value, speed: m.speed });
        }
        let done = if on { self.hold_on(i, &after, &f, look, wind) } else { self.set_free(i, &after, &f, was, &t) };
        if on || was {
            self.weigh(i, &mut t, &after);
        }
        t.ask = Default::default();
        self.entities[i].char.as_mut().unwrap().travel = Some(t);
        done
    }
    /// Die Figur ist da, wo ihr Halt sie hinstellt
    fn hold_on(&mut self, i: usize, me: &Me, f: &Frame, look: Option<Vec3>, wind: Vec3) -> bool {
        let dt = self.dt;
        let e = &mut self.entities[i];
        (e.pos, e.rot) = (me.pos, Quat::from_rotation_y(me.yaw.to_radians()));
        let c = e.char.as_mut().unwrap();
        (c.yaw, c.vel, c.vy) = (me.yaw, level(me.vel), 0.0);
        (c.stance.last, c.stance.rope, c.stance.push) = (me.pos, me.pos, Vec3::ZERO);
        (c.stance.on, c.stance.sliding, c.stance.stood) = (0, false, false);
        if f.placed {
            (c.grounded, c.stance.stood, c.stance.normal) = (true, true, Vec3::Y);
            c.marks.hands = f.hold;
            self.pose(i, true, me.vel, look, wind);
            self.entities[i].char.as_mut().unwrap().marks.hands = None;
            return true;
        }
        c.grounded = false;
        let Some(h) = f.hold else { return true };
        c.marks.lean = Some(Quat::from_rotation_y(-me.yaw.to_radians()) * h.body);
        let input = Input {
            pos: me.pos + pivot(h.body, me.s),
            yaw: me.yaw,
            scale: e.scale.x,
            vel: me.vel,
            look,
            wind: if f.afloat > 0.5 { Vec3::ZERO } else { wind },
            airborne: true,
            second: 0.115,
            hold: Some(h),
            afloat: f.afloat,
            ..Default::default()
        };
        let low = me.pos.y - 1e4;
        c.anim.solve(&input, dt, &|_, _| (low, Vec3::Y), None);
        true
    }
    /// Auf eigenen Füßen: Sprünge und kleine Hilfen, den Rest macht das Laufen
    fn set_free(&mut self, i: usize, me: &Me, f: &Frame, was: bool, t: &Travel) -> bool {
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        if was {
            (e.pos, c.stance.last, c.stance.rope) = (me.pos, me.pos, me.pos);
        }
        e.pos += me.nudge;
        c.stance.last += me.nudge;
        if let Some(v) = f.launch {
            (c.vel, c.vy) = (level(v), v.y);
            c.stance.push = Vec3::ZERO;
            // Wer aufsteht, steht. Wer springt oder fällt, ist in der Luft
            c.grounded = v.y == 0.0;
            c.stance.stood = c.grounded;
        }
        if let Some(v) = t.flight.filter(|_| !c.grounded && !c.stance.sliding) {
            let steer = t.ask.way() * 3.0 * me.s * self.dt;
            let v = (v + steer).clamp_length_max(v.length().max(3.0 * me.s));
            (c.vel, c.want) = (v, v);
        }
        if let Some(most) = me.most {
            c.want = c.want.clamp_length_max(most);
        }
        false
    }
    fn weigh(&mut self, i: usize, t: &mut Travel, me: &Me) {
        let c = self.entities[i].char.as_mut().unwrap();
        if !c.marks.asked {
            return;
        }
        let mut last = c.marks.last;
        let cx = Ctx::new(self, me);
        let report = t.measure(&self.entities[i].char.as_ref().unwrap().anim, &mut last, &cx);
        let c = self.entities[i].char.as_mut().unwrap();
        (c.marks.last, c.marks.report) = (last, report);
    }
    /// Ein Seil, an dem jemand hängt, zieht sofort mit, sonst rutschten die Hände darauf
    fn haul(&mut self, id: u32, load: super::cord::Load, wind: Vec3) {
        let Some(k) = self.index(id) else { return };
        let Some(mut c) = self.entities[k].rope.take() else { return };
        let feel = Touch { phys: &self.phys, height: self.height.as_deref(), own: id };
        c.step(self.entities[k].pos, Some(load), wind, self.dt, &feel);
        c.fresh = true;
        self.entities[k].rope = Some(c);
    }
    /// Freie Seile schwingen aus, danach folgen die Modelle ihren Punkten
    pub(crate) fn move_ropes(&mut self, wind: Vec3) {
        let mut from = 0;
        while let Some(k) = self.entities.next(from, CLIMB) {
            from = k + 1;
            let Some(mut c) = self.entities[k].rope.take() else { continue };
            let e = &self.entities[k];
            let (at, id) = (e.pos, e.id);
            let feel = Touch { phys: &self.phys, height: self.height.as_deref(), own: id };
            let near = at.distance(self.eye(at)) < 80.0;
            match std::mem::take(&mut c.fresh) {
                true => {}
                false if near => c.step(at, None, wind, self.dt, &feel),
                // Auch der Server ohne Bild muss wissen, wo ein Seil hängt
                false => c.far(at, self.dt, &feel),
            }
            self.entities[k].rope = Some(c);
        }
    }
}
impl Travel {
    /// Harte Landung: in die Knie
    fn crouch(&self, c: &mut Char) {
        if let Some(clip) = clips::find(&self.clips, "tr_land") {
            c.anim.play(clip, 0.06, 1.0, 0.0, false);
        }
    }
    /// Animation dieses Zustands als Ebene über der Grundhaltung
    fn pose(&mut self, c: &mut Char, f: &Frame) {
        let name = f.take.as_ref().map_or(f.clip, |t| &t.0.name);
        if name != self.clip {
            let new = f.take.as_ref().map(|t| t.0.clone()).or_else(|| clips::find(&self.clips, f.clip));
            if let Some(clip) = new {
                c.anim.play(clip, 0.16, f.pace, 0.0, true);
            } else if c.anim.current().is_some_and(|a| a.0 == self.clip) {
                c.anim.stop(0.22);
            }
            self.clip = name.into();
        } else if c.anim.current().is_some_and(|a| a.0 == self.clip) {
            let k = damp(6.0, 1.0 / 60.0);
            let v = c.anim.speed();
            c.anim.set_speed(v + (f.pace - v) * k);
        }
        if let Some((_, t)) = f.take.as_ref().filter(|_| c.anim.current().is_some_and(|a| a.0 == self.clip)) {
            // Die Aufnahme geht mit dem Weg, nicht nach der Uhr
            c.anim.set_speed(f.pace);
            c.anim.seek(*t);
        }
    }
}
