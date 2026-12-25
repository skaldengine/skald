mod later;

use super::*;
use std::{
    io::{Read, Seek, SeekFrom},
    sync::{Arc, atomic::AtomicU64},
};

/// Leerer Ordner nur für diesen Test
fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("skald_files_{name}_{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(&d).unwrap();
    d
}
/// Rauschen, das sich nicht packen lässt
fn noise(n: usize, mut s: u32) -> Vec<u8> {
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 24) as u8
        })
        .collect()
}
fn text(n: usize) -> Vec<u8> {
    (0..n).map(|i| b"abcd efgh ijkl\n"[(i / 7 + i) % 15]).collect()
}
fn write(d: &Path, name: &str, limit: Option<u64>, all: &[(&str, &[u8])]) -> Vec<PackId> {
    let mut w = Writer::new(d, name, limit);
    all.iter().for_each(|(n, b)| w.add(n, b).unwrap());
    w.finish().unwrap()
}
fn load(d: &Path, packs: Vec<PackId>) -> std::result::Result<Packs, String> {
    let m = Manifest { packs, ..Default::default() };
    Packs::of(d, &m).map(Option::unwrap).map_err(|e| format!("{e:#}"))
}

#[derive(Default)]
struct Held {
    bytes: Vec<u8>,
    calls: AtomicU64,
    read: AtomicU64,
}
impl Bytes for Held {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }
    fn read_at(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        self.read.fetch_add(out.len() as u64, Ordering::Relaxed);
        let from = self.bytes.get(at as usize..at as usize + out.len()).ok_or(ErrorKind::UnexpectedEof)?;
        out.copy_from_slice(from);
        Ok(())
    }
}
fn hold(f: &Path) -> anyhow::Result<(Pack, Vec<Entry>)> {
    let held = Held { bytes: std::fs::read(f)?, ..Default::default() };
    Pack::from_bytes(f.file_name().unwrap().to_str().unwrap(), Arc::new(held))
}
fn load_held(d: &Path, packs: &[PackId]) -> std::result::Result<Packs, String> {
    let files = packs.iter().map(|p| d.join(&p.file)).chain(packs::patches(d));
    files
        .map(|f| hold(&f))
        .collect::<anyhow::Result<_>>()
        .and_then(|all| Packs::join(d, all))
        .map_err(|e| e.to_string())
}
fn both(d: &Path, packs: Vec<PackId>) -> [Packs; 2] {
    let held = load_held(d, &packs).unwrap();
    [load(d, packs).unwrap(), held]
}

