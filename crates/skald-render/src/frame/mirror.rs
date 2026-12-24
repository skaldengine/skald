//! Was die Karte von einer Liste schon hat. In den meisten Bildern steht das meiste still: Verglichen wird mit dem
//! letzten Mal, und nur was anders ist, reist noch einmal. Wer zuletzt etwas bewegt hat, muss dafür niemand melden.
use bytemuck::{NoUninit, bytes_of, cast_slice};
use skald_gpu::{Buffer, Cmd};
use skald_work::gather;
use std::{
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

/// So viele Zeilen vergleicht ein Kern am Stück
const GRAIN: usize = 256;
/// Liegen so wenige gleiche dazwischen, reisen sie mit: Ein Stück mehr kostet auch etwas
const GAP: usize = 4;
/// So viele Stücke höchstens, sonst werden die Lücken größer
const MOST: usize = 256;

pub(crate) struct Mirror<T> {
    old: Vec<T>,
    /// Das Bild, mit dem es hinaufging, wurde abgeschickt. `None`: Dort liegt noch nichts
    sent: Option<Arc<AtomicBool>>,
}
impl<T> Default for Mirror<T> {
    fn default() -> Self {
        Self { old: vec![], sent: None }
    }
}
impl<T: NoUninit + Sync> Mirror<T> {
    /// Liegt auf der Karte, was [`Self::old`] sagt?
    pub fn is_there(&self) -> bool {
        self.sent.as_ref().is_some_and(|s| s.load(Relaxed))
    }
    /// Der Speicher dort ist ein anderer
    pub fn forget(&mut self) {
        self.sent = None;
    }
    /// Was zuletzt hinaufging
    pub fn old(&self) -> &[T] {
        &self.old
    }
    /// Stücke von `new`, die dort noch fehlen, von vorn nach hinten
    pub fn news(&self, new: &[T]) -> Vec<Range<usize>> {
        if !self.is_there() {
            return std::iter::once(0..new.len()).filter(|r| !r.is_empty()).collect();
        }
        let found = gather(new.len(), GRAIN, |r, out| {
            // Meist ist das ganze Stück gleich, das sieht der Vergleich am schnellsten
            if self.old.get(r.clone()).is_some_and(|o| cast_slice::<T, u8>(o) == cast_slice::<T, u8>(&new[r.clone()])) {
                return;
            }
            for k in r {
                if self.old.get(k).is_none_or(|o| bytes_of(o) != bytes_of(&new[k])) {
                    add(out, k..k + 1, GAP);
                }
            }
        });
        let mut gap = GAP;
        let mut all = joined(found, gap);
        while all.len() > MOST {
            gap *= 4;
            all = joined(all, gap);
        }
        all
    }
    /// Diese Stücke von `new` hinauf nach `to`. Barrieren davor und danach setzt, wer ruft
    pub fn send(&mut self, cmd: &Cmd, to: &Buffer, new: &[T], parts: &[Range<usize>]) {
        cmd.upload_parts(to, new, parts);
        self.keep(new, parts);
        self.sent = Some(cmd.sent());
    }
    fn keep(&mut self, new: &[T], parts: &[Range<usize>]) {
        self.old.truncate(new.len());
        let n = self.old.len();
        for p in parts.iter().filter(|p| p.start < n) {
            let p = p.start..p.end.min(n);
            self.old[p.clone()].copy_from_slice(&new[p]);
        }
        self.old.extend_from_slice(&new[n..]);
    }
}
/// Anhängen. Liegt nur wenig dazwischen, wird es mit dem letzten eines
fn add(to: &mut Vec<Range<usize>>, r: Range<usize>, gap: usize) {
    match to.last_mut() {
        Some(l) if r.start <= l.end + gap => l.end = r.end,
        _ => to.push(r),
    }
}
fn joined(all: Vec<Range<usize>>, gap: usize) -> Vec<Range<usize>> {
    let mut out = Vec::with_capacity(all.len());
    all.into_iter().for_each(|r| add(&mut out, r, gap));
    out
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;
    /// Tut, als wäre alles angekommen
    fn after(old: &[u32]) -> Mirror<u32> {
        Mirror { old: old.to_vec(), sent: Some(Arc::new(AtomicBool::new(true))) }
    }
    #[test]
    fn only_what_changed_travels() {
        let old: Vec<u32> = (0..2000).collect();
        let mut m = after(&old);
        assert!(m.news(&old).is_empty());
        let mut new = old.clone();
        for k in [3, 5, 100, 255, 256, 1999] {
            new[k] = 7777;
        }
        let parts = m.news(&new);
        assert_eq!(parts, [3..6, 100..101, 255..257, 1999..2000]);
        m.keep(&new, &parts);
        assert_eq!(m.old, new);
        // Kürzer und wieder länger: Was wegfiel, zählt als neu
        assert!(m.news(&new[..1500]).is_empty());
        m.keep(&new[..1500], &[]);
        assert_eq!(m.old().len(), 1500);
        let parts = m.news(&new);
        assert_eq!(parts, [1500..2000]);
        m.keep(&new, &parts);
        assert_eq!(m.old, new);
    }
    #[test]
    fn a_picture_that_was_never_sent_brought_nothing() {
        let mut m = after(&[1, 2, 3]);
        m.sent = Some(Arc::new(AtomicBool::new(false)));
        assert_eq!(m.news(&[1, 2, 3]), [0..3]);
        m.forget();
        assert_eq!((m.news(&[1, 2]), m.news(&[]).len()), (vec![0..2], 0));
    }
    #[test]
    fn many_pieces_become_fewer_larger_ones() {
        let old = vec![0; 20_000];
        let new: Vec<u32> = (0..20_000).map(|k| (k % 10 == 0) as u32).collect();
        let parts = after(&old).news(&new);
        assert!(parts.len() <= MOST && parts[0].start == 0);
        assert!((0..20_000).step_by(10).all(|k| parts.iter().any(|p| p.contains(&k))));
    }
}
