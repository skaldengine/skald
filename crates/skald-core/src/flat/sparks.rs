//! Teilchen in 2D. Dieselben Effekte wie in 3D, aber wo ein Teilchen gerade ist, folgt aus seinem Stoß, seiner Nummer
//! und der Zeit, siehe shaders/flat_spark.slang. Hier entsteht nur die Liste der Stöße. Vom Festen kennen sie den Boden
//! unter ihrem Ursprung, Wasser und Wände nicht, und aus ihnen entstehen keine weiteren.
use super::view::Easel;
use crate::world::World;
use glam::{Vec2, Vec3};
use skald_render::{Brush, LOOK_HAZE, SparkBurst, SparkKind, SparkView};
use std::collections::HashMap;

/// Mehr zeigt ein Bild nicht
const MOST: u32 = 60_000;
/// So tief darunter wird nach Boden gesucht, in Metern
const DEEP: f32 = 12.0;

impl World {
    /// Weiche Scheiben, im Pixelstil Punkte, über allem auf der Ebene des Spiels
    pub(super) fn sparks(&self, e: &mut Easel) -> SparkView {
        let layer = e.plane.desc.layer("").unwrap_or(0);
        let mut v = SparkView { layer: layer as u32, ..Default::default() };
        let (share, at) = (1.0 - self.desk.fewer[1], e.at[layer].extend(0.0));
        let mut known: HashMap<u32, u32> = HashMap::new();
        for (b, k, age) in self.fx.flying().filter(|f| f.1.look < LOOK_HAZE) {
            let n = ((b.count as f32 * share).ceil() as u32).min(MOST - v.count);
            if n == 0 {
                continue;
            }
            let kind = *known.entry(b.kind).or_insert_with(|| {
                v.kinds.push(SparkKind::new(k));
                v.kinds.len() as u32 - 1
            });
            let from = Vec3::from(b.pos);
            let mut s = SparkBurst { first: v.count, kind, pos: (from - at).into(), ..SparkBurst::new(b, age) };
            if v.kinds[kind as usize].lands() {
                let hit = e.plane.stage.solids.ray(from.truncate(), Vec2::NEG_Y * DEEP, true, 0);
                s.low = hit.map_or(s.low, |h| from.y - at.y - h.0 * DEEP);
            }
            v.count += n;
            v.bursts.push(s);
        }
        if v.count > 0 {
            e.cover(layer, 1e3, Brush::Sparks);
        }
        v
    }
}
