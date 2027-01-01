use crate::{Film, Player, avi};
use skald_work::alone;
use std::{io::Cursor, path::PathBuf};

const THREE: &[u8] = include_bytes!("../tests/files/three.avi");

fn three() -> Film {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/files/three.avi");
    Film::open(&path).unwrap()
}
fn at(px: &[u8], x: usize, y: usize) -> [i32; 3] {
    [0, 1, 2].map(|c| i32::from(px[(y * 64 + x) * 4 + c]))
}
fn grey(px: &[u8]) -> i32 {
    at(px, 50, 28)[0]
}
fn near(a: [i32; 3], b: [i32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 4)
}
fn why(b: &[u8]) -> String {
    avi::read(&mut Cursor::new(b)).err().map(|e| format!("{e:#}")).unwrap_or_default()
}
fn with(change: impl Fn(&mut Vec<u8>)) -> Vec<u8> {
    let mut b = THREE.to_vec();
    change(&mut b);
    b
}
fn find(b: &[u8], word: &[u8]) -> usize {
    b.windows(word.len()).position(|w| w == word).unwrap()
}

#[test]
fn a_film_keeps_its_colours_and_the_order_of_its_pictures() {
    let f = three();
    assert_eq!((f.size, f.rate, f.count()), ([64, 36], 30.0, 12));
    assert!((f.secs() - 0.4).abs() < 1e-9);
    let mut px = vec![];
    for n in (0..12).rev() {
        f.picture(n, &mut px).unwrap();
        assert_eq!(px.len(), 64 * 36 * 4);
        assert!(near(at(&px, 10, 10), [224, 48, 32]), "{:?}", at(&px, 10, 10));
        assert!(near(at(&px, 50, 6), [32, 160, 96]), "{:?}", at(&px, 50, 6));
        assert!(near(at(&px, 50, 28), [n as i32 * 20; 3]) && px[3] == 255, "{n}: {:?}", at(&px, 50, 28));
    }
    assert!(f.picture(12, &mut px).is_err());
}
#[test]
fn every_moment_has_its_picture() {
    let f = three();
    let all = [-1.0, 0.0, 0.03, 1.0 / 30.0, 0.05, 2.0 / 30.0, 0.39, 0.4, 9.0].map(|t| f.number(t));
    assert_eq!(all, [0, 0, 0, 1, 1, 2, 11, 11, 11]);
    let film = (0..24).map(|k| f.number(f64::from(k) / 60.0)).collect::<Vec<_>>();
    assert_eq!(film, (0..24).map(|k| k / 2).collect::<Vec<_>>());
}
#[test]
fn a_wrong_file_says_what_is_wrong() {
    assert_eq!(why(THREE), "");
    assert!(why(b"").contains("empty"));
    assert!(why(b"\0\0\0\x20ftypisom and more").contains("no AVI file"));
    let coded = with(|b| {
        while let Some(k) = b.windows(4).position(|w| w == b"MJPG") {
            b[k..k + 4].copy_from_slice(b"H264");
        }
    });
    assert!(why(&coded).contains("stored as 'H264'"), "{}", why(&coded));
    let cut = &THREE[..find(THREE, b"idx1")];
    assert!(why(cut).contains("list of its pictures"), "{}", why(cut));
    assert!(why(&THREE[..200]).contains("too early"), "{}", why(&THREE[..200]));
    let large = with(|b| b.extend(b"RIFF\0\0\0\0AVIX"));
    assert!(why(&large).contains("1 GB"), "{}", why(&large));
    let still = with(|b| {
        let k = find(b, b"vids") + 24;
        b[k..k + 4].fill(0);
    });
    assert!(why(&still).contains("how many pictures"), "{}", why(&still));
}
#[test]
fn a_picture_without_content_repeats_the_one_before() {
    let b = with(|b| {
        let k = find(b, b"idx1") + 8 + 5 * 16 + 12;
        b[k..k + 4].fill(0);
    });
    let d = avi::read(&mut Cursor::new(b)).unwrap();
    assert!(d.places[5] == d.places[4] && d.places[6] != d.places[5]);
}
#[test]
fn a_film_that_is_recorded_gets_every_picture() {
    let mut p = Player::new(three());
    for n in 0..12 {
        assert_eq!(p.show(n, true).map(|px| (grey(&px) + 10) / 20), Some(n as i32));
        assert!(p.show(n, true).is_none(), "the same picture comes only once");
    }
    assert_eq!(p.show(3, true).map(|px| (grey(&px) + 10) / 20), Some(3), "and it can go back");
    assert_eq!((p.settle(), p.fault()), (0, None));
}
#[test]
fn pictures_wait_before_they_are_needed() {
    let mut p = Player::new(three());
    let number = |px: Vec<u8>| (grey(&px) + 10) / 20;
    assert_eq!(p.show(0, false).map(number), Some(0), "the first picture is there at once");
    assert_eq!(p.settle(), if alone() { 0 } else { 11 });
    assert_eq!(p.show(1, false).map(number), Some(1));
    assert_eq!(p.show(6, false).map(number), Some(6), "after a hitch the right picture is there");
    assert!(p.show(5, false).is_none() || alone(), "it does not tremble backwards");
    assert_eq!(p.show(99, true).map(number), Some(11));
    assert!(p.settle() <= 11);
}
#[test]
fn a_damaged_picture_is_told_and_left_out() {
    let dir = std::env::temp_dir().join(format!("skald-video-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("broken.avi");
    let at = avi::read(&mut Cursor::new(THREE)).unwrap().places[2];
    std::fs::write(&file, with(|b| b[at.0 as usize..][..at.1 as usize].fill(7))).unwrap();
    let mut p = Player::new(Film::open(&file).unwrap());
    assert!(p.show(1, true).is_some() && p.show(2, true).is_none());
    assert!(p.fault().is_some_and(|f| f.contains("picture 3 is damaged")));
    assert!(p.show(3, true).is_some() && p.fault().is_none());
    drop(p);
    std::fs::remove_dir_all(dir).unwrap();
}
