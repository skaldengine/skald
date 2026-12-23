//! Licht im fertigen Bild: Schwarzes, Ausgebranntes und ein Held, der im Hintergrund verschwindet.
use super::{Finding, Ground};
use crate::see::{name::named, scan::Scan};
use skald_core::world::Entity;

pub fn light(g: &Ground, s: &Scan, hero: Option<&Entity>) -> Vec<Finding> {
    let mut out = whole(s);
    for (id, t) in &s.things {
        let Some(e) = g.w.get(*id).filter(|e| e.char.is_some() || named(e)) else { continue };
        /// Dunkler als das ist eine Figur nur noch ein Loch
        const LEAST: f32 = 4.0;
        if s.share(t.px) > 0.003 && t.light() < LEAST {
            let text = format!("only {:.1} of 100 bright", t.light());
            let fix = "add a light near it, or raise ambient light or exposure in [env]".into();
            out.push(Finding::new("too_dark", e, t.light(), LEAST, text).seen(t.rect).fix(fix));
        }
    }
    out.extend(hero.and_then(|h| contrast(s, h)));
    out
}
fn contrast(s: &Scan, hero: &Entity) -> Option<Finding> {
    const LEAST: f32 = 8.0;
    let t = s.things.get(&hero.id).filter(|t| s.share(t.px) > 0.001)?;
    let c = s.contrast(hero.id).filter(|c| *c < LEAST)?;
    let text = format!("differs by only {c:.1} from what is behind it");
    let fix = "light it from the side or from behind, or make the background lighter, darker or mistier".into();
    Some(Finding::new("no_contrast", hero, c, LEAST, text).seen(t.rect).fix(fix))
}
/// Große Flächen ohne Zeichnung: Feld für Feld, zusammenhängende Felder sind ein Befund
fn whole(s: &Scan) -> Vec<Finding> {
    const CELL: u32 = 16;
    let [w, h] = [s.seen.w.div_ceil(CELL), s.seen.h.div_ceil(CELL)];
    let mean = |x: u32, y: u32, f: &dyn Fn(f32) -> bool| {
        let (mut n, mut k) = (0u32, 0u32);
        for v in (y * CELL..((y + 1) * CELL).min(s.seen.h)).step_by(3) {
            for u in (x * CELL..((x + 1) * CELL).min(s.seen.w)).step_by(3) {
                (n, k) = (n + 1, k + f(s.lab(u, v)[0]) as u32);
            }
        }
        k * 10 > n * 9
    };
    let mut out = vec![];
    let dark = |l: f32| l < 1.5;
    let white = |l: f32| l > 98.5;
    // Art, Prüfung einer Helligkeit, erlaubter Anteil, Befund, Abhilfe
    type Row<'a> = (&'static str, &'a dyn Fn(f32) -> bool, f32, &'a str, &'a str);
    let kinds: [Row; 2] = [
        ("too_dark", &dark, 0.25, "is black", "add light, raise 'sky' or exposure in [env], or show less of it"),
        ("too_bright", &white, 0.03, "is burnt out", "lower the light, glow or exposure there"),
    ];
    for (kind, test, most, word, fix) in kinds {
        let cells: Vec<bool> = (0..w * h).map(|i| mean(i % w, i / w, test)).collect();
        for r in super::noise::regions(&cells, w) {
            let share = r.n as f32 / cells.len() as f32;
            if share > most {
                let rect = r.pixels(CELL, s);
                let text = format!("{:.0} % of the picture in one piece {word}", share * 100.0);
                out.push(Finding::whole(kind, share, most, text).seen(rect).fix(fix.into()));
            }
        }
    }
    out
}
