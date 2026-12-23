//! Wer ist in der Nähe? Alle nach Feldern sortiert, eine Suche schaut nur in die Felder ringsum.
use glam::Vec2;

#[derive(Clone, Default)]
pub struct Grid {
    size: f32,
    /// Feld und Nummer, nach Feld sortiert
    list: Vec<((i32, i32), u32)>,
    at: Vec<Vec2>,
}
impl Grid {
    pub fn fill(&mut self, size: f32, at: impl Iterator<Item = Vec2>) {
        self.size = size;
        self.at.clear();
        self.at.extend(at);
        self.list.clear();
        self.list.extend(self.at.iter().enumerate().map(|(i, p)| (field(*p, size), i as u32)));
        self.list.sort_unstable();
    }
    /// Alle höchstens `far` entfernten, in fester Reihenfolge
    pub fn near(&self, p: Vec2, far: f32, mut f: impl FnMut(usize, f32)) {
        if self.list.is_empty() {
            return;
        }
        let (lo, hi) = (field(p - far, self.size), field(p + far, self.size));
        for x in lo.0..=hi.0 {
            let from = self.list.partition_point(|e| e.0 < (x, lo.1));
            for (_, i) in self.list[from..].iter().take_while(|e| e.0 <= (x, hi.1)) {
                let d = self.at[*i as usize].distance(p);
                if d <= far {
                    f(*i as usize, d);
                }
            }
        }
    }
}
fn field(p: Vec2, size: f32) -> (i32, i32) {
    ((p.x / size).floor() as i32, (p.y / size).floor() as i32)
}
