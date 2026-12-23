//! Was im laufenden Spiel auf den Boden gemalt wird: Straßen, Höfe, Farbkarten, Linien. Shader: ground_plan.slang
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use std::sync::Arc;

/// Abstände reichen von -8 bis 8 m
const FAR: f32 = 8.0;

/// Straßen als Gitter: je Punkt der Abstand zum nächsten Rand und die Nummer der Straße
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// Ein anderer Plan, keine neue Fassung dieses einen
    pub id: u64,
    /// Mitte des ersten Punkts
    pub from: Vec2,
    pub per_m: f32,
    pub w: u32,
    pub h: u32,
    pub grid: Arc<Vec<u32>>,
    /// Zählt mit jeder Änderung hoch
    pub version: u64,
    /// Die letzten Änderungen: Fassung, erste und letzte Zeile
    pub changes: Vec<(u64, u32, u32)>,
    pub strips: Vec<Strip>,
    /// Materialien, auf die `Strip::look` zeigt
    pub looks: Vec<String>,
    pub colors: Option<Colors>,
    pub lines: Vec<PlanLine>,
}
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    /// Nummer in `Plan::looks`, `None` = nichts malen
    pub look: Option<u32>,
    pub half_width: f32,
    pub rut: f32,
    pub color: u32,
}
/// Farbkarte der Übersicht, RGBA mit Deckung
#[derive(Clone, Debug)]
pub struct Colors {
    pub from: Vec2,
    pub per_m: f32,
    pub w: u32,
    pub h: u32,
    pub data: Arc<Vec<u32>>,
}
/// Strich, oder Ring mit dem Radius `width`, wenn beide Enden gleich sind
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct PlanLine {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub width: f32,
    pub color: u32,
}
impl Plan {
    /// Ein Punkt des Gitters. `d`: Abstand zum Rand in Metern, innen negativ
    pub fn point(d: f32, strip: u32) -> u32 {
        ((d + FAR) * 256.0).round().clamp(0.0, 4095.0) as u32 | strip << 12
    }
    pub fn distance(v: u32) -> f32 {
        (v & 4095) as f32 / 256.0 - FAR
    }
    /// Zeilen, die seit dieser Fassung anders sind. `None`: So weit reicht das Gedächtnis nicht
    pub fn since(&self, version: u64) -> Option<(u32, u32)> {
        let new = self.changes.iter().filter(|c| c.0 > version);
        if version > self.version || (new.clone().count() as u64) < self.version - version {
            return None;
        }
        Some(new.fold((u32::MAX, 0), |a, c| (a.0.min(c.1), a.1.max(c.2))))
    }
    /// Zeilen `first` bis `last` sind neu
    pub fn changed(&mut self, first: u32, last: u32) {
        self.version += 1;
        self.changes.push((self.version, first, last));
        if self.changes.len() > 32 {
            self.changes.remove(0);
        }
    }
}
/// Farbe mit Deckung für Farbkarten, Straßen und Linien
pub fn rgba(c: [f32; 3], a: f32) -> u32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    b(c[0]) | b(c[1]) << 8 | b(c[2]) << 16 | b(a) << 24
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_point_keeps_its_distance() {
        for (d, n) in [(-2.5, 7), (0.0, 0), (3.25, 1000), (99.0, 3)] {
            let v = Plan::point(d, n);
            assert!((Plan::distance(v) - d.min(8.0)).abs() < 0.01, "{d}: {}", Plan::distance(v));
            assert_eq!(v >> 12, n);
        }
    }
    #[test]
    fn only_what_is_new_travels() {
        let mut p = Plan::default();
        p.changed(3, 9);
        p.changed(20, 21);
        assert_eq!((p.since(0), p.since(1), p.since(3)), (Some((3, 21)), Some((20, 21)), None));
        assert_eq!(p.since(2), Some((u32::MAX, 0)));
        (0..40).for_each(|_| p.changed(1, 1));
        assert_eq!(p.since(2), None);
    }
}
