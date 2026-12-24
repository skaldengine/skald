//! Was in `cast.toml`, `quests/`, `items.toml`, `codex/` und `skills.toml` stehen darf.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Wer spricht, `dialogue/cast.toml`
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct CastDesc {
    /// Name im Untertitel
    pub name: String,
    /// Ding in der Szene, sonst heißt es wie der Eintrag
    pub entity: Option<String>,
    /// Der Spieler: spricht die Antworten
    pub player: bool,
    /// Farbe des Namens
    pub color: Option<[f32; 4]>,
    /// Knochen, auf den die Kamera schaut
    pub head: Option<String>,
    /// Stimmung oder Kennzeichen → Animation: `{ nod = "nicken" }`
    pub anim: BTreeMap<String, String>,
    /// Animationen, aus denen beim Reden Gesten gewählt werden
    pub gestures: Vec<String>,
    /// Zeichen pro Sekunde ohne Sprachaufnahme
    pub pace: Option<f32>,
    /// Bild aus `ui/` und Tonhöhe der Buchstaben, für `skald/dialogue/box`
    pub picture: Option<String>,
    pub pitch: Option<f32>,
}

/// Ort einer Aufgabe: Name eines Dings, eine Stelle oder mehrere davon
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(untagged)]
pub enum Spot {
    Thing(String),
    At([f32; 3]),
    Many(Vec<Spot>),
}
/// `quests/<id>.toml`
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct QuestDesc {
    pub title: String,
    /// Eintrag im Tagebuch
    pub text: String,
    /// Eintrag, wenn sie erledigt ist
    pub after: String,
    /// Hauptgeschichte, steht oben
    pub main: bool,
    pub order: i32,
    /// Beginnt von selbst, sobald das stimmt
    pub start: Option<String>,
    /// Misslingt, sobald das stimmt
    pub fail: Option<String>,
    /// Luau-Anweisung beim Abschluss
    pub reward: Option<String>,
    pub step: Vec<StepDesc>,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct StepDesc {
    pub id: String,
    /// Was zu tun ist
    pub text: String,
    /// Fertig, sobald das stimmt. Ohne Bedingung meldet das Skript es mit `quests.finish_step`
    pub done: Option<String>,
    /// Ausdruck mit dem Stand, dazu `of`: „2 / 3“
    pub count: Option<String>,
    pub of: Option<f32>,
    /// Wohin der Zeiger zeigt
    pub mark: Option<Spot>,
    /// Zusatz im Tagebuch, wenn der Schritt erledigt ist
    pub note: String,
    /// Hilfe nach `hint_after` Sekunden
    pub hint: String,
    pub hint_after: Option<f32>,
    /// Beginnt zusammen mit dem Schritt davor
    pub together: bool,
    pub optional: bool,
    /// Luau-Anweisung, wenn er erledigt ist
    pub run: Option<String>,
    /// Anderer nächster Schritt: Ausdruck mit einer Kennung, oder die Kennung selbst. `end` beendet die Aufgabe
    pub next: Option<String>,
}
impl QuestDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(!self.title.is_empty(), "'title' is missing");
        ensure!(!self.step.is_empty(), "a quest needs at least one [[step]]");
        for (i, s) in self.step.iter().enumerate() {
            ensure!(!s.id.is_empty() && !s.text.is_empty(), "[[step]] {} needs 'id' and 'text'", i + 1);
            ensure!(!self.step[..i].iter().any(|o| o.id == s.id), "the step '{}' exists twice", s.id);
            ensure!(s.of.is_none() || s.count.is_some(), "step '{}': 'of' needs 'count'", s.id);
            if let Some(n) = s.next.as_ref().filter(|n| n.chars().all(|c| c.is_alphanumeric() || c == '_')) {
                ensure!(n == "end" || self.step.iter().any(|o| o.id == *n), "step '{}': there is no step '{n}'", s.id);
            }
        }
        Ok(())
    }
    /// Bedingungen (`true`) und Anweisungen (`false`), um sie zu prüfen
    pub fn code(&self) -> Vec<(bool, &str)> {
        let mut out: Vec<(bool, &Option<String>)> =
            vec![(true, &self.start), (true, &self.fail), (false, &self.reward)];
        for s in &self.step {
            out.extend([(true, &s.done), (true, &s.count), (false, &s.run)]);
        }
        out.into_iter().filter_map(|(c, s)| Some((c, s.as_deref()?))).collect()
    }
}

/// `items.toml`
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct ItemDesc {
    pub name: String,
    pub text: String,
    /// Zeichen aus `ui.toml` oder Bild aus `ui/`
    pub icon: Option<String>,
    pub picture: Option<String>,
    /// Gruppe in der Tasche
    pub kind: String,
    /// So viele davon passen hinein
    pub stack: u32,
    /// Platz, an dem man es trägt
    pub slot: Option<String>,
    /// Werte, die es beim Tragen ändert
    pub stats: BTreeMap<String, f32>,
    /// Luau-Anweisung beim Benutzen, `used` = verbraucht es
    #[serde(rename = "use")]
    pub on_use: Option<String>,
    pub used: bool,
    /// Lässt sich nicht weglegen
    pub key: bool,
    /// Gewicht und Wert eines einzelnen. Beides zählt nur, wenn `bag.toml` oder ein Händler danach fragt
    pub weight: f32,
    pub value: f32,
    /// Wie selten es ist: Farbe des Stils `rare_<name>`
    pub rare: Option<String>,
}
impl Default for ItemDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            text: String::new(),
            icon: None,
            picture: None,
            kind: "things".into(),
            stack: 99,
            slot: None,
            stats: BTreeMap::new(),
            on_use: None,
            used: false,
            key: false,
            weight: 0.0,
            value: 0.0,
            rare: None,
        }
    }
}
/// `codex/<id>.toml`
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct CodexDesc {
    pub title: String,
    pub text: String,
    pub group: String,
    pub picture: Option<String>,
    pub order: i32,
    /// Wird von selbst entdeckt, sobald das stimmt
    pub unlock: Option<String>,
}
/// `skills.toml`
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SkillDesc {
    pub name: String,
    pub text: String,
    pub icon: Option<String>,
    pub group: String,
    /// Punkte je Stufe
    pub cost: u32,
    pub levels: Option<u32>,
    pub needs: Vec<String>,
    pub stats: BTreeMap<String, f32>,
    /// Erst ab dieser Stufe des Spielers, siehe `experience.toml`
    pub from: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quests_are_checked() {
        let q = |t: &str| toml::from_str::<QuestDesc>(t).unwrap().check().map_err(|e| e.to_string());
        assert_eq!(q("title = 'A'\n[[step]]\nid = 'a'\ntext = 'x'\nmark = ['fire', [1, 2, 3]]"), Ok(()));
        assert!(q("title = 'A'").unwrap_err().contains("[[step]]"));
        assert!(q("title='A'\n[[step]]\nid='a'\ntext='x'\nnext='end'").is_ok());
        assert!(q("title='A'\n[[step]]\nid='a'\ntext='x'\nnext='b'").unwrap_err().contains("no step 'b'"));
        assert!(toml::from_str::<QuestDesc>("titel = 'A'").is_err());
    }
}
