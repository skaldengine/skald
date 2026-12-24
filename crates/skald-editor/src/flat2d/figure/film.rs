//! Eine gemalte Bewegung als Folge von Bildern: lesen, umstellen und so aufschreiben, wie man es selbst täte.
use super::read::{Doc, Piece};
use crate::inspector::value::tidy;
use anyhow::{Result, ensure};
use skald_core::scene::flat2d::{Clip, ClipDesc, Frames, Sheet};
use skald_edit::{Project, Value, json};

#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    /// Bild im ganzen Bogen
    pub cell: u32,
    pub secs: f32,
    /// Ereignis, wenn es erscheint, leer: keins
    pub event: String,
}
pub struct Film<'a> {
    pub shots: Vec<Shot>,
    /// Wo sie steht und was dort steht. `None`: Sie kommt aus Aseprite und wird dort geändert
    pub own: Option<(&'a Piece, &'a ClipDesc)>,
}
/// `None`: Diese Bewegung gibt es nicht, oder ihr Text ist gerade falsch
pub fn of<'a>(doc: &'a Doc, s: &Sheet, name: &str) -> Option<Film<'a>> {
    let own = doc.moving(name).zip(doc.desc.clip.get(name));
    // Ohne `frames` gelten die Bilder des Tags aus Aseprite, wenn es eines gibt
    let own = own.filter(|(_, d)| d.frames.is_some() || !tagged(s));
    let clip = match own {
        Some((_, d)) => Clip::new(name, d, s.columns, s.atlas.cells.len() as u32).ok()?,
        None => s.clips.iter().find(|c| c.name == name)?.clone(),
    };
    Some(Film { shots: shots(&clip), own })
}
fn tagged(s: &Sheet) -> bool {
    s.files.iter().any(|f| !f.ends_with(".toml") && !f.ends_with(".png"))
}
fn shots(c: &Clip) -> Vec<Shot> {
    let event = |i: usize| c.events.iter().find(|e| e.0 as usize == i).map_or(String::new(), |e| e.1.clone());
    c.frames.iter().enumerate().map(|(i, f)| Shot { cell: f.0, secs: f.1, event: event(i) }).collect()
}
/// `0-3, 1`: was aufeinander folgt, vorwärts oder rückwärts, zusammengefasst
fn numbers(all: &[u32]) -> String {
    let (mut out, mut i): (Vec<String>, usize) = (vec![], 0);
    while i < all.len() {
        let run = |step: i64| {
            let next = |(k, v): &(usize, &u32)| **v as i64 == all[i] as i64 + *k as i64 * step;
            all[i..].iter().enumerate().take_while(next).count()
        };
        let n = run(1).max(run(-1));
        let (a, b) = (all[i], all[i + n - 1]);
        out.push(if n > 1 { format!("{a}-{b}") } else { a.to_string() });
        i += n;
    }
    out.join(", ")
}
/// Nur was anders ist, damit der Rest des Textes bleibt, wie er war
fn put(p: &mut Project, q: &Piece, key: &str, v: Value) -> Result<()> {
    let path = q.path(key);
    let old = p.get(q.id, &path);
    if old.is_none() && v.is_null() || old.as_ref() == Some(&v) {
        return Ok(());
    }
    p.set(q.id, &path, v)
}
/// `columns`: Bilder in einer Zeile des Bogens
pub fn write(p: &mut Project, (q, d): (&Piece, &ClipDesc), columns: u32, all: &[Shot]) -> Result<()> {
    ensure!(!all.is_empty(), "a clip needs at least one picture, delete the clip instead");
    // Liegt jetzt ein Bild vor der Zeile, zählt alles von vorn
    let from = d.row * columns;
    let from = if all.iter().all(|s| s.cell >= from) { from } else { 0 };
    if from == 0 {
        put(p, q, "row", Value::Null)?;
    }
    let list: Vec<u32> = all.iter().map(|s| s.cell - from).collect();
    let as_list = matches!(d.frames, Some(Frames::List(_)));
    put(p, q, "frames", if as_list { json!(list) } else { json!(numbers(&list)) })?;
    if all.windows(2).all(|w| (w[0].secs - w[1].secs).abs() < 5e-4) {
        put(p, q, "times", Value::Null)?;
        let speed = 1.0 / all[0].secs.max(1e-3) as f64;
        if (speed - d.speed as f64).abs() > 1e-3 {
            put(p, q, "speed", tidy((speed * 100.0).round() / 100.0))?;
        }
    } else {
        let times: Vec<Value> = all.iter().map(|s| tidy((s.secs as f64 * 1000.0).round() / 1000.0)).collect();
        put(p, q, "times", json!(times))?;
        put(p, q, "speed", Value::Null)?;
    }
    let mut events = json!({});
    for (i, s) in all.iter().enumerate().filter(|s| !s.1.event.is_empty()) {
        events[i.to_string()] = json!(s.event);
    }
    let none = events.as_object().is_none_or(|o| o.is_empty());
    put(p, q, "events", if none { Value::Null } else { events })
}

#[cfg(test)]
mod tests {
    use super::{
        super::read::{Sort, read, tests::open},
        *,
    };
    #[test]
    fn numbers_are_written_the_short_way() {
        assert_eq!(numbers(&[0, 1, 2, 3, 2, 1]), "0-3, 2-1");
        assert_eq!(numbers(&[5]), "5");
        assert_eq!(numbers(&[4, 4, 7]), "4, 4, 7");
    }
    #[test]
    fn a_changed_film_reads_the_same() {
        let (mut p, d) = open("cave/hero");
        let own = |d: &Doc| Clip::new("run", &d.desc.clip["run"], 6, 99).unwrap();
        let mut all = shots(&own(&d));
        // Ein Bild nach vorn, eines länger, eines mit Ereignis
        all.swap(0, 3);
        (all[1].secs, all[2].event) = (0.2, "step".into());
        let run = d.find(Sort::Clip, "run").unwrap();
        write(&mut p, (run, &d.desc.clip["run"]), 6, &all).unwrap();
        let d = read(&p, "cave/hero").unwrap();
        let new = shots(&own(&d));
        assert_eq!(new.iter().map(|s| s.cell).collect::<Vec<_>>(), all.iter().map(|s| s.cell).collect::<Vec<_>>());
        assert!((new[1].secs - 0.2).abs() < 1e-4 && new[2].event == "step");
        // Und zurück: wieder gleichmäßig, ohne Liste und Ereignis
        let even: Vec<Shot> = new.into_iter().map(|s| Shot { secs: 0.1, event: String::new(), ..s }).collect();
        let run = d.find(Sort::Clip, "run").unwrap();
        write(&mut p, (run, &d.desc.clip["run"]), 6, &even).unwrap();
        let c = &read(&p, "cave/hero").unwrap().desc.clip["run"];
        assert!(c.times.is_empty() && c.events.is_empty() && c.speed == 10.0);
    }
    #[test]
    fn pictures_before_the_row_count_from_the_start() {
        let mut d = ClipDesc { row: 2, ..Default::default() };
        d.frames = Some(Frames::Text("0-1".into()));
        assert_eq!(shots(&Clip::new("a", &d, 4, 12).unwrap())[0].cell, 8);
    }
}
