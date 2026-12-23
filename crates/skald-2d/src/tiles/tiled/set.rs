//! Ein Satz Kacheln aus Tiled: aus einem Bogen oder aus vielen einzelnen Bildern.
use super::{
    Read,
    data::{class, int, join, list, num, property, sint},
};
use crate::{
    Paper, aseprite,
    tiles::{GridKind, SetDesc, Shape, TileDesc, TileSet},
};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// Mehr Kacheln hat kein Satz aus einzelnen Bildern
const MOST: u32 = 4096;

/// `file`: die Datei, in der der Satz steht. `cell`: Zelle der Karte in Punkten
pub(super) fn set(
    name: &str,
    file: &str,
    s: &Value,
    kind: GridKind,
    cell: [u32; 2],
    read: Read,
    files: &mut Vec<String>,
) -> Result<TileSet> {
    let mut d = SetDesc { grid: kind, cell: Some(cell), ..Default::default() };
    let (papers, count, columns) = match s["image"].as_str() {
        Some(i) => {
            d.size = [int(&s["tilewidth"]), int(&s["tileheight"])];
            (d.margin, d.spacing) = (int(&s["margin"]), int(&s["spacing"]));
            ensure!(d.size[0] > 1 && d.size[1] > 1, "tilewidth and tileheight are missing");
            let papers = sheets(&join(file, i), read, files)?;
            let (c, gap) = (papers[0].as_ref().context("the picture is missing")?, d.spacing);
            let many = |all: u32, s: u32| (all + gap).saturating_sub(d.margin) / (s + gap);
            let (nx, ny) = (many(c.w, d.size[0]), many(c.h, d.size[1]));
            (papers, nx * ny, nx.max(1))
        }
        None => {
            let (p, size, count, columns) = album(file, s, read, files)?;
            d.size = size;
            ([Some(p), None, None], count, columns)
        }
    };
    // Tiled stellt Bilder mit der linken unteren Ecke in die Zelle, Skald mit der Mitte ihrer Unterkante
    let by = &s["tileoffset"];
    d.offset = [sint(&by["x"]) + (d.size[0] as i32 - cell[0] as i32) / 2, -sint(&by["y"])];
    // Namen in der Reihenfolge der Nummern, denn so stehen sie nachher in der Liste
    let label = |i: u32| format!("{i:05}");
    for i in 0..count {
        d.tile.insert(label(i), TileDesc { at: [i % columns, i / columns], ..Default::default() });
    }
    for t in list(&s["tiles"]) {
        let i = int(&t["id"]);
        let Some(e) = d.tile.get_mut(&label(i)) else { continue };
        let word = |k: &str| property(t, k).map(|v| v.as_str().map_or_else(|| v.to_string(), String::from));
        e.solid = match word("solid") {
            Some(w) => Shape::parse(&w).with_context(|| format!("tile {i}"))?,
            None => drawn(&t["objectgroup"], d.size, kind),
        };
        e.one_way = word("one_way").as_deref() == Some("true");
        e.tags = word("tags").unwrap_or_default().split([' ', ',']).map(String::from).collect();
        e.tags.push(class(t).to_string());
        e.tags.retain(|t| !t.is_empty());
        let film: Vec<u32> = list(&t["animation"]).map(|f| int(&f["tileid"])).collect();
        if film.len() > 1 {
            let long: f32 = list(&t["animation"]).map(|f| num(&f["duration"])).sum();
            e.film = film.iter().map(|f| [f % columns, f / columns]).collect();
            e.speed = 1000.0 * film.len() as f32 / long.max(1.0);
        }
    }
    TileSet::build(name, &d, papers)
}
/// Ein Bogen. Eine Datei aus Aseprite hat Normalen und Leuchten in eigenen Ebenen, neben `cave.png` dürfen `cave_normal.png` und `cave_glow.png` liegen
pub(in crate::tiles) fn sheets(image: &str, read: Read, files: &mut Vec<String>) -> Result<[Option<Paper>; 3]> {
    let b = read(image)?;
    files.push(image.into());
    if let Some(p) = aseprite::still(&b) {
        return p.with_context(|| image.to_string());
    }
    let color = Paper::read(&b).with_context(|| image.to_string())?;
    let mut more = |what: &str| {
        let (stem, end) = image.rsplit_once('.')?;
        let f = format!("{stem}_{what}.{end}");
        let p = Paper::read(&read(&f).ok()?).ok().filter(|p| (p.w, p.h) == (color.w, color.h))?;
        files.push(f);
        Some(p)
    };
    let (normal, glow) = (more("normal"), more("glow"));
    Ok([Some(color), normal, glow])
}
/// Einzelne Bilder in gleich große Felder eines Bogens kleben, jedes an die linke untere Ecke. Zurück kommen der Bogen,
/// die Größe eines Feldes, die Zahl der Felder und die der Spalten
fn album(file: &str, s: &Value, read: Read, files: &mut Vec<String>) -> Result<(Paper, [u32; 2], u32, u32)> {
    let mut all = vec![];
    for t in list(&s["tiles"]) {
        let Some(n) = t["image"].as_str().map(|n| join(file, n)) else { continue };
        let p = Paper::read(&read(&n)?).with_context(|| n.clone())?;
        files.push(n);
        let or = |k: &str, whole: u32| if t[k].is_u64() { int(&t[k]) } else { whole };
        let r = [or("x", 0), or("y", 0), or("width", p.w), or("height", p.h)];
        ensure!(r[0] + r[2] <= p.w && r[1] + r[3] <= p.h, "tile {}: its part lies outside the picture", t["id"]);
        all.push((int(&t["id"]), p, r));
    }
    let count = all.iter().map(|t| t.0 + 1).max().context("the tile set has no pictures")?;
    ensure!(count <= MOST, "a tile set of single pictures can have {MOST} tiles at most");
    let size = all.iter().fold([2, 2], |s: [u32; 2], t| [s[0].max(t.2[2]), s[1].max(t.2[3])]);
    let columns = (count as f32).sqrt().ceil() as u32;
    let whole = [size[0] * columns, size[1] * count.div_ceil(columns)];
    ensure!(whole.iter().all(|w| *w <= 16384), "the pictures of the tile set are too large to be put together");
    let mut out = Paper::new(whole[0], whole[1]);
    for (i, p, r) in &all {
        out.put(p, *r, [i % columns * size[0], (i / columns + 1) * size[1] - r[3]]);
    }
    Ok((out, size, count, columns))
}
/// Feste Form aus dem, was im Kollisionseditor von Tiled an die Kachel gemalt ist
fn drawn(group: &Value, size: [u32; 2], kind: GridKind) -> Shape {
    let (w, h) = (size[0] as f32, size[1] as f32);
    let (mut some, mut full, mut top) = (false, false, [0f32; 2]);
    for o in list(&group["objects"]) {
        some = true;
        let (x, y) = (num(&o["x"]), num(&o["y"]));
        let mut points: Vec<[f32; 2]> = list(&o["polygon"]).map(|p| [x + num(&p["x"]), y + num(&p["y"])]).collect();
        if points.is_empty() {
            let (r, b) = (x + num(&o["width"]), y + num(&o["height"]));
            points = vec![[x, y], [r, y], [r, b], [x, b]];
            // Eine halb breite Wand ist keine Schräge
            full |= r - x < w * 0.9;
        }
        // Höhe der Fläche an beiden Seiten. Was eine Seite nicht berührt, zählt dort nicht
        for p in points {
            for (side, edge) in [0.0, w].into_iter().enumerate() {
                if (p[0] - edge).abs() < w * 0.1 {
                    top[side] = top[side].max((1.0 - p[1] / h).clamp(0.0, 1.0));
                }
            }
        }
    }
    let is_flat = |t: [f32; 2]| t[0] > 0.95 && t[1] > 0.95 || t[0] + t[1] < 0.05;
    match some {
        false => Shape::None,
        true if full || kind != GridKind::Square || is_flat(top) => Shape::Full,
        true => Shape::Slope(top[0], top[1]),
    }
}
