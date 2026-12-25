use std::collections::HashMap;

const REST: u64 = 3;

#[derive(Default)]
pub(crate) struct Slots {
    at: HashMap<u64, u32>,
    all: Vec<(u64, u64)>,
    free: Vec<u32>,
}
impl Slots {
    pub fn of(&mut self, mut id: u64, n: u64) -> u32 {
        loop {
            match self.at.get(&id) {
                Some(&s) if self.all[s as usize].1 == n => id = id.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
                Some(&s) => {
                    self.all[s as usize].1 = n;
                    return s;
                }
                None => break,
            }
        }
        let s = self.free.pop().unwrap_or_else(|| {
            self.all.push((0, 0));
            self.all.len() as u32 - 1
        });
        self.all[s as usize] = (id, n);
        self.at.insert(id, s);
        s
    }
    pub fn tidy(&mut self, n: u64) {
        let (all, free) = (&self.all, &mut self.free);
        self.at.retain(|_, s| {
            let keep = all[*s as usize].1 + REST > n;
            if !keep {
                free.push(*s);
            }
            keep
        });
        free.sort_unstable_by(|a, b| b.cmp(a));
    }
    pub fn len(&self) -> usize {
        self.all.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lamps_keep_their_place() {
        let mut s = Slots::default();
        assert_eq!([s.of(7, 1), s.of(9, 1), s.of(7, 1)], [0, 1, 2]);
        s.tidy(1);
        assert_eq!(s.of(9, 2), 1);
        s.tidy(2);
        assert_eq!(s.of(5, 3), 3);
        s.of(9, 3);
        s.tidy(3);
        s.of(9, 4);
        s.tidy(4);
        assert_eq!((s.of(6, 5), s.len()), (0, 4));
    }
}
