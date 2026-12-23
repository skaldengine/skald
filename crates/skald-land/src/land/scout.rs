//! Straßen mit `find = true`, nach denen eine Ebene fragt (`near`, `away`): Der Weg braucht den fertigen Boden und der
//! Boden den Weg. Deshalb geht hier jemand voraus. Er sucht den Weg auf dem Boden ohne diese Ebenen, danach steht er fest,
//! und sie richten sich nach ihm. Das dauert so lang wie noch einmal das Land, aber nur, wenn sich daran etwas ändert.
use super::{
    Land, Sources, cache,
    trail::{Runs, legs},
};
use crate::desc::{LandDesc, LayerDesc, SplineDesc};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;
use twox_hash::XxHash3_64;

/// Ändert sich, wenn sich die Suche ändert
const VERSION: u32 = 1;

/// Wege, die schon feststehen, bevor es den Boden gibt
#[derive(Default)]
pub(super) struct Found {
    /// Die Datei, in der sie liegen. Leer: Es gibt keine
    pub file: String,
    pub roads: BTreeMap<String, Runs>,
}

pub(super) fn scout(d: &LandDesc, from: &Sources) -> Result<Found> {
    let Some((land, asked)) = without(d) else { return Ok(Found::default()) };
    let mut text = toml::to_string(&land).context("the splines cannot be written down")?;
    text.push_str(&format!("#{VERSION}{}", cache::images(&land.layer, from)?));
    let file = format!("{:016x}.way", XxHash3_64::oneshot(text.as_bytes()));
    let roads = |all: Runs| {
        let mut all = all.into_iter();
        let mut out = BTreeMap::new();
        for s in land.spline.iter().filter(|s| asked.contains(&s.name)) {
            let n = legs(s, &s.knots()?);
            let runs: Runs = all.by_ref().take(n).collect();
            ensure!(runs.len() == n, "a stretch of '{}' is missing", s.name);
            out.insert(s.name.clone(), runs);
        }
        anyhow::Ok(out)
    };
    // Was nicht passt, wird neu gesucht
    if let Some(old) = from.keep.and_then(|k| k.get(&file)).and_then(|b| cache::points(&b))
        && let Ok(roads) = roads(old)
    {
        return Ok(Found { file, roads });
    }
    let mut first = Land::build(land.clone(), from, Found::default())?;
    let runs: Runs = land
        .spline
        .iter()
        .filter(|s| asked.contains(&s.name))
        .flat_map(|s| first.runs.remove(&s.name).unwrap_or_default())
        .collect();
    if let Some(k) = from.keep {
        k.put(&file, &cache::pack_points(&runs));
    }
    Ok(Found { file, roads: roads(runs)? })
}
/// Das Land ohne die Ebenen, die nach solchen Straßen fragen, und deren Namen. `None`: Keine fragt
fn without(d: &LandDesc) -> Option<(LandDesc, Vec<String>)> {
    let asks = |l: &LayerDesc, s: &SplineDesc| {
        let mut all = l.place.near.keys().chain(l.place.away.keys());
        all.any(|k| *k == s.name || k == s.kind.word())
    };
    let on = |l: &&LayerDesc| !l.off;
    let asked: Vec<bool> =
        d.spline.iter().map(|s| s.find && !s.off && d.layer.iter().filter(on).any(|l| asks(l, s))).collect();
    let last = asked.iter().rposition(|a| *a)?;
    let names: Vec<String> = d.spline.iter().zip(&asked).filter(|s| *s.1).map(|s| s.0.name.clone()).collect();
    let mut layer = d.layer.clone();
    layer.iter_mut().for_each(|l| l.water = None);
    for l in &mut layer {
        l.off |= d.spline.iter().zip(&asked).any(|(s, a)| *a && asks(l, s));
    }
    // Wer nach einem Fluss oder See fragt, den es deshalb noch nicht gibt, fehlt auch
    loop {
        let gone: Vec<String> = layer.iter().filter(|l| l.off && !l.name.is_empty()).map(|l| l.name.clone()).collect();
        let lost = |l: &LayerDesc| l.place.near.keys().chain(l.place.away.keys()).any(|k| gone.contains(k));
        let Some(i) = layer.iter().position(|l| !l.off && lost(l)) else { break };
        layer[i].off = true;
    }
    // Eine Linie zählt, wenn sie vor der letzten dieser Straßen liegt oder eine der übrigen Ebenen nach ihr fragt
    let counts = |i: usize, s: &SplineDesc| i <= last || !s.find && layer.iter().filter(on).any(|l| asks(l, s));
    let spline = d.spline.iter().enumerate().filter(|(i, s)| !s.off && counts(*i, s)).map(|s| s.1.clone()).collect();
    let land = LandDesc {
        size: d.size,
        seed: d.seed,
        base: d.base,
        grid: d.grid,
        horizon: 0.0,
        sea: d.sea,
        spline,
        layer,
        ..LandDesc::default()
    };
    Some((land, names))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::{Use, tests::Shelf};
    use glam::{Vec2, Vec3Swizzles};

    /// Ein Berg liegt zwischen den beiden Enden. Entlang der Straße hebt eine Ebene den Boden
    const HILL: &str = r#"
size = 1024
grid = 2
horizon = 0
[[layer]]
kind = "tilt"
height = 300
angle = 270
[[layer]]
kind = "peak"
name = "dam"
at = [0, 0]
height = 40
radius = 2000
where = { near = { pass = 30 } }
[[spline]]
name = "pass"
kind = "road"
find = true
shape = 0
rows = """
200 0
-150 40
"""
"#;
    fn make(text: &str, shelf: &Shelf) -> Land {
        let d = LandDesc::parse(&[("hill.toml".into(), text.into())]).unwrap();
        Land::new(d, &Sources { read: &|n| anyhow::bail!("no file {n}"), keep: Some(shelf) }).unwrap()
    }
    #[test]
    fn a_layer_follows_the_found_way() {
        let shelf = Shelf::default();
        let plain = make(&HILL.replace("near = { pass = 30 }", "near = { sea = 1 }"), &shelf);
        for land in [make(HILL, &shelf), make(HILL, &shelf)] {
            let way = &land.line("pass").unwrap().way;
            assert!(way.length() > 850.0, "{}", way.length());
            let more = |p: Vec2| land.height(p, 0.5, Use::Walk) - plain.height(p, 0.5, Use::Walk);
            let on = way.points().step_by(20).map(|s| more(s.pos.xz())).fold(f32::MAX, f32::min);
            assert!(on > 10.0, "somewhere the ground is raised only {on} m under the road");
            // Mitten auf der geraden Linie, aber weit weg vom Weg
            let far = (0..35).map(|k| Vec2::new(200.0 - k as f32 * 10.0, k as f32 * 40.0 / 35.0));
            let far = far.filter(|p| way.nearest(*p).away > 60.0).map(more).fold(0.0, f32::max);
            assert!(far < 0.5, "{far}");
        }
    }
    #[test]
    fn only_layers_that_ask_are_left_out() {
        let d = LandDesc::parse(&[("hill.toml".into(), HILL.into())]).unwrap();
        let (land, asked) = without(&d).unwrap();
        assert_eq!(land.layer.iter().map(|l| l.off).collect::<Vec<_>>(), [false, true]);
        assert_eq!(asked, ["pass"]);
        assert!(without(&land).is_none(), "the one who goes ahead has nobody ahead");
        let mut d = d;
        d.spline[0].find = false;
        assert!(without(&d).is_none());
    }
}
