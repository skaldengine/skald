//! Figuren aus Teilen: jedes Teil dorthin zeichnen, wo sein Knochen gerade ist, und Knochen in der Welt finden.
use super::{
    Sprite,
    paint::{pose, spread},
    view::Easel,
};
use crate::world::{Entity, World};
use anyhow::{Context, Result};
use glam::{Mat2, Vec2, Vec3};
use skald_render::{Brush, SpriteGpu};
use skald_scene::flat2d::puppet::{Place, Puppet, Rig};

/// Wo die Figur steht, und wohin ein Punkt nach rechts und einer nach oben führt. `eye`: davon aus gemessen
pub(super) fn place(t: &Entity, s: &Sprite, texels: f32, eye: Vec2) -> [Vec2; 3] {
    let (p, k) = (pose(t, s, eye), per_point(s, texels));
    [p.at, p.x * k.x, p.y * k.y]
}
/// Dasselbe in einer 3D-Szene, in der Ebene des Bildes ab dem Fußpunkt
pub(super) fn stand(t: &Entity, s: &Sprite, texels: f32) -> [Vec2; 3] {
    let k = per_point(s, texels) * spread(t, s);
    [Vec2::ZERO, Vec2::X * k.x, Vec2::Y * k.y]
}
/// Meter je Punkt
fn per_point(s: &Sprite, texels: f32) -> Vec2 {
    let sheet = &s.drawn.sheet;
    let own = Vec2::splat(1.0 / sheet.texels.unwrap_or(texels));
    s.desc.size.map_or(own, |w| Vec2::from(w) / Vec2::from(sheet.size))
}
/// Ein Teil an seinem Platz: Zelle im Bogen, Mitte und halbe Kanten
pub(super) struct Posed {
    pub cell: usize,
    pub mid: Vec2,
    pub ax: Vec2,
    pub ay: Vec2,
}
/// Alle sichtbaren Teile von hinten nach vorn
pub(super) fn posed(s: &Sprite, p: &Puppet, [at, x, y]: [Vec2; 3]) -> Vec<Posed> {
    let (Some(rig), clips) = (&s.rig, &s.drawn.sheet.clips) else { return vec![] };
    let places = rig.places(p, &s.play, clips);
    let world = |v: Vec2| x * v.x + y * v.y;
    let one = |i: usize| {
        let (q, b) = (&p.parts[rig.shown(p, i, &s.play, clips)?], &places[p.parts[i].bone]);
        let m = b.m * Mat2::from_angle(q.angle);
        let (ax, ay) = (world(m.x_axis * q.half.x), world(m.y_axis * q.half.y));
        Some(Posed { cell: q.cell, mid: at + world(b.at + b.m * q.mid), ax, ay })
    };
    (0..p.parts.len()).filter_map(one).collect()
}
/// Rechtecke um alle Teile, in Metern ab dem Fußpunkt, ohne Lage und Größe des Dings
pub(super) fn boxes(s: &Sprite, p: &Puppet, texels: f32) -> Vec<[f32; 4]> {
    let k = per_point(s, texels);
    let all = posed(s, p, [Vec2::ZERO, Vec2::X * k.x, Vec2::Y * k.y]).into_iter();
    all.map(|q| (q.mid, q.ax.abs() + q.ay.abs())).map(|(m, r)| [m.x - r.x, m.y - r.y, m.x + r.x, m.y + r.y]).collect()
}
/// `g`: alles, was für jedes Teil gleich ist
pub(super) fn paint(e: &mut Easel, t: &Entity, s: &Sprite, p: &Puppet, brush: Brush, mut g: SpriteGpu) {
    let place = place(t, s, e.plane.desc.canvas.texels, e.at[s.layer]);
    let sheet = &s.drawn.sheet;
    // Auch mit ausgestreckten Armen nicht im Bild: nichts rechnen
    let reach = Vec2::from(sheet.size).length() * place[1].length().max(place[2].length()) * 1.5;
    if (place[0].abs() - e.half).max_element() > reach {
        return;
    }
    let all = posed(s, p, place);
    // Wind verböge jedes Teil für sich
    g.sway = 0.0;
    let edge = g.outline;
    // Erst alle Umrisse, darüber alle Teile, sonst läge der Umriss des einen auf dem anderen
    for line in [edge, 0].into_iter().skip((edge == 0) as usize) {
        g.outline = line;
        for q in &all {
            let c = sheet.atlas.cells[q.cell].map(|v| v as f32);
            g.cell = [c[0], c[1], c[0] + c[2], c[1] + c[3]];
            g.uv = g.cell;
            (g.pos, g.ax, g.ay) = (q.mid.into(), q.ax.into(), q.ay.into());
            e.put(s.layer, s.desc.order, t.pos.y, brush, g);
        }
    }
}

