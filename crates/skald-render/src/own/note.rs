//! Was der Editor über die Shader wissen will: alle Dateien, und was der Kommentar hinter einem Wert sagt, also von wo bis
//! wo er geht und ob er eine Farbe ist.
use super::{Kind, OwnValue, Shelf, is_effect};

impl Shelf {
    /// Jede lesbare Datei, auch die zum Einbinden und für 2D: Name, Bezeichnung und Text
    pub fn all(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.sources.iter().filter_map(|(f, s)| Some((f.strip_suffix(".slang")?, s.1.as_str(), s.0.as_str())))
    }
    /// Zeichnet diese Datei Bilder in 2D?
    pub fn is_flat(&self, name: &str) -> bool {
        self.sources.get(&format!("{name}.slang")).is_some_and(|s| is_effect(&s.0))
    }
}

impl OwnValue {
    /// `// width of the cracks, 0 to 1`. `None`: Es steht nicht da, oder der Wert hat keine Grenzen
    pub fn range(&self) -> Option<[f32; 2]> {
        if matches!(self.kind, Kind::Bool | Kind::Image | Kind::Grid | Kind::Picture) {
            return None;
        }
        let words: Vec<&str> = self.note.split_whitespace().collect();
        words.windows(3).find_map(|w| {
            let (a, b) = (number(w[0])?, number(w[2])?);
            (w[1] == "to" && a < b).then_some([a, b])
        })
    }
    pub fn is_color(&self) -> bool {
        let said = format!("{} {}", self.name, self.note).to_lowercase();
        let named = ["color", "colour", "tint"].iter().any(|w| said.contains(w));
        named && matches!(self.kind, Kind::Float(3 | 4))
    }
}
/// `0`, `-1.5`, auch mit Klammer davor oder Komma dahinter
fn number(w: &str) -> Option<f32> {
    let w = w.trim_start_matches(['(', '[']).trim_end_matches([',', ';', ':', '.', ')', ']']);
    let first = w.chars().next()?;
    (first.is_ascii_digit() || ['-', '.', '−'].contains(&first)).then(|| w.replace('−', "-").parse().ok())?
}

#[test]
fn a_note_says_how_far_a_value_goes() {
    let v = |kind, note: &str| OwnValue { name: "crack".into(), kind, default: [0.0; 4], note: note.into() };
    let range = |note: &str| v(Kind::Float(1), note).range();
    assert_eq!(range("width of the cracks, 0 to 1"), Some([0.0, 1.0]));
    assert_eq!(range("bend (-1.5 to .5), in metres"), Some([-1.5, 0.5]));
    assert_eq!(range("0 is cold rock"), None);
    assert_eq!(range("from here to 1"), None);
    assert_eq!(range("5 to 2"), None);
    assert_eq!(v(Kind::Bool, "0 to 1").range(), None);
    assert!(v(Kind::Float(3), "Colour of the edge").is_color() && !v(Kind::Float(1), "a colour").is_color());
}
