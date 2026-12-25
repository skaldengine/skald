//! Woraus die Suche schöpft und wie sie ordnet.
use super::{
    filter::{self, Filter},
    line::{self, Known, Line},
};
use crate::{
    action, buttons,
    editor::Cx,
    fuzzy,
    inspector::schema::{self, Field},
    panel::PANELS,
    theme::{self, icons},
    tree,
};
use egui::Color32;
use skald_core::{assets::Folder, files::Workspace};
use skald_edit::{Item, Kind as Sort};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Saved,
    Command,
    Thing,
    Library,
    Setting,
    Scene,
    File,
    Manual,
}
impl Kind {
    pub const ALL: [Kind; 7] =
        [Self::Command, Self::Thing, Self::Library, Self::Setting, Self::Scene, Self::File, Self::Manual];
    pub fn title(self) -> &'static str {
        match self {
            Self::Saved => "Saved searches",
            Self::Command => "Commands",
            Self::Thing => "In the scene",
            Self::Library => "Library",
            Self::Setting => "Settings",
            Self::Scene => "Scenes",
            Self::File => "Files",
            Self::Manual => "Manual",
        }
    }
}
pub enum Act {
    Write(String),
    Line(Line),
    Nothing,
    Run(&'static str),
    Show(&'static str),
    Scene(String),
    Thing(Item),
    /// In diesem Bereich danach suchen
    Seek(&'static str, String),
    File(String),
    /// `scene-format#light`
    Page(String),
}
pub struct Hit {
    pub kind: Kind,
    pub icon: &'static str,
    pub tint: Color32,
    pub title: String,
    /// Schwächer dahinter
    pub more: String,
    /// Rechts: Taste oder Herkunft
    pub tail: String,
    pub act: Act,
}
/// Je Art, wenn alles gezeigt wird, und wenn nur eine gezeigt wird
const FEW: usize = 6;
const MANY: usize = 200;

/// Was sich beim Öffnen einmal liest
pub struct Sources {
    files: Vec<String>,
    pages: Vec<(String, String, String)>,
}
impl Sources {
    pub fn read(root: &Workspace, game: &str) -> Self {
        let brought = Folder::open(root, game).map(|f| f.packs.pages()).unwrap_or_default();
        let pages = crate::manual::headings(&root.engine("docs/en"), brought);
        Self { files: crate::find::list(&root.game(game)), pages }
    }
}
struct Bag<'q> {
    q: &'q str,
    all: Vec<(i32, Hit)>,
}
impl Bag<'_> {
    /// `also`: zählt weniger als der Titel
    fn add(&mut self, bonus: i32, also: &str, h: Hit) {
        let near = fuzzy::score(self.q, &h.title);
        // In langen Texten zählen nur ganze Wörter, einzelne Buchstaben findet man dort überall
        let far = || {
            let hay = format!("{} {also}", h.title).to_lowercase();
            self.q.to_lowercase().split_whitespace().all(|w| hay.contains(w)).then_some(20)
        };
        if let Some(s) = near.filter(|s| *s > 30).or_else(far).or(near) {
            self.all.push((s + bonus, h));
        }
    }
}
fn hit(kind: Kind, icon: &'static str, title: impl Into<String>, act: Act) -> Hit {
    Hit { kind, icon, tint: theme::WEAK, title: title.into(), more: String::new(), tail: String::new(), act }
}

pub fn find(cx: &mut Cx, src: &Sources, q: &str, only: Option<Kind>) -> Vec<Hit> {
    let filter = Filter::read(q);
    let (plain, unsaved) = (filter.is_empty(), cx.ed.docs.p.unsaved_files());
    let mut b = Bag { q: if plain { q } else { &filter.words }, all: vec![] };
    let want = |k: Kind| {
        let knows_filters = matches!(k, Kind::Thing | Kind::File | Kind::Library);
        only.is_none_or(|o| o == k) && (plain || knows_filters)
    };
    if want(Kind::Command) {
        if let Some(h) = written(q) {
            return vec![h];
        }
        saved(cx, &mut b);
        commands(cx, &mut b);
    }
    // Ohne Frage nur Befehle und Szenen, sonst stünde hier die halbe Welt
    let some = !q.trim().is_empty() || only.is_some();
    if want(Kind::Thing) && some {
        things(cx, &mut b, &filter, &unsaved);
    }
    if want(Kind::Library) && some {
        let all = cx.ed.library.all.values().flat_map(|m| m.values());
        for e in all.filter(|e| filter.fits(|k, w| asset(e.asset.kind.title(), &e.asset.name, k, w))) {
            let act = Act::Seek("library", e.asset.name.clone());
            let mut h = hit(Kind::Library, e.asset.kind.icon(), &e.asset.name, act);
            h.tail = e.asset.kind.title().into();
            b.add(if e.own { 4 } else { 0 }, e.asset.kind.title(), h);
        }
    }
    if want(Kind::Setting) && some {
        settings(cx, &mut b);
    }
    if want(Kind::Scene) {
        for f in src.files.iter().filter(|f| f.starts_with("scenes/") && f.matches('/').count() == 1) {
            let name = f.trim_start_matches("scenes/").trim_end_matches(".toml").to_string();
            b.add(0, "", hit(Kind::Scene, icons::FILM_SLATE, &name, Act::Scene(name.clone())));
        }
    }
    if want(Kind::File) && some {
        for f in src.files.iter().filter(|f| filter.fits(|k, w| filter::file(&unsaved, f, k, w))) {
            let icon = if f.ends_with(".luau") { icons::FILE_CODE } else { icons::FILE_TEXT };
            b.add(-10, "", hit(Kind::File, icon, f, Act::File(f.clone())));
        }
    }
    if want(Kind::Manual) && some {
        for (page, title, head) in &src.pages {
            let act = Act::Page(format!("{page}#{}", crate::manual::parse::anchor(head)));
            let mut h = hit(Kind::Manual, icons::BOOK_OPEN_TEXT, head, act);
            h.more = if head == title { String::new() } else { title.clone() };
            b.add(if head == title { 10 } else { 0 }, title, h);
        }
    }
    let mut all = order(b.all, only.is_none() && plain);
    if plain && want(Kind::File) && some && !q.trim().is_empty() {
        let title = format!("Find \"{}\" in all files", q.trim());
        all.push(hit(Kind::File, icons::LIST_MAGNIFYING_GLASS, title, Act::Seek("find", q.trim().into())));
    }
    all
}
/// Arten bleiben beisammen, die mit dem besten Treffer steht oben. Die Anleitung kommt zuletzt: Sie erklärt, statt zu
/// tun, und ihre Überschriften heißen oft genau wie das Gesuchte
fn order(mut all: Vec<(i32, Hit)>, mixed: bool) -> Vec<Hit> {
    all.sort_by_key(|h| -h.0);
    let mut kinds: Vec<Kind> = vec![];
    for (_, h) in &all {
        if !kinds.contains(&h.kind) {
            kinds.push(h.kind);
        }
    }
    kinds.sort_by_key(|k| *k == Kind::Manual);
    let mut lists: Vec<Vec<Hit>> = kinds.iter().map(|_| vec![]).collect();
    let most = if mixed { FEW } else { MANY };
    for (_, h) in all {
        let k = kinds.iter().position(|k| *k == h.kind).unwrap();
        if lists[k].len() < most {
            lists[k].push(h);
        }
    }
    lists.into_iter().flatten().collect()
}
fn asset(kind: &str, name: &str, key: &str, word: &str) -> bool {
    match key {
        "name" => name.to_lowercase().contains(word),
        "kind" => kind.to_lowercase().contains(word),
        "model" => kind.eq_ignore_ascii_case("models") && name.to_lowercase().contains(word),
        _ => false,
    }
}
fn written(q: &str) -> Option<Hit> {
    let (known, line) = line::read(q)?;
    let fault = match &line {
        Err(e) => Some(format!("{e:#}")),
        Ok(_) if !buttons::is_built(known.name) => Some("is not built yet".into()),
        Ok(_) => None,
    };
    let mut h = hit(Kind::Command, icons::TERMINAL, q.trim(), line.map_or(Act::Nothing, Act::Line));
    if let Some(fault) = fault {
        (h.more, h.tint, h.act) = (fault, theme::WARN, Act::Nothing);
    } else {
        (h.more, h.tail) = (known.help.into(), "Enter".into());
    }
    Some(h)
}
fn saved(cx: &Cx, b: &mut Bag) {
    for q in &cx.ed.prefs.searches {
        b.add(15, "", hit(Kind::Saved, icons::STAR, q, Act::Write(q.clone())));
    }
}
fn commands(cx: &Cx, b: &mut Bag) {
    for k in Known::all().filter(|k| buttons::is_built(k.name) && !b.q.trim().is_empty()) {
        let mut h = hit(Kind::Command, icons::TERMINAL, k.words(), Act::Write(format!("{} ", k.words())));
        (h.more, h.tail) = (k.help.into(), k.usage());
        b.add(0, k.help, h);
    }
    for a in action::all().iter().filter(|a| (a.on)(cx)) {
        let icon = if a.icon.is_empty() { icons::COMMAND } else { a.icon };
        let keys = cx.ed.keys.text(a);
        let mut h = hit(Kind::Command, icon, a.title, Act::Run(a.id));
        (h.tail, h.more) = if keys.is_empty() { (a.menu.into(), String::new()) } else { (keys, a.menu.into()) };
        b.add(10, a.menu, h);
    }
    for p in PANELS {
        let mut h = hit(Kind::Command, p.icon, p.title, Act::Show(p.id));
        (h.more, h.tail) = (p.help.into(), "Panel".into());
        b.add(12, p.help, h);
    }
}
fn things(cx: &mut Cx, b: &mut Bag, filter: &Filter, unsaved: &[String]) {
    let list = cx.ed.docs.list();
    for i in list.iter().filter(|i| filter.fits(|k, w| filter::object(cx, unsaved, i, k, w))) {
        let s = tree::describe(i, cx.ed.docs.p.values(i.id));
        let mut h = hit(Kind::Thing, s.icon, s.title, Act::Thing(i.id.into()));
        h.tint = s.tint.unwrap_or(theme::WEAK);
        h.more = s.more;
        h.tail = if i.group.is_empty() { i.key.clone() } else { i.group.clone() };
        let also = format!("{} {} {} {}", i.key, i.group, i.file, h.more);
        // Wer `light` sucht, meint zuerst die Lampen dieser Szene
        let kind = b.q.trim().eq_ignore_ascii_case(&i.key);
        b.add(if kind { 200 } else { 6 }, &also, h);
    }
}
fn settings(cx: &Cx, b: &mut Bag) {
    let mut add = |f: &Field, panel: &'static str, place: &str| {
        let mut h = hit(Kind::Setting, icons::SLIDERS_HORIZONTAL, &f.title, Act::Seek(panel, f.path.clone()));
        (h.more, h.tail) = (f.help.into(), format!("{place} › {}", f.section));
        b.add(2, &format!("{} {} {}", f.path, f.section, f.help), h);
    };
    schema::fields(Sort::Table, "env").iter().for_each(|f| add(f, "environment", "Environment"));
    if let Some(i) = cx.ed.select.primary().and_then(|i| cx.ed.docs.p.info(i.thing)) {
        schema::fields(i.kind, &i.key).iter().for_each(|f| add(f, "inspector", "Selection"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn h(kind: Kind, t: &str) -> Hit {
        hit(kind, "", t, Act::Show(""))
    }
    #[test]
    fn kinds_stay_together_and_the_best_leads() {
        let all = vec![(5, h(Kind::File, "a")), (9, h(Kind::Thing, "b")), (7, h(Kind::File, "c"))];
        let v: Vec<String> = order(all, true).into_iter().map(|h| h.title).collect();
        assert_eq!(v, ["b", "c", "a"]);
        let all = vec![(99, h(Kind::Manual, "m")), (1, h(Kind::File, "f"))];
        assert_eq!(order(all, true)[0].title, "f");
        let many = (0..50).map(|k| (k, h(Kind::Thing, "x"))).collect();
        assert_eq!(order(many, true).len(), FEW);
    }
}