#[test]
fn ranges_across_blocks_and_parts() {
    let d = folder("ranges");
    let (a, b, c) = (noise(3 * BLOCK + 77, 1), text(5 * BLOCK + 1), noise(9 * BLOCK, 5));
    let ids = write(&d, "base", Some(1 << 20), &[("a", &a), ("t/b", &b), ("t/c", &c), ("t/leer", b"")]);
    assert!(ids.len() >= 3, "{ids:?}");
    assert_eq!((&*ids[0].file, &*ids[1].file), ("base.skp", "base.2.skp"));
    ids.iter().for_each(|i| assert!(std::fs::metadata(d.join(&i.file)).unwrap().len() <= 1 << 20));
    for p in both(&d, ids) {
        for (n, x) in [("a", &a), ("t/b", &b), ("t/c", &c)] {
            assert!(p.read(n).unwrap() == *x, "{n}");
            let (k, end) = (BLOCK as u64, x.len() as u64);
            for (o, l) in [(0, 1), (k - 1, 2), (k, BLOCK), (5, 3 * BLOCK), (end - 3, 3), (end, 0)] {
                assert!(p.read_range(n, o, l).unwrap() == x[o as usize..o as usize + l], "{n} {o} {l}");
            }
            assert_eq!(p.read_range(n, end - 1, 2).unwrap_err().kind(), ErrorKind::UnexpectedEof);
        }
        assert!(p.read("t/leer").unwrap().is_empty());
        assert!(p.get("t/b").unwrap().stored() < b.len() as u64 / 4 && p.get("a").unwrap().stored() == a.len() as u64);
    }
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn stream_equals_file() {
    let d = folder("stream");
    let a = noise(2 * BLOCK + 9, 3);
    for p in both(&d, write(&d, "base", None, &[("a", &a)])) {
        let (mut s, mut v) = (p.stream("a").unwrap(), vec![]);
        s.read_to_end(&mut v).unwrap();
        assert!(v == a);
        s.seek(SeekFrom::End(-4)).unwrap();
        v.clear();
        s.read_to_end(&mut v).unwrap();
        assert_eq!(v, a[a.len() - 4..]);
    }
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn many_threads_read_at_once() {
    let d = folder("threads");
    let a = noise(20 * BLOCK, 9);
    let all = both(&d, write(&d, "base", None, &[("a", &a)]));
    std::thread::scope(|s| {
        for t in 0..32usize {
            let (p, a) = (&all[t % 2], &a);
            s.spawn(move || {
                for i in 0..40 {
                    let o = (t * 7919 + i * 104729) % (a.len() - 5000);
                    assert!(p.read_range("a", o as u64, 5000).unwrap() == a[o..o + 5000]);
                }
            });
        }
    });
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn patches_override_in_order() {
    let d = folder("order");
    let big = noise(5 * BLOCK, 2);
    let ids = write(&d, "base", Some(700 << 10), &[("a", &big), ("b", b"alt"), ("c", b"alt"), ("d", b"alt")]);
    write(&d, "patch10", None, &[("b", b"zehn"), ("a", b"kurz")]);
    let mut w = Writer::new(&d, "patch2", None);
    w.add("b", b"zwei").unwrap();
    w.add("c", b"zwei").unwrap();
    w.gone("d").unwrap();
    w.finish().unwrap();
    for p in both(&d, ids) {
        let t = |n: &str| String::from_utf8(p.read(n).unwrap()).unwrap();
        assert_eq!([t("a"), t("b"), t("c")], ["kurz", "zehn", "zwei"]);
        assert_eq!(p.read("d").unwrap_err().kind(), ErrorKind::NotFound);
    }
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn names_and_folders() {
    let d = folder("names");
    let all: [(&str, &[u8]); 4] = [("s/A.toml", b"1"), ("s/b.toml", b"2"), ("s/u/c.toml", b"3"), ("s2.toml", b"4")];
    for p in both(&d, write(&d, "base", None, &all)) {
        assert_eq!(p.list("s").collect::<Vec<_>>(), ["A.toml", "b.toml"]);
        assert_eq!(p.below("s").collect::<Vec<_>>(), ["A.toml", "b.toml", "u/c.toml"]);
        assert_eq!(p.list("").collect::<Vec<_>>(), ["s2.toml"]);
        assert_eq!(p.name(&d.join("s").join("..").join("s/b.toml")).unwrap(), "s/b.toml");
        assert_eq!((p.name(Path::new("anderswo/x")), p.name(&d.join("../x"))), (None, None));
        assert_eq!(p.read("S/a.TOML").unwrap(), b"1");
    }
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn damage_is_named() {
    let d = folder("damage");
    let (a, b) = (noise(3 * BLOCK, 4), text(BLOCK));
    let ids = write(&d, "base", None, &[("a", &a), ("b", &b)]);
    let more = write(&d, "scene-x", None, &[("c", &a)]);
    let (all, f) = ([ids, more].concat(), d.join("base.skp"));
    let good = std::fs::read(&f).unwrap();
    // Ein gekipptes Bit im zweiten Block: nur wer ihn liest, merkt es
    let mut bad = good.clone();
    bad[40 + BLOCK] ^= 1;
    std::fs::write(&f, &bad).unwrap();
    for (p, help) in both(&d, all.clone()).into_iter().zip(["Copy all files of the game", "Load the game"]) {
        assert!(p.read_range("a", 0, 100).is_ok() && p.read("b").is_ok());
        assert_eq!(p.read("a").unwrap_err().to_string(), format!("base.skp is damaged. {help} again."));
    }
    std::fs::write(&f, &good[..good.len() - 10]).unwrap();
    let short = "base.skp is damaged (the file is too short). Load the game again.";
    assert_eq!(load_held(&d, &all).err().unwrap(), short);
    assert!(
        load(&d, all.clone()).err().unwrap().starts_with("base.skp is damaged (the file is too short). Copy all files")
    );
    std::fs::write(&f, b"etwas anderes").unwrap();
    assert!(load_held(&d, &all).err().unwrap().starts_with("base.skp is damaged ("));
    assert!(load(&d, all.clone()).err().unwrap().starts_with("base.skp is damaged ("));
    std::fs::remove_file(&f).unwrap();
    assert_eq!(load(&d, all.clone()).err().unwrap(), "base.skp is missing. Copy all files of the game again.");
    write(&d, "base", None, &[("a", &b)]);
    assert!(load(&d, all).err().unwrap().starts_with("base.skp belongs to another version of the game."));
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn same_input_same_bytes() {
    let (d, e) = (folder("same1"), folder("same2"));
    let (a, b) = (noise(4 * BLOCK, 6), text(3 * BLOCK + 5));
    let all: [(&str, &[u8]); 3] = [("a", &a), ("b", &b), ("c", b"c")];
    let ids = write(&d, "base", Some(600 << 10), &all);
    assert_eq!(ids, write(&e, "base", Some(600 << 10), &all));
    for i in ids {
        assert!(std::fs::read(d.join(&i.file)).unwrap() == std::fs::read(e.join(&i.file)).unwrap());
    }
    [d, e].iter().for_each(|d| std::fs::remove_dir_all(d).unwrap());
}
#[test]
fn the_same_content_is_stored_once() {
    let d = folder("twice");
    let (a, b) = (noise(3 * BLOCK + 9, 6), text(BLOCK));
    let ids = write(&d, "base", None, &[("a", &a), ("b", &b), ("c", &a), ("d", b""), ("e", b"")]);
    let size = std::fs::metadata(d.join(&ids[0].file)).unwrap().len();
    assert!(size < a.len() as u64 + 8000, "{size}");
    for p in both(&d, ids) {
        assert!(p.read("a").unwrap() == a && p.read("c").unwrap() == a && p.read("b").unwrap() == b);
        assert!(p.read("e").unwrap().is_empty());
    }
    // Mit einer Grenze zeigt kein Eintrag in eine andere Datei
    let ids =
        write(&d, "cut", Some(900 << 10), &[("a", &a), ("x", &noise(2 * BLOCK, 9)), ("c", &a), ("b", &b), ("f", &b)]);
    assert!(ids.len() >= 2, "{ids:?}");
    ids.iter().for_each(|i| assert!(std::fs::metadata(d.join(&i.file)).unwrap().len() <= 900 << 10));
    for p in both(&d, ids) {
        assert!(["a", "c"].iter().all(|n| p.read(n).unwrap() == a));
        assert!(["b", "f"].iter().all(|n| p.read(n).unwrap() == b));
    }
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn a_small_file_fetches_only_its_blocks() {
    let d = folder("fetch");
    let (big, small) = (noise(20 * BLOCK, 7), text(BLOCK + 300));
    write(&d, "base", None, &[("big", &big), ("small", &small), ("tiny", b"seven b")]);
    let held = Arc::new(Held { bytes: std::fs::read(d.join("base.skp")).unwrap(), ..Default::default() });
    let p = Packs::join(&d, vec![Pack::from_bytes("base.skp", held.clone()).unwrap()]).unwrap();
    let count = |read: &dyn Fn()| {
        [&held.calls, &held.read].iter().for_each(|n| n.store(0, Ordering::Relaxed));
        read();
        (held.calls.load(Ordering::Relaxed), held.read.load(Ordering::Relaxed))
    };
    assert_eq!(count(&|| assert!(p.read("tiny").unwrap() == b"seven b")), (1, 7));
    assert_eq!(count(&|| assert!(p.read("small").unwrap() == small)), (1, p.get("small").unwrap().stored()));
    let one = count(&|| assert!(p.read_range("big", 5, 10).unwrap() == big[5..15]));
    assert_eq!(one, (1, BLOCK as u64));
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn pack_inside_the_program() {
    let d = folder("single");
    let exe = d.join("spiel.exe");
    std::fs::write(&exe, noise(12345, 8)).unwrap();
    assert!(Packs::single(&exe).unwrap().is_none());
    let mut w = Writer::append(&exe).unwrap();
    w.add("a", &text(BLOCK * 2)).unwrap();
    w.finish().unwrap();
    seal(&exe, 12345, &Manifest { game: "x".into(), ..Default::default() }).unwrap();
    let (p, m) = Packs::single(&exe).unwrap().unwrap();
    assert!(m.game == "x" && p.read("a").unwrap() == text(BLOCK * 2));
    assert!(std::fs::read(&exe).unwrap()[..12345] == noise(12345, 8));
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn many_write_the_same_file_at_once() {
    let f = folder("beside").join("a.nav");
    let one = |k: u8, f: &Path| {
        for _ in 0..50 {
            let tmp = beside(f);
            std::fs::write(&tmp, vec![k; 5000]).unwrap();
            std::fs::rename(tmp, f).unwrap();
        }
    };
    std::thread::scope(|s| {
        (0..6).for_each(|k| {
            drop(s.spawn({
                let f = &f;
                move || one(k, f)
            }))
        })
    });
    let b = std::fs::read(&f).unwrap();
    assert!(b.len() == 5000 && b.iter().all(|x| *x == b[0]));
    assert_eq!(std::fs::read_dir(f.parent().unwrap()).unwrap().count(), 1);
}
