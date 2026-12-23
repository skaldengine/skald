//! JSON, das Aseprite neben einen Bogen schreibt ("Export Sprite Sheet", Array oder Hash), mit seinen Tags als
//! Bewegungen.
use crate::Clip;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

pub struct Ase {
    pub cells: Vec<[u32; 4]>,
    pub shift: Vec<[f32; 2]>,
    pub size: [f32; 2],
    pub clips: Vec<Clip>,
}
pub fn parse(b: &[u8]) -> Result<Ase> {
    let v: Value = serde_json::from_slice(b).context("this is not JSON")?;
    // Als Hash stehen die Bilder in der Reihenfolge ihrer Namen; die Nummer am Ende entscheidet
    let frames: Vec<&Value> = match &v["frames"] {
        Value::Array(a) => a.iter().collect(),
        Value::Object(o) => {
            let mut all: Vec<_> = o.iter().collect();
            all.sort_by_key(|(n, _)| number(n));
            all.into_iter().map(|x| x.1).collect()
        }
        _ => anyhow::bail!("'frames' is missing. Export the sheet from Aseprite with JSON data"),
    };
    ensure!(!frames.is_empty(), "there are no frames in it");
    let rect = |v: &Value, k: [&str; 4]| k.map(|k| v[k].as_u64().unwrap_or(0) as u32);
    let (mut cells, mut shift, mut times, mut size) = (vec![], vec![], vec![], [0.0; 2]);
    for (i, f) in frames.iter().enumerate() {
        ensure!(f["rotated"] != true, "frame {i} is rotated, switch that off in the export");
        let r = rect(&f["frame"], ["x", "y", "w", "h"]);
        ensure!(r[2] > 0 && r[3] > 0, "frame {i} has no size");
        cells.push(r);
        let s = rect(&f["spriteSourceSize"], ["x", "y", "w", "h"]);
        shift.push([s[0] as f32, s[1] as f32]);
        let full = rect(&f["sourceSize"], ["w", "h", "w", "h"]);
        size = [f32::max(size[0], full[0].max(r[2]) as f32), f32::max(size[1], full[1].max(r[3]) as f32)];
        times.push(f["duration"].as_f64().unwrap_or(100.0) as f32 / 1000.0);
    }
    let mut clips = vec![];
    for t in v["meta"]["frameTags"].as_array().into_iter().flatten() {
        let name = t["name"].as_str().context("a tag has no name")?;
        let (a, b) = (t["from"].as_u64().unwrap_or(0) as u32, t["to"].as_u64().unwrap_or(0) as u32);
        ensure!(a <= b && (b as usize) < cells.len(), "tag '{name}' goes beyond the last frame");
        let mut list: Vec<u32> = (a..=b).collect();
        match t["direction"].as_str().unwrap_or("forward") {
            "reverse" => list.reverse(),
            "pingpong" if list.len() > 2 => list.extend((a + 1..b).rev()),
            _ => {}
        }
        // Aseprite schreibt die Zahl der Wiederholungen als Text
        let once = t["repeat"].as_str().is_some_and(|r| r == "1") || t["repeat"] == 1;
        let frames = list.into_iter().map(|f| (f, times[f as usize].max(1e-3))).collect();
        clips.push(Clip { name: name.into(), frames, once, next: None, events: vec![] });
    }
    if clips.is_empty() {
        let frames = (0..cells.len() as u32).map(|f| (f, times[f as usize].max(1e-3))).collect();
        clips.push(Clip { name: "all".into(), frames, once: false, next: None, events: vec![] });
    }
    Ok(Ase { cells, shift, size, clips })
}
/// Die letzte Zahl in `hero 12.aseprite`
fn number(n: &str) -> u64 {
    let stem = n.rsplit_once('.').map_or(n, |s| s.0);
    let d: String = stem.chars().rev().take_while(|c| c.is_ascii_digit()).collect();
    d.chars().rev().collect::<String>().parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_with_tags_and_trimmed_frames() {
        let f = |x: u32| {
            format!(
                r#"{{"frame":{{"x":{x},"y":0,"w":6,"h":8}},"spriteSourceSize":{{"x":1,"y":2,"w":6,"h":8}},
                "sourceSize":{{"w":16,"h":16}},"duration":80}}"#
            )
        };
        let t = format!(
            r#"{{"frames":{{"h 10.ase":{},"h 2.ase":{},"h 1.ase":{}}},
            "meta":{{"frameTags":[{{"name":"run","from":0,"to":2,"direction":"pingpong"}}]}}}}"#,
            f(20),
            f(10),
            f(0)
        );
        let a = parse(t.as_bytes()).unwrap();
        assert_eq!((a.cells[2][0], a.size, a.shift[0]), (20, [16.0, 16.0], [1.0, 2.0]));
        assert_eq!(a.clips[0].frames.iter().map(|f| f.0).collect::<Vec<_>>(), [0, 1, 2, 1]);
    }
}
