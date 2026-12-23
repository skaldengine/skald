//! Welches Bild eine Kachel bekommt, hängt von ihren acht Nachbarn ab. Drei Wege: 16 Bilder nach den vier Seiten, sechs
//! Bilder, aus deren Vierteln alle 47 Fälle entstehen, und eigene Regeln.
use super::GridKind;
use crate::{Paper, atlas};
use anyhow::{Result, bail, ensure};
use serde::Deserialize;

/// Nachbarn als Bits: N, NO, O, SO, S, SW, W, NW. Gesetzt: gehört dazu
pub const N: u8 = 1;
pub const E: u8 = 4;
pub const S: u8 = 16;
pub const W: u8 = 64;
/// Lage der Nachbarn in derselben Reihenfolge, y nach oben
pub const AROUND: [(i32, i32); 8] = [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)];

#[derive(Clone, Copy, Deserialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Auto {
    /// Immer dasselbe Bild
    #[default]
    None,
    /// 4 × 4 Bilder: Spalte und Reihe aus N = 1, O = 2, S = 4, W = 8. Bei Sechsecken 8 × 8, die Seiten im Uhrzeigersinn
    Edges,
    /// 2 × 3 Bilder: allein, Innenecken, darunter ein Block von 2 × 2
    Blob,
}
/// Für Kacheln, die ringsum von ihresgleichen umgeben sind
#[derive(Clone, Copy, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fill {
    /// Spalte und Reihe im Bogen, dazu Breite und Höhe in Kacheln
    pub at: [u32; 2],
    #[serde(default = "one")]
    pub size: [u32; 2],
    /// Durcheinander statt als zusammenhängendes, großes Bild
    #[serde(default)]
    pub mix: bool,
}
fn one() -> [u32; 2] {
    [1, 1]
}
/// `[[tile.<name>.rule]]`: Die erste, die passt, gilt
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RuleDesc {
    /// Drei Reihen, `#` = gehört dazu, `.` = nicht, `?` = egal, in der Mitte die Kachel selbst
    pub near: String,
    /// Eins davon, nach Zufall
    pub at: Vec<[u32; 2]>,
}
/// `[[tile.<name>.deco]]`: zusätzlich ein Bild daneben, etwa Gras auf der Kante
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct DecoDesc {
    pub near: String,
    pub at: Vec<[u32; 2]>,
    /// Kacheln neben dieser
    #[serde(default)]
    pub offset: [i32; 2],
    #[serde(default = "always")]
    pub chance: f32,
    /// Vor allem auf der Ebene, etwa vor der Figur
    #[serde(default)]
    pub front: bool,
    /// So weit biegt der Wind den oberen Rand, in Metern
    #[serde(default)]
    pub sway: f32,
}
fn always() -> f32 {
    1.0
}

/// Muster als zwei Masken: was dazugehören muss und was nicht
pub fn near(text: &str) -> Result<[u8; 2]> {
    let c: Vec<char> = text.chars().filter(|c| !c.is_whitespace() && *c != '/').collect();
    ensure!(c.len() == 9, "near needs three rows of three signs, for example \"?.?/###/###\"");
    let mut m = [0; 2];
    for (bit, (x, y)) in AROUND.into_iter().enumerate() {
        match c[((1 - y) * 3 + x + 1) as usize] {
            '#' => m[0] |= 1 << bit,
            '.' => m[1] |= 1 << bit,
            '?' => {}
            o => bail!("near: '{o}' means nothing. Use # for the same tile, . for another one, ? for any"),
        }
    }
    Ok(m)
}
/// Dasselbe für jedes Raster. Sechsecke haben sechs Nachbarn, dort sind es sieben Zeichen
pub fn near_on(kind: GridKind, text: &str) -> Result<[u8; 2]> {
    // Zeichen von oben nach unten, von links nach rechts. 6 ist die Kachel selbst
    let (order, example) = match kind {
        GridKind::Hex => ([5, 0, 4, 6, 1, 3, 2], "??/###/.."),
        GridKind::HexFlat => ([0, 5, 1, 6, 4, 2, 3], "?/??/#/##/."),
        _ => return near(text),
    };
    let c: Vec<char> = text.chars().filter(|c| !c.is_whitespace() && *c != '/').collect();
    ensure!(c.len() == 7, "near needs seven signs on this grid, for example \"{example}\"");
    let mut m = [0; 2];
    for (c, bit) in c.into_iter().zip(order).filter(|p| p.1 < 6) {
        match c {
            '#' => m[0] |= 1 << bit,
            '.' => m[1] |= 1 << bit,
            '?' => {}
            o => bail!("near: '{o}' means nothing. Use # for the same tile, . for another one, ? for any"),
        }
    }
    Ok(m)
}
pub fn fits(m: [u8; 2], mask: u8) -> bool {
    mask & m[0] == m[0] && mask & m[1] == 0
}
/// Fester Würfel für eine Stelle der Karte, 0 bis 1
pub fn luck(x: i32, y: i32, salt: u32) -> f32 {
    let mut h =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ h >> 12).wrapping_mul(0x297A_2D39);
    ((h ^ h >> 15) >> 8) as f32 / (1u32 << 24) as f32
}

