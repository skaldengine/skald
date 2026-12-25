//! Die Suche im Baum: `lamp kind:light -is:hidden`. Das Menü daneben schreibt nur dieselben Wörter in das Feld,
//! man lernt sie also nebenbei.
use super::words::text;
use crate::{beside, editor::Cx, fuzzy, theme::icons};
use egui::Ui;
use skald_edit::{Info, Kind, ThingKind, Value};

/// Arten in der Reihenfolge des Menüs: Wort, Anzeige
pub const KINDS: &[(&str, &str)] = &[
    ("model", "Models"),
    ("character", "Characters"),
    ("light", "Lights"),
    ("fire", "Fires"),
    ("wall", "Invisible walls"),
    ("place", "Rows of things"),
    ("prefab", "Prefabs"),
    ("scatter", "Scatter"),
    ("water", "Water"),
    ("mist", "Mist"),
    ("decal", "Decals"),
    ("zone", "Zones"),
    ("indoor", "Rooms"),
    ("joint", "Joints"),
    ("rope", "Ropes"),
    ("cloth", "Cloths"),
    ("volume", "Volumes"),
    ("vehicle", "Vehicles"),
    ("land", "The land"),
    ("track", "The track"),
    ("traffic", "Traffic"),
    ("layer", "Layers"),
    ("spline", "Roads, paths and lines"),
    ("region", "Regions"),
    ("map", "Tiles"),
    ("compute", "Steps with a memory"),
    ("screen", "Steps over the picture"),
];
/// Zustände: Wort, Anzeige
const STATES: &[(&str, &str)] = &[
    ("selected", "Selected"),
    ("hidden", "Hidden"),
    ("locked", "Locked"),
    ("agent", "Changed by others, not looked at yet"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    /// Freie Wörter, alle müssen vorkommen
    words: Vec<String>,
    /// `art:wert`. Gleiche Arten gelten als „oder“, verschiedene als „und“
    keys: Vec<(String, String)>,
    /// Mit einem Minus davor
    not: Vec<(String, String)>,
}
/// Was der Filter über ein Ding wissen muss
pub struct Seen<'v> {
    pub info: &'v Info,
    pub values: Option<&'v Value>,
    pub selected: bool,
    pub hidden: bool,
    pub locked: bool,
    pub agent: bool,
}

