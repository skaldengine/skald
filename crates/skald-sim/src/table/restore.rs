use super::{Column, Data, Table, Type};

impl Column {
    pub(crate) fn words(&self) -> u64 {
        if let Type::Choice(w) = &self.kind { w.len() as u64 } else { u64::MAX }
    }
}
impl Table {
    pub(crate) fn restore(&mut self, turn: Vec<u16>, live: Vec<u32>, free: Vec<u32>) {
        let n = turn.len();
        self.count = live.iter().filter(|l| **l != 0).count();
        (self.turn, self.live, self.free) = (turn, live, free);
        for c in &mut self.cols {
            match &mut c.data {
                Data::F(v) => v.resize(n, c.first),
                Data::U(v) => v.resize(n, c.first as u32),
            }
        }
        let mut seen = vec![false; n];
        let empty = |r: &u32| {
            let r = *r as usize;
            r < n && self.live[r] == 0 && !std::mem::replace(&mut seen[r], true)
        };
        if !self.free.iter().all(empty) {
            self.refree();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_empty_rows_are_free() {
        for free in [vec![1, 9], vec![0], vec![1, 1], vec![1, 2]] {
            let mut t = Table::new("fox");
            t.restore(vec![1; 3], vec![1, 0, 0], free);
            let mut rows: Vec<usize> = (0..3).map(|_| t.spawn().unwrap().row()).collect();
            rows.sort_unstable();
            assert_eq!((rows, t.count()), (vec![1, 2, 3], 4));
        }
    }
}
