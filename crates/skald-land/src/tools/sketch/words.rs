//! Wörter eines Satzes zu Dingen mit Ort und Größe.
use super::compass;
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Mountains,
    Hills,
    Plain,
    Peak,
    Plateau,
    Valley,
    Canyon,
    Cliff,
    Terraces,
    Island,
    Sea,
    Lake,
    River,
    Road,
    Path,
    Village,
    Forest,
    Meadow,
    Swamp,
    Snow,
    Desert,
    Cave,
    Rocks,
}
use What::*;
/// Alle Wörter einer Art, das erste ist ihr Name
pub const KNOWN: &[(&[&str], What)] = &[
    (&["mountains", "mountain range", "ridge", "ridges", "alps"], Mountains),
    (&["hills", "hill", "hilly", "rolling"], Hills),
    (&["plain", "plains", "flat", "steppe"], Plain),
    (&["peak", "mountain", "summit", "volcano"], Peak),
    (&["plateau", "mesa", "tableland"], Plateau),
    (&["valley", "dale"], Valley),
    (&["canyon", "gorge", "ravine"], Canyon),
    (&["cliff", "cliffs", "escarpment"], Cliff),
    (&["terraces", "terraced"], Terraces),
    (&["island", "isle"], Island),
    (&["sea", "coast", "ocean", "shore", "beach"], Sea),
    (&["lake", "pond", "tarn"], Lake),
    (&["river", "stream", "brook", "creek"], River),
    (&["road", "street", "highway"], Road),
    (&["path", "trail", "track"], Path),
    (&["village", "town", "camp", "castle", "farm", "settlement", "hamlet"], Village),
    (&["forest", "woods", "wood", "trees", "woodland", "jungle"], Forest),
    (&["meadow", "meadows", "grassland"], Meadow),
    (&["swamp", "marsh", "bog", "moor"], Swamp),
    (&["snow", "snowy", "winter"], Snow),
    (&["desert", "dunes", "sand"], Desert),
    (&["cave", "cavern", "den"], Cave),
    (&["rocks", "boulders", "rocky"], Rocks),
];
#[derive(Clone, Debug)]
pub struct Thing {
    pub what: What,
    /// Wie es im Satz hieß
    pub word: String,
    /// Himmelsrichtung im Einheitsquadrat
    pub at: Option<Vec2>,
    pub from: Option<Vec2>,
    pub to: Option<Vec2>,
    /// Ding, zu dem es gehört: "village on the plateau"
    pub on: Option<What>,
    pub to_thing: Option<What>,
    pub from_thing: Option<What>,
    /// 1 = normal, 0.5 = klein, 1.7 = groß
    pub size: f32,
}
/// Wörter ohne eigene Bedeutung
const FILL: &str = " a an the with and of in on at by near next to from into through over across some there is are it its \
                    runs flows leads lies stands around along side which that surrounded beside between over above below \
                    one two few many land landscape part edge corner top foot up down back front end up ";
const LARGE: &str = " large big huge high tall wide long deep vast great dense thick steep ";
const SMALL: &str = " small little tiny low narrow short shallow gentle sparse thin light ";

fn known(w: &str) -> Option<What> {
    KNOWN.iter().find(|k| k.0.contains(&w)).map(|k| k.1)
}
/// Dinge in der Reihenfolge des Satzes, dazu Hinweise auf unbekannte Wörter
pub fn read(sentence: &str) -> (Vec<Thing>, Vec<String>) {
    let clean = sentence.to_lowercase().replace("mountain range", "mountains");
    let (mut all, mut notes): (Vec<Thing>, Vec<String>) = (vec![], vec![]);
    for part in clean.split([',', ';', '.', '\n']) {
        let mut size = 1.0;
        let mut link = "";
        // Ab hier im Satzteil: Dinge nach einem Bindewort beschreiben das erste
        let first = all.len();
        for w in part.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-')) {
            let spaced = format!(" {w} ");
            if w.is_empty() {
                continue;
            }
            if let Some(d) = compass(w) {
                let Some(t) = all.get_mut(first..).and_then(|a| a.last_mut()) else {
                    // "northern mountains": gilt dem nächsten Ding
                    link = match d {
                        d if d == Vec2::new(0.0, -1.0) => "!north",
                        d if d == Vec2::new(0.0, 1.0) => "!south",
                        d if d == Vec2::new(1.0, 0.0) => "!east",
                        d if d == Vec2::new(-1.0, 0.0) => "!west",
                        _ => "",
                    };
                    continue;
                };
                match link {
                    "from" => t.from = Some(d),
                    "to" | "into" => t.to = Some(d),
                    _ => t.at = Some(d),
                }
                continue;
            }
            if let Some(what) = known(w) {
                let relation = all.len() > first
                    && matches!(link, "on" | "by" | "at" | "near" | "beside" | "to" | "into" | "from");
                if relation {
                    let t = all.last_mut().unwrap();
                    match link {
                        "to" | "into" => t.to_thing = Some(what),
                        "from" => t.from_thing = Some(what),
                        _ => t.on = Some(what),
                    }
                } else {
                    let at = link.strip_prefix('!').and_then(compass);
                    let new = Thing {
                        what,
                        word: w.into(),
                        at,
                        from: None,
                        to: None,
                        on: None,
                        to_thing: None,
                        from_thing: None,
                        size,
                    };
                    all.push(new);
                }
                (size, link) = (1.0, "");
                continue;
            }
            match w {
                "from" | "to" | "into" | "on" | "by" | "at" | "near" | "beside" => link = w_static(w),
                "with" | "and" => link = "",
                _ if LARGE.contains(&spaced) => size = 1.7,
                _ if SMALL.contains(&spaced) => size = 0.55,
                _ if FILL.contains(&spaced) => {}
                _ => notes.push(format!("'{w}' is not a word this tool knows, so it did nothing")),
            }
        }
    }
    // "village on the plateau": Vom Plateau war sonst nie die Rede, also gibt es eines
    for t in all.clone() {
        for what in [t.on, t.to_thing, t.from_thing].into_iter().flatten() {
            if !all.iter().any(|o| o.what == what) {
                let word = KNOWN.iter().find(|k| k.1 == what).map_or("", |k| k.0[0]).into();
                let at = if t.on == Some(what) { t.at } else { None };
                all.push(Thing {
                    what,
                    word,
                    at,
                    from: None,
                    to: None,
                    on: None,
                    to_thing: None,
                    from_thing: None,
                    size: 1.0,
                });
            }
        }
    }
    (all, notes)
}
fn w_static(w: &str) -> &'static str {
    ["from", "to", "into", "on", "by", "at", "near", "beside"].into_iter().find(|k| *k == w).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relations_and_directions() {
        let (t, n) = read("river from the north into the lake, small village on the plateau in the west");
        assert!(n.is_empty(), "{n:?}");
        assert_eq!((t[0].what, t[0].from, t[0].to_thing), (River, Some(Vec2::new(0.0, -1.0)), Some(Lake)));
        assert_eq!(
            (t[1].what, t[1].on, t[1].at, t[1].size),
            (Village, Some(Plateau), Some(Vec2::new(-1.0, 0.0)), 0.55)
        );
        let (t, _) = read("northern mountains and hills");
        assert_eq!((t[0].at, t[1].what), (Some(Vec2::new(0.0, -1.0)), Hills));
    }
}
