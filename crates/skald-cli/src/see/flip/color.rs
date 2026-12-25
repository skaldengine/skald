// Part of FLIP, Copyright (c) 2020-2025, NVIDIA CORPORATION & AFFILIATES, see docs/licences/flip.txt

pub type C = [f32; 3];
/// Bezugsweiß D65
const WHITE: C = [0.950_428_55, 1.0, 1.088_900_4];

pub fn linear(s: f32) -> f32 {
    if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
}
fn xyz(c: C) -> C {
    const K: f32 = 24_577_794.0;
    const L: f32 = 12_288_897.0;
    const M: f32 = 73_733_382.0;
    let sum = |a: f32, b: f32, d: f32| c[0] * a + c[1] * b + c[2] * d;
    [
        sum(10_135_552.0 / K, 8_788_810.0 / K, 4_435_075.0 / K),
        sum(2_613_072.0 / L, 8_788_810.0 / L, 887_015.0 / L),
        sum(1_425_312.0 / M, 8_788_810.0 / M, 70_074_184.0 / M),
    ]
}
/// Helligkeit und zwei Farbachsen, linear: darin darf gefiltert werden
pub fn ycxcz(c: C) -> C {
    let v = xyz(c);
    let [x, y, z] = [v[0] / WHITE[0], v[1] / WHITE[1], v[2] / WHITE[2]];
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}
/// Zurück in lineares RGB, begrenzt auf den Farbraum des Schirms
pub fn rgb(c: C) -> C {
    let y = (c[0] + 16.0) / 116.0;
    let [x, y, z] = [(y + c[1] / 500.0) * WHITE[0], y * WHITE[1], (y - c[2] / 200.0) * WHITE[2]];
    [
        3.241_003_3 * x - 1.537_399 * y - 0.498_615_86 * z,
        -0.969_224_33 * x + 1.875_930_1 * y + 0.041_554_224 * z,
        0.055_639_423 * x - 0.204_011_2 * y + 1.057_148_9 * z,
    ]
    .map(|v| v.clamp(0.0, 1.0))
}
/// CIELab
pub fn lab(c: C) -> C {
    const D: f32 = 6.0 / 29.0;
    let v = xyz(c);
    let f = |i: usize| {
        let v = v[i] / WHITE[i];
        if v > D * D * D { v.cbrt() } else { v / (3.0 * D * D) + 4.0 / 29.0 }
    };
    let [x, y, z] = [f(0), f(1), f(2)];
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}
/// Dunkle Farben wirken blasser (Hunt)
pub fn hunt(c: C) -> C {
    [c[0], 0.01 * c[0] * c[1], 0.01 * c[0] * c[2]]
}
/// Abstand, der auch für große Unterschiede stimmt
pub fn hyab(a: C, b: C) -> f32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).hypot(a[2] - b[2])
}
