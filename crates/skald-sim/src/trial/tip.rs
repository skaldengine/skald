//! Den Augenblick finden, in dem eine Welt kippt, und was davor zuerst aus dem Rahmen fiel.
use crate::Sim;

#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    /// Tag, an dem weniger als die Hälfte des Höchststands übrig war
    pub day: f32,
    /// Reihe, die zusammenbrach
    pub what: String,
    /// Was vorher aus dem Rahmen fiel: Tag, Reihe, vorher, nachher
    pub first: Vec<(f32, String, f32, f32)>,
}
/// Eine Art, von der weniger als die Hälfte des Höchststands bleibt, ist gekippt
pub fn tip(s: &Sim) -> Option<Tip> {
    let per_day = 24.0 / s.series.hours() as f32;
    let falls = |v: &[f32]| -> Option<usize> {
        let mut most = 0.0f32;
        let mut at = None;
        for (i, x) in v.iter().enumerate() {
            most = most.max(*x);
            // Nur wenn es sich nicht wieder erholt
            if *x < most * 0.5 && most >= 8.0 {
                at = at.or(Some(i));
            } else if *x > most * 0.7 {
                at = None;
            }
        }
        at
    };
    // Was jemand baut, stirbt nicht
    let own =
        if s.factory.is_some() { &s.stage.tables[1 + crate::factory::NAMES.len()..] } else { &s.stage.tables[1..] };
    let kinds = own.iter().filter(|t| t.name != "carts" && t.name != "buildings");
    let (what, at) =
        kinds.filter_map(|t| Some((t.name.clone(), falls(s.series.get(&t.name)?)?))).min_by_key(|f| f.1)?;
    let mut first = vec![];
    for n in s.series.names().filter(|n| **n != what) {
        // Zähler, die nur steigen, sagen nichts
        if ["made.", "used."].iter().any(|p| n.starts_with(p))
            || ["born", "died", "arrived", "left", "starved"].contains(&&n[..])
        {
            continue;
        }
        let v = &s.series.get(n).unwrap()[..=at];
        let head = (per_day as usize).clamp(2, v.len().max(2)).min(v.len());
        let base = v[..head].iter().sum::<f32>() / head.max(1) as f32;
        let span =
            (v[..head].iter().fold(0.0f32, |a, x| a.max((x - base).abs())) * 2.5).max(base.abs() * 0.6).max(1e-3);
        if let Some(i) = v.iter().position(|x| (x - base).abs() > span) {
            first.push((i as f32 / per_day, n.clone(), base, v[(i + head / 2).min(at)]));
        }
    }
    first.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    first.truncate(4);
    Some(Tip { day: at as f32 / per_day, what, first })
}
