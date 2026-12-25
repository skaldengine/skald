//! Was ein loses Teil an Wasser verdrängt: Sein Inneres ist in gleich große Zellen geteilt, jede drückt für sich nach
//! oben. Daraus folgen Tiefgang, Schräglage und Aufrichten von selbst, für Kisten, Fässer und Boote gleichermaßen.
use super::{
    Phys, V, g,
    layer::{LIGHT, MAN, group},
    pose, v,
};
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;
pub use skald_scene::BoatDesc;

/// Ungefähr so viele Zellen hat ein Teil
const CELLS: f32 = 40.0;

fn corners(d: &BoatDesc) -> Vec<V> {
    let [l, _, h] = d.size;
    let mut p = vec![];
    for k in 0..=8 {
        let t = k as f32 / 4.0 - 1.0;
        let (x, z, lift) = (d.half(t), t * l * 0.5, h * 0.35 * t.abs().powi(4));
        for (s, w, y) in
            [(1.0, 1.0, h * 0.5), (-1.0, 1.0, h * 0.5), (1.0, 0.6, lift - h * 0.5), (-1.0, 0.6, lift - h * 0.5)]
        {
            p.push(v(d.offset + Vec3::new(x * s * w, y, z)));
        }
    }
    p
}
/// Ruder und Riemen, −1 bis 1. Rechts ist positiv
#[derive(Clone, Copy, Debug, Default)]
pub struct Helm {
    pub power: f32,
    pub rudder: f32,
    /// Leine: woran und wie lang
    pub moor: Option<(Vec3, f32)>,
}
#[derive(Clone)]
pub struct Hull {
    /// Mitten der Zellen im Teil
    pub cells: Vec<Vec3>,
    /// Rauminhalt einer Zelle und ihre halbe Höhe
    pub volume: f32,
    pub half: f32,
    /// Wie weit jede Zelle im letzten Bild unter Wasser lag
    pub under: Vec<f32>,
    pub radius: f32,
    pub boat: Option<(BoatDesc, Helm)>,
    /// Auftrieb im letzten Bild, um Schlafendes schlafen zu lassen
    pub lift: f32,
    /// So hoch hat das Teil den Spiegel um sich herum selbst gedrückt. Davon wird es nicht wieder gehoben, sonst
    /// schaukeln sich beide auf
    pub own: f32,
    /// Wo es zuletzt im Wasser lag
    pub last: Vec3,
    /// Gerade erst da: Was schon im Wasser liegt, hat es längst verdrängt
    pub fresh: bool,
    /// Spiegel und Strömung an seinem Ort, als es zuletzt gerechnet wurde
    pub calm: Option<(f32, Vec3)>,
    pub dry: bool,
}
impl Hull {
    pub(super) fn new(c: &Collider) -> Self {
        let own = c.position_wrt_parent().copied().unwrap_or(Pose::IDENTITY);
        let b = c.shape().compute_local_aabb();
        let (lo, size) = (g(b.mins), g(b.maxs) - g(b.mins));
        let volume = c.volume().max(1e-6);
        // Rauminhalt des Quaders je Zelle so, dass die gewünschte Zahl in die Form fällt
        let edge = (volume / CELLS).cbrt();
        let n = (size / edge).round().clamp(Vec3::splat(2.0), Vec3::splat(24.0));
        let step = size / n;
        let mut cells = vec![];
        for k in 0..(n.x * n.y * n.z) as usize {
            let (x, y) = (k % n.x as usize, k / n.x as usize % n.y as usize);
            let p = lo + (Vec3::new(x as f32, y as f32, (k / (n.x * n.y) as usize) as f32) + 0.5) * step;
            if c.shape().contains_local_point(v(p)) {
                cells.push(g(own * v(p)));
            }
        }
        if cells.is_empty() {
            cells.push(g(own.translation));
        }
        // Eine Scheibe ohne Dicke taucht trotzdem nach und nach ein
        let half = (step.y * 0.5).max(1e-3);
        Self {
            volume: volume / cells.len() as f32,
            half,
            under: vec![0.0; cells.len()],
            radius: (size.x + size.z) * 0.25,
            cells,
            boat: None,
            lift: 0.0,
            own: 0.0,
            last: Vec3::ZERO,
            fresh: true,
            calm: None,
            dry: false,
        }
    }
    /// Bruchstück aus vielen Formen oder Glied: eine Zelle je Form
    pub(super) fn of_parts<'a>(parts: impl Iterator<Item = &'a Collider>) -> Self {
        let (mut cells, mut all, mut flat) = (vec![], 0.0, 0.0f32);
        for c in parts {
            let b = c.shape().compute_local_aabb();
            let own = c.position_wrt_parent().copied().unwrap_or(Pose::IDENTITY);
            let at = g(own * b.center());
            cells.push(at);
            all += c.volume();
            flat = flat.max(at.length() + (b.maxs.x - b.mins.x + b.maxs.z - b.mins.z) * 0.25);
        }
        if cells.is_empty() {
            cells.push(Vec3::ZERO);
        }
        let volume = all.max(1e-6) / cells.len() as f32;
        Self {
            half: volume.cbrt() * 0.5,
            under: vec![0.0; cells.len()],
            volume,
            radius: flat,
            cells,
            boat: None,
            lift: 0.0,
            own: 0.0,
            last: Vec3::ZERO,
            fresh: true,
            calm: None,
            dry: false,
        }
    }
}

