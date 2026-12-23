//! Aus einem Satz eine Landdatei: "river from the north, village on the plateau, forest in the west". Kein Zauber,
//! sondern Wörter, die für Schichten, Linien und Gegenden stehen. Das Ergebnis ist Text zum Weiterarbeiten.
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
}
/// `size`: Kante in Metern. `grounds`: die Böden, die es im Spiel schon gibt, als fertiger Text, sonst Vorgaben
pub fn sketch(sentence: &str, size: f32, seed: u32, grounds: Option<&str>) -> Result<Sketch> {
    let (things, notes) = read(sentence);
    ensure!(
        !things.is_empty(),
        "no known word in this sentence. Known are: {}",
        words::KNOWN.iter().map(|k| k.0[0]).collect::<Vec<_>>().join(", ")
    );
    let text = write::write(sentence, &things, size, seed, grounds);
    let d = LandDesc::parse(&[("sketch".into(), text.clone())])?;
    debug_assert!(d.layer.iter().any(|l| l.kind != LayerKind::Rough));
    Ok(Sketch { text, notes })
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
        let k = sketch(s, 1024.0, 3, None).unwrap();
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
    fn unknown_words_are_said() {
        let k = sketch("hills with a spaceship", 1024.0, 3, None).unwrap();
        assert!(k.notes[0].contains("spaceship"));
        assert!(sketch("nothing at all", 1024.0, 3, None).is_err());
    }
    #[test]
    fn islands_have_a_sea() {
        let d =
            LandDesc::parse(&[("a".into(), sketch("an island with hills", 2048.0, 3, None).unwrap().text)]).unwrap();
        assert!(d.sea.is_some() && d.layer.iter().any(|l| l.kind == LayerKind::SeaFloor));
    }
}
