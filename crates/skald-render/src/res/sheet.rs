//! Bogen: ein unkomprimiertes Bild für die Oberfläche, das der Hauptspeicher vorhält und das sich stückweise ändern
//! darf. So kommen Buchstaben, Bilder der Anzeige und Vorschaubilder von Spielständen auf die Karte.
use std::sync::{
    Mutex, MutexGuard,
    atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(1);

/// Ein Rechteck in Punkten: x, y, Breite, Höhe
pub type Patch = [u32; 4];

pub struct Sheet {
    /// Unverwechselbar, solange das Programm läuft
    pub id: u64,
    pub size: [u32; 2],
    /// Bytes je Punkt: 1 = Abstandsfeld, 4 = Farbe mit Deckkraft
    pub bytes: u32,
    inner: Mutex<Inner>,
}
#[derive(Default)]
pub struct Inner {
    /// Alle Stufen hintereinander, die feinste zuerst
    pub px: Vec<u8>,
    pub offsets: Vec<u64>,
    dirty: Vec<Patch>,
}
impl Sheet {
    /// Leerer Bogen, der sich nach und nach füllt
    pub fn empty(size: [u32; 2], bytes: u32) -> Self {
        let px = vec![0; (size[0] * size[1] * bytes) as usize];
        Self::with(size, bytes, Inner { px, offsets: vec![0], dirty: vec![] })
    }
    /// Fertiges Bild in Farbe, kleinere Stufen kommen dazu
    pub fn picture(size: [u32; 2], rgba: Vec<u8>) -> Self {
        let mut i = Inner { px: rgba, offsets: vec![0], dirty: vec![] };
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
    /// Einen Teil der feinsten Stufe ersetzen
    pub fn put(&self, at: Patch, px: &[u8]) {
        let (w, b) = (self.size[0] as usize, self.bytes as usize);
        let row = at[2] as usize * b;
        let mut i = self.lock();
        for (y, line) in px.chunks_exact(row.max(1)).enumerate() {
            let o = ((at[1] as usize + y) * w + at[0] as usize) * b;
            i.px[o..o + row].copy_from_slice(line);
        }
        i.dirty.push(at);
    }
}
impl Inner {
    /// Was sich seit dem letzten Mal geändert hat
    pub fn changes(&mut self) -> Vec<Patch> {
        std::mem::take(&mut self.dirty)
    }
}
/// Auf halbe Größe mitteln. Farbe zählt nach Deckkraft, sonst säumen durchsichtige Ränder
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
    }
    #[test]
    fn small_levels_ignore_the_colour_of_clear_points() {
        let s = Sheet::picture([2, 1], vec![200, 100, 0, 255, 0, 0, 255, 0]);
        assert_eq!(s.lock().px[8..], [200, 100, 0, 127]);
    }
}
