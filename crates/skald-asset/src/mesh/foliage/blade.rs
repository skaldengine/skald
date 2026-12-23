//! Ein loser Teil (Nadel, Halm, Blatt) wird zu einer Fläche mit wenigen Zahlen vereinfacht.
use super::card::{Frame, card};
use crate::mesh::{Mesh, Vertex, pack_normal, pack_tangent, unpack_normal};
use glam::{Vec2, Vec3};

/// Ein Halm als flaches Dreieck: breite Wurzel, spitzes Ende.
#[derive(Clone, Copy)]
pub(super) struct Blade {
    pub root: Vec3,
    pub tip: Vec3,
    pub side: Vec3,
    pub width: f32,
    /// Abweichung vom ursprünglichen Halm.
    pub err: f32,
    pub normal: Vec3,
    pub ends: [u32; 2],
    pub color: [[f32; 4]; 2],
    /// Mitte des Halms in der Textur. Ausgeschnittene Blätter sind dort sicher nicht durchsichtig
    pub uv: Option<Vec2>,
    /// Blattkarte mit eigenem Texturausschnitt: bleibt ein Viereck, dessen Umriss die Textur ausschneidet
    pub card: Option<[Vec2; 4]>,
}

pub(super) fn color(verts: &[Vertex], i: u32) -> [f32; 4] {
    verts[i as usize].color.map(|c| c as f32)
}

impl Blade {
    /// `cards`: Das Material schneidet seinen Umriss aus der Textur aus
    pub fn of(part: &[u32], verts: &[Vertex], cards: bool) -> Self {
        let p = |i: u32| Vec3::from(verts[i as usize].pos);
        let far = |o: Vec3| {
            let further = |a: &u32, b: &u32| p(*a).distance_squared(o).total_cmp(&p(*b).distance_squared(o));
            part.iter().copied().max_by(further).unwrap()
        };
        let mid = part.iter().map(|i| p(*i)).sum::<Vec3>() / part.len() as f32;
        let a = far(mid);
        let b = far(p(a));
        let axis = (p(b) - p(a)).normalize_or(Vec3::Y);
        let len = p(a).distance(p(b)).max(1e-5);
        let (mut spread, mut n, mut wide, mut err, mut area) = ([0.0f32; 2], Vec3::ZERO, Vec3::ZERO, 0.0f32, 0.0f32);
        for i in part {
            let d = p(*i) - p(a);
            let t = d.dot(axis);
            let off = d - axis * t;
            let h = (t > len * 0.5) as usize;
            spread[h] = spread[h].max(off.length());
            err = err.max(off.length());
            wide = if off.length_squared() > wide.length_squared() { off } else { wide };
            n += unpack_normal(verts[*i as usize].normal);
        }
        for t in part.chunks_exact(3) {
            area += (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).length() * 0.5;
        }
        let (r, e) = if spread[0] >= spread[1] { (a, b) } else { (b, a) };
        let normal = n.normalize_or(Vec3::Y);
        if cards && let Some(c) = card(part, verts, &Frame { start: p(a), axis, len, wide }, [r, e], normal) {
            return c;
        }
        let uv = || part.iter().map(|i| Vec2::from(verts[*i as usize].uv)).sum::<Vec2>() / part.len() as f32;
        Self {
            root: p(r),
            tip: p(e),
            side: wide.try_normalize().unwrap_or_else(|| axis.any_orthonormal_vector()),
            // Von allen Seiten betrachtet zeigt ein Halm im Mittel ein Viertel seiner Oberfläche,
            // ein flaches Dreieck die Hälfte seiner Fläche.
            width: area / len,
            // Beeren und andere Knubbel würden als ein einziges Dreieck viel zu breit.
            err: err.max((area / len * 0.5 - err) * 0.7),
            normal,
            ends: [r, e],
            color: [color(verts, r), color(verts, e)],
            uv: cards.then(uv),
            card: None,
        }
    }

    /// Ein Haar ist ein flaches Band und liegt auf der Haut: seine Breite behält ihre Richtung, sonst stünden
    /// die gröberen Haare hochkant und das Tier wäre von weitem kahl. u läuft von der Wurzel zur Spitze.
    pub fn hair(part: &[u32], verts: &[Vertex]) -> Self {
        let mut b = Self::of(part, verts, false);
        if verts[b.ends[0] as usize].uv[0] > verts[b.ends[1] as usize].uv[0] {
            (b.root, b.tip) = (b.tip, b.root);
            b.ends.reverse();
            b.color.reverse();
        }
        let p = |i: u32| Vec3::from(verts[i as usize].pos);
        let flat: Vec3 = part.chunks_exact(3).map(|t| (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]))).sum();
        let axis = b.tip - b.root;
        b.side = flat.cross(axis).try_normalize().unwrap_or(b.side);
        b.width *= 2.0;
        // Die Biegung fällt zwischen tausend anderen Haaren kaum auf
        b.err *= 0.2;
        b
    }

    /// Ecken in der Reihenfolge, in der sie gezeichnet werden. Ein Halm hat nur die ersten drei
    pub fn corners(&self) -> [Vec3; 4] {
        let half = self.side * self.width * 0.5;
        let end = if self.card.is_some() { half } else { Vec3::ZERO };
        [self.root - half, self.root + half, self.tip + end, self.tip - end]
    }

    /// Als neue Ecken an das Netz hängen: ein Dreieck, bei Karten ein Viereck. Seine Ecken kommen nach `idx`.
    pub fn draw(&self, out: &mut Mesh, idx: &mut Vec<u32>) {
        let n = out.vertices.len() as u32;
        let axis = (self.tip - self.root).normalize_or(Vec3::Y);
        for (k, p) in self.corners().into_iter().enumerate().take(if self.card.is_some() { 4 } else { 3 }) {
            let e = k / 2;
            let src = out.vertices[self.ends[e] as usize].uv;
            out.vertices.push(Vertex {
                pos: p.into(),
                normal: pack_normal(self.normal),
                tangent: pack_tangent(axis, 1.0),
                uv: self.card.map(|c| c[k]).or(self.uv).map_or(src, |u| u.into()),
                color: self.color[e].map(|c| c.round() as u8),
            });
            if !out.skin.is_empty() {
                let s = out.skin[self.ends[e] as usize];
                out.skin.push(s);
            }
            if !out.morph_of.is_empty() {
                out.morph_of.push(out.morph_of[self.ends[e] as usize]);
            }
        }
        idx.extend([n, n + 1, n + 2]);
        if self.card.is_some() {
            idx.extend([n, n + 2, n + 3]);
        }
    }
}
