#[path = "../tests/made/mod.rs"]
mod made;

use glam::Vec2;
use made::{Shelf, ground, lines, make, moved, text};
use skald_land::{Land, LandDesc, Sources, Use, tile::Key};
use std::{hint::black_box, path::Path, time::Instant};
use twox_hash::XxHash3_64;

fn sum(v: &[u32]) -> u64 {
    XxHash3_64::oneshot(bytemuck::cast_slice(v))
}
fn timed<T>(what: &str, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let out = f();
    println!("  {what:<34} {:>9.1} ms", t.elapsed().as_secs_f64() * 1e3);
    out
}
fn look(l: &Land) {
    println!("  = field {:016x}", sum(&l.field.v.iter().map(|v| v.to_bits()).collect::<Vec<_>>()));
    println!("  = lines {:016x}", sum(&lines(l)));
    println!("  = ground {:016x}", sum(&ground(l, 200)));
    let sheets = timed("models of roads, walls, bridges", || l.sheets());
    let points = sheets.iter().flat_map(|s| &s.points).flat_map(|p| [p.pos, p.normal]);
    println!(
        "  = {} models {:016x}",
        sheets.len(),
        sum(&points.flat_map(|v| v.to_array().map(f32::to_bits)).collect::<Vec<_>>())
    );
    for level in [0, 5] {
        let at = |k: usize| l.lines[k * 7 % l.lines.len()].way.at(40.0).pos;
        let keys = (0..if l.lines.is_empty() { 0 } else { 20 })
            .map(|k| Key::at(Vec2::new(at(k).x, at(k).z), level, l.desc.cell));
        timed(&format!("20 tiles of level {level}"), || keys.for_each(|k| drop(black_box(l.tile(k, false)))));
    }
    let spots =
        |k: usize| Vec2::new((k % 1000) as f32, (k / 1000) as f32) * (l.desc.size / 1100.0) - l.desc.size * 0.45;
    timed("200000 heights", || black_box((0..200_000).map(|k| l.height(spots(k), 0.25, Use::Walk)).sum::<f32>()));
}
fn from_file(file: &str) -> anyhow::Result<Land> {
    let file = Path::new(file);
    let mut files = vec![(file.display().to_string(), std::fs::read_to_string(file)?)];
    let mut more: Vec<_> = std::fs::read_dir(file.with_extension("")).into_iter().flatten().flatten().collect();
    more.sort_by_key(|e| e.path());
    for e in more {
        files.push((e.path().display().to_string(), std::fs::read_to_string(e.path())?));
    }
    let root = file.parent().unwrap_or(Path::new("."));
    let read = |n: &str| Ok(std::fs::read(root.join(n))?);
    Land::new(LandDesc::parse(&files)?, &Sources { read: &read, keep: None })
}
fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for a in &args {
        let Some((size, roads)) = a.split_once(':') else {
            println!("{a}");
            look(&timed("computed", || from_file(a))?);
            continue;
        };
        let (roads, alone) = roads.split_once(':').map_or((roads, false), |r| (r.0, r.1 == "alone"));
        let first = text(size.parse()?, roads.parse()?, 700.0);
        let first = if alone { first.replace("away = { road = 14 }", "away = { river = 14 }") } else { first };
        println!("{size} m, {roads} splines");
        let shelf = Shelf::default();
        let old = timed("first time", || make(&first, Some(&shelf), None));
        let stored = timed("every other start", || make(&first, Some(&shelf), None));
        println!("  {:.0} km", old.lines.iter().map(|l| l.way.length()).sum::<f32>() / 1e3);
        look(&old);
        println!("  the stored land is the fresh one: {}", lines(&stored) == lines(&old));
        let next = moved(&first, "way5");
        let new = timed("after a change of one road", || make(&next, Some(&shelf), Some(&old)));
        let fresh = make(&next, None, None);
        println!("  the changed land is the fresh one: {}", lines(&new) == lines(&fresh));
        println!("  = lines {:016x}", sum(&lines(&fresh)));
    }
    Ok(())
}
