//! Startplätze, Zonen und Fahnen der Partien einer Szene und ihre `[[nav.spot]]`: Kann man dort stehen, und kommt man
//! von dort zu den anderen? Jede Meldung nennt Datei, Zeile und den nächsten freien Ort zum Einsetzen.
use anyhow::{Context, Result};
use glam::Vec3;
use serde::Deserialize;
use skald_core::{ai::Place, assets::Assets, script::Game, world::World};
use toml::de::DeTable;

/// Eine Zeile aus `skald/match/places`
#[derive(Deserialize)]
struct Row {
    file: String,
    /// Weg zur Liste in der Datei, `spawn` oder `nav.spot`
    list: String,
    /// Der wievielte, ab 1
    nr: usize,
    pos: [f32; 3],
    size: [f32; 3],
    radius: f32,
    /// Höhen der Datei zählen vom Boden aus
    ground: bool,
}

pub fn places(a: &Assets, g: &Game, scene: &str) -> Result<Vec<String>> {
    let w = g.world.borrow();
    // Zonen einer großen Welt können noch bringen, was jetzt fehlt
    let (Some(desc), true) = (&w.scene.nav, w.scene.zone.is_empty()) else { return Ok(vec![]) };
    let spots = desc.spot.clone();
    drop(w);
    let mut rows = vec![];
    if !a.list("matches", "toml").is_empty() {
        let v = g.script.json("return require('skald/match/places').all()")?;
        // Eine leere Luau-Tabelle kommt als Objekt an
        if v.is_array() {
            rows = serde_json::from_value::<Vec<Row>>(v).context("skald/match/places")?;
        }
    }
    let mut all: Vec<Place> = rows
        .iter()
        .map(|r| Place { pos: r.pos.into(), size: r.size.into(), radius: r.radius, ..Default::default() })
        .collect();
    all.extend(spots.iter().map(|s| Place { pos: s.pos, ring: s.ring, slack: [0.8, 1.2], ..Default::default() }));
    let w = g.world.borrow();
    let Some(nav) = &w.ai.nav else { return Ok(vec![]) };
    // Ohne Partie hat jeder Ort seine eigenen Leute, die nirgendwo sonst hin müssen
    let doubts = nav.doubt(&all, !rows.is_empty());
    let own = spots.iter().zip(1..).map(|(s, nr)| Row {
        file: format!("scenes/{scene}.toml"),
        list: "nav.spot".into(),
        nr,
        pos: s.pos.into(),
        size: [0.0; 3],
        radius: 0.0,
        ground: false,
    });
    rows.extend(own);
    // Ein Netz, das mitwandert, kennt nur die Orte, bei denen gerade jemand ist
    let known = rows.iter().zip(doubts).filter(|(r, _)| !nav.unknown(r.pos.into()));
    let bad = known.filter_map(|(r, d)| d.map(|d| (r, d)));
    let told = bad.map(|(r, d)| {
        let line = a.text(&r.file).ok().and_then(|t| line(&t, &r.list, r.nr));
        let line = line.map_or(String::new(), |l| format!(":{l}"));
        let free = d.free.map_or(String::new(), |p| format!(". The nearest free place is {}", written(&w, r, p)));
        format!("{}{line}: [[{}]] {}: {}{free}", r.file, r.list, r.nr, d.what)
    });
    let told: Vec<String> = told.collect();
    Ok(told)
}
/// So, wie es in der Datei stehen muss
fn written(w: &World, r: &Row, p: Vec3) -> String {
    let y = if r.ground { p.y - w.ground(p.x, p.z) } else { p.y };
    // Aus −0,001 würde sonst „-0“
    let [x, y, z] = [p.x, y, p.z].map(|v| (v * 100.0).round() / 100.0 + 0.0);
    format!("pos = [{x}, {y}, {z}]")
}
/// Zeile, in der `pos` vom `nr`-ten Eintrag einer Liste steht, oder wo er beginnt
fn line(text: &str, list: &str, nr: usize) -> Option<usize> {
    let t = DeTable::parse(text).ok()?;
    let mut keys = list.split('.');
    let mut v = t.get_ref().get(keys.next()?)?;
    for k in keys {
        v = v.get_ref().as_table()?.get(k)?;
    }
    let item = v.get_ref().as_array()?.get(nr.checked_sub(1)?)?;
    let at = item.get_ref().as_table().and_then(|t| t.get("pos")).unwrap_or(item).span().start;
    Some(text.get(..at)?.matches('\n').count() + 1)
}

#[cfg(test)]
mod tests {
    use super::line;
    #[test]
    fn finds_the_line_of_a_place() {
        let t = "title = \"t\"\n[[spawn]]\nteam = \"a\"\npos = [0, 0, 0]\n\n[[spawn]]\nteam = \"b\"\npos = [1, 0, 0]\n";
        assert_eq!((line(t, "spawn", 1), line(t, "spawn", 2), line(t, "spawn", 3)), (Some(4), Some(8), None));
        assert_eq!(line("spawn = [\n  { pos = [0, 0, 0] },\n  { yaw = 3 },\n]\n", "spawn", 2), Some(3));
        assert_eq!(line("[nav]\n[[nav.spot]]\nkind = \"sit\"\npos = [0, 0, 0]\n", "nav.spot", 1), Some(4));
    }
}
