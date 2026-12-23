//! Umriss eines Sees in einer Landschaft: Sein Rechteck deckt auch Täler neben ihm ab, dort darf kein Wasser stehen.
use glam::Vec2;

/// Abstand zum Ufer auf einem Raster, innen negativ
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Shore {
    pub lo: Vec2,
    pub step: f32,
    pub cols: usize,
    pub v: Vec<f32>,
}
impl Shore {
    /// So weit reicht das Wasser unter das Land, damit am Ufer keine Lücke bleibt
    pub fn margin(&self) -> f32 {
        self.step * 1.5 + 3.0
    }
    /// Abstand an einer Stelle, außerhalb des Rasters weit weg
    pub fn at(&self, p: Vec2) -> f32 {
        let rows = self.v.len() / self.cols.max(1);
        let u = (p - self.lo) / self.step.max(1e-3);
        if rows < 2 || self.cols < 2 || u.min_element() < 0.0 {
            return f32::MAX;
        }
        let (i, j) = (u.x as usize, u.y as usize);
        if i + 1 >= self.cols || j + 1 >= rows {
            return f32::MAX;
        }
        let (t, k) = (u - Vec2::new(i as f32, j as f32), j * self.cols + i);
        let row = |k: usize| self.v[k] + (self.v[k + 1] - self.v[k]) * t.x;
        row(k) + (row(k + self.cols) - row(k)) * t.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water::{WaterDesc, WaterSet};
    use std::sync::Arc;
    #[test]
    fn a_lake_stays_within_its_shore() {
        // Rund, mit 40 m Radius in einem Rechteck von 120 m
        let v = (0..31 * 31).map(|k| {
            let p = Vec2::new((k % 31) as f32, (k / 31) as f32) * 4.0 - 60.0;
            p.length() - 40.0
        });
        let shore = Shore { lo: Vec2::splat(-60.0), step: 4.0, cols: 31, v: v.collect() };
        assert!((shore.at(Vec2::new(50.0, 0.0)) - 10.0).abs() < 0.1 && shore.at(Vec2::splat(99.0)) == f32::MAX);
        let d = WaterDesc { size: [120.0; 2], shore: Some(Arc::new(shore)), ..Default::default() };
        let s = WaterSet::new(&[d]);
        assert!(s.at(35.0, 0.0).is_some() && s.at(55.0, 55.0).is_none() && s.at(0.0, 55.0).is_none());
    }
}
