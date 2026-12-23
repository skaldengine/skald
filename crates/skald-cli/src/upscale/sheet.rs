//! Bogen: je Verfahren eine Zeile, je Zeitpunkt eine Spalte, ein Ausschnitt in voller Größe.
use super::Opts;
use crate::engine::{Engine, Eye, Img};
use anyhow::Result;

/// Ausschnitte zu den gezeigten Zeitpunkten
pub fn pick(v: &[Img], o: &Opts) -> Vec<Img> {
    let n = o.shown.clamp(1, v.len());
    let at = |k: usize| if n == 1 { v.len() - 1 } else { k * (v.len() - 1) / (n - 1) };
    (0..n).map(|k| crop(&v[at(k)], &o.crop)).collect()
}
/// Ohne Angabe die Mitte
fn crop(i: &Img, c: &[u32]) -> Img {
    let (w, h) = (c.get(2).map_or(640, |v| *v).min(i.w), c.get(3).map_or(400, |v| *v).min(i.h));
    let x = c.first().map_or((i.w - w) / 2, |v| *v).min(i.w - w);
    let y = c.get(1).map_or((i.h - h) / 2, |v| *v).min(i.h - h);
    let row = |r: u32| {
        let s = (((y + r) * i.w + x) * 4) as usize;
        i.px[s..s + w as usize * 4].iter().copied()
    };
    Img { w, h, px: (0..h).flat_map(row).collect() }
}
/// Zeilen untereinander, mit dem Namen in der ersten Spalte
pub fn strip(e: &mut Engine, rows: Vec<(String, Vec<Img>)>) -> Result<Img> {
    let cols = rows[0].1.len() as u32;
    let mut all = vec![];
    for (name, mut pics) in rows {
        paste(&mut pics[0], &tag(e, &name)?);
        all.extend(pics);
    }
    Ok(Img::sheet(&all, cols))
}
/// Der Name als Bild: Die Engine schreibt ihn unten links ins Bild, siehe `Engine::label`
fn tag(e: &mut Engine, name: &str) -> Result<Img> {
    e.game.world.borrow_mut().ui.items.clear();
    e.label(name);
    let (k, px) = (e.size[1] as f32 / 1080.0, e.game.world.borrow().ui.font.width(name, 34.0, 1.0) + 40.0);
    e.draw(None, &Eye::default())?;
    let c = [20.0, 1000.0, px, 60.0].map(|v| (v * k) as u32);
    Ok(crop(&e.capture()?, &c).half(2))
}
fn paste(onto: &mut Img, i: &Img) {
    let w = (i.w.min(onto.w) * 4) as usize;
    for y in 0..i.h.min(onto.h) {
        let (d, s) = ((y * onto.w * 4) as usize, (y * i.w * 4) as usize);
        onto.px[d..d + w].copy_from_slice(&i.px[s..s + w]);
    }
}
