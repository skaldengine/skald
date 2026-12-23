//! Ein Läufer in 2D: sein Stand beim Server und wie er hier nach derselben Eingabe stand. Auf einem geteilten Ding zählt,
//! wo er darauf steht, denn das Ding selbst ist hier noch dort, wo es beim Server vor einem Augenblick war.
use super::super::stage::Stage;
use crate::world::World;
use glam::Vec2;
use skald_net::bits::{Bad, Got, Reader, Writer};

/// Weiter weg und schneller ist niemand
const WILD: [f32; 2] = [2e6, 2e3];

#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pos: Vec2,
    vel: Vec2,
    gravity: f32,
    slope: f32,
    wall: i32,
    /// Bewegung seines Bildes, 0 = er hat keines
    clip: u32,
    /// Nummer des geteilten Dings, auf dem er steht, und wo darauf
    on: Option<(u16, Vec2)>,
    ground: bool,
    thin: bool,
    ceiling: bool,
    drop: bool,
    flip: bool,
}
impl Pin {
    /// Nur wer je Eingabe geht, lässt sich voraussehen. `rides`: Mit dem Boden ist er in diesem Bild schon mitgefahren
    pub fn of(w: &World, ent: u32, stage: &Stage, rides: bool) -> Option<Self> {
        let e = w.get(ent)?;
        let b = e.body2.as_deref().filter(|b| b.ahead.is_some())?;
        let (m, pos) = (b.mover.as_ref()?, e.pos.truncate());
        let floor = |id: u32| {
            let (f, net) = (w.get(id)?, stage.live.get(&id)?.net);
            let at = if rides { f.pos } else { f.prev.w_axis.truncate() };
            Some((net, pos - at.truncate()))
        };
        Some(Self {
            pos,
            vel: m.vel,
            gravity: b.desc.gravity,
            slope: m.slope,
            wall: m.wall as i32,
            clip: e.sprite.as_ref().map_or(0, |s| s.play.clip as u32 + 1),
            on: Some(m.on).filter(|id| m.ground && *id != 0).and_then(floor),
            ground: m.ground,
            thin: m.thin,
            ceiling: m.ceiling,
            drop: m.drop,
            flip: e.sprite.as_ref().is_some_and(|s| s.desc.flip),
        })
    }
    pub fn write(&self, w: &mut Writer) {
        for v in [self.pos.x, self.pos.y, self.vel.x, self.vel.y, self.gravity] {
            w.float(v);
        }
        w.bit(self.slope != 0.0);
        if self.slope != 0.0 {
            w.float(self.slope);
        }
        w.signed(self.wall);
        w.small(self.clip);
        for b in [self.ground, self.thin, self.ceiling, self.drop, self.flip, self.on.is_some()] {
            w.bit(b);
        }
        if let Some((net, at)) = self.on {
            w.put(net as u32, 16);
            w.float(at.x);
            w.float(at.y);
        }
    }
    pub fn read(r: &mut Reader) -> Got<Self> {
        let pos = Vec2::new(r.float()?, r.float()?);
        let vel = Vec2::new(r.float()?, r.float()?);
        if pos.abs().max_element() > WILD[0] || vel.length() > WILD[1] {
            return Err(Bad("a figure"));
        }
        let gravity = r.float()?;
        let slope = if r.bit()? { r.float()? } else { 0.0 };
        let (wall, clip) = (r.signed()?.clamp(-1, 1), r.small()?);
        let (ground, thin, ceiling, drop, flip) = (r.bit()?, r.bit()?, r.bit()?, r.bit()?, r.bit()?);
        let on = if r.bit()? { Some((r.get(16)? as u16, Vec2::new(r.float()?, r.float()?))) } else { None };
        if on.is_some_and(|(_, at)| at.abs().max_element() > WILD[0]) || gravity.abs().max(slope.abs()) > WILD[1] {
            return Err(Bad("a figure"));
        }
        Ok(Self { pos, vel, gravity, slope, wall, clip, on, ground, thin, ceiling, drop, flip })
    }
    /// So weit liegen beide auseinander
    pub fn off(&self, p: &Pin) -> f32 {
        match (self.on, p.on) {
            (Some(a), Some(b)) if a.0 == b.0 => a.1.distance(b.1),
            _ => self.pos.distance(p.pos),
        }
    }
    /// Hätte es der Server genauso gerechnet?
    pub fn agrees(&self, p: &Pin) -> bool {
        self.off(p) < 0.02
            && self.vel.distance(p.vel) < 0.3
            && (self.gravity - p.gravity).abs() < 0.05
            && self.on.map(|o| o.0) == p.on.map(|o| o.0)
            && (self.ground, self.drop, self.flip, self.clip) == (p.ground, p.drop, p.flip, p.clip)
    }
}
/// Den Läufer so hinstellen, wie der Server ihn hatte
pub fn put(w: &mut World, ent: u32, p: &Pin, stage: &Stage) {
    w.ahead2(ent, true);
    // Mit dem Boden fährt er erst nach seinen Eingaben weiter
    let floor = p.on.and_then(|(net, by)| {
        let id = *stage.nets.get(&net)?;
        Some((id, w.get(id)?.prev.w_axis.truncate().truncate() + by))
    });
    let (on, at) = floor.unwrap_or((0, p.pos));
    let Some(e) = w.get_mut(ent) else { return };
    e.pos = at.extend(e.pos.z);
    if let Some(b) = e.body2.as_deref_mut() {
        b.desc.gravity = p.gravity;
        if let Some(m) = &mut b.mover {
            (m.vel, m.slope, m.wall, m.on) = (p.vel, p.slope, p.wall as f32, on);
            (m.ground, m.thin, m.ceiling, m.drop) = (p.ground, p.thin, p.ceiling, p.drop);
        }
    }
    if let Some(s) = &mut e.sprite {
        s.desc.flip = p.flip;
        let clip = p.clip.checked_sub(1).filter(|c| *c as usize != s.play.clip);
        let name = clip.and_then(|c| s.drawn.sheet.clips.get(c as usize)).map(|c| c.name.clone());
        if let Some(n) = name {
            // Es gibt sie, eben kam ihr Name aus demselben Bogen
            let _ = s.go(&n, None, false);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_in_2d_survives_the_line_and_stays_small() {
        let p = Pin {
            pos: Vec2::new(120.5, -3.25),
            vel: Vec2::new(7.0, -11.5),
            gravity: 1.35,
            slope: 0.5,
            wall: -1,
            clip: 4,
            on: Some((513, Vec2::new(0.4, 0.2))),
            ground: true,
            thin: true,
            ceiling: false,
            drop: false,
            flip: true,
        };
        let mut w = Writer::new();
        p.write(&mut w);
        let b = w.done();
        assert!(b.len() < 40, "{} bytes", b.len());
        let q = Pin::read(&mut Reader::new(&b)).unwrap();
        assert!(q == p && p.agrees(&q));
        // Wo das Ding gerade ist, auf dem beide gleich stehen, ist einerlei
        let far = Pin { pos: Vec2::ZERO, ..p.clone() };
        assert!(p.agrees(&far) && p.off(&far) < 0.001);
        assert!(!p.agrees(&Pin { on: None, ..p.clone() }) && !p.agrees(&Pin { ground: false, ..p.clone() }));
        // Auch von einem Ding aus steht niemand am Ende der Welt, und niemand fällt dorthin
        for wild in [Pin { on: Some((513, Vec2::splat(1e30))), ..p.clone() }, Pin { gravity: 1e30, ..p.clone() }] {
            let mut w = Writer::new();
            wild.write(&mut w);
            assert!(Pin::read(&mut Reader::new(&w.done())).is_err());
        }
        // Halb angekommen ist nichts
        assert!((0..b.len()).all(|n| Pin::read(&mut Reader::new(&b[..n])).is_err()));
    }
}