/// Eine Figur aus Teilen, ihr Zustand und ihr Bild
fn figure(e: &mut Entity) -> Result<(&Puppet, &mut Rig)> {
    let name = &e.name;
    let s = e.sprite.as_deref_mut().with_context(|| format!("'{name}' has no sprite"))?;
    let (Some(p), Some(r)) = (&s.drawn.sheet.puppet, s.rig.as_deref_mut()) else {
        anyhow::bail!("sprite '{}' has no bones, see [bone.name] in docs/en/2d.md", s.drawn.sheet.name)
    };
    Ok((p, r))
}
fn named<'a>(i: Option<usize>, what: &str, n: &str, all: impl Iterator<Item = &'a String>) -> Result<usize> {
    i.with_context(|| {
        let all: Vec<&str> = all.map(String::as_str).collect();
        format!("there is no {what} '{n}', only {}", all.join(", "))
    })
}
impl World {
    /// Anfang eines Knochens in der Welt und seine Drehung in Grad gegen die stehende Figur
    pub fn bone2(&self, id: u32, n: &str) -> Result<(Vec3, f32)> {
        let e = self.get(id).context("the entity no longer exists")?;
        let s = e.sprite.as_deref().with_context(|| format!("'{}' has no sprite", e.name))?;
        let sheet = &s.drawn.sheet;
        let (Some(p), Some(rig)) = (&sheet.puppet, &s.rig) else {
            anyhow::bail!("sprite '{}' has no bones, see [bone.name] in docs/en/2d.md", sheet.name)
        };
        let i = named(p.bone(n), "bone", n, p.bones.iter().map(|b| &b.name))?;
        let texels = self.texels2();
        let [at, x, y] = if self.is_flat() { place(e, s, texels, Vec2::ZERO) } else { stand(e, s, texels) };
        let b: Place = rig.places(p, &s.play, &sheet.clips)[i];
        let turned = b.m * Vec2::X;
        let turned = x * turned.x + y * turned.y;
        Ok((self.off(e, s, at + x * b.at.x + y * b.at.y), x.angle_to(turned).to_degrees()))
    }
    /// Einen Knochen zusätzlich drehen, in Grad gegen den Uhrzeiger, wenn die Figur nach rechts schaut
    pub fn turn2(&mut self, id: u32, n: &str, by: f32) -> Result<()> {
        let Some(e) = self.get_mut(id) else { return Ok(()) };
        let (p, rig) = figure(e)?;
        rig.add[named(p.bone(n), "bone", n, p.bones.iter().map(|b| &b.name))?] = by.to_radians();
        Ok(())
    }
    /// Wohin die Glieder aus `[reach.<n>]` greifen, `None`: wieder wie in der Bewegung
    pub fn reach2(&mut self, id: u32, n: &str, to: Option<Vec3>) -> Result<()> {
        let to = to.map(|p| match self.get(id).and_then(|e| Some((e, e.sprite.as_deref()?))) {
            Some((e, s)) => self.onto(e, s, p),
            None => p.truncate(),
        });
        let Some(e) = self.get_mut(id) else { return Ok(()) };
        let (p, rig) = figure(e)?;
        let i = p.reaches.iter().position(|r| r.name == n);
        rig.targets[named(i, "reach", n, p.reaches.iter().map(|r| &r.name))?] = to;
        Ok(())
    }
    /// Statt des Teils `n` das Bild eines anderen, `Some(None)`: keines, `None`: wieder das eigene
    pub fn wear2(&mut self, id: u32, n: &str, what: Option<Option<&str>>) -> Result<()> {
        let Some(e) = self.get_mut(id) else { return Ok(()) };
        let (p, rig) = figure(e)?;
        let of = |n: &str| named(p.part(n), "part", n, p.parts.iter().map(|p| &p.name));
        rig.worn[of(n)?] = what.map(|w| w.map(of).transpose()).transpose()?;
        Ok(())
    }
}
