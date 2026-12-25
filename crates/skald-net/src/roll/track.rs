use crate::{
    bits::{Bad, Got, Reader, Writer},
    share::Press,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Beat {
    pub here: bool,
    pub press: Press,
    pub talk: Vec<u8>,
}
pub const TALK: usize = 240;
impl Beat {
    pub fn held(&self) -> Self {
        let press = Press { look: [0; 2], wheel: 0, ..self.press };
        Self { here: self.here, press, talk: vec![] }
    }
    pub(super) fn write(&self, w: &mut Writer, old: &Self) {
        w.bit(self != old);
        if self != old {
            w.bit(self.here);
            self.press.write(w, &old.press);
            w.blob(&self.talk);
        }
    }
    pub(super) fn read(r: &mut Reader, old: &Self) -> Got<Self> {
        if !r.bit()? {
            return Ok(old.clone());
        }
        let here = r.bit()?;
        let press = Press { n: old.press.n, ..Press::read(r, &old.press)? };
        Ok(Self { here, press, talk: r.blob(TALK)? })
    }
}
#[derive(Clone, Default)]
pub struct Track {
    changes: Vec<(u32, Beat)>,
    pub have: u32,
}
pub(super) fn blank() -> Beat {
    Beat { press: Press { dt: 1, ..Default::default() }, ..Default::default() }
}
impl Track {
    pub fn push(&mut self, b: Beat) {
        self.push_to(b, self.have + 1);
    }
    fn push_to(&mut self, b: Beat, to: u32) {
        if to <= self.have {
            return;
        }
        if self.changes.last().map_or(blank(), |c| c.1.clone()) != b {
            self.changes.push((self.have, b));
        }
        self.have = to;
    }
    pub fn at(&self, t: u32) -> Beat {
        let k = self.changes.partition_point(|c| c.0 <= t);
        let b = k.checked_sub(1).map_or(blank(), |k| self.changes[k].1.clone());
        if t < self.have { b } else { b.held() }
    }
    pub(super) fn start(&mut self, from: u32, other: &Self) {
        let k = other.changes.partition_point(|c| c.0 <= from).saturating_sub(1);
        self.changes = other.changes[k..].to_vec();
    }
    pub fn write(&self, w: &mut Writer, from: u32, to: u32) {
        let mut old = from.checked_sub(1).map_or(blank(), |t| self.at(t));
        let mut t = from;
        while t < to {
            let b = self.at(t);
            let k = self.changes.partition_point(|c| c.0 <= t);
            let end = self.changes.get(k).map_or(to, |c| c.0).min(to);
            w.small(end - t);
            b.write(w, &old);
            (old, t) = (b, end);
        }
    }
    pub fn read(&mut self, r: &mut Reader, from: u32, to: u32) -> Got<()> {
        if from > self.have || to < from {
            return Err(Bad("a gap in the input"));
        }
        let mut old = from.checked_sub(1).map_or(blank(), |t| self.at(t));
        let mut t = from;
        while t < to {
            let n = r.small()?;
            if n == 0 || n > to - t {
                return Err(Bad("input"));
            }
            let b = Beat::read(r, &old)?;
            self.push_to(b.clone(), t + n);
            (old, t) = (b, t + n);
        }
        Ok(())
    }
}
