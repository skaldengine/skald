use super::NONE;
use crate::frame::Turn;
use std::collections::BTreeMap;

const NEW: u32 = 1 << 30;
const WAITS: u32 = 1 << 31;

#[derive(Default)]
pub struct Soft {
    waits: BTreeMap<u32, u32>,
    new: BTreeMap<u32, u32>,
}
impl Soft {
    pub fn rows(&mut self, news: BTreeMap<u32, u32>, turn: Turn) -> BTreeMap<u32, u32> {
        let mut out = BTreeMap::new();
        for (p, s) in news {
            self.new.remove(&p);
            if s == NONE {
                self.waits.remove(&p);
                out.insert(p, NONE);
            } else {
                self.waits.insert(p, s);
                out.insert(p, s | WAITS);
            }
        }
        if turn == Turn::On {
            return out;
        }
        out.extend(std::mem::take(&mut self.new));
        let come = std::mem::take(&mut self.waits);
        if turn == Turn::Now {
            out.extend(come);
        } else {
            out.extend(come.iter().map(|(p, s)| (*p, s | NEW)));
            self.new = come;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn one(p: u32, s: u32) -> BTreeMap<u32, u32> {
        [(p, s)].into()
    }
    #[test]
    fn a_page_waits_then_fades_in_then_is_there() {
        let mut s = Soft::default();
        assert_eq!(s.rows(one(7, 3), Turn::On), one(7, 3 | WAITS));
        assert_eq!(s.rows(BTreeMap::new(), Turn::On), BTreeMap::new());
        assert_eq!(s.rows(BTreeMap::new(), Turn::Start), one(7, 3 | NEW));
        assert_eq!(s.rows(BTreeMap::new(), Turn::Start), one(7, 3));
        assert_eq!(s.rows(BTreeMap::new(), Turn::Start), BTreeMap::new());
    }
    #[test]
    fn a_page_that_goes_does_not_come_back() {
        let mut s = Soft::default();
        s.rows(one(7, 3), Turn::On);
        assert_eq!(s.rows(one(7, NONE), Turn::On), one(7, NONE));
        assert_eq!(s.rows(BTreeMap::new(), Turn::Start), BTreeMap::new());
        s.rows(one(7, 3), Turn::Start);
        assert_eq!(s.rows(one(7, NONE), Turn::Start), one(7, NONE));
        assert_eq!(s.rows(one(7, 4), Turn::Now), one(7, 4));
    }
}
