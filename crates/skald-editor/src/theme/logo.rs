//! Der Rabe von Skald, aus der SVG-Datei in genau der Größe gerechnet, in der er zu sehen ist.
use crate::named::Named;
use egui::{
    Color32, ColorImage, Context, Id, Pos2, Rect, Response, Sense, TextureHandle, TextureOptions, Ui, pos2, vec2,
};
use std::sync::OnceLock;

const SVG: &str = include_str!("../../../../assets/logo.svg");
/// Kante der Zeichenfläche in der Datei
const BOX: f32 = 256.0;
pub const GOLD: Color32 = Color32::from_rgb(0xf2, 0xa5, 0x41);
/// Waagrechte Schnitte je Pixel
const FINE: usize = 8;

/// Quadrat mit dem Raben. Rückgabe wie bei einem Knopf
pub fn show(ui: &mut Ui, size: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    resp.named(egui::Role::Button, "Skald");
    paint(ui, r);
    resp
}
/// `r` soll quadratisch sein
pub fn paint(ui: &Ui, r: Rect) {
    let px = (r.width() * ui.ctx().pixels_per_point()).round().clamp(8.0, 1024.0) as usize;
    let t = texture(ui.ctx(), px);
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    ui.painter().image(t.id(), r, uv, Color32::WHITE);
}
fn texture(ctx: &Context, px: usize) -> TextureHandle {
    let id = Id::unique(("logo", px));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let img = ColorImage::new([px, px], raster(px).into_iter().map(|a| GOLD.gamma_multiply(a)).collect());
    let t = ctx.load_texture("logo", img, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}
/// Die geschlossenen Linienzüge. In der Datei stehen nur M, L und Z
fn loops() -> &'static [Vec<[f32; 2]>] {
    static ALL: OnceLock<Vec<Vec<[f32; 2]>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let d = SVG.split(" d=\"").nth(1).and_then(|t| t.split('"').next()).unwrap_or_default();
        let one = |t: &str| {
            let gap = |c: char| c.is_ascii_alphabetic() || c.is_whitespace() || c == ',';
            let n: Vec<f32> = t.split(gap).filter_map(|n| n.parse().ok()).collect();
            n.chunks_exact(2).map(|p| [p[0], p[1]]).collect::<Vec<_>>()
        };
        d.split('Z').map(one).filter(|p| p.len() > 2).collect()
    })
}
/// Deckung jedes Pixels von 0 bis 1
fn raster(px: usize) -> Vec<f32> {
    let k = px as f32 / BOX;
    let mut out = vec![0.0; px * px];
    let mut cuts: Vec<f32> = vec![];
    for line in 0..px * FINE {
        let y = (line as f32 + 0.5) / FINE as f32;
        cuts.clear();
        for p in loops() {
            for (i, a) in p.iter().enumerate() {
                let b = p[(i + 1) % p.len()];
                let (ay, by) = (a[1] * k, b[1] * k);
                if (ay <= y) != (by <= y) {
                    cuts.push((a[0] + (b[0] - a[0]) * (y - ay) / (by - ay)) * k);
                }
            }
        }
        cuts.sort_by(f32::total_cmp);
        let row = &mut out[line / FINE * px..][..px];
        // Zwischen dem ersten und zweiten Schnitt ist innen, danach wieder außen
        for c in cuts.chunks_exact(2) {
            let (from, to) = (c[0].clamp(0.0, px as f32), c[1].clamp(0.0, px as f32));
            for (x, v) in row.iter_mut().enumerate().take(to.ceil() as usize).skip(from as usize) {
                *v += (to.min(x as f32 + 1.0) - from.max(x as f32)).max(0.0) / FINE as f32;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_raven_has_a_body_and_an_eye() {
        let r = raster(64);
        let share = r.iter().sum::<f32>() / r.len() as f32;
        assert!((0.15..0.6).contains(&share) && r.iter().all(|a| (0.0..=1.001).contains(a)), "{share}");
        assert!(loops().len() > 1, "without the eye");
        assert_eq!(r[0], 0.0);
    }
}
