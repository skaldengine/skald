//! Angriffe: scharfe Klingen und Glieder, und wen sie zwischen zwei Bildern treffen.
use crate::{
    phys::seg_seg,
    world::{Attack, Char, Entity, Event, World},
};
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};

/// Strecke: Anfang und Ende
type Seg = (Vec3, Vec3);

impl World {
    /// Klinge oder Glied scharf machen. Gibt die Nummer zurück, die im Treffer wiederkommt.
    pub fn start_attack(&mut self, id: u32, radius: Option<f32>, bone: Option<&str>) -> Result<u32> {
        let key = self.new_id();
        let e = self.get_mut(id).context("the character no longer exists")?;
        let s = e.scale.x;
        let c = e.char.as_mut().context("only characters can attack")?;
        let (from, to, r, b) = match bone {
            Some(b) => (
                Vec3::ZERO,
                Vec3::ZERO,
                radius.unwrap_or(0.4),
                Some(c.anim.rig.bone(b).with_context(|| format!("there is no bone '{b}'"))?),
            ),
            None => {
                let w = c.desc.weapon.as_ref().context("the character has no weapon")?;
                (
                    w.offset + Vec3::X * w.blade[0] * w.scale,
                    w.offset + Vec3::X * w.blade[1] * w.scale,
                    radius.unwrap_or(w.blade[2]) * s,
                    None,
                )
            }
        };
        c.attack = Some(Attack { key, from, to, radius: r, bone: b, last: None, done: vec![id] });
        Ok(key)
    }
    /// Klinge einer Figur in der Welt: Anfang und Spitze
    pub fn blade(&self, id: u32) -> Option<(Vec3, Vec3)> {
        let e = self.get(id)?;
        let c = e.char.as_ref()?;
        let w = c.desc.weapon.as_ref()?;
        let m = c.anim.weapon[1] * Mat4::from_scale(e.scale);
        Some((
            m.transform_point3(w.offset + Vec3::X * w.blade[0] * w.scale),
            m.transform_point3(w.offset + Vec3::X * w.blade[1] * w.scale),
        ))
    }

    pub(super) fn attacks(&mut self, chars: &[usize]) {
        for &i in chars {
            let e = &self.entities[i];
            let c = e.char.as_ref().unwrap();
            let Some(a) = &c.attack else { continue };
            let seg = a.edge(e, c);
            let last = a.last.unwrap_or(seg);
            let targets = chars.iter().map(|j| &self.entities[*j]).filter(|t| !a.done.contains(&t.id));
            let hits: Vec<_> =
                targets.filter_map(|t| a.sweep(last, seg, e.pos, t).map(|(pos, dir)| (t.id, pos, dir))).collect();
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
impl Attack {
    /// Lage der Schneide oder des Glieds in der Welt
    fn edge(&self, e: &Entity, c: &Char) -> Seg {
        match self.bone {
            Some(b) => {
                let (q, p) = c.anim.global[b];
                (p, p + q * Vec3::new(0.0, -0.05, 0.0))
            }
            None => {
                let m = c.anim.weapon[1] * Mat4::from_scale(e.scale);
                (m.transform_point3(self.from), m.transform_point3(self.to))
            }
        }
    }
    /// Klingen zwischen zwei Bildern als überstrichene Fläche prüfen, damit schnelle Hiebe nichts überspringen.
    /// Gibt Ort und Richtung des ersten Treffers zurück. `from`: Standort des Angreifers.
    fn sweep(&self, last: Seg, now: Seg, from: Vec3, t: &Entity) -> Option<(Vec3, Vec3)> {
        let c = t.char.as_ref().unwrap();
        if !c.hurtable || !t.visible {
            return None;
        }
        let n = ((last.1.distance(now.1) / self.radius.max(0.05)).ceil() as usize).clamp(1, 16);
        for k in 1..=n {
            let u = k as f32 / n as f32;
            let (p, q) = (last.0.lerp(now.0, u), last.1.lerp(now.1, u));
            for (x, y, r) in &c.hurt {
                let (d, at) = seg_seg(p, q, c.anim.global[*x].1, c.anim.global[*y].1);
                if d < self.radius + r * t.scale.x {
                    let tip = at + (p.lerp(q, 0.7) - at).normalize_or_zero() * r * t.scale.x;
                    return Some((tip, (now.1 - last.1).normalize_or((t.pos - from).normalize_or(Vec3::Y))));
                }
            }
        }
        None
    }
}
