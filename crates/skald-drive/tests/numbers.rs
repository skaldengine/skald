//! Die eingebauten Autos gegen Messwerte ihrer Klasse.
use skald_drive::{CarDesc, measure::sheet};

/// (Vorlage, 0–100 s, Spitze km/h, Bremsweg 100–0 m, Querbeschleunigung g)
type Row = (&'static str, [f32; 2], [f32; 2], [f32; 2], [f32; 2]);
const CLASS: [Row; 6] = [
    ("hatchback", [5.9, 6.8], [240.0, 262.0], [33.5, 38.0], [0.90, 1.02]),
    ("muscle", [4.3, 5.1], [245.0, 292.0], [32.0, 37.0], [0.92, 1.05]),
    ("gt", [3.1, 3.8], [300.0, 330.0], [28.5, 32.5], [1.10, 1.30]),
    ("rally", [3.4, 4.6], [185.0, 220.0], [34.0, 46.0], [0.80, 1.02]),
    // Bremst nur hinten: Der Bereich ist aus Radlast und Reibung gerechnet, dafür gibt es keine Messung zum Vergleich
    ("kart", [5.0, 8.0], [105.0, 135.0], [34.0, 48.0], [1.6, 2.5]),
    ("truck", [15.0, 32.0], [80.0, 150.0], [45.0, 80.0], [0.40, 0.75]),
];

#[test]
fn numbers_of_the_class() {
    let mut wrong = vec![];
    for (n, to, top, stop, side) in CLASS {
        let (d, t) = CarDesc::preset(n).unwrap();
        let (s, _) = sheet(d, &t);
        println!("{n:10} {}", serde_json(&s));
        let mut test = |what: &str, v: Option<f32>, r: [f32; 2]| match v {
            Some(v) if (r[0]..=r[1]).contains(&v) => (),
            v => wrong.push(format!("{n}: {what} {v:?}, expected {r:?}")),
        };
        test("0-100", s.to_100, to);
        test("top", Some(s.top_kmh), top);
        test("100-0", s.brake_100, stop);
        test("corner", Some(s.corner), side);
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
fn serde_json(s: &skald_drive::measure::Sheet) -> String {
    toml::to_string(s).unwrap().replace('\n', "  ")
}
