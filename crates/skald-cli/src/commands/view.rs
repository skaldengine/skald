//! Angaben zur Kamera, die mehrere Befehle gemeinsam haben, und die Ansicht, die daraus entsteht.
use super::args::{Arg, Args, Kind::*, may};
use crate::{
    engine::{Engine, Eye},
    see::name::find,
};
use anyhow::{Context, Result};
use glam::Vec3;

pub const VIEW: &[Arg] = &[
    may(
        "at",
        Text,
        "Frame this entity of the scene: a name like boss, a model, or model#id as describe and inspect print it. \
         With :bone only the area around that bone, for example held:head",
    ),
    may(
        "side",
        Text,
        "Side to look at 'at' from: front, back, left, right, top, drei (oblique, default) or an angle in degrees",
    ),
    may("dist", Num, "Distance to 'at' as a multiple of its size, default 1"),
    may("cam", Vec3, "Camera position x,y,z"),
    may("target", Vec3, "Point to look at x,y,z"),
    may("fov", Num, "Field of view in degrees"),
    may(
        "debug",
        Num,
        "Debug view: 1 colour, 2 normals, 3 roughness/metal/snow as red/green/blue, 4 received light, \
         5 occlusion, 6 distance, 7 clusters, 8 skeletons with foot contacts and paths, \
         9 movement (colour = direction), 10 what the movement does not explain, 11 light cache, \
         12 how often each of its cells was measured, 13 light field",
    ),
];

/// Kamera aus den Angaben. `None`: nichts angegeben.
pub fn view(e: &Engine, a: &Args) -> Result<Option<Eye>> {
    let mut o = Eye {
        pos: a.floats("cam")?.map(Vec3::from),
        target: a.floats("target")?.map(Vec3::from),
        fov: a.num("fov"),
        debug: a.num("debug").unwrap_or(0.0) as u32,
    };
    if let Some(at) = a.text("at") {
        let sight = sight(e, at)?;
        let fov = o.fov.unwrap_or(32.0);
        let pos = sight.camera(e, a.text("side").unwrap_or("drei"), fov, a.num("dist").unwrap_or(1.0))?;
        (o.pos, o.target, o.fov) = (o.pos.or(Some(pos)), o.target.or(Some(sight.center)), Some(fov));
    }
    Ok((o.free() || o.debug != 0).then_some(o))
}

/// Ansicht schräg von vorn auf ein Ding, `dist` mal so weit weg, wie es groß ist
pub fn frame(e: &Engine, at: &str, dist: f32) -> Result<Eye> {
    let (s, fov) = (sight(e, at)?, 32.0);
    Ok(Eye { pos: Some(s.camera(e, "drei", fov, dist)?), target: Some(s.center), fov: Some(fov), debug: 0 })
}

/// Was ins Bild soll: Mitte, Umkreis und Blickrichtung des Dings in Grad
struct Sight {
    center: Vec3,
    radius: f32,
    yaw: f32,
}
/// `name` oder `name:knochen` in der Szene suchen
fn sight(e: &Engine, at: &str) -> Result<Sight> {
    let w = e.game.world.borrow();
    let (name, bone) = at.split_once(':').map_or((at, None), |(n, b)| (n, Some(b)));
    let have = || w.entities.iter().map(|e| e.name.as_str()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
    let x = find(&w, name).with_context(|| format!("'{name}' does not exist. Available: {}", have()))?;
    let (mut center, mut radius) = e.a.models.get(&x.model).map_or((Vec3::ZERO, 0.5), |m| (m.center, m.radius));
    center = x.xform().transform_point3(center);
    radius *= x.scale.max_element();
    if let Some(b) = bone {
        let own = || x.char.as_ref().and_then(|c| c.anim.bone_pos(b));
        center = match &x.sprite {
            Some(_) => {
                let p = w.bone2(x.id, b)?.0;
                if w.is_flat() { Vec3::new(p.x, p.y, x.pos.z) } else { p }
            }
            None => own().with_context(|| format!("'{name}' has no bone '{b}'"))?,
        };
        radius *= 0.22;
    }
    if let (Some(s), None) = (&x.sprite, bone) {
        // Die Mitte des Bildes statt der eines Modells
        let sheet = &s.drawn.sheet;
        let texels = sheet.texels.unwrap_or(w.texels2());
        let size = s.desc.size.unwrap_or(sheet.size.map(|v| v / texels));
        // In 3D dreht es sich um seinen Fußpunkt zur Kamera, dort zählt nur die Höhe
        let side = if w.is_flat() { 0.5 - sheet.foot[0] / sheet.size[0] } else { 0.0 };
        let up = Vec3::new(side, sheet.foot[1] / sheet.size[1] - 0.5, 0.0);
        center = x.pos + up * Vec3::new(size[0], size[1], 0.0) * x.scale;
        radius = size[0].max(size[1]) * 0.5 * x.scale.max_element();
    }
    let yaw = x.char.as_ref().map_or_else(|| x.rot.to_euler(glam::EulerRot::YXZ).0.to_degrees(), |c| c.yaw);
    Ok(Sight { center, radius, yaw })
}
impl Sight {
    /// Platz der Kamera, von dem aus alles ins Bild passt, nie unter dem Boden
    fn camera(&self, e: &Engine, side: &str, fov: f32, dist: f32) -> Result<Vec3> {
        let (turn, up) = match side {
            "front" => (0.0, 0.08),
            "back" => (180.0, 0.08),
            "left" => (90.0, 0.08),
            "right" => (-90.0, 0.08),
            "top" => (0.0, 12.0),
            "drei" => (-35.0, 0.22),
            s => (s.parse::<f32>().context("side: expected front, back, left, right, top, drei or degrees")?, 0.15),
        };
        if e.game.world.borrow().is_flat() {
            // Nur von vorn, und nie so nah, dass man nichts mehr drumherum sieht
            let high = (self.radius * 4.0 * dist).max(1.0);
            return Ok(self.center + Vec3::Z * (high * 0.5 / (fov.to_radians() * 0.5).tan()));
        }
        let y = (self.yaw + turn).to_radians();
        let dir = Vec3::new(-y.sin(), up, -y.cos()).normalize();
        let mut p = self.center + dir * (self.radius / (fov.to_radians() * 0.5).sin() * dist);
        p.y = p.y.max(e.game.world.borrow().ground(p.x, p.z) + 0.15);
        Ok(p)
    }
}
