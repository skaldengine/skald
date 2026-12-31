use super::*;

const RATES: [f32; 3] = [30.0, 60.0, 144.0];
const WIDTH: f32 = 0.26;

fn drive(r: &mut Rubber, rate: f32, time: f32, dark: f32, way: &dyn Fn(f32) -> Vec2) {
    let mut skid = Skid::new(way(0.0), dark);
    for n in 1..=(time * rate).round() as u32 {
        let mut at = way(n as f32 / rate);
        at.x = at.x.rem_euclid(r.len);
        skid = r.lay(skid, at, WIDTH, dark);
    }
}
fn along(r: &Rubber, time: std::ops::Range<f32>, way: &dyn Fn(f32) -> Vec2) -> Vec<u8> {
    let n = 4000;
    let at = |k: u32| time.start + (time.end - time.start) * k as f32 / n as f32;
    let row = |k: u32| {
        let (p, q) = (way(at(k)), way(at(k) + 1e-2));
        let side = (q - p).normalize().perp();
        [-0.08, 0.0, 0.08].map(|t| p + side * t).map(|p| r.read(p.x.rem_euclid(r.len), p.y))
    };
    (0..n).flat_map(row).collect()
}
fn mean(all: &[u8]) -> f32 {
    all.iter().map(|v| *v as f32).sum::<f32>() / all.len() as f32 / 255.0
}
type Way = Box<dyn Fn(f32) -> Vec2>;

fn ways() -> [(&'static str, Way); 4] {
    [
        ("straight", Box::new(|t: f32| Vec2::new(100.0 + 33.0 * t, 0.013))),
        ("slanted", Box::new(|t: f32| Vec2::new(100.0 + 21.0 * t, 5.0 - 8.0 * t))),
        ("turning", Box::new(|t: f32| Vec2::new(100.0 + 9.0 * t, 0.0) + Vec2::from_angle(4.0 * t) * 1.5)),
        ("over the line", Box::new(|t: f32| Vec2::new(785.0 + 25.0 * t, 1.0 + t))),
    ]
}

#[test]
fn a_locked_wheel_leaves_one_strip_without_a_gap_at_every_frame_rate() {
    for (name, way) in ways() {
        let maps = RATES.map(|rate| {
            let mut r = Rubber::new(800.03, 7.0);
            drive(&mut r, rate, 1.2, 1.0, &way);
            along(&r, 0.05..1.1, &way)
        });
        for (all, rate) in maps.iter().zip(RATES) {
            let (least, m) = (all.iter().min().unwrap(), mean(all));
            assert!(*least > 60, "{name} at {rate}: a gap of {least}");
            assert!((0.45..0.65).contains(&m), "{name} at {rate}: {m}");
            let off = all.iter().zip(&maps[1]).map(|(a, b)| a.abs_diff(*b) as f32).sum::<f32>() / all.len() as f32;
            assert!(off < 6.0, "{name} at {rate}: differs by {off}");
        }
    }
}
#[test]
fn every_cell_is_painted_once_in_one_pass() {
    let slant = |t: f32| Vec2::new(100.0 + 21.0 * t, 5.0 - 8.0 * t);
    let mut whole = Rubber::new(800.0, 7.0);
    whole.lay(Skid::new(slant(0.0), 1.0), slant(1.2), WIDTH, 1.0);
    for rate in RATES {
        let mut r = Rubber::new(800.0, 7.0);
        drive(&mut r, rate, 1.2, 1.0, &slant);
        let end = (slant(1.1).x / CELL[0]) as usize;
        let same = |k: usize| k % WIDE as usize > end || r.data[k].abs_diff(whole.data[k]) <= 1;
        assert!((0..r.data.len()).all(same), "{rate} frames in a second");
    }
}
#[test]
fn faint_slip_stays_faint_and_many_laps_do_not_turn_black() {
    let way = |t: f32| Vec2::new(100.0 + 40.0 * t, 0.013);
    let after = |dark: f32, laps: u32| {
        let mut r = Rubber::new(800.0, 7.0);
        (0..laps).for_each(|_| drive(&mut r, 60.0, 0.5, dark, &way));
        mean(&along(&r, 0.05..0.4, &way))
    };
    assert_eq!(after(0.02, 20), 0.0);
    assert!(after(0.1, 1) < 0.02 && after(0.2, 1) < 0.03);
    assert!(after(0.2, 100) < 0.36, "{}", after(0.2, 100));
    assert!(after(1.0, 100) < 0.85, "{}", after(1.0, 100));
}
#[test]
fn a_strip_fades_between_its_ends() {
    let mut r = Rubber::new(800.0, 7.0);
    let s = r.lay(Skid::new(Vec2::new(100.0, 0.0), 1.0), Vec2::new(102.0, 0.0), WIDTH, 0.0);
    let part = |s: f32| mean(&[-0.08, -0.03, 0.03, 0.08].map(|t| r.read(s, t)));
    assert!(part(100.15) > part(101.15) && part(101.15) > part(101.85), "{} {}", part(100.15), part(101.85));
    assert!(s.dark < 0.02 && part(101.95) < 0.02 && part(102.15) == 0.0);
}
#[test]
fn what_changed_stays_small_also_over_the_line_and_from_row_to_row() {
    let mut r = Rubber::new(1700.0, 7.0);
    assert_eq!(r.high, 3 * r.band);
    for at in [0.5, WIDE as f32 * CELL[0] + 0.5] {
        let from = Vec2::new((at - 1.2f32).rem_euclid(r.len), 0.0);
        r.lay(Skid::new(from, 1.0), Vec2::new(at, 0.0), WIDTH, 1.0);
    }
    assert_eq!(r.changed.len(), 4);
    assert!(r.changed.iter().all(|c| (c[2] - c[0]) * (c[3] - c[1]) < 200), "{:?}", r.changed);
    assert_eq!(r.since(1).unwrap().count(), 4);
    let still = Skid::new(Vec2::new(50.0, 0.0), 1.0);
    r.lay(still, Vec2::new(50.05, 0.0), WIDTH, 1.0);
    assert_eq!(r.changed.len(), 4);
}
