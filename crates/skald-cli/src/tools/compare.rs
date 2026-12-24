//! `skald compare`: feste Ansichten aus `pictures.toml` mit den gespeicherten Bildern vergleichen.
use crate::{
    engine::{Engine, Img, measure::measure},
    see::judge::judge,
    views,
};
use anyhow::{Result, ensure};
use skald_core::files::Workspace;

/// Rückgabe: alle Bilder stimmen
pub fn compare(root: &Workspace, game: &str, accept: bool, only: Option<&str>, validate: bool) -> Result<bool> {
    let mut e = Engine::headless(root, game, None, [1280, 720], validate)?;
    let p = views::load(&e.a)?;
    // Mehrere mit Kommas, immer in der Reihenfolge der Datei
    let some: Option<Vec<&str>> = only.map(|o| o.split(',').map(str::trim).collect());
    for o in some.iter().flatten() {
        let names: Vec<_> = p.iter().map(|p| p.name.as_str()).collect();
        ensure!(names.contains(o), "pictures.toml has no picture '{o}'. Available: {}", names.join(", "));
    }
    let gold = e.a.game.join("pictures");
    let mut good = true;
    for p in p.iter().filter(|p| some.as_ref().is_none_or(|s| s.contains(&p.name.as_str()))) {
        // Ein Bild, das nicht zustande kommt, hält die anderen nicht auf
        let (img, eye) = match p.shoot(&mut e) {
            Ok(x) => x,
            Err(x) => {
                println!("FAILED  {:<16} there is no picture: {x:#}", p.name);
                good = false;
                continue;
            }
        };
        let ms = measure(&mut e, &eye, 20)?.total;
        // Die Prüfschicht bremst, ihre Zeiten sagen nichts
        let slow = !validate && p.max_ms > 0.0 && ms > p.max_ms;
        let note = if slow { format!(", too slow: limit {} ms", p.max_ms) } else { String::new() };
        good &= !slow;
        let f = gold.join(format!("{}.png", p.name));
        if accept || !f.exists() {
            img.save(&f)?;
            println!("NEW     {:<16} {ms:5.1} ms{note}", p.name);
            continue;
        }
        let old = Img::load(&f)?;
        if [old.w, old.h] != [img.w, img.h] {
            println!("FAILED  {:<16} the stored picture has another size. Replace it with --accept", p.name);
            good = false;
            continue;
        }
        let v = judge(&old, &img);
        let bad = v.seen * 100.0 > p.limit || v.flip > p.flip;
        good &= !bad;
        let word = if bad || slow { "FAILED" } else { "OK    " };
        let (flip, seen) = (v.flip, v.seen * 100.0);
        println!("{word}  {:<16} FLIP {flip:.3}, visible on {seen:.2} % of the picture, {ms:5.1} ms{note}", p.name);
        if bad {
            if let Some(c) = &v.cause {
                println!("        {c}");
            }
            for s in &v.spots {
                println!("        {} {:?}, FLIP {:.2}: {}", s.at, s.rect, s.flip, s.cause);
            }
            let o = root.join(format!("cache/compare/{}.png", p.name));
            Img::sheet(&[old, img, v.map], 2).save(&o)?;
            println!("        old, new, difference: {}", o.display());
        }
    }
    Ok(good)
}
