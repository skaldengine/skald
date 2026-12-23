use super::*;
const NONE: Setting = Setting { lines: &[], lakes: None, sea: None, field: None, far: None, maps: None, volumes: &[] };
const KNOWN: Known = Known { lines: &[], lakes: &[], volumes: None };
fn mask(t: &str) -> Mask {
    Mask::new(&toml::from_str(t).unwrap(), &KNOWN, 5).unwrap()
}
#[test]
fn patches_cover_their_share() {
    for share in [0.15, 0.5, 0.8] {
        let n = 200;
        let sum: f32 = (0..n * n).map(|k| patch(Vec2::new((k % n) as f32, (k / n) as f32) * 7.0, 30.0, share, 3)).sum();
        assert!((sum / (n * n) as f32 - share).abs() < 0.06, "{share} {}", sum / (n * n) as f32);
    }
}
#[test]
fn conditions_multiply_and_keep_natural_limits() {
    let m = mask("slope = [30, 90]\nmoist = [0.2, 1]");
    let f = |slope, moist| Facts { slope, moist, ..Default::default() };
    assert_eq!(m.weight(Vec2::ZERO, &f(60.0, 1.0), &NONE), 1.0);
    assert_eq!(m.weight(Vec2::ZERO, &f(10.0, 1.0), &NONE), 0.0);
    assert!((m.weight(Vec2::ZERO, &f(30.0, 1.0), &NONE) - 0.5).abs() < 1e-3);
    let m = mask("faces = [180, 90]");
    let south = Facts { slope: 20.0, down: Vec2::Y, ..Default::default() };
    assert_eq!(m.weight(Vec2::ZERO, &south, &NONE), 1.0);
    assert_eq!(m.weight(Vec2::ZERO, &Facts { down: Vec2::X, ..south }, &NONE), 0.0);
}
#[test]
fn polygons_and_circles() {
    let m = mask("area = [[0, 0], [100, 0], [100, 100], [0, 100]]\nsoft = 10");
    let at = |x, y| m.weight(Vec2::new(x, y), &Facts::default(), &NONE);
    assert_eq!((at(50.0, 50.0), at(-20.0, 50.0)), (1.0, 0.0));
    assert!((at(0.0, 50.0) - 0.5).abs() < 1e-3);
    assert!(Mask::new(&toml::from_str("near = { nothing = 3 }").unwrap(), &KNOWN, 1).is_err());
    // Höhlen und Wände gibt es erst, wenn die Form steht
    assert!(Mask::new(&toml::from_str("near = { cliff = 3 }").unwrap(), &KNOWN, 1).is_err());
}
#[test]
fn a_ragged_edge_keeps_its_share() {
    let m = mask("slope = [20, 90]\nfade = 0.4");
    for slope in [16.0, 20.0, 25.0] {
        let f = Facts { slope, ..Default::default() };
        let n = 160;
        let at = |k: i32| Vec2::new((k % n) as f32, (k / n) as f32) * 1.3;
        let all: Vec<f32> = (0..n * n).map(|k| m.broken(at(k), &f, &NONE, 0.25)).collect();
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        let even = m.weight(Vec2::ZERO, &f, &NONE);
        assert!((mean - even).abs() < 0.12, "{slope}: {mean} {even}");
        // Es sind Flecken und keine gleichmäßige Mischung
        let spread = all.iter().map(|v| (v - mean).abs()).sum::<f32>() / all.len() as f32;
        assert!(spread > 0.1, "{slope}: {spread}");
    }
}
