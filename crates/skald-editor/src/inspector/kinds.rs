//! Sind Dinge verschiedener Art ausgewählt: eine davon, oder was sie gemeinsam haben.
use super::{
    kind_name,
    schema::{Field, fields},
};
use crate::theme::icons;
use egui::Ui;
use skald_edit::{Info, Item, Project, Value};
use std::mem::discriminant;

/// Was dieselben Felder hat
pub struct Group {
    pub info: Info,
    pub items: Vec<Item>,
}
#[derive(Default)]
pub struct Kinds {
    pick: Pick,
}
#[derive(Default, PartialEq)]
enum Pick {
    /// Die Art des zuletzt gewählten
    #[default]
    Last,
    All,
    One(String),
}
/// Auch Szene und Landschaft haben Tabellen gleichen Namens
fn key(i: &Info) -> String {
    format!("{} {:?} {}", i.file.split('/').next().unwrap_or(""), i.kind, i.key)
}
/// Nach Art, die des zuletzt gewählten Dings kommt zum Schluss
pub fn groups(p: &Project, items: &[Item]) -> Vec<Group> {
    let mut out: Vec<Group> = vec![];
    for i in items {
        let Some(info) = p.info(i.thing) else { continue };
        let k = key(&info);
        match out.iter().position(|g| key(&g.info) == k) {
            Some(n) => {
                let mut g = out.remove(n);
                g.info = info;
                g.items.push(*i);
                out.push(g);
            }
            None => out.push(Group { info, items: vec![*i] }),
        }
    }
    out
}
impl Kinds {
    /// Eine Zeile zum Umschalten. Rückgabe: welche davon, `None`: alle
    pub fn ui(&mut self, ui: &mut Ui, all: &[Group]) -> Option<usize> {
        let last = all.len() - 1;
        if last == 0 {
            return Some(0);
        }
        // Was hier gewählt war, ist vielleicht nicht mehr dabei
        if matches!(&self.pick, Pick::One(k) if !all.iter().any(|g| key(&g.info) == *k)) {
            self.pick = Pick::Last;
        }
        let find = |p: &Pick| match p {
            Pick::Last => Some(last),
            Pick::All => None,
            Pick::One(k) => all.iter().position(|g| key(&g.info) == *k),
        };
        let mut now = find(&self.pick);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let n: usize = all.iter().map(|g| g.items.len()).sum();
            if ui
                .selectable_label(now.is_none(), format!("All {n}"))
                .on_hover_text("What they have in common")
                .clicked()
            {
                (self.pick, now) = (Pick::All, None);
            }
            for (k, g) in all.iter().enumerate() {
                let text = format!("{}  {} {}", icons::of_kind(&g.info.key), g.items.len(), g.info.key);
                if ui.selectable_label(now == Some(k), text).on_hover_text(kind_name(&g.info)).clicked() {
                    (self.pick, now) = (Pick::One(key(&g.info)), Some(k));
                }
            }
        });
        now
    }
}
/// Felder, die es in allen gibt und die überall dasselbe bedeuten. Ein Name gehört nur einem
pub fn common(all: &[Group]) -> Vec<Field> {
    let of = |g: &Group| fields(g.info.kind, &g.info.key);
    let Some((last, rest)) = all.split_last() else { return vec![] };
    let like = |a: &Field, b: &Field| {
        let size = |v: &Value| v.as_array().map(|a| a.len());
        a.path == b.path
            && discriminant(&a.hint) == discriminant(&b.hint)
            && discriminant(&a.default) == discriminant(&b.default)
            && size(&a.default) == size(&b.default)
    };
    let own = of(last).iter().filter(|f| f.part.is_none() && f.path != "name");
    own.filter(|f| rest.iter().all(|g| of(g).iter().any(|x| like(x, f)))).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::{Kind, ThingId, ThingKind};
    #[test]
    fn a_thing_and_a_prefab_share_their_place() {
        let of = |k: ThingKind| {
            let (kind, key) = (Kind::Thing(k), k.key().to_string());
            let (file, name, group) = ("scenes/a.toml".into(), String::new(), String::new());
            let info = Info { id: ThingId(0), kind, key, file, line: 1, name, group, label: String::new(), rows: 0 };
            Group { info, items: vec![] }
        };
        let f = common(&[of(ThingKind::Entity), of(ThingKind::Prefab)]);
        let has = |p: &str| f.iter().any(|f| f.path == p);
        assert!(has("pos") && has("rot") && !has("name") && !has("model"), "{f:?}");
    }
}
