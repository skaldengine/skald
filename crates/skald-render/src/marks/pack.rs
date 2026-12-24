//! Spuren im Spielstand: die jüngsten, so tief, wie sie gerade noch sind.
use super::Marks;
use crate::Stamp;
use anyhow::{Result, ensure};
use glam::Vec2;
use std::f32::consts::TAU;

/// So viele Abdrücke stehen in einem Spielstand
const KEPT: usize = 8192;
/// Bytes eines Abdrucks
const SIZE: usize = 21;

impl Marks {
    pub fn pack(&self) -> Vec<u8> {
        let all = self.cells.values().flatten();
        let mut all: Vec<(f32, f32, Stamp)> = all.filter_map(|m| Some((m.time, m.heal, self.left(m)?))).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut out = vec![];
        for (_, heal, s) in &all[all.len().saturating_sub(KEPT)..] {
            let part = |v: f32, one: f32| ((v / one).round().clamp(0.0, 65535.0) as u16).to_le_bytes();
            s.pos.iter().for_each(|v| out.extend(v.to_le_bytes()));
            let turn = s.dir[1].atan2(s.dir[0]).rem_euclid(TAU);
            out.extend(
                [part(turn, TAU / 65535.0), part(s.len, 1e-3), part(s.width, 1e-3), part(s.depth, 1e-4)].concat(),
            );
            out.push((s.pack.clamp(0.0, 1.0) * 255.0) as u8);
            out.extend(heal.to_le_bytes());
        }
        out
    }
    pub fn unpack(b: &[u8]) -> Result<Self> {
        ensure!(b.len().is_multiple_of(SIZE), "the tracks of this save are damaged");
        let mut m = Self::default();
        for c in b.chunks_exact(SIZE) {
            let long = |k: usize| f32::from_le_bytes([c[k], c[k + 1], c[k + 2], c[k + 3]]);
            let short = |k: usize, one: f32| u16::from_le_bytes([c[k], c[k + 1]]) as f32 * one;
            let s = Stamp {
                pos: [long(0), long(4)],
                dir: Vec2::from_angle(short(8, TAU / 65535.0)).into(),
                len: short(10, 1e-3),
                width: short(12, 1e-3),
                depth: short(14, 1e-4),
                pack: c[16] as f32 / 255.0,
            };
            let heal = long(17);
            m.press(s, if heal.is_finite() { heal.max(0.0) } else { 0.0 });
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Mark;
    use super::*;
    #[test]
    fn a_save_keeps_tracks_as_deep_as_they_are() {
        let mut m = Marks::default();
        let dir = Vec2::from_angle(-1.1);
        let s = Stamp { pos: [-3.25, 812.5], dir: dir.into(), len: 0.31, width: 0.12, depth: 0.12, pack: 0.8 };
        m.press(s, 0.002);
        m.pass(10.0, 0.0);
        let b = m.pack();
        let old = Marks::unpack(&b).unwrap();
        let all: Vec<&Mark> = old.cells.values().flatten().collect();
        assert_eq!(all.len(), 1);
        let t = &all[0].s;
        assert_eq!(t.pos, s.pos);
        assert!((t.depth - 0.10).abs() < 2e-4 && dir.distance(t.dir.into()) < 1e-3 && all[0].heal == 0.002);
        assert!(Marks::unpack(&b[1..]).is_err());
    }
}
