//! Aus einem Satz eine Landdatei: "river from the north, village on the plateau, forest in the west". Kein Zauber,
//! sondern Wörter, die für Schichten, Linien und Gegenden stehen. Das Ergebnis ist Text zum Weiterarbeiten.
mod cover;
mod words;
mod write;

pub use words::{Thing, What, read};

use crate::{LandDesc, desc::LayerKind};
use anyhow::{Result, ensure};
use glam::Vec2;

/// Der Text der Datei und was mit Wörtern geschah, die niemand kennt
pub struct Sketch {
    pub text: String,
    pub notes: Vec<String>,
    /// Der Satz will einen Wald
    pub forest: bool,
    /// Er will Schnee. Der gehört zum Wetter der Szene
    pub snow: bool,
    /// Mitte seines Dorfs
    pub home: Option<Vec2>,
}
/// Was das Spiel schon hat
pub struct Stock {
    /// Texturen für Wiese, Erde, Fels. Leer: Das Spiel hat keine
    pub ground: [String; 3],
    /// Es gibt biomes/forest.toml
    pub forest: bool,
    /// Es gibt biomes/meadow.toml
    pub meadow: bool,
}
impl Default for Stock {
    fn default() -> Self {
        Self { ground: ["grass", "earth", "rock"].map(Into::into), forest: false, meadow: false }
    }
}
/// `size`: Kante in Metern
pub fn sketch(sentence: &str, size: f32, seed: u32, stock: &Stock) -> Result<Sketch> {
    let (things, mut notes) = read(sentence);
    ensure!(
        !things.is_empty(),
        "no known word in this sentence. Known are: {}",
        words::KNOWN.iter().map(|k| k.0[0]).collect::<Vec<_>>().join(", ")
    );
    let text = write::write(sentence, &things, size, seed, stock);
    let d = LandDesc::parse(&[("sketch".into(), text.clone())])?;
    debug_assert!(d.layer.iter().any(|l| l.kind != LayerKind::Rough));
    let has = |w: What| things.iter().any(|t| t.what == w);
    if has(What::Cave) {
        notes.push(
            "a cave needs a slope it can lead into, so only its region was written. Find one with `skald land map --show \
             slope` and write a [[volume]] there, see \"Volumes\" in `skald docs land`"
                .into(),
        );
    }
    let home = write::home(&things, size);
    Ok(Sketch { text, notes, forest: has(What::Forest), snow: has(What::Snow), home })
}
/// Himmelsrichtung als Stelle im Einheitsquadrat, z nach Süden
fn compass(word: &str) -> Option<Vec2> {
    Some(match word {
        "north" | "northern" => Vec2::new(0.0, -1.0),
        "south" | "southern" => Vec2::new(0.0, 1.0),
        "east" | "eastern" => Vec2::new(1.0, 0.0),
        "west" | "western" => Vec2::new(-1.0, 0.0),
        "northeast" | "north-east" => Vec2::new(0.8, -0.8),
        "northwest" | "north-west" => Vec2::new(-0.8, -0.8),
        "southeast" | "south-east" => Vec2::new(0.8, 0.8),
        "southwest" | "south-west" => Vec2::new(-0.8, 0.8),
        "middle" | "centre" | "center" => Vec2::ZERO,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Land, Sources};
    #[test]
    fn sentences_become_lands() {
        let s = "high mountains in the north, river from the north to the south, village on the plateau, a small lake in the \
                 west, road from the east to the village, dense forest, cliff in the southeast";
        let k = sketch(s, 1024.0, 3, &Stock::default()).unwrap();
        assert!(k.notes.is_empty(), "{:?}", k.notes);
        let d = LandDesc::parse(&[("a".into(), k.text.clone())]).unwrap();
        for kind in [LayerKind::Mountains, LayerKind::River, LayerKind::Lake, LayerKind::Plateau, LayerKind::Cliff] {
            assert!(d.layer.iter().any(|l| l.kind == kind), "{kind:?}\n{}", k.text);
        }
        assert!(d.spline.iter().any(|s| s.is_road()) && d.region.iter().any(|r| r.name == "village"));
        let l = Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap();
        // Die Straße endet im Dorf
        let road = l.lines.iter().find(|l| l.is("road")).unwrap();
        let village = Vec2::from(l.desc.region[0].place.at.unwrap());
        assert!(road.way.nearest(village).away < 40.0);
    }
    #[test]
    fn the_river_crosses_and_the_plateau_is_there() {
        let s = "river from the north, village on the plateau, mountains in the east, forest in the west";
        let stock = Stock { forest: true, ..Default::default() };
        let k = sketch(s, 2048.0, 1, &stock).unwrap();
        let d = LandDesc::parse(&[("a".into(), k.text.clone())]).unwrap();
        // Der Wald braucht die Datei, die hier niemand hat
        let d = LandDesc { biome: vec![], ..d };
        let l = Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap();
        let river = l.lines.iter().find(|l| l.is("river")).unwrap();
        assert!(river.way.length() > 1700.0, "{}", river.way.length());
        let v = Vec2::from(l.desc.region[0].place.at.unwrap());
        let high = |p| l.height(p, 1.0, crate::Use::Walk);
        assert!(high(v) > high(v + Vec2::new(-420.0, 0.0)) + 25.0, "no plateau\n{}", k.text);
        assert!(k.forest && k.text.contains("\n[[biome]]"));
    }
    #[test]
    fn people_live_in_a_clearing_on_a_meadow() {
        let stock = Stock { forest: true, meadow: true, ..Default::default() };
        let k = sketch("village in the west, forest, rocks, snow, a cave", 1024.0, 1, &stock).unwrap();
        let d = LandDesc::parse(&[("a".into(), k.text.clone())]).unwrap();
        assert_eq!(d.biome.iter().map(|b| b.file.as_str()).collect::<Vec<_>>(), ["meadow", "forest"]);
        assert!(d.layer.iter().any(|l| l.kind == LayerKind::Crags) && k.snow && k.notes.len() == 1, "{:?}", k.notes);
        let l = Land::new(LandDesc { biome: vec![], ..d }, &Sources { read: &|_| anyhow::bail!("none"), keep: None });
        let (l, home) = (l.unwrap(), k.home.unwrap());
        assert_eq!((l.planted(home, "tree"), l.planted(home + Vec2::X * 200.0, "tree")), (0.0, 1.0));
    }
    #[test]
    fn lines_lead_somewhere() {
        let read = |s: &str| {
            let text = sketch(s, 1024.0, 3, &Stock::default()).unwrap().text;
            LandDesc::parse(&[("a".into(), text)]).unwrap()
        };
        let d = read("river through the middle");
        let river = d.layer.iter().find(|l| l.kind == LayerKind::River).unwrap();
        assert!(Vec2::from(river.from.unwrap()).distance(river.to.unwrap().into()) > 800.0);
        for s in ["road through the middle", "village on the hill, road from the village"] {
            let k = read(s).spline[0].knots().unwrap();
            let (a, b) = (k[0], k[k.len() - 1]);
            assert!(Vec2::new(a.x - b.x, a.z - b.z).length() > 300.0, "{s}");
        }
        // Jedes liegt beim nächsten, im Kreis
        read("village on the hills, hills near the lake, lake by the village");
    }
    #[test]
    fn unknown_words_are_said() {
        let k = sketch("hills with a spaceship", 1024.0, 3, &Stock::default()).unwrap();
        assert!(k.notes[0].contains("spaceship"));
        assert!(sketch("nothing at all", 1024.0, 3, &Stock::default()).is_err());
    }
    #[test]
    fn islands_have_a_sea() {
        let d = LandDesc::parse(&[(
            "a".into(),
            sketch("an island with hills", 2048.0, 3, &Stock::default()).unwrap().text,
        )])
        .unwrap();
        assert!(d.sea.is_some() && d.layer.iter().any(|l| l.kind == LayerKind::SeaFloor));
    }
}
