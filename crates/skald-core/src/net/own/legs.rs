//! Eine Figur auf Beinen: ihr Stand beim Server und wie sie hier nach derselben Eingabe stand.
use super::super::stage::{Name, Stage};
use crate::{
    anim::Kept,
    traverse::{Seed, Travel},
    world::{Char, Stance, World},
};
use glam::Vec3;
use skald_net::bits::{Bad, Got, Reader, Writer};

/// Weiter weg ist niemand, Meter, und schneller auch nicht, m/s
const WILD: [f32; 2] = [2e6, 2e3];

/// Stand beim Server, ungerundet
#[derive(Clone, Debug)]
pub struct Pin {
    pos: Vec3,
    vel: Vec3,
    push: Vec3,
    vy: f32,
    yaw: f32,
    grounded: bool,
    /// Ein Tier, das schwimmt, und wer fliegt
    lift: [bool; 2],
    root_scale: f32,
    clip: Option<(String, f32, f32, bool)>,
    base: String,
    /// Woran sie hängt, klettert oder schwimmt, und wie das Ding dazu auf der Leitung heißt
    travel: Option<(Seed, Option<Name>)>,
}
/// Zustand ihrer Fortbewegung, 0 = auf eigenen Füßen
fn tag(c: &Char) -> u8 {
    if c.marks.far != 0 { c.marks.far } else { c.travel.as_ref().map_or(0, |t| t.tag()) }
}
impl Pin {
    pub fn of(w: &World, ent: u32, stage: &Stage) -> Option<Self> {
        let e = w.get(ent)?;
        let c = e.char.as_deref()?;
        let clip = c.anim.running().map(|p| (p.name.to_string(), p.t, p.speed, p.hold));
        Some(Self {
            pos: e.pos,
            vel: c.vel,
            push: c.stance.push,
            vy: c.vy,
            yaw: c.yaw,
            grounded: c.grounded,
            lift: [c.stance.float, c.stance.fly],
            root_scale: c.root_scale,
            clip,
            base: c.anim.base.name.clone(),
            travel: c.travel.as_ref().map(|t| {
                let s = t.seed();
                let name = Some(s.on).filter(|on| *on != 0).and_then(|on| stage.name_of(w, on));
                (s, name)
            }),
        })
    }
    fn tag(&self) -> u8 {
        self.travel.as_ref().map_or(0, |t| t.0.tag)
    }
    pub fn write(&self, w: &mut Writer) {
        self.pos.to_array().iter().for_each(|v| w.float(*v));
        for v in [self.vel, self.push] {
            w.bit(v != Vec3::ZERO);
            if v != Vec3::ZERO {
                v.to_array().iter().for_each(|v| w.float(*v));
            }
        }
        w.float(self.vy);
        w.float(self.yaw);
        w.float(self.root_scale);
        w.bit(self.grounded);
        self.lift.iter().for_each(|b| w.bit(*b));
        w.text(&self.base);
        w.bit(self.clip.is_some());
        if let Some((name, t, speed, hold)) = &self.clip {
            w.text(name);
            w.float(*t);
            w.float(*speed);
            w.bit(*hold);
        }
        w.bit(self.travel.is_some());
        if let Some((s, name)) = &self.travel {
            w.put(s.tag as u32, 5);
            w.put(s.at.len() as u32, 5);
            s.at.iter().for_each(|v| w.float(*v));
            w.bit(name.is_some());
            name.iter().for_each(|n| n.write(w));
        }
    }
    pub fn read(r: &mut Reader) -> Got<Self> {
        let vec = |r: &mut Reader| Ok(Vec3::new(r.float()?, r.float()?, r.float()?));
        let some = |r: &mut Reader| if r.bit()? { vec(r) } else { Ok(Vec3::ZERO) };
        let (pos, vel, push) = (vec(r)?, some(r)?, some(r)?);
        let (vy, yaw, root_scale) = (r.float()?, r.float()?, r.float()?);
        if pos.abs().max_element() > WILD[0] || vel.length().max(push.length()).max(vy.abs()) > WILD[1] {
            return Err(Bad("a figure"));
        }
        let (grounded, lift, base) = (r.bit()?, [r.bit()?, r.bit()?], r.text(200)?);
        let clip = if r.bit()? { Some((r.text(200)?, r.float()?, r.float()?, r.bit()?)) } else { None };
        let travel = if r.bit()? { Some(seed(r)?) } else { None };
        Ok(Self { pos, vel, push, vy, yaw, grounded, lift, root_scale, clip, base, travel })
    }
}
fn seed(r: &mut Reader) -> Got<(Seed, Option<Name>)> {
    let (tag, n) = (r.get(5)? as u8, r.get(5)? as usize);
    if tag >= Seed::TAGS || n > Seed::MOST {
        return Err(Bad("a figure that climbs in an unknown way"));
    }
    let at = (0..n).map(|_| r.float()).collect::<Got<_>>()?;
    let name = if r.bit()? { Some(Name::read(r)?) } else { None };
    Ok((Seed { tag, on: 0, at }, name))
}
/// Wie sie nach einer Eingabe hier stand
pub struct Then {
    pos: Vec3,
    vel: Vec3,
    want: Vec3,
    vy: f32,
    yaw: f32,
    grounded: bool,
    root_scale: f32,
    stance: Stance,
    kept: Kept,
    tag: u8,
    travel: Option<Box<Travel>>,
}
impl Then {
    pub fn of(w: &World, ent: u32) -> Option<Self> {
        let e = w.get(ent)?;
        let c = e.char.as_deref()?;
        Some(Self {
            pos: e.pos,
            vel: c.vel,
            want: c.want,
            vy: c.vy,
            yaw: c.yaw,
            grounded: c.grounded,
            root_scale: c.root_scale,
            stance: c.stance.clone(),
            kept: c.anim.keep(),
            tag: tag(c),
            travel: c.travel.clone(),
        })
    }
    pub fn off(&self, p: &Pin) -> f32 {
        self.pos.distance(p.pos)
    }
    /// Hing sie hier noch, während sie beim Server schon am Boden stand?
    pub fn hangs(&self, p: &Pin) -> bool {
        !self.grounded && p.grounded
    }
    /// Hätte es der Server genauso gerechnet?
    pub fn agrees(&self, p: &Pin) -> bool {
        let clip = match (self.kept.running(), &p.clip) {
            (Some((a, t)), Some((b, u, ..))) => a == b && (t - u).abs() < 0.1,
            (None, None) => true,
            _ => false,
        };
        // Im Wasser trägt die Welle jeden ein wenig anders
        let wet = p.lift[0] || self.travel.as_ref().is_some_and(|t| t.afloat());
        let near = if wet { 0.08 } else { 0.02 };
        clip && self.kept.base() == p.base
            && self.tag == p.tag()
            && self.stance.fly == p.lift[1]
            && self.off(p) < near
            && (self.vy - p.vy).abs() < 0.3
            && self.vel.distance(p.vel) < 0.3
            && ((self.yaw - p.yaw + 180.0).rem_euclid(360.0) - 180.0).abs() < 1.0
    }
}
/// Die Figur so hinstellen, wie der Server sie hatte
pub fn put(w: &mut World, ent: u32, p: &Pin, then: Option<&Then>, stage: &Stage) {
    let seed = p.travel.as_ref().map(|(s, name)| {
        let on = name.and_then(|n| stage.find(w, n)).unwrap_or(0);
        Seed { on, ..s.clone() }
    });
    let clip = p.clip.as_ref().and_then(|c| w.clip(ent, &c.0).ok());
    let base = w.clip(ent, &p.base).ok();
    let Some(e) = w.get_mut(ent) else { return };
    let Some(c) = &mut e.char else { return };
    match then {
        Some(s) => {
            c.stance = s.stance.clone();
            c.stance.shift(p.pos - s.pos);
            c.want = s.want;
            c.root_scale = s.root_scale;
            c.anim.restore(&s.kept);
            // Schaltet das Skript das Klettern erst jetzt ein oder aus, bleibt es dabei
            if let (Some(t), Some(old)) = (&mut c.travel, &s.travel) {
                let opts = t.opts;
                t.clone_from(old);
                t.opts = opts;
            }
        }
        None => c.stance = Stance { rope: p.pos, last: p.pos, stood: p.grounded, ..Default::default() },
    }
    c.stance.push = p.push;
    [c.stance.float, c.stance.fly] = p.lift;
    e.pos = p.pos;
    (c.vel, c.vy, c.yaw, c.grounded, c.root_scale) = (p.vel, p.vy, p.yaw, p.grounded, p.root_scale);
    if let Some(b) = base {
        c.anim.set_base(b);
    }
    let same = c.anim.running().map(|r| r.name.to_string()) == p.clip.as_ref().map(|c| c.0.clone());
    match (&p.clip, clip) {
        (Some((_, t, speed, hold)), Some(clip)) if !same => c.anim.play(clip, 0.1, *speed, *t, *hold),
        (Some((_, t, speed, _)), _) => {
            c.anim.seek(*t);
            c.anim.set_speed(*speed);
        }
        (None, _) if !same => c.anim.stop(0.15),
        _ => {}
    }
    w.resume(ent, seed.as_ref());
}