/// Ecken zählen nur, wenn beide Seiten daneben dazugehören: So bleiben 47 von 256 Fällen
pub fn blob(mask: u8) -> u8 {
    let mut m = mask;
    for (corner, a, b) in [(1, N, E), (3, S, E), (5, S, W), (7, N, W)] {
        if m & a == 0 || m & b == 0 {
            m &= !(1 << corner);
        }
    }
    m
}
/// Alle 47 Fälle in fester Reihenfolge
pub fn cases() -> Vec<u8> {
    (0..=255).filter(|m| blob(*m) == *m).collect()
}
/// Ein Bild für `mask` aus den Vierteln des Blocks bei `at` (in Punkten) zusammensetzen
pub fn compose(src: &Paper, at: [u32; 2], size: [u32; 2], mask: u8, out: &mut Paper, to: [u32; 2]) {
    let half = size.map(|s| s / 2);
    // Je Viertel: Seite waagerecht, Seite senkrecht, Ecke, dann Stellen im 4×4-Raster des Blocks
    let quarters = [
        ([0, 0], W, N, 1 << 7, [[0, 0], [2, 0], [0, 2], [2, 2]]),
        ([1, 0], E, N, 1 << 1, [[3, 0], [1, 0], [3, 2], [1, 2]]),
        ([0, 1], W, S, 1 << 5, [[0, 3], [2, 3], [0, 1], [2, 1]]),
        ([1, 1], E, S, 1 << 3, [[3, 3], [1, 3], [3, 1], [1, 1]]),
    ];
    for (q, h, v, corner, at4) in quarters {
        let (h, v, d) = (mask & h != 0, mask & v != 0, mask & corner != 0);
        let from = match (h, v) {
            // Innenecke: im zweiten Bild der oberen Reihe
            (true, true) if !d => [2 + q[0], q[1]],
            (true, true) => add(at4[3]),
            (true, false) => add(at4[1]),
            (false, true) => add(at4[2]),
            (false, false) => add(at4[0]),
        };
        let cell: atlas::Cell = [at[0] + from[0] * half[0], at[1] + from[1] * half[1], half[0], half[1]];
        out.put(src, cell, [to[0] + q[0] * half[0], to[1] + q[1] * half[1]]);
    }
}
/// Der Block liegt unter der oberen Reihe
fn add(q: [u32; 2]) -> [u32; 2] {
    [q[0], q[1] + 2]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_are_47_cases() {
        assert_eq!(cases().len(), 47);
        assert_eq!(blob(0b1000_0010), 0);
        assert_eq!(blob(255), 255);
    }
    #[test]
    fn patterns_read_from_top_to_bottom() {
        // Oben nichts, links und rechts dasselbe
        let m = near("?.?/###/???").unwrap();
        assert!(fits(m, E | W) && !fits(m, E | W | N) && !fits(m, E));
        assert!(near("##/##").is_err() && near("?.?/#x#/??q").is_err());
    }
    #[test]
    fn patterns_for_hexagons_have_seven_signs() {
        // Rechts oben ist der erste Nachbar, links oben der letzte
        assert_eq!(near_on(GridKind::Hex, "#?/?#./??").unwrap(), [1 << 5, 1 << 1]);
        assert_eq!(near_on(GridKind::HexFlat, "#/??/#/??/.").unwrap(), [1, 1 << 3]);
        assert!(near_on(GridKind::Hex, "???/###/???").is_err());
    }
    #[test]
    fn quarters_come_from_the_right_place() {
        // 2×3 Bilder zu 2 Punkten, jeder Punkt kennt seine Stelle
        let mut p = Paper::new(4, 6);
        for y in 0..6 {
            for x in 0..4 {
                p.set(x, y, [x as u8, y as u8, 0, 255]);
            }
        }
        let one = |mask| {
            let mut o = Paper::new(2, 2);
            compose(&p, [0, 0], [2, 2], mask, &mut o, [0, 0]);
            [o.at(0, 0), o.at(1, 0), o.at(0, 1), o.at(1, 1)].map(|c| [c[0], c[1]])
        };
        // Allein: die vier äußeren Ecken des Blocks
        assert_eq!(one(0), [[0, 2], [3, 2], [0, 5], [3, 5]]);
        // Mitten drin: das Innere
        assert_eq!(one(255), [[2, 4], [1, 4], [2, 3], [1, 3]]);
        // Seiten ja, Ecken nein: Innenecken
        assert_eq!(one(N | E | S | W), [[2, 0], [3, 0], [2, 1], [3, 1]]);
    }
}
