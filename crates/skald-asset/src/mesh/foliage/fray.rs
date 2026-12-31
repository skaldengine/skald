use super::blade::Blade;
use crate::mesh::{Cluster, FRAYED, GROW_CARDS, GROW_NOT};
use glam::Vec3;

const FROM: f32 = 1.6;
const TO: f32 = 5.6;
const MOST: f32 = 1.5;
const OWN: u32 = 16;
const NEXT: u32 = 22;
pub(super) const BITS: u32 = FRAYED | 63 << OWN | 63 << NEXT;

pub(super) struct Fray(Option<u32>);

impl Fray {
    pub fn of(made: &[Blade], stiff: bool) -> Self {
        let all = stiff && made.iter().all(|b| b.card.is_some());
        let mean = made.iter().map(share).sum::<f32>() / made.len().max(1) as f32;
        Self(all.then(|| (mean * 63.0).round() as u32))
    }
    pub fn begins(&self, c: &mut Cluster, blades: &[Blade]) {
        let Some(k) = self.0.filter(|k| *k > 0) else { return };
        c.grow = GROW_NOT | FRAYED | k << OWN | k << NEXT;
        let mid = Vec3::from_slice(&c.sphere[..3]);
        c.sphere[3] = blades.iter().flat_map(reach).map(|q| q.distance(mid)).fold(c.sphere[3], f32::max);
    }
    pub fn ends(&self, c: &mut Cluster) {
        let Some(k) = self.0 else { return };
        if c.grow & GROW_CARDS != 0 && (k > 0 || c.grow & FRAYED != 0) {
            c.grow = c.grow & !(63 << NEXT) | FRAYED | k << NEXT;
        }
    }
}

fn share(b: &Blade) -> f32 {
    let wider = b.width / b.root.distance(b.tip).max(1e-9) / b.slim.max(1e-9);
    ((wider / FROM).max(1e-9).ln() / (TO / FROM).ln()).clamp(0.0, 1.0)
}

pub(super) fn reach(b: &Blade) -> [Vec3; 4] {
    let most = if b.card.is_some() && share(b) > 0.0 { 1.0 + MOST } else { 1.0 };
    Blade { width: b.width * most, ..*b }.corners()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Mesh, RawMesh, Vertex, pack_normal};

    const BLADES: usize = 640;

    fn tuft(wide: f32) -> Mesh {
        let mut m = RawMesh { materials: vec!["grass".into()], ..Default::default() };
        for k in 0..BLADES {
            let part = |step: f32| (k as f32 * step).fract() - 0.5;
            let foot = Vec3::new(part(0.754_878), 0.0, part(0.569_84)) * 0.8;
            let turn = part(0.618_034) * std::f32::consts::TAU;
            let side = Vec3::new(turn.cos(), 0.0, turn.sin()) * wide * 0.5;
            let up = Vec3::new(part(0.414_214) * 0.2, 0.3 + part(0.732_051) * 0.1, part(0.236_068) * 0.2);
            let n = m.vertices.len() as u32;
            for (p, uv) in [
                (foot - side, [0.0, 1.0]),
                (foot + side, [1.0, 1.0]),
                (foot + side + up, [1.0, 0.0]),
                (foot - side + up, [0.0, 0.0]),
            ] {
                m.vertices.push(Vertex {
                    pos: p.into(),
                    normal: pack_normal(Vec3::Y),
                    uv,
                    color: [200; 4],
                    ..Default::default()
                });
            }
            m.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
            m.tri_material.extend([0, 0]);
        }
        m.cook(&["grass".into()], &[]).unwrap()
    }
    fn cut(c: &Cluster) -> Option<[u32; 2]> {
        (c.grow & FRAYED != 0).then(|| [OWN, NEXT].map(|k| c.grow >> k & 63))
    }
    fn corners(m: &Mesh, c: &Cluster) -> Vec<Vec3> {
        m.cluster_verts[c.vert_off as usize..][..c.verts()].iter().map(|k| m.vertices[*k as usize].pos.into()).collect()
    }

    #[test]
    fn only_blades_that_became_wide_cards_are_cut_and_one_level_leads_to_the_next() {
        let m = tuft(0.01);
        let at = |e: f32| m.clusters.iter().filter(move |c| c.in_cut(e));
        assert!(at(0.0).all(|c| cut(c).is_none()), "grass close by is as it was made");
        assert!(at(1.0).all(|c| cut(c) == Some([63, 63])), "{:?}", at(1.0).map(cut).collect::<Vec<_>>());
        for c in m.clusters.iter().filter(|c| c.parent_error < f32::MAX && c.grow & GROW_CARDS != 0) {
            let next = cut(c).map_or(0, |k| k[1]);
            let ends = |p: &&Cluster| p.lod_error == c.parent_error && p.lod_sphere == c.parent_sphere;
            let mut after = m.clusters.iter().filter(ends).map(|p| cut(p).map_or(0, |k| k[0])).peekable();
            assert!(after.peek().is_some() && after.all(|own| own == next));
        }
    }
    #[test]
    fn a_wider_card_stays_inside_of_its_sphere() {
        let m = tuft(0.01);
        for c in m.clusters.iter().filter(|c| cut(c).is_some_and(|k| k[0] > 0)) {
            let more = 1.0 + cut(c).unwrap()[0] as f32 / 63.0 * MOST;
            let mid = Vec3::from_slice(&c.sphere[..3]);
            for q in corners(&m, c).chunks_exact(4) {
                let (c0, c1) = ((q[0] + q[3]) * 0.5, (q[1] + q[2]) * 0.5);
                let out = (c1 - c0) * 0.5 * (more - 1.0);
                let far = [q[0] - out, q[1] + out, q[2] + out, q[3] - out].map(|p| p.distance(mid));
                assert!(far.iter().all(|r| *r <= c.sphere[3] + 1e-3), "{far:?} of {}", c.sphere[3]);
            }
        }
    }
    #[test]
    fn a_leaf_that_was_wide_from_the_start_is_never_cut() {
        assert!(tuft(0.11).clusters.iter().all(|c| cut(c).is_none_or(|k| k == [0, 0])));
    }
    #[test]
    fn grass_far_away_has_half_the_triangles_with_every_step() {
        let m = tuft(0.01);
        let mut errors: Vec<f32> = m.clusters.iter().map(|c| c.lod_error).collect();
        errors.sort_by(f32::total_cmp);
        let tris = |e: f32| m.clusters.iter().filter(|c| c.in_cut(e)).map(Cluster::tris).sum::<usize>();
        assert_eq!(tris(0.0), BLADES * 2);
        assert!(errors.windows(2).all(|e| tris(e[1]) <= tris(e[0])));
        assert!(tris(*errors.last().unwrap()) <= 6, "{} are left", tris(*errors.last().unwrap()));
    }
}
