//! Bilder und Figuren für 2D aus `sprites/`: welche es gibt und wie sie dastehen.
use super::thumbs::SIZE;
use anyhow::{Context, Result};
use egui::{Color32, ColorImage};
use glam::Vec2;
use skald_core::{
    assets::Assets,
    scene::flat2d::{ENDINGS, Sheet, SheetDesc, puppet::Puppet},
};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

pub struct Found {
    /// Ab dem Spielordner
    pub file: String,
    /// Texte, Größen und Zeiten, aus denen das Bild entsteht
    pub stamp: String,
}
/// `cave/hero` für `sprites/cave/hero.toml`
fn bare(file: &str) -> Option<String> {
    Some(file.strip_prefix("sprites/")?.rsplit_once('.')?.0.to_string())
}
/// Bilder, die zu dieser Datei gehören, auch die, die es nicht gibt
fn pictures(file: &str, d: &SheetDesc) -> Vec<String> {
    let Some((dir, own)) = file.rsplit_once('/') else { return vec![] };
    let own = own.trim_end_matches(".toml");
    let color = if d.image.is_empty() { own } else { d.image.as_str() };
    let words = [color, d.normal.as_str(), d.glow.as_str()].into_iter().filter(|w| !w.is_empty());
    let mut v: Vec<String> = words.map(|w| format!("{dir}/{w}.png")).collect();
    if d.aseprite.is_empty() {
        v.extend(ENDINGS[1..].iter().map(|e| format!("{dir}/{own}.{e}")));
    } else {
        let end = if d.aseprite.contains('.') { "" } else { ".json" };
        v.push(format!("{dir}/{}{end}", d.aseprite));
    }
    v
}
/// Alles, was `sprite = "…"` nennen kann. Normalen und Leuchten eines anderen Bildes stehen nicht für sich
pub fn all(a: &Assets) -> BTreeMap<String, Found> {
    let time = |f: &String| {
        let m = std::fs::metadata(a.game.join(f)).ok()?;
        Some((m.len(), m.modified().ok()?))
    };
    let (mut out, mut taken) = (BTreeMap::new(), HashSet::new());
    for file in a.below("sprites", "toml") {
        let Some(name) = bare(&file) else { continue };
        let text = a.text(&file).unwrap_or_default();
        let files = pictures(&file, &toml::from_str(&text).unwrap_or_default());
        let times: Vec<_> = files.iter().map(time).collect();
        taken.extend(files);
        out.insert(name, Found { file, stamp: format!("{text}{times:?}") });
    }
    for file in ENDINGS.iter().flat_map(|e| a.below("sprites", e)).filter(|f| !taken.contains(f)) {
        let Some(name) = bare(&file) else { continue };
        let stamp = format!("{:?}", time(&file));
        out.entry(name).or_insert(Found { file, stamp });
    }
    out
}
/// Das Bild, mit dem es anfängt, oder die stehende Figur. `game`: Ordner des Spiels
pub fn picture(game: &Path, name: &str) -> Result<ColorImage> {
    let at = |n: &str| skald_core::files::within(game, n);
    let s = Sheet::load(name, |n| at(n).is_ok_and(|p| p.is_file()), |n| Ok(std::fs::read(at(n)?)?))?;
    if let Some(p) = &s.puppet {
        return Ok(stand(p, &s));
    }
    let first = s.clips.get(s.start).and_then(|c| c.frames.first()).map_or(0, |f| f.0 as usize);
    let cells = &s.atlas.cells;
    let [x, y, w, h] = *cells.get(first).or_else(|| cells.first()).context("no picture")?;
    let c = &s.atlas.color;
    let all = image::RgbaImage::from_raw(c.w, c.h, c.px.clone()).context("broken picture")?;
    let cut = image::imageops::crop_imm(&all, x, y, w, h).to_image();
    Ok(super::flat::from(&image::DynamicImage::from(cut).thumbnail(SIZE, SIZE).to_rgba8()))
}
/// Die Teile an ihren Knochen, für jeden Punkt von vorn nach hinten gesammelt, bis nichts mehr durchscheint
fn stand(p: &Puppet, s: &Sheet) -> ColorImage {
    let [l, b, r, t] = p.bounds();
    let k = SIZE as f32 / (r - l).max(t - b).max(1e-3);
    let side = |v: f32| ((v * k).round() as usize).clamp(1, SIZE as usize);
    let mut img = ColorImage::filled([side(r - l), side(t - b)], Color32::TRANSPARENT);
    let [w, h] = img.resolution();
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        let at = Vec2::new(l + (x as f32 + 0.5) / k, t - (y as f32 + 0.5) / k);
        let mut sum = [0.0f32; 4];
        for q in p.parts.iter().rev().filter(|q| !q.hidden) {
            let own = Vec2::from_angle(-q.angle).rotate(at - p.bones[q.bone].at - q.mid);
            let Some([cx, cy, cw, ch]) = s.atlas.cells.get(q.cell).copied() else { continue };
            if own.x.abs() >= q.half.x || own.y.abs() >= q.half.y || cw == 0 || ch == 0 {
                continue;
            }
            let (u, v) = (own.x / q.half.x * 0.5 + 0.5, 0.5 - own.y / q.half.y * 0.5);
            let (u, v) = (((u * cw as f32) as u32).min(cw - 1), ((v * ch as f32) as u32).min(ch - 1));
            let c = s.atlas.color.at(cx + u, cy + v).map(|v| v as f32);
            let share = c[3] / 255.0 * (1.0 - sum[3]);
            (0..3).for_each(|i| sum[i] += c[i] * share);
            sum[3] += share;
            if sum[3] > 0.99 {
                break;
            }
        }
        let [r, g, b, a] = [sum[0], sum[1], sum[2], sum[3] * 255.0].map(|v| v.round() as u8);
        img[(x, y)] = Color32::from_rgba_premultiplied(r, g, b, a);
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_leave_out_folder_and_ending() {
        assert_eq!(bare("sprites/cave/hero.toml").as_deref(), Some("cave/hero"));
        assert_eq!(bare("sprites/slab.png").as_deref(), Some("slab"));
        assert_eq!(bare("tiles/cave.toml"), None);
    }
    #[test]
    fn a_sheet_owns_the_pictures_it_names() {
        let d = SheetDesc { normal: "hero_n".into(), ..Default::default() };
        let v = pictures("sprites/cave/hero.toml", &d);
        assert_eq!(v[..2], ["sprites/cave/hero.png", "sprites/cave/hero_n.png"]);
        let d = SheetDesc { aseprite: "all".into(), ..Default::default() };
        assert_eq!(pictures("sprites/a.toml", &d), ["sprites/a.png", "sprites/all.json"]);
    }
    #[test]
    fn a_figure_stands_on_its_picture() {
        let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/labor");
        for n in ["cave/hero", "knochen/knight"] {
            let i = picture(&game, n).unwrap();
            let (size, px) = (i.resolution(), i.pixels());
            let full = px.iter().filter(|c| c.a() > 128).count() as f32 / px.len() as f32;
            assert!(size.contains(&(SIZE as usize)) && full > 0.08 && full < 0.98, "{n}: {size:?} {full}");
        }
    }
}
