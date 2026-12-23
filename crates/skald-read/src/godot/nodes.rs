//! Der Baum einer Szene. Jeder Knoten nennt den Weg zu seinem Elternknoten. Ein Knoten kann eine ganze andere Szene oder
//! ein Modell sein, und was darin anders ist, steht als Knoten ohne Art dahinter.
use super::{
    Project,
    file::File,
    text::{Part, Value},
};
use crate::project::{MOST, short};
use anyhow::{Context, Result, ensure};
use glam::Mat4;
use serde_json::json;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    rc::Rc,
};

/// So tief dürfen Szenen ineinanderstecken
const DEEP: usize = 32;
/// So lang darf ein Weg darin sein
const LONG: usize = 2000;

/// Eine Szene, die schon dasteht
#[derive(Default)]
pub struct Tree {
    /// Oberster Knoten
    pub node: usize,
    /// Weg von dort → Knoten, ohne den obersten
    all: HashMap<String, usize>,
}
impl Tree {
    fn get(&self, way: &str) -> Option<usize> {
        if way.is_empty() { Some(self.node) } else { self.all.get(way).copied() }
    }
    /// Der Knoten oder der nächste über ihm, den es gibt
    fn near(&self, mut way: &str) -> usize {
        loop {
            if let Some(n) = self.get(way) {
                return n;
            }
            way = way.rsplit_once('/').map_or("", |w| w.0);
        }
    }
    /// Godot baut Modelle beim Einlesen etwas um, Knochen etwa hängen woanders. Dann hilft der Name, wenn es ihn nur
    /// einmal gibt
    fn find(&self, way: &str) -> Option<usize> {
        self.get(way).or_else(|| {
            let last = |w: &str| w.rsplit('/').next().unwrap_or_default().to_string();
            let name = last(way);
            let mut same = self.all.iter().filter(|(w, _)| last(w) == name);
            same.next().filter(|_| same.next().is_none()).map(|(_, n)| *n)
        })
    }
}
fn join(up: &str, name: &str) -> String {
    if up.is_empty() { name.into() } else { format!("{up}/{name}") }
}
/// So heißt ein Knoten eines Modells in Godot
fn clean(name: &str) -> String {
    name.chars().map(|c| if ".:@/\"%".contains(c) { '_' } else { c }).collect()
}
/// `Transform3D(…)`: drei Zeilen der Drehung mit Größe, dann der Ort
pub fn lie(v: &Value) -> Option<Mat4> {
    let t = v.numbers::<12>()?;
    Some(Mat4::from_cols_array_2d(&[
        [t[0], t[3], t[6], 0.0],
        [t[1], t[4], t[7], 0.0],
        [t[2], t[5], t[8], 0.0],
        [t[9], t[10], t[11], 1.0],
    ]))
}

