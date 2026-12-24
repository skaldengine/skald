//! Ein Block naher Kopien mit seinen Zeilen und seinen Einträgen für die Strahlen. Beides bleibt stehen, bis sich daran
//! etwas geändert haben kann. Viele Blöcke rechnen auf mehreren Kernen zugleich.
use super::{
    BLOCK, Bed, Field, Growth, Seed, far, meadow,
    near::{SLACK, reach},
    shelf::{Seat, Shelf},
};
use crate::{
    I_WIND, View,
    frame::{Found, Look, One, Rays, See, see},
    gpu_types::{InstanceGpu, rows},
    own::{self, Owned},
    view::{I_MOVED, I_UNSEEN},
};
use glam::{Mat4, Vec3};
use std::{cell::RefCell, mem::swap};

/// Bis hierhin zählt jeder Meter, den sich die Kamera bewegt
const CLOSE: f32 = 12.0;
/// So weit darf sie sich bewegen: wenn der Block an der Reihe ist, wenn er nah ist, und in jedem Fall
const STEPS: [f32; 3] = [0.3, 0.8, 3.0];

/// Ein Feld oder ein Stück Bewuchs, wie es dieses Bild sieht
pub struct Sort<'a> {
    /// Kennung. Ein Stück bekommt mit jeder Änderung eine neue
    pub key: u64,
    seeds: &'a [Seed],
    /// Kugeln um die Blöcke und die größte Kopie in jedem
    pub blocks: &'a [[f32; 4]],
    pub most: &'a [f32],
    /// Ein Feld weiß, welche seiner Blöcke sich änderten. Fehlt es, sind es Pflanzen dieser Arten
    pub field: Option<&'a Field>,
    sorts: &'a [meadow::Sort],
    /// Welche davon hier stehen
    kinds: &'a [u16],
    limit: f32,
    /// Dieselbe Grenze für das, was die Kamera zeichnet: Danach richtet sich, wie breit etwas ist
    seen: f32,
    /// Weiter weg steht nichts davon, 0 = überall. `all`: Kugel um das Ganze
    pub far: f32,
    pub all: Option<[f32; 4]>,
    /// Zu jedem Modell sein Netz, wenn es da ist
    pub meshes: &'a [Option<u32>],
    /// Zu jedem Modell, was ein Shader des Spiels an ihm tut
    pub own: &'a [Owned],
    /// Kennzahl dieser Netze: Ändert sie sich, gilt nichts mehr
    pub sign: u64,
    pub snow: f32,
    /// Echter Schnee liegt mindestens so hoch
    pub least: f32,
}
impl<'a> Sort<'a> {
    pub fn new(field: &'a Field, (meshes, own): (&'a [Option<u32>], &'a [Owned]), sign: u64, v: &View) -> Self {
        Self {
            key: field.key,
            seeds: &field.seeds,
            blocks: &field.blocks,
            most: &field.most,
            field: Some(field),
            sorts: &[],
            kinds: &[],
            limit: 1.0,
            seen: 1.0,
            far: field.looks.far,
            all: None,
            meshes,
            own,
            sign,
            snow: super::kinds::snow(field, v),
            least: v.snow_least,
        }
    }
    pub fn plants(
        b: &'a Bed,
        g: &'a Growth,
        (meshes, own): (&'a [Option<u32>], &'a [Owned]),
        sign: u64,
        v: &View,
    ) -> Self {
        let limit = g.limit[2].max(1e-3);
        let here = b.kinds.iter().map(|k| &g.sorts[*k as usize]);
        Self {
            key: b.version,
            seeds: &b.seeds,
            blocks: &b.balls,
            most: &b.most,
            field: None,
            sorts: &g.sorts,
            kinds: &b.kinds,
            limit,
            seen: g.limit[1].max(1e-3),
            far: here.filter(|s| s.rt).map(|s| s.far * limit).fold(1e-3, f32::max),
            all: Some(b.mid.extend(b.radius).into()),
            meshes,
            own,
            sign,
            snow: g.snow,
            least: v.snow_least,
        }
    }
    /// Halbmesser des größten Netzes darin
    pub fn size(&self, l: &Look) -> f32 {
        let radius = |i: &Option<u32>| i.map_or(0.0, |i| l.meshes[i as usize].radius);
        match self.field {
            Some(_) => self.meshes.iter().map(radius).fold(0.0, f32::max),
            None => self.kinds.iter().map(|k| radius(&self.meshes[*k as usize])).fold(0.0, f32::max),
        }
    }
    fn style(&self, kind: u16) -> Style {
        match self.field {
            Some(Field { looks: l, .. }) => Style { far: l.far, uneven: 0.6, sight: 0.0, wind: l.wind, rt: l.rt },
            None => {
                let s = &self.sorts[kind as usize];
                let sight = if s.grass { 0.0 } else { s.far };
                Style { far: s.far * self.limit, uneven: far::uneven(s.far), sight, wind: s.wind, rt: s.rt }
            }
        }
    }
}

