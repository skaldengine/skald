//! Speicher zählen, ohne ihn zu bremsen: eine Zählung je Thread für das, was ein Bild anfordert, eine gemeinsame für
//! das, was der Prozess gerade hält.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    sync::atomic::{AtomicI64, Ordering::Relaxed},
};

/// So viel sammelt ein Thread, bevor er es der gemeinsamen Zählung sagt: sonst stritten alle um dieselbe Zeile
const LUMP: i64 = 256 << 10;

thread_local! {
    /// Anforderungen und Bytes dieses Threads
    static SEEN: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static DEBT: Cell<i64> = const { Cell::new(0) };
}
static HELD: AtomicI64 = AtomicI64::new(0);

/// Allokator des Systems mit Zähler: `#[global_allocator] static A: Counting = Counting(System);`
pub struct Counting<A = System>(pub A);

/// Anforderungen und Bytes dieses Threads seit seinem Beginn
pub fn seen() -> (u64, u64) {
    SEEN.try_with(Cell::get).unwrap_or_default()
}
/// Bytes, die das Programm gerade hält, auf etwa ein Viertel MB je Thread genau
pub fn held() -> u64 {
    HELD.load(Relaxed).max(0) as u64
}
#[inline]
fn count(new: usize, by: i64) {
    // Beim Abbau eines Threads gibt es den Zähler nicht mehr
    if new > 0 {
        let _ = SEEN.try_with(|s| {
            let (n, b) = s.get();
            s.set((n + 1, b + new as u64));
        });
    }
    let _ = DEBT.try_with(|d| {
        let v = d.get() + by;
        if v.abs() < LUMP {
            d.set(v);
        } else {
            d.set(0);
            HELD.fetch_add(v, Relaxed);
        }
    });
}
// Reicht alles unverändert weiter, daneben wird nur gezählt
unsafe impl<A: GlobalAlloc> GlobalAlloc for Counting<A> {
    #[inline]
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count(l.size(), l.size() as i64);
        unsafe { self.0.alloc(l) }
    }
    #[inline]
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        count(0, -(l.size() as i64));
        unsafe { self.0.dealloc(p, l) }
    }
    #[inline]
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        count(l.size(), l.size() as i64);
        unsafe { self.0.alloc_zeroed(l) }
    }
    #[inline]
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        count(new, new as i64 - l.size() as i64);
        unsafe { self.0.realloc(p, l, new) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[global_allocator]
    static A: Counting = Counting(System);
    #[test]
    fn counts_what_this_thread_asks_for() {
        let a = seen();
        let v = std::hint::black_box(vec![1u8; 5000]);
        let b = seen();
        assert_eq!((b.0 - a.0, b.1 - a.1), (1, 5000));
        drop(v);
        assert_eq!(seen(), b);
    }
    #[test]
    fn knows_what_is_held() {
        let _alone = crate::memory::tests::ALONE.lock();
        let before = held();
        let v = std::hint::black_box(vec![1u8; 64 << 20]);
        assert!(held() > before + (60 << 20));
        drop(v);
        assert!(held() < before + (32 << 20));
    }
}
