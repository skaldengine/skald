//! `skald text ids`: Zeilen in `dialogue/*.talk` eine feste Kennung geben.
use anyhow::Result;
use skald_core::{
    assets::Assets,
    story::{Story, talk::Op},
};

pub fn pin(a: &Assets) -> Result<()> {
    let story = Story::load(a)?;
    let mut n = 0;
    for t in story.talks.values() {
        let p = a.game.join("dialogue").join(format!("{}.talk", t.name));
        let body = std::fs::read_to_string(&p)?;
        let mut lines: Vec<String> = body.lines().map(String::from).collect();
        let mut keys: Vec<(usize, &str)> = vec![];
        for o in &t.ops {
            match o {
                Op::Line(l) => keys.push((l.at, &l.key)),
                Op::Choose { list, .. } => keys.extend(list.iter().map(|c| (c.at, &c.key[..]))),
                _ => {}
            }
        }
        let before = n;
        for (at, k) in keys {
            let l = &mut lines[at - 1];
            if l.contains(" #id:") {
                continue;
            }
            // Vor einem Kommentar am Ende
            let cut = l.find(" //").unwrap_or(l.len());
            let (text, rest) = l.split_at(cut);
            *l = format!("{} #id:{k}{rest}", text.trim_end());
            n += 1;
        }
        if n > before {
            let end = if body.contains("\r\n") { "\r\n" } else { "\n" };
            skald_edit::write(&p, &(lines.join(end) + end))?;
            println!("{}: {} new ids", p.display(), n - before);
        }
    }
    if n == 0 {
        println!("Every line has an id already");
    }
    Ok(())
}
