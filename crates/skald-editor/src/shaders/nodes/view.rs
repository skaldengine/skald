//! Das Bild der Knoten: Linien ziehen, Knoten wählen, hinzufügen. Wo sie stehen, rechnet der Graph aus.
use super::{
    super::defaults::short,
    add, cut_loose, edit, fields, file, joined,
    kinds::{Base, KINDS},
    write::{Node, link, read, write},
};
use crate::{
    code::part,
    editor::Cx,
    graph::{self, Edge, Graph, Mood, Row, View},
    theme::{self, icons, widgets},
};
use egui::Ui;
use skald_edit::Value;
use std::sync::Arc;

#[derive(Default)]
pub struct Picture {
    /// Dieser Shader zu diesem Stand des Textes
    of: (u64, String),
    all: Arc<Vec<Node>>,
    graph: Arc<Graph>,
    /// Was sich nicht zeichnen lässt
    wrong: Option<String>,
    /// Der Text sagt etwas anderes: Jemand hat ihn von Hand geändert
    apart: bool,
    view: View,
    pick: Option<String>,
    fields: fields::Fields,
}
impl Picture {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, name: &str) {
        self.look(cx, name);
        self.head(ui, cx, name);
        let all = ui.available_rect_before_wrap();
        let wide = all.width() > 520.0;
        let (left, right) = if wide {
            all.split_left_right_at_x(all.right() - (all.width() * 0.34).clamp(210.0, 300.0))
        } else {
            all.split_top_bottom_at_y(all.top() + all.height() * 0.55)
        };
        let g = self.graph.clone();
        let nodes = self.all.clone();
        let pick = self.pick.as_deref().and_then(|k| g.find(k));
        let wrong = self.wrong.as_ref().and_then(|w| w.split(':').next()).and_then(|k| g.find(k));
        let mood = |i: usize| if Some(i) == wrong { Mood::Bad } else { Mood::Plain };
        let mut did = graph::Did::default();
        part(ui, left, |ui| did = graph::show(ui, &g, &mut self.view, pick, mood));
        if let Some((i, _)) = did.click {
            self.pick = Some(g.nodes[i].key.clone());
        } else if did.away {
            self.pick = None;
        }
        if let Some([a, b]) = did.link {
            connect(cx, name, &nodes, a, b);
        }
        part(ui, right, |ui| match pick.and_then(|i| nodes.get(i)) {
            Some(n) => {
                if let Some(to) = self.fields.ui(ui, cx, (name, &nodes), n) {
                    self.pick = Some(to);
                }
            }
            None => {
                let more = "Click one to change it. Drag from a node onto a line of another to connect them";
                widgets::empty(ui, icons::TREE_STRUCTURE, "No node is chosen", more);
            }
        });
    }
    fn look(&mut self, cx: &Cx, name: &str) {
        let p = &cx.ed.docs.p;
        if self.of.0 == p.revision() && self.of.1 == name {
            return;
        }
        if self.of.1 != name {
            (self.pick, self.view) = (None, View::default());
        }
        self.of = (p.revision(), name.into());
        (self.wrong, self.apart) = (None, false);
        match read(p, &file(name)) {
            Ok(all) => {
                match write(&all, name) {
                    Ok(t) => {
                        let now = p.text(&format!("shaders/{name}.slang"));
                        self.apart = now.is_some_and(|now| now.replace("\r\n", "\n") != t);
                    }
                    Err(e) => self.wrong = Some(e),
                }
                (self.graph, self.all) = (Arc::new(picture(&all)), Arc::new(all));
            }
            Err(e) => {
                (self.graph, self.all) = Default::default();
                self.wrong = Some(e);
            }
        }
    }
    fn head(&mut self, ui: &mut Ui, cx: &mut Cx, name: &str) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.menu_button(format!("{}  Add a node", icons::PLUS), |ui| {
                ui.set_min_width(180.0);
                for k in KINDS.iter().filter(|k| !k.is_end()) {
                    if ui.button(format!("{}   {}", k.icon, k.title)).on_hover_text(k.help).clicked() {
                        if let Some(n) = add(cx, name, k) {
                            self.pick = Some(n);
                        }
                        ui.close();
                    }
                }
            });
            if widgets::mini(ui, icons::CORNERS_OUT, "Show everything").clicked() {
                self.view = View::whole();
            }
            let tip = "Take the text over: the nodes go away, and you write on in the text";
            if widgets::mini(ui, icons::FILE_TEXT, tip).clicked() {
                cut_loose(cx, name);
            }
        });
        if let Some(e) = &self.wrong {
            ui.label(theme::small(format!("{}  {e}", icons::WARNING)).color(theme::BAD));
        }
        if self.apart {
            ui.horizontal_wrapped(|ui| {
                let t = "The text was changed by hand. The next change here writes it anew";
                ui.label(theme::small(t).color(theme::WARN));
                if ui.small_button("Write it now").clicked() {
                    edit(cx, name, &format!("Write {name} anew"), |_| Ok(()));
                }
            });
        }
    }
}
/// Eine gezogene Linie. Sie darf auch am Eingang beginnen
fn connect(cx: &mut Cx, name: &str, all: &[Node], a: (usize, Option<usize>), b: (usize, Option<usize>)) {
    let input = |(k, row): (usize, Option<usize>)| Some((all.get(k)?, all[k].kind.ins.get(row?)?));
    let ((from, _), (to, i)) = match (input(b), input(a)) {
        (Some(to), _) => (a, to),
        (None, Some(to)) => (b, to),
        // Auf den Kopf gezogen: an den ersten freien Eingang
        _ => {
            let Some(n) = all.get(b.0) else { return };
            let free = n.kind.ins.iter().find(|i| n.v.get(i.key).and_then(link).is_none());
            let Some(i) = free else { return };
            (a, (n, i))
        }
    };
    let Some(from) = all.get(from) else { return };
    let Some(out) = from.kind.out_for(i.ty) else { return };
    // Den ersten nennt man nicht
    let out = if from.kind.outs[0].0 == out { "" } else { out };
    edit(cx, name, &format!("Connect {} with {}", from.name, to.name), |p| {
        p.set(to.id, i.key, joined(&from.name, out))
    });
}
/// Kästen und Linien: Jede Zeile ist ein Eingang
fn picture(all: &[Node]) -> Graph {
    let mut edges = vec![];
    let mut nodes = vec![];
    for (to, n) in all.iter().enumerate() {
        let mut rows = vec![];
        for (r, i) in n.kind.ins.iter().enumerate() {
            let v = n.v.get(i.key);
            let from = v.and_then(link).and_then(|l| all.iter().position(|n| n.name == l.0));
            edges.extend(from.map(|from| Edge { from, to, row: None, into: Some(r), maybe: false }));
            let (icon, ink) = if from.is_some() { (icons::ARROW_LEFT, theme::TEXT) } else { ("", theme::WEAK) };
            rows.push(Row { icon, text: format!("{}  {}", i.key, said(v, i.base)), ink });
        }
        for (key, ..) in n.kind.more.iter().filter(|m| m.0 != "note") {
            if let Some(v) = n.v.get(*key) {
                rows.push(Row {
                    icon: "",
                    text: format!("{key}  {}", said(Some(v), Base::Material)),
                    ink: theme::WEAK,
                });
            }
        }
        let tail = if n.name == n.kind.id { String::new() } else { n.kind.title.into() };
        nodes.push(graph::Node { key: n.name.clone(), icon: n.kind.icon, title: n.name.clone(), tail, rows });
    }
    let mut g = Graph::new(nodes, edges);
    g.wires = true;
    g
}
fn said(v: Option<&Value>, base: Base) -> String {
    let number = |v: &Value| short(v.as_f64().unwrap_or_default());
    match (v, base) {
        (Some(Value::String(t)), _) => t.clone(),
        (Some(Value::Array(a)), _) => a.iter().map(number).collect::<Vec<_>>().join(" "),
        (Some(v), _) => number(v),
        (None, Base::Number(x)) => short(x.into()),
        (None, Base::Code(_, t)) => t.into(),
        (None, Base::Material) => "as the material says".into(),
    }
}

#[test]
fn every_input_is_a_line() {
    let dir = std::env::temp_dir().join(format!("skald_view_{}", std::process::id()));
    let mut p = skald_edit::Project::new(dir);
    super::create(&mut p, "x").unwrap();
    let g = picture(&read(&p, &file("x")).unwrap());
    let end = g.find("surface").unwrap();
    assert_eq!(g.nodes[end].rows[0].text, "color  paint");
    assert!(g.edges.iter().any(|e| e.to == end && e.into == Some(0) && g.nodes[e.from].key == "paint"));
    assert!(
        g.wires && p.text("shaders/x.slang").unwrap().contains("float3 n_paint = lerp(v.dark, v.light, n_patches);")
    );
}
