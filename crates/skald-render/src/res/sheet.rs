use std::{
    borrow::Cow,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
};

static NEXT: AtomicU64 = AtomicU64::new(1);

pub type Patch = [u32; 4];

pub struct Sheet {
    pub id: u64,
    pub size: [u32; 2],
    pub bytes: u32,
    inner: Mutex<Inner>,
}
#[derive(Default)]
pub struct Inner {
    pub px: Vec<u8>,
    pub offsets: Vec<u64>,
    dirty: Vec<Patch>,
    edition: u64,
}
impl Sheet {
    pub fn empty(size: [u32; 2], bytes: u32) -> Self {
        let px = vec![0; (size[0] * size[1] * bytes) as usize];
        Self::with(size, bytes, Inner { px, offsets: vec![0], ..Default::default() })
    }
    pub fn picture(size: [u32; 2], rgba: Vec<u8>) -> Self {
        let mut i = Inner { px: rgba, offsets: vec![0], ..Default::default() };
        let (mut s, mut from) = (size, 0);
        while s[0].max(s[1]) > 1 {
            let half = s.map(|v| (v / 2).max(1));
            let small = shrink(&i.px[from..], s, half);
            from = i.px.len();
            i.offsets.push(from as u64);
            i.px.extend(small);
            s = half;
        }
        Self::with(size, 4, i)
    }
    fn with(size: [u32; 2], bytes: u32, inner: Inner) -> Self {
        Self { id: NEXT.fetch_add(1, Ordering::Relaxed), size, bytes, inner: Mutex::new(inner) }
    }
    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn put(&self, at: Patch, px: &[u8]) {
        let (w, b) = (self.size[0] as usize, self.bytes as usize);
        let row = at[2] as usize * b;
        let mut i = self.lock();
        for (y, line) in px.chunks_exact(row.max(1)).enumerate() {
            let o = ((at[1] as usize + y) * w + at[0] as usize) * b;
            i.px[o..o + row].copy_from_slice(line);
        }
        i.dirty.push(at);
        i.edition += 1;
    }
    pub fn swap(&self, px: Vec<u8>) -> Vec<u8> {
        let mut i = self.lock();
        if px.len() != i.px.len() {
            return px;
        }
        i.dirty = vec![[0, 0, self.size[0], self.size[1]]];
        i.edition += 1;
        std::mem::replace(&mut i.px, px)
    }
    pub fn edition(&self) -> (u64, u64) {
        (self.id, self.lock().edition)
    }
}
impl Inner {
    pub fn changes(&mut self) -> Vec<Patch> {
        std::mem::take(&mut self.dirty)
    }
    pub fn cut(&self, wide: u32, bytes: u32, at: Patch) -> Cow<'_, [u8]> {
        let (row, b) = (wide as usize * bytes as usize, bytes as usize);
        if at[0] == 0 && at[2] == wide {
            return Cow::Borrowed(&self.px[at[1] as usize * row..(at[1] + at[3]) as usize * row]);
        }
        let line = |y: u32| {
            let o = y as usize * row + at[0] as usize * b;
            &self.px[o..o + at[2] as usize * b]
        };
        Cow::Owned((at[1]..at[1] + at[3]).flat_map(|y| line(y).iter().copied()).collect())
    }
}
fn shrink(px: &[u8], [w, h]: [u32; 2], half: [u32; 2]) -> Vec<u8> {
    let mut out = Vec::with_capacity((half[0] * half[1] * 4) as usize);
    for y in 0..half[1] {
        for x in 0..half[0] {
            let mut s = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let o = (((y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)) * 4) as usize;
                let a = px[o + 3] as u32;
                (0..3).for_each(|k| s[k] += px[o + k] as u32 * a);
                s[3] += a;
            }
            (0..3).for_each(|k| out.push((s[k] / s[3].max(1)) as u8));
            out.push((s[3] / 4) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patches_land_where_they_belong() {
        let s = Sheet::empty([4, 3], 1);
        s.put([1, 1, 2, 2], &[1, 2, 3, 4]);
        let mut i = s.lock();
        assert_eq!(i.px, [0, 0, 0, 0, 0, 1, 2, 0, 0, 3, 4, 0]);
        assert_eq!((i.changes(), i.changes()), (vec![[1, 1, 2, 2]], vec![]));
        assert_eq!(*i.cut(4, 1, [1, 1, 2, 2]), [1, 2, 3, 4]);
        assert!(matches!(i.cut(4, 1, [0, 1, 4, 2]), Cow::Borrowed([0, 1, 2, 0, 0, 3, 4, 0])));
    }
    #[test]
    fn a_new_picture_takes_the_place_of_the_old_one() {
        let s = Sheet::empty([2, 1], 4);
        let first = s.edition();
        assert_eq!(s.swap(vec![7; 8]), [0; 8]);
        assert_eq!(s.swap(vec![9; 3]), [9; 3], "a picture of another size is not taken");
        assert!(s.edition() != first && s.edition().0 == first.0);
        let mut i = s.lock();
        assert_eq!((i.changes(), &i.px[..]), (vec![[0, 0, 2, 1]], &[7; 8][..]));
    }
    #[test]
    fn small_levels_ignore_the_colour_of_clear_points() {
        let s = Sheet::picture([2, 1], vec![200, 100, 0, 255, 0, 0, 255, 0]);
        assert_eq!(s.lock().px[8..], [200, 100, 0, 127]);
    }
}
