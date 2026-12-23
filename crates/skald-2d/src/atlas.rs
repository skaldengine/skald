//! Die Zellen eines Bogens mit Rand neu auslegen: Beim Verkleinern und Glätten mischt sich sonst der Nachbar hinein,
//! und zwischen Kacheln blitzen Fugen auf.
use crate::Paper;

/// Ein Bild des Bogens: Lage in Punkten im neuen Bogen, x, y, Breite, Höhe
pub type Cell = [u32; 4];

#[derive(Clone, Debug, Default)]
pub struct Atlas {
    pub color: Paper,
    /// Richtung der Oberfläche, so groß wie `color`
    pub normal: Option<Paper>,
    /// Was von selbst leuchtet
    pub glow: Option<Paper>,
    pub cells: Vec<Cell>,
}
impl Atlas {
    /// `cells` aus `src` nehmen. `pad`: Rand in Punkten, `stretch`: der Rand setzt das Bild fort (Kacheln), sonst ist er
    /// durchsichtig
    pub fn pack(src: [&Option<Paper>; 3], cells: &[Cell], pad: u32, stretch: bool) -> Self {
        let place = lay(cells, pad);
        let (w, h) = place.iter().fold((1, 1), |a, c| (a.0.max(c[0] + c[2] + pad), a.1.max(c[1] + c[3] + pad)));
        let copy = |p: &Option<Paper>| {
            p.as_ref().map(|p| {
                let mut out = Paper::new(w, h);
                for (from, to) in cells.iter().zip(&place) {
                    // Ein zu kleines Bild daneben ist kein Grund zum Absturz, geprüft wird vorher
                    if from[0] + from[2] <= p.w && from[1] + from[3] <= p.h {
                        out.put(p, *from, [to[0], to[1]]);
                    }
                    if stretch {
                        spread(&mut out, *to, pad);
                    }
                }
                out
            })
        };
        let [color, normal, glow] = src.map(copy);
        Self { color: color.unwrap_or_default(), normal, glow, cells: place }
    }
}
/// Reihen, so dass der Bogen ungefähr quadratisch wird
fn lay(cells: &[Cell], pad: u32) -> Vec<Cell> {
    let area: u64 = cells.iter().map(|c| ((c[2] + pad * 2) * (c[3] + pad * 2)) as u64).sum();
    let widest = cells.iter().map(|c| c[2] + pad * 2).max().unwrap_or(1);
    let wide = ((area as f64).sqrt().ceil() as u32).max(widest);
    let (mut x, mut y, mut high, mut out) = (0, 0, 0, vec![]);
    for c in cells {
        let (w, h) = (c[2] + pad * 2, c[3] + pad * 2);
        if x + w > wide && x > 0 {
            (x, y, high) = (0, y + high, 0);
        }
        out.push([x + pad, y + pad, c[2], c[3]]);
        (x, high) = (x + w, high.max(h));
    }
    out
}
/// Die äußersten Punkte einer Zelle nach außen fortsetzen
fn spread(p: &mut Paper, c: Cell, pad: u32) {
    for y in 0..c[3] + pad * 2 {
        for x in 0..c[2] + pad * 2 {
            let (tx, ty) = (c[0] - pad + x, c[1] - pad + y);
            let (sx, sy) = (tx.clamp(c[0], c[0] + c[2] - 1), ty.clamp(c[1], c[1] + c[3] - 1));
            if (sx, sy) != (tx, ty) {
                p.set(tx, ty, p.at(sx, sy));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cells_keep_their_points_and_get_a_border() {
        let mut p = Paper::new(4, 2);
        p.set(2, 0, [9, 8, 7, 255]);
        let (color, none) = (Some(p), None);
        let a = Atlas::pack([&color, &none, &none], &[[0, 0, 2, 2], [2, 0, 2, 2]], 2, true);
        let c = a.cells[1];
        assert_eq!(a.color.at(c[0], c[1]), [9, 8, 7, 255]);
        assert_eq!(a.color.at(c[0] - 2, c[1] - 1), [9, 8, 7, 255]);
        assert_eq!(a.color.at(c[0] + 1, c[1]), [0; 4]);
        assert!(a.normal.is_none());
    }
}
