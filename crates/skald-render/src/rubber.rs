use std::collections::VecDeque;

pub const CELL: [f32; 2] = [0.10, 0.05];
pub const WIDE: u32 = 8192;
const KEPT: usize = 2048;
const JUMP: u32 = 64;
const NONE: [u32; 4] = [u32::MAX, u32::MAX, 0, 0];

#[derive(Clone, Debug)]
pub struct Rubber {
    pub data: Vec<u8>,
    pub high: u32,
    pub band: u32,
    pub len: f32,
    pub half: f32,
    pub version: u64,
    pub changed: VecDeque<[u32; 4]>,
}
impl Rubber {
    pub fn new(len: f32, half: f32) -> Self {
        let long = (len / CELL[0]).ceil() as u32;
        let band = (half * 2.0 / CELL[1]).ceil() as u32;
        let high = long.div_ceil(WIDE) * band;
        Self { data: vec![0; (WIDE * high) as usize], high, band, len, half, version: 1, changed: VecDeque::new() }
    }
    pub fn paint(&mut self, at: [f32; 2], go: [f32; 2], width: f32, dark: f32) {
        let steps = (go[0].hypot(go[1]) / 0.07).ceil().clamp(1.0, 60.0) as u32;
        let across = (width / CELL[1]).round().max(1.0) as i32;
        let (mut part, mut last) = (NONE, None::<[u32; 2]>);
        for k in 0..steps {
            let f = k as f32 / steps as f32;
            let s = (at[0] - go[0] * f).rem_euclid(self.len);
            let t = at[1] - go[1] * f + self.half;
            let i = (s / CELL[0]) as u32;
            let (x, row) = (i % WIDE, i / WIDE);
            if last.replace([x, row]).is_some_and(|l| l[1] != row || l[0].abs_diff(x) > JUMP) {
                self.note(std::mem::replace(&mut part, NONE));
            }
            let first = (t / CELL[1]) as i32 - across / 2;
            for j in 0..across {
                let y = first + j;
                if y < 0 || y >= self.band as i32 {
                    continue;
                }
                let edge = ((j as f32 + 0.5) / across as f32 * 2.0 - 1.0).abs();
                let grain = 0.7
                    + 0.3 * (((i.wrapping_mul(2654435761) ^ (y as u32).wrapping_mul(40503)) >> 13) % 8) as f32 / 7.0;
                let v = dark * (0.62 + 0.38 * edge) * grain * 26.0;
                let y = row * self.band + y as u32;
                let c = &mut self.data[(y * WIDE + x) as usize];
                *c = c.saturating_add((v * (1.0 - *c as f32 / 235.0).max(0.0)) as u8);
                part = [part[0].min(x), part[1].min(y), part[2].max(x + 1), part[3].max(y + 1)];
            }
        }
        self.note(part);
    }
    fn note(&mut self, part: [u32; 4]) {
        if part[0] < part[2] {
            self.version += 1;
            if self.changed.len() == KEPT {
                self.changed.pop_front();
            }
            self.changed.push_back(part);
        }
    }
    pub fn since(&self, version: u64) -> Option<impl Iterator<Item = [u32; 4]> + '_> {
        let n = self.version.checked_sub(version)? as usize;
        (n <= self.changed.len()).then(|| self.changed.iter().skip(self.changed.len() - n).copied())
    }
    pub fn cut(&self, [x0, y0, x1, y1]: [u32; 4]) -> Vec<u8> {
        let row = |y: u32| &self.data[(y * WIDE + x0) as usize..(y * WIDE + x1) as usize];
        (y0..y1).flat_map(row).copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_skid_lies_where_the_tyre_was() {
        let mut r = Rubber::new(1700.0, 7.0);
        assert_eq!(r.high, 3 * r.band);
        for _ in 0..6 {
            r.paint([1000.0, 2.0], [1.3, 0.0], 0.24, 1.0);
        }
        let read = |s: f32, t: f32| {
            let (i, j) = ((s / CELL[0]) as u32, ((t + 7.0) / CELL[1]) as u32);
            r.data[((i / WIDE * r.band + j) * WIDE + i % WIDE) as usize]
        };
        assert!(read(999.5, 2.0) > 60 && read(999.5, 2.4) == 0 && read(1001.0, 2.0) == 0);
        assert_eq!(r.changed.len(), 6);
    }
    #[test]
    fn a_skid_over_the_line_changes_only_its_ends() {
        let mut r = Rubber::new(1700.0, 7.0);
        for at in [0.5, WIDE as f32 * CELL[0] + 0.5] {
            r.paint([at, 0.0], [1.2, 0.0], 0.24, 1.0);
        }
        assert_eq!(r.changed.len(), 4);
        assert!(r.changed.iter().all(|c| (c[2] - c[0]) * (c[3] - c[1]) < 200), "{:?}", r.changed);
        assert_eq!(r.since(1).unwrap().count(), 4);
    }
}