impl Project {
    /// Eine Szene hinstellen. Sie hängt noch an nichts. `None`: Sie lässt sich nicht lesen
    pub fn scene(&mut self, path: &Path, deep: usize) -> Result<Option<Tree>> {
        ensure!(deep < DEEP, "{} contains itself, or scenes are nested too deeply", short(path));
        let Some(f) = self.file(path) else { return Ok(None) };
        let mut tree: Option<Tree> = None;
        for p in f.parts.iter().filter(|p| p.tag == "node") {
            ensure!(self.stage.doc.list("nodes").len() < MOST, "the scene has more than {MOST} nodes. Split it");
            let name = p.name("name");
            let own = self.one(&f, p, deep).with_context(|| format!("'{name}' in {}", short(path)))?;
            let Some(t) = &mut tree else {
                // Der oberste Knoten hat keinen Weg. Steht die Szene in einer anderen, sagt die, wie er heißt
                let own = own.with_context(|| format!("the first node of {} has no type", short(path)))?;
                self.fill(&f, p, own.node, None);
                tree = Some(own);
                continue;
            };
            let up = p.name("parent").trim_start_matches("./");
            let up = if up == "." { "" } else { up };
            let way = join(up, name);
            match own {
                Some(own) => {
                    let up = t.near(up);
                    self.stage.hang(own.node, up);
                    self.fill(&f, p, own.node, Some(up));
                    t.all.extend(own.all.into_iter().map(|(w, n)| (join(&way, &w), n)));
                    t.all.insert(way, own.node);
                }
                None => match t.find(&way) {
                    Some(n) => self.fill(&f, p, n, None),
                    None => {
                        let what = "These nodes change something inside a model or a scene, but it is not there";
                        self.stage.lose(what, format!("{way} in {}", short(path)));
                    }
                },
            }
        }
        Ok(tree)
    }
    /// Ein neuer Knoten mit allem, was er mitbringt. `None`: Er ändert nur einen, den es schon gibt
    fn one(&mut self, f: &Rc<File>, p: &Part, deep: usize) -> Result<Option<Tree>> {
        let (name, kind) = (p.name("name"), p.name("type"));
        let Some(v) = p.head.get("instance") else {
            if p.head.contains_key("instance_placeholder") {
                self.stage.lose("Scenes that are only loaded later (placeholders) are left out", name);
            } else if kind.is_empty() {
                return Ok(None);
            }
            let node = self.stage.node(name, Mat4::IDENTITY);
            self.kinds.insert(node, kind.into());
            return Ok(Some(Tree { node, ..Default::default() }));
        };
        let empty = |s: &mut Self| Ok(Some(Tree { node: s.stage.node(name, Mat4::IDENTITY), ..Default::default() }));
        let Some(way) = Self::way(f, v) else {
            self.stage.lose("The scene or model behind these nodes is not in the project", name);
            return empty(self);
        };
        let end = way.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ["tscn", "escn", "scn"].contains(&end.as_str()) {
            let Some(t) = self.scene(&way, deep + 1)? else { return empty(self) };
            *self.stage.at(t.node, "name") = name.into();
            return Ok(Some(t));
        }
        let node = self.stage.node(name, Mat4::IDENTITY);
        let mut t = Tree { node, ..Default::default() };
        if let Some(m) = self.stage.model(&way) {
            let (mut todo, mut seen): (Vec<(usize, String)>, HashSet<usize>) = (vec![], HashSet::new());
            for n in self.stage.stand(&m) {
                self.stage.hang(n, node);
                todo.push((n, String::new()));
            }
            while let Some((n, up)) = todo.pop() {
                // Eine kaputte Datei hängt einen Knoten an sich selbst
                if !seen.insert(n) || up.len() > LONG {
                    continue;
                }
                let own = self.stage.doc.list("nodes")[n]["name"].as_str().map(clean).unwrap_or_default();
                let way = if own.is_empty() { up } else { join(&up, &own) };
                todo.extend(self.stage.below(n).into_iter().map(|c| (c, way.clone())));
                if !own.is_empty() {
                    t.all.entry(way).or_insert(n);
                }
            }
        }
        Ok(Some(t))
    }
    /// Körper gelten für das Netz, unter dem sie hängen, sonst für alles, was mit ihnen am selben Knoten hängt. Das
    /// braucht dann keinen eigenen mehr
    pub fn cover(&mut self) {
        let n = self.stage.doc.list("nodes").len();
        let mut above = vec![None; n];
        for i in 0..n {
            self.stage.below(i).into_iter().for_each(|c| above[c] = Some(i));
        }
        let mut seen = vec![false; n];
        for body in std::mem::take(&mut self.bodies) {
            let meshed = |s: &Self, i: usize| !s.stage.doc.list("nodes")[i]["mesh"].is_null();
            if let Some(up) = above[body].filter(|u| meshed(self, *u)) {
                *self.stage.at(up, "extras") = json!({"skald_body": true});
                continue;
            }
            let mut todo = vec![body];
            while let Some(i) = todo.pop() {
                if std::mem::replace(&mut seen[i], true) {
                    continue;
                }
                if meshed(self, i) {
                    *self.stage.at(i, "extras") = json!({"skald_body": true});
                }
                todo.extend(self.stage.below(i));
            }
        }
    }
}
