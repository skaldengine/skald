#[derive(Clone, Debug, Default, PartialEq)]
pub struct Still {
    pub epoch: u64,
    pub stamps: Vec<u64>,
}
impl Still {
    pub fn is_same(&self, old: &Self, k: usize) -> bool {
        let stamp = self.stamps.get(k).filter(|s| **s != 0 && self.epoch != 0 && self.epoch == old.epoch);
        stamp.is_some() && stamp == old.stamps.get(k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_known_stamp_of_the_same_time_is_the_same_thing() {
        let of = |epoch, stamps: &[u64]| Still { epoch, stamps: stamps.into() };
        let old = of(7, &[4, 0, 9]);
        let same = |new: &Still| [0, 1, 2, 3].map(|k| new.is_same(&old, k));
        assert_eq!(same(&of(7, &[4, 0, 8, 5])), [true, false, false, false]);
        assert_eq!(same(&of(8, &[4, 0, 9])), [false; 4]);
        assert!(!of(0, &[4]).is_same(&of(0, &[4]), 0) && !of(7, &[]).is_same(&old, 0));
    }
}