impl Phys {
    /// Boot zu Wasser lassen. Sein Deck kommt danach mit `fixed` dazu.
    pub fn launch(&mut self, id: u32, d: &BoatDesc, p: Vec3, q: Quat, scale: f32) -> Result<()> {
        let pts: Vec<V> = corners(d).into_iter().map(|c| c * scale).collect();
        let shape = ColliderBuilder::convex_hull(&pts).context("boat: size must be larger than 0")?;
        let [l, b, h] = d.size.map(|v| v * scale);
        let m = d.mass / 12.0;
        let turn = V::new(m * (l * l + h * h), m * (l * l + b * b), m * (b * b + h * h));
        let mid = d.offset * scale - Vec3::Y * d.ballast * scale;
        let body = RigidBodyBuilder::dynamic()
            .pose(pose(p, q))
            .angular_damping(0.2)
            .additional_mass_properties(MassProperties::new(v(mid), d.mass, turn))
            .user_data(id as u128);
        let shape = shape
            .density(0.0)
            .friction(0.3)
            .restitution(0.1)
            .user_data(id as u128)
            // Wer darauf steht, drückt es über `load` ein, nicht mit seinem Leib
            .collision_groups(group(LIGHT, Group::ALL.difference(MAN)));
        let (h, c) = self.w.insert(body, shape);
        self.bodies.insert(id, h);
        let mut hull = Hull::new(&self.w.colliders[c]);
        hull.boat = Some((d.clone(), Helm::default()));
        self.hulls.insert(id, hull);
        Ok(())
    }
    /// Hat ein Skript, das Netz oder ein Spielstand das Boot umgesetzt, kommt sein Rumpf mit
    pub fn berth(&mut self, id: u32, p: Vec3, q: Quat) {
        let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get(*h)) else { return };
        let r = b.rotation();
        if g(b.translation()) != p || Quat::from_xyzw(r.x, r.y, r.z, r.w) != q {
            self.put(id, p, q, false);
        }
    }
    /// Nur das Deck eines Boots fortnehmen, es schwimmt und fährt weiter
    pub fn strip_deck(&mut self, id: u32) {
        self.apart.belts.remove(&id);
        if let Some(h) = self.fixed.remove(&id) {
            self.w.remove_collider(h);
        }
    }
    /// Steuer eines Boots, `None` wenn das Ding keines ist
    pub fn helm(&mut self, id: u32) -> Option<&mut Helm> {
        self.hulls.get_mut(&id)?.boat.as_mut().map(|b| &mut b.1)
    }
    /// Leine eines Boots
    pub fn moored(&self, id: u32) -> Option<(Vec3, f32)> {
        self.hulls.get(&id)?.boat.as_ref()?.1.moor
    }
    /// Rümpfe der Boote: Lage und Beschreibung. In ihnen steht kein Wasser
    pub fn boats(&self) -> impl Iterator<Item = (Vec3, Quat, &BoatDesc)> {
        self.hulls.iter().filter_map(|(id, h)| {
            let b = self.w.bodies.get(*self.bodies.get(id)?)?;
            let (p, r) = (b.translation(), b.rotation());
            Some((g(p), Quat::from_xyzw(r.x, r.y, r.z, r.w), &h.boat.as_ref()?.0))
        })
    }
    /// Dieselben mit Nummer und Geschwindigkeit
    pub fn sailing(&self) -> impl Iterator<Item = (u32, Vec3, Quat, Vec3, &BoatDesc)> {
        self.hulls.iter().filter_map(|(id, h)| {
            let b = self.w.bodies.get(*self.bodies.get(id)?)?;
            let (p, r) = (b.translation(), b.rotation());
            let turn = Quat::from_xyzw(r.x, r.y, r.z, r.w);
            Some((*id, g(p), turn, g(b.linvel()), &h.boat.as_ref()?.0))
        })
    }
    pub fn velocity(&self, id: u32) -> Option<(Vec3, Vec3)> {
        let b = self.w.bodies.get(*self.bodies.get(&id)?)?;
        Some((g(b.linvel()), g(b.angvel())))
    }
    /// Der Wind treibt Boote, so weit sie aus dem Wasser ragen. Bei einer leichten Brise liegen sie still.
    /// `wind`: Luft an einem Ort in m/s
    pub fn blow_boats(&mut self, dt: f32, wind: &dyn Fn(Vec3) -> Vec3) {
        let Self { w, bodies, hulls, .. } = self;
        for (id, hull) in hulls.iter().filter(|h| h.1.lift > 0.0) {
            let Some((d, _)) = hull.boat.as_ref().filter(|b| b.0.wind > 0.0) else { continue };
            let Some((h, b)) = bodies.get(id).and_then(|h| Some((*h, w.bodies.get(*h)?))) else { continue };
            let air = wind(g(b.translation())).with_y(0.0) * d.wind;
            let grip = skald_drive::smooth(2.0, 5.0, air.length());
            if grip <= 0.0 || !air.is_finite() {
                continue;
            }
            // Fläche über dem Wasser, die der Wind trifft. `size` gilt vor `scale`
            let r = b.rotation();
            let (side, rel) = (Quat::from_xyzw(r.x, r.y, r.z, r.w) * Vec3::X, air - g(b.linvel()).with_y(0.0));
            let across = rel.normalize_or_zero().dot(side).abs();
            let scale = hull.radius * 4.0 / (d.size[0] + d.size[1]).max(1e-3);
            let dry = 1.0 - hull.under.iter().sum::<f32>() / hull.under.len().max(1) as f32;
            let area = (d.size[0] * across + d.size[1] * (1.0 - across * across).max(0.0).sqrt())
                * d.size[2]
                * dry
                * scale.powi(2);
            // Staudruck: halbe Luftdichte mal Fläche mal Quadrat der Geschwindigkeit. Ein glatter Rumpf fängt 0,6 davon
            let push = (0.36 * area * rel.length() * dt / b.mass().max(1e-3)).min(0.5) * grip;
            let new = g(b.linvel()) + rel * push;
            if let Some(b) = w.bodies.get_mut(h) {
                b.set_linvel(v(new), true);
            }
        }
    }
    /// Gewicht, das an einer Stelle auf einem losen Teil lastet, etwa eine Figur auf einem Boot
    pub fn load(&mut self, id: u32, at: Vec3, impulse: Vec3) {
        if let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get_mut(*h)) {
            b.apply_impulse_at_point(v(impulse), v(at), true);
        }
    }
}
