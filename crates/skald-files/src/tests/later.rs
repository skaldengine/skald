use super::*;
use std::sync::atomic::AtomicBool;

fn game(d: &Path, limit: Option<u64>) -> (Manifest, Vec<u8>, Vec<u8>) {
    let (mill, cave) = (noise(6 * BLOCK + 5, 11), noise(4 * BLOCK, 12));
    let mut packs = write(d, "base", None, &[("scenes/mill.toml", b"mill"), ("a", &mill)]);
    packs.extend(write(d, "scene-cave", limit, &[("m/Cave.skm", &cave), ("scenes/extra.toml", b"cave")]));
    packs.extend(write(d, "scene-top", None, &[("m/top.skm", b"top")]));
    (Manifest { packs, ..Default::default() }, mill, cave)
}
fn names(p: &Packs, dir: &str) -> Vec<String> {
    p.below(dir).map(String::from).collect()
}

#[test]
fn a_pack_added_later_is_found_by_the_next_read() {
    let d = folder("later");
    let (m, mill, cave) = game(&d, None);
    let p = Packs::awaiting(&d, &m);
    assert!(!p.has_scene("mill") && p.read("a").is_err() && names(&p, "").is_empty());
    let of = |n: &str| hold(&d.join(n)).unwrap();
    p.add(of("base.skp")).unwrap();
    assert!(p.has_scene("mill") && !p.has_scene("cave") && !p.has_scene("top"));
    assert_eq!(p.read("m/Cave.skm").unwrap_err().kind(), ErrorKind::NotFound);
    let (stop, seen) = (AtomicBool::new(false), AtomicU64::new(0));
    std::thread::scope(|s| {
        for t in 0..6 {
            let (p, mill, cave, stop, seen) = (&p, &mill, &cave, &stop, &seen);
            s.spawn(move || {
                let mut found = false;
                while !(found && stop.load(Ordering::Relaxed)) {
                    let at = (t * 7919) % (mill.len() - 3000);
                    assert!(p.read_range("a", at as u64, 3000).unwrap() == mill[at..at + 3000]);
                    let there = p.has_scene("cave");
                    match p.read("m/cave.skm") {
                        Ok(b) => assert!(b == *cave),
                        Err(e) => assert!(!there && !found && e.kind() == ErrorKind::NotFound),
                    }
                    found |= there;
                }
                seen.fetch_add(1, Ordering::Relaxed);
            });
        }
        p.add(of("scene-cave.skp")).unwrap();
        assert!(p.has_scene("cave") && p.read("m/Cave.skm").unwrap() == cave);
        p.add(of("scene-top.skp")).unwrap();
        stop.store(true, Ordering::Relaxed);
    });
    assert_eq!(seen.load(Ordering::Relaxed), 6);
    assert_eq!(names(&p, ""), ["a", "m/Cave.skm", "m/top.skm", "scenes/extra.toml", "scenes/mill.toml"]);
    assert_eq!(names(&p, "scenes"), ["extra.toml", "mill.toml"]);
    assert_eq!((p.iter().count(), p.packs().count()), (5, 3));
    p.add(of("scene-top.skp")).unwrap();
    assert_eq!(p.packs().count(), 3);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn a_scene_in_parts_appears_when_all_are_here() {
    let d = folder("parts");
    let (m, _, cave) = game(&d, Some(600 << 10));
    let parts: Vec<_> = m.packs.iter().map(|p| p.file.as_str()).filter(|f| f.starts_with("scene-cave")).collect();
    assert!(parts.len() >= 2, "{parts:?}");
    let p = Packs::awaiting(&d, &m);
    p.add(hold(&d.join("base.skp")).unwrap()).unwrap();
    for f in parts.iter().rev() {
        assert!(!p.has_scene("cave") && p.read("m/Cave.skm").is_err());
        p.add(hold(&d.join(f)).unwrap()).unwrap();
    }
    assert!(p.has_scene("cave") && p.read("m/Cave.skm").unwrap() == cave);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn later_packs_win_and_strangers_are_refused() {
    let d = folder("win");
    let (m, _, _) = game(&d, None);
    let p = Packs::awaiting(&d, &m);
    p.add(hold(&d.join("base.skp")).unwrap()).unwrap();
    let mut w = Writer::new(&d, "patch1", None);
    w.add("scenes/mill.toml", b"new").unwrap();
    w.gone("a").unwrap();
    w.finish().unwrap();
    p.add(hold(&d.join("patch1.skp")).unwrap()).unwrap();
    assert_eq!(p.read("scenes/mill.toml").unwrap(), b"new");
    assert!(p.read("a").is_err() && names(&p, "") == ["scenes/mill.toml"]);
    std::fs::remove_file(d.join("scene-top.skp")).unwrap();
    write(&d, "scene-top", None, &[("m/top.skm", b"other")]);
    let e = p.add(hold(&d.join("scene-top.skp")).unwrap()).unwrap_err().to_string();
    assert_eq!(e, "scene-top.skp belongs to another version of the game. Load the game again.");
    assert!(!p.has_scene("top"));
    std::fs::remove_dir_all(d).unwrap();
}