/// Was für alle Kopien eines Modells gilt
struct Style {
    far: f32,
    /// Um diesen Anteil früher verschwinden manche
    uneven: f32,
    /// Sichtweite der Art. Gras und Felder: 0, sie werden in der Ferne nicht breiter
    sight: f32,
    wind: bool,
    rt: bool,
}

#[derive(Default)]
pub struct Patch {
    /// Feld und Block darin. `sort`: sein Platz unter den Feldern dieses Bildes
    pub field: u64,
    pub block: u32,
    pub sort: u32,
    pub sign: u64,
    /// Muss auf jeden Fall neu entstehen
    pub fresh: bool,
    /// Auf der Karte liegt etwas anderes
    pub dirty: bool,
    /// Darf in diesem Bild fehlende Teile bestellen
    pub asks: bool,
    /// Kopien darin, die nah genug sind
    pub count: usize,
    pub seat: Option<Seat>,
    /// Zeilen der Kopien, dahinter die für weitere Teile. Die Einträge zählen ab der ersten davon
    pub rows: Vec<InstanceGpu>,
    pub rays: Rays,
    /// Kugeln um die durchsichtigen
    pub balls: Vec<(Vec3, f32)>,
    pub used: Vec<(u32, u32)>,
    pub wants: Vec<(u32, u32, f32)>,
    /// Womit das entstand
    eye: Vec3,
    rough: f32,
    snow: [f32; 2],
    limit: f32,
}
impl Patch {
    pub fn new(s: &Sort, sort: u32, block: u32) -> Self {
        Self { field: s.key, block, sort, sign: s.sign, fresh: true, ..Default::default() }
    }
    /// Kann sich etwas geändert haben? `turn`: Der Block ist an der Reihe. `exact`: Dieses Bild steht für sich allein
    pub fn is_due(&self, s: &Sort, l: &Look, turn: bool, exact: bool) -> bool {
        if self.fresh {
            return true;
        }
        let moved = self.eye.distance(l.eye);
        let snow = (self.snow[0] - s.snow).abs().max((self.snow[1] - s.least).abs());
        // Ein gewünschtes Teil ist da
        let came = || self.wants.iter().any(|(m, p, _)| l.meshes[*m as usize].rays[*p as usize].ray.is_some());
        if exact {
            return moved > 0.0 || snow > 0.0 || self.rough != l.rough || self.limit != s.limit || came();
        }
        if turn {
            let rough = (self.rough / l.rough - 1.0).abs();
            let limit = (self.limit - s.limit).abs();
            return moved > STEPS[0] || snow > 0.02 || rough > 0.1 || limit > 0.02 || came();
        }
        let b = &s.blocks[self.block as usize];
        let close = Vec3::from_slice(b).distance(l.eye) - b[3] < CLOSE;
        moved > if close { STEPS[1] } else { STEPS[2] }
    }
    pub fn fill(&mut self, s: &Sort, l: &Look) {
        // Zwischenspeicher je Kern: So fordert hier im Betrieb niemand Speicher an
        #[derive(Default)]
        struct Desk {
            old: Vec<InstanceGpu>,
            found: Found,
        }
        thread_local! {
            static DESK: RefCell<Desk> = RefCell::default();
        }
        (self.fresh, self.eye, self.rough, self.snow) = (false, l.eye, l.rough, [s.snow, s.least]);
        self.limit = s.limit;
        DESK.with_borrow_mut(|d| {
            swap(&mut d.old, &mut self.rows);
            self.rows.clear();
            self.rays.clear();
            self.balls.clear();
            d.found.used.clear();
            d.found.wants.clear();
            self.copies(s, l, &mut d.found);
            self.count = self.rows.len();
            d.found.tidy();
            swap(&mut d.found.used, &mut self.used);
            swap(&mut d.found.wants, &mut self.wants);
            d.found.pour(&mut self.rows, &mut self.rays);
            self.dirty |= bytemuck::cast_slice::<_, u8>(&d.old) != bytemuck::cast_slice::<_, u8>(&self.rows);
        });
    }
    fn copies(&mut self, s: &Sort, l: &Look, found: &mut Found) {
        for c in s.seeds[self.block as usize * BLOCK..].iter().take(BLOCK).filter(|c| c.scale > 0.0) {
            let Some(mesh) = s.meshes[c.kind as usize] else { continue };
            let m = &l.meshes[mesh as usize];
            let style = s.style(c.kind);
            if !style.rt && m.clear.kinds == 0 {
                continue;
            }
            let (d, size) = (l.eye.distance(c.pos.into()), m.gpu.sphere[3] * c.stretch());
            let far = style.far * (1.0 - style.uneven * (1.0 - c.variation()));
            if d >= reach(size) + SLACK || far > 0.0 && d >= far + SLACK {
                continue;
            }
            // Vor seiner Grenze wird alles kleiner, im Bild auch: siehe `look` in shaders/fields.slang
            let soft = if s.field.is_none() { 7.0 } else { 5.0 };
            let grown = if far > 0.0 { ((1.0 - d / far) * soft).clamp(0.02, 1.0) } else { 1.0 };
            let girth = far::wider(style.sight, s.seen, d);
            let x = c.xform() * Mat4::from_scale(Vec3::new(girth, 1.0, girth) * grown);
            // Wie `stretch`: der größte Maßstab in einer Richtung
            let (size, scale) = (size * girth, c.scale * (c.girth() * girth).max(1.0) * grown);
            if m.clear.kinds != 0 {
                self.balls.push((x.transform_point3(Vec3::from_slice(&m.gpu.sphere[..3])), size * grown));
            }
            // Kopien verschieben ihre Ecken nur im Bild
            let mine = own::flags(s.own[c.kind as usize]) & !I_MOVED;
            let flags = see(m.clear) | if style.wind { I_WIND } else { 0 } | mine;
            let mut own = InstanceGpu {
                m: rows(&x),
                p: rows(&x),
                mesh,
                flags: flags | I_UNSEEN,
                channels: 1,
                scale,
                snow: (s.snow * (0.55 + 0.6 * c.variation())).max(s.least),
                glow: 1.0,
                variation: c.variation(),
                tint: c.tint(),
                lod_bias: 1.0,
                materials: m.gpu.materials,
                ..bytemuck::Zeroable::zeroed()
            };
            // Schatten wirft nur, was dafür da ist. Das andere ist hier, weil es durchsichtig ist
            let far = l.is_far(mesh, x.w_axis.truncate(), scale);
            let see = See { flags, rt: style.rt, casts: style.rt, far, rough: 1.0, thin: false };
            found.parts(l, &One { mesh, x, scale, row: self.rows.len() as u32, who: 0, see }, &mut own);
            self.rows.push(own);
        }
    }
    /// Ein passender Platz auf der Karte
    pub fn sit(&mut self, shelf: &mut Shelf) {
        if !self.seat.is_some_and(|s| s.fits(self.rows.len())) {
            shelf.give(self.seat.take());
            self.seat = shelf.take(self.rows.len());
        }
    }
}
