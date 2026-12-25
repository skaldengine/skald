//! Worauf die Materialien eines Spiels jeden seiner Shader benutzen.
use super::Shelf;
use crate::MaterialDesc;

/// Der große Schritt für Materialien ruft den Shader des Spiels an zwei Stellen: für Dinge, bevor Dreck und Schnee darauf
/// kommen, und für Böden, nachdem sie gemischt sind. Der Treiber setzt an jeder Stelle alle Shader ein, die dort stehen,
/// und übersetzt sie jedes Mal. Deshalb steht jeder nur dort, wo ein Material ihn braucht
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum On {
    /// Nur auf Gelände
    Ground,
    /// Auf beidem, oder kein Material nennt ihn
    #[default]
    Both,
    /// Nur auf Dingen
    Things,
}
impl On {
    /// `file`: Name der Datei, ihre Fassungen zählen zusammen
    pub fn of(file: &str, mats: &[(String, MaterialDesc)]) -> Self {
        let (mut ground, mut things) = (false, false);
        // Aufkleber und die Böden einer Landschaft rechnen andere Schritte
        for m in mats.iter().map(|m| &m.1).filter(|m| m.decal.is_none() && !m.ground) {
            if m.shader.as_deref().is_some_and(|s| s.split(':').next() == Some(file)) {
                *if m.special == "terrain" { &mut ground } else { &mut things } = true;
            }
        }
        match (ground, things) {
            (true, false) => Self::Ground,
            (false, true) => Self::Things,
            _ => Self::Both,
        }
    }
}
impl Shelf {
    /// Steht jeder Shader dort, wo diese Materialien ihn brauchen?
    pub fn suits(&self, mats: &[(String, MaterialDesc)]) -> bool {
        self.shaders.iter().all(|s| s.on == On::of(s.parts().0, mats))
    }
}

#[test]
fn a_shader_stands_only_where_a_material_needs_it() {
    let mat = |shader: &str, special: &str| {
        let d = MaterialDesc { shader: Some(shader.into()), special: special.into(), ..Default::default() };
        (format!("{shader} {special}"), d)
    };
    let mats = [mat("snow", "terrain"), mat("rock:wet", ""), mat("rock", ""), mat("moss", ""), mat("moss", "terrain")];
    let all = ["snow", "rock", "moss", "nobody"].map(|f| On::of(f, &mats));
    assert_eq!(all, [On::Ground, On::Things, On::Both, On::Both]);
}
