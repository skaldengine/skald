//! Abstand halten: schnell wissen, ob in der Nähe schon etwas steht.
use glam::Vec3;
use std::collections::HashMap;

/// Was schon steht, in Würfeln so groß wie der Abstand
pub struct Near {
    cell: f32,
    all: HashMap<[i32; 3], Vec<Vec3>>,
}
impl Near {
    pub fn new(cell: f32) -> Self {
        Self { cell: cell.max(0.02), all: HashMap::new() }
    }
    fn key(&self, p: Vec3) -> [i32; 3] {
        (p / self.cell).floor().as_ivec3().to_array()
    }
    pub fn add(&mut self, p: Vec3) {
        self.all.entry(self.key(p)).or_default().push(p);
    }
    pub fn free(&self, p: Vec3) -> bool {
        let k = self.key(p);
        (0..27).all(|i| {
            let k = [k[0] + i % 3 - 1, k[1] + i / 3 % 3 - 1, k[2] + i / 9 - 1];
            self.all.get(&k).is_none_or(|v| v.iter().all(|q| q.distance(p) >= self.cell))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nothing_stands_closer_than_the_gap() {
        let mut n = Near::new(0.5);
        n.add(Vec3::new(0.49, 0.0, 0.0));
        assert!(!n.free(Vec3::new(0.51, 0.0, 0.0)) && !n.free(Vec3::new(0.0, 0.0, 0.0)));
        assert!(n.free(Vec3::new(1.0, 0.0, 0.0)));
    }
}