impl Filter {
    pub fn read(q: &str) -> Self {
        let mut f = Self::default();
        for w in q.to_lowercase().split_whitespace() {
            let (minus, w) = w.strip_prefix('-').filter(|w| !w.is_empty()).map_or((false, w), |w| (true, w));
            match w.split_once(':') {
                // Halb getippt: `kind:` filtert noch nichts
                Some((_, "")) => {}
                Some((k, v)) if minus => f.not.push((k.into(), v.into())),
                Some((k, v)) => f.keys.push((k.into(), v.into())),
                None if minus => f.not.push((String::new(), w.into())),
                None => f.words.push(w.into()),
            }
        }
        f
    }
    /// Hängt das Ergebnis an Auswahl, Auge oder Schloss?
    pub fn of_state(&self) -> bool {
        self.keys.iter().chain(&self.not).any(|k| k.0 == "is")
    }
    pub fn fits(&self, s: &Seen) -> bool {
        let hay = hay(s);
        self.passes(&hay, &s.info.label, |key, word| one(s, &hay, key, word))
    }
    pub fn passes(&self, hay: &str, label: &str, one: impl Fn(&str, &str) -> bool) -> bool {
        let words = || self.words.iter().all(|w| hay.contains(w.as_str()));
        let like = || fuzzy::score(&self.words.join(" "), label).is_some_and(|n| n > 40);
        let any = |k: &str| self.keys.iter().filter(|x| x.0 == k).any(|x| one(&x.0, &x.1));
        (self.words.is_empty() || words() || like())
            && self.keys.iter().all(|k| any(&k.0))
            && !self.not.iter().any(|(k, v)| one(k, v))
    }
}
fn hay(s: &Seen) -> String {
    let (i, v) = (s.info, s.values);
    let model = text(v, "model").unwrap_or_default();
    format!("{} {} {} {} {} {model}", i.name, i.label, i.key, i.group, tags(v).join(" ")).to_lowercase()
}
fn tags(v: Option<&Value>) -> Vec<String> {
    let t = v.and_then(|v| v.get("tags")).and_then(|t| t.as_array());
    t.into_iter().flatten().filter_map(|t| t.as_str().map(str::to_lowercase)).collect()
}
fn one(s: &Seen, hay: &str, key: &str, word: &str) -> bool {
    let part = |t: &str| t.to_lowercase().contains(word);
    let v = s.values;
    match key {
        "" => hay.contains(word),
        "kind" => kind(s.info, v, word),
        "tag" => tags(v).iter().any(|t| t == word),
        "model" => ["model", "prefab", "character"].iter().filter_map(|k| text(v, k)).any(|m| part(&m)),
        "file" => part(&s.info.file),
        "group" => part(&s.info.group),
        "name" => part(&s.info.name),
        // Trägt es diesen Schlüssel überhaupt?
        "has" => word.split('.').try_fold(v, |v, k| Some(v?.get(k))).flatten().is_some(),
        "is" => match word {
            "selected" => s.selected,
            "hidden" => s.hidden,
            "locked" => s.locked,
            "agent" => s.agent,
            _ => false,
        },
        _ => false,
    }
}
fn kind(i: &Info, v: Option<&Value>, word: &str) -> bool {
    let has = |k: &str| v.is_some_and(|v| v.get(k).is_some());
    let Kind::Thing(k) = i.kind else {
        let all = word == "land" && beside::land(i) || word == "track" && beside::track(i);
        return i.key == word || all;
    };
    match word {
        "model" => k == ThingKind::Entity && has("model"),
        "character" | "fire" => has(word),
        "light" => k == ThingKind::Light || has("light"),
        "wall" => k == ThingKind::Entity && !["model", "character", "fire", "light"].iter().any(|k| has(k)),
        w => k.key() == w,
    }
}
/// Ein Wort in die Suche setzen oder herausnehmen
fn toggle(q: &mut String, word: &str) {
    let had = has(q, word);
    let mut all: Vec<&str> = q.split_whitespace().filter(|w| !w.eq_ignore_ascii_case(word)).collect();
    if !had {
        all.push(word);
    }
    *q = all.join(" ");
}
fn has(q: &str, word: &str) -> bool {
    q.split_whitespace().any(|w| w.eq_ignore_ascii_case(word))
}
/// Das Menü mit dem Trichter
pub fn menu(ui: &mut Ui, cx: &mut Cx, q: &mut String) {
    let icon = crate::theme::icon(icons::FUNNEL);
    let on = q.split_whitespace().any(|w| w.contains(':'));
    let icon = if on { icon.color(crate::theme::ACCENT) } else { icon };
    let b = ui.menu_button(icon, |ui| {
        ui.set_min_width(210.0);
        let list = cx.ed.docs.list();
        for (w, t) in KINDS {
            let n = list.iter().filter(|i| kind(i, cx.ed.docs.p.values(i.id), w)).count();
            if n > 0 {
                line(ui, q, &format!("kind:{w}"), t, &n.to_string());
            }
        }
        ui.separator();
        for (w, t) in STATES {
            line(ui, q, &format!("is:{w}"), t, "");
        }
        ui.separator();
        ui.menu_button("Tag", |ui| {
            let mut all: Vec<String> = list.iter().flat_map(|i| tags(cx.ed.docs.p.values(i.id))).collect();
            all.sort();
            all.dedup();
            if all.is_empty() {
                ui.weak("Nothing in this scene has a tag");
            }
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                all.iter().for_each(|t| line(ui, q, &format!("tag:{t}"), t, ""));
            });
        });
        ui.separator();
        if ui.add_enabled(!q.is_empty(), egui::Button::new("Show everything")).clicked() {
            q.clear();
            ui.close();
        }
    });
    crate::named::Named::named(&b.response, egui::Role::Button, "Show only some kinds of things");
    b.response.on_hover_text("Show only some kinds of things. You can also type kind:light, tag:rock, -is:hidden …");
}
pub(super) fn line(ui: &mut Ui, q: &mut String, word: &str, title: &str, more: &str) {
    let b = egui::Button::selectable(has(q, word), title).right_text(egui::RichText::new(more).weak());
    if ui.add(b).on_hover_text(word).clicked() {
        toggle(q, word);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::ThingId;
    fn info(name: &str, k: ThingKind) -> Info {
        let (key, label) = (k.key().to_string(), name.to_string());
        let (name, file, group) = (name.into(), "scenes/a.toml".into(), "hall/left".into());
        Info { id: ThingId(1), kind: Kind::Thing(k), key, name, label, file, line: 1, group, rows: 0 }
    }
    fn fits(q: &str, i: &Info, v: &str) -> bool {
        let v: Value = serde_json::from_str(v).unwrap();
        let s = Seen { info: i, values: Some(&v), selected: true, hidden: false, locked: false, agent: false };
        Filter::read(q).fits(&s)
    }
    #[test]
    fn words_keys_and_minus() {
        let lamp = info("lamp", ThingKind::Entity);
        let v = r#"{"model": "lantern", "tags": ["Night"], "light": {"power": 3}}"#;
        for q in [
            "",
            "lamp",
            "LANTERN lamp",
            "kind:light",
            "kind:model kind:water",
            "tag:night",
            "has:light.power",
            "kind:",
            "is:selected",
            "-is:hidden",
            "file:a.toml group:hall",
            "-tree",
        ] {
            assert!(fits(q, &lamp, v), "{q}");
        }
        for q in ["tree", "kind:water", "kind:light tag:day", "-lamp", "-kind:light", "is:locked", "has:fire", "x:y"] {
            assert!(!fits(q, &lamp, v), "{q}");
        }
    }
    #[test]
    fn a_wall_is_a_thing_without_a_picture() {
        assert!(fits("kind:wall", &info("w", ThingKind::Entity), r#"{"collider": {}}"#));
        assert!(!fits("kind:wall", &info("w", ThingKind::Zone), "{}"));
    }
    #[test]
    fn the_menu_writes_words() {
        let mut q = String::from("lamp");
        toggle(&mut q, "kind:light");
        assert_eq!(q, "lamp kind:light");
        toggle(&mut q, "kind:light");
        assert_eq!(q, "lamp");
    }
}
