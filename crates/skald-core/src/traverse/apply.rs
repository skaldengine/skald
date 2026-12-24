//! Ein Schritt Fortbewegung in der Welt: die Figur herausnehmen, sie entscheiden lassen, das Ergebnis zurückschreiben.
//! Danach die Haltung dazu, auch nach mehreren Schritten nur einmal je Bild.
use super::{
    Frame, Travel,
    check::Report,
    clips,
    ctx::{Ctx, Me, damp, level},
    limb::FOOT,
};
use crate::{
    anim::{Hold, Input},
    phys::Moved,
    world::{Char, Event, World},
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
    /// Halt nach der letzten Eingabe, wenn sie je Eingabe geht
    pub(crate) held: Option<Box<Held>>,
    /// Der Server hält sie in diesem Zustand, und hier fehlt etwas dazu: Sie bleibt, wo er sie zeigt. 0 = nichts davon
    pub(crate) far: u8,
}
/// Womit ein Schritt an einem Halt endete
#[derive(Clone)]
pub(crate) struct Held {
    hold: Option<Hold>,
    afloat: f32,
    placed: bool,
    vel: Vec3,
    /// Größe gegenüber einem Menschen
    s: f32,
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
        let Some(h) = self.travel(i, false) else { return false };
        self.stay(i, &h, look, wind);
        true
    }
    /// Ein Stück weiter, noch ohne Haltung. `None`: Sie geht auf eigenen Füßen. `late`: Was in diesem Bild umzog, hat sie
    /// schon mitgenommen
    pub(crate) fn travel(&mut self, i: usize, late: bool) -> Option<Held> {
        let e = &mut self.entities[i];
        // Ein Skript hat sie versetzt: Was sie dort hielt, holt sie nicht zurück
        if let Some(c) = &mut e.char
            && c.travel.as_ref().is_some_and(|t| t.attached() && !t.afloat())
            && c.stance.last.distance_squared(e.pos) > 1.0
        {
            c.unhand(true);
        }
        let mut t = e.char.as_mut()?.travel.take()?;
        let mut me = Me::read(&self.entities[i]);
        if t.strides {
            let c = self.entities[i].char.as_ref().unwrap();
            t.brace(&mut me, c);
        }
        // Bilder ohne Eingabe holt sie jetzt nach
        let owed = t.owed.take().map(|o| self.phys.moved_of(o.id).map_or(o, |m| Moved::of(m.id, o.from, m.to)));
        let cx = Ctx { new: late, owed, ..Ctx::new(self, &me) };
        let was = t.attached();
        let f = t.run(&mut me, &cx);
        t.body = match f.hold.filter(|h| !h.walks) {
            Some(h) => h.body,
            None => Quat::from_rotation_y(me.yaw.to_radians()),
        };
        let after = me.clone();
        if let Some((id, load)) = f.pull {
            self.haul(id, load);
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
        let held = if on {
            Some(self.hold_on(i, &after, &f))
        } else {
            self.set_free(i, &after, &f, was, &t);
            None
        };
        t.ask = Default::default();
        self.entities[i].char.as_mut().unwrap().travel = Some(t);
        if was && !on {
            self.weigh(i);
        }
        held
    }
    /// Die Figur ist da, wo ihr Halt sie hinstellt
    fn hold_on(&mut self, i: usize, me: &Me, f: &Frame) -> Held {
        let e = &mut self.entities[i];
        (e.pos, e.rot) = (me.pos, Quat::from_rotation_y(me.yaw.to_radians()));
        let c = e.char.as_mut().unwrap();
        (c.yaw, c.vel, c.vy) = (me.yaw, level(me.vel), 0.0);
        (c.stance.last, c.stance.rope, c.stance.push) = (me.pos, me.pos, Vec3::ZERO);
        (c.stance.on, c.stance.sliding, c.stance.stood) = (0, false, false);
        c.grounded = f.placed;
        if f.placed {
            (c.stance.stood, c.stance.normal) = (true, Vec3::Y);
        } else if let Some(h) = f.hold {
            c.marks.lean = Some(Quat::from_rotation_y(-me.yaw.to_radians()) * h.body);
        }
        Held { hold: f.hold, afloat: f.afloat, placed: f.placed, vel: me.vel, s: me.s }
    }
    /// Haltung an diesem Halt
    pub(crate) fn stay(&mut self, i: usize, held: &Held, look: Option<Vec3>, wind: Vec3) {
        let dt = self.dt;
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        if held.placed {
            c.marks.hands = held.hold;
            self.pose(i, true, held.vel, look, wind);
            self.entities[i].char.as_mut().unwrap().marks.hands = None;
        } else if let Some(h) = held.hold {
            let input = Input {
                pos: e.pos + c.slip + pivot(h.body, held.s),
                yaw: c.yaw,
                scale: e.scale.x,
                vel: held.vel,
                look,
                wind: if held.afloat > 0.5 { Vec3::ZERO } else { wind },
                airborne: true,
                second: 0.115,
                hold: Some(h),
                afloat: held.afloat,
                ..Default::default()
            };
            let low = e.pos.y - 1e4;
            c.anim.solve(&input, dt, &|_, _| (low, Vec3::Y), None);
        }
        self.weigh(i);
    }
    /// Auf eigenen Füßen: Sprünge und kleine Hilfen, den Rest macht das Laufen
    fn set_free(&mut self, i: usize, me: &Me, f: &Frame, was: bool, t: &Travel) {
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
    }
    fn weigh(&mut self, i: usize) {
        let c = self.entities[i].char.as_mut().unwrap();
        if !c.marks.asked {
            return;
        }
        let (Some(mut t), mut last) = (c.travel.take(), c.marks.last) else { return };
        let me = Me::read(&self.entities[i]);
        let cx = Ctx::new(self, &me);
        let report = t.measure(&self.entities[i].char.as_ref().unwrap().anim, &mut last, &cx);
        let c = self.entities[i].char.as_mut().unwrap();
        (c.marks.last, c.marks.report, c.travel) = (last, report, Some(t));
    }
}
impl Travel {
    /// Schultern und Hüften aus der Lage des Leibs allein. Mehrere Schritte in einem Bild sähen sonst alle dieselbe alte
    /// Haltung, und beim Server und beim Mitspieler nicht einmal die gleiche
    fn brace(&self, me: &mut Me, c: &Char) {
        let hip = Vec3::Y * HIP * me.s;
        for (k, r) in me.root.iter_mut().enumerate() {
            // Wer sich festhält, zieht die Schultern hoch
            let raised = if k < FOOT && self.attached() { 0.05 * me.s } else { 0.0 };
            r.0 = hip + self.body * (c.anim.from_hip(k) * me.s / c.anim.rig.unit().max(1e-3) + Vec3::Y * raised);
        }
    }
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
