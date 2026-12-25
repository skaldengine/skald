//! Ein Graph aus Kästen und Linien: Gespräche, Aufgaben, Bewegungen. Wo die Kästen stehen, rechnet `layout` aus, denn
//! in den Textdateien steht davon nichts. Verschieben und Zoomen gilt für alle gleich.
mod draw;
mod layout;
pub mod sheet;

use crate::named::Named;
use egui::{Color32, Pos2, Rect, Sense, Ui, Vec2, pos2, vec2};

/// Breite eines Kastens und Höhe seiner Zeilen
pub const WIDTH: f32 = 230.0;
const HEAD: f32 = 25.0;
const ROW: f32 = 18.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mood {
    #[default]
    Plain,
    /// Steht woanders, z. B. in einer anderen Datei
    Ghost,
    /// War im laufenden Spiel schon dran
    Seen,
    /// Gerade jetzt
    Live,
    Bad,
}
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub icon: &'static str,
    pub text: String,
    pub ink: Color32,
}
#[derive(Clone, Debug, Default)]
pub struct Node {
    /// Woran man ihn wiederfindet
    pub key: String,
    pub icon: &'static str,
    pub title: String,
    /// Rechts im Kopf, z. B. ein Zähler
    pub tail: String,
    pub rows: Vec<Row>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    /// Zeile, aus der die Linie kommt. `None`: aus dem Kopf
    pub row: Option<usize>,
    /// Zeile, in der sie ankommt. `None`: am Kopf
    pub into: Option<usize>,
    /// Nur vielleicht: gestrichelt
    pub maybe: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// Aus einem Kasten lässt sich eine Linie ziehen, siehe [`Did::link`]
    pub wires: bool,
    /// Linke obere Ecken
    at: Vec<Pos2>,
}
impl Graph {
    pub fn new(nodes: Vec<Node>, mut edges: Vec<Edge>) -> Self {
        edges.retain(|e| e.from < nodes.len() && e.to < nodes.len());
        let at = layout::place(&nodes.iter().map(Node::size).collect::<Vec<_>>(), &edges);
        Self { nodes, edges, wires: false, at }
    }
    pub fn find(&self, key: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.key == key)
    }
    pub fn rect(&self, i: usize) -> Rect {
        Rect::from_min_size(self.at[i], self.nodes[i].size())
    }
    fn bounds(&self) -> Rect {
        (0..self.nodes.len()).fold(Rect::NOTHING, |r, i| r.union(self.rect(i)))
    }
}
impl Node {
    pub fn size(&self) -> Vec2 {
        let rows = self.rows.len() as f32 * ROW;
        vec2(WIDTH, HEAD + rows + if rows > 0.0 { 8.0 } else { 0.0 })
    }
}

/// Ausschnitt. `zoom` 0: der Anfang, groß genug zum Lesen
#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    pub pan: Vec2,
    pub zoom: f32,
    /// Diesen Kasten in die Mitte holen
    pub seek: Option<usize>,
    /// Diese Linie leuchtet: der Weg, der zuletzt genommen wurde
    pub lit: Option<usize>,
}
impl View {
    /// Alles auf einmal, notfalls klein
    pub fn whole() -> Self {
        Self { zoom: -1.0, ..Self::default() }
    }
}
/// Was die Maus getan hat
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Did {
    /// Kasten und Zeile
    pub click: Option<(usize, Option<usize>)>,
    pub double: Option<usize>,
    /// Eine Linie wurde gezogen: von hier, bis hier. Jeweils Kasten und Zeile
    pub link: Option<[(usize, Option<usize>); 2]>,
    /// Klick ins Leere
    pub away: bool,
}

/// `mood` färbt jeden Kasten, `pick` ist gewählt
pub fn show(ui: &mut Ui, g: &Graph, v: &mut View, pick: Option<usize>, mood: impl Fn(usize) -> Mood) -> Did {
    let area = ui.available_rect_before_wrap();
    let back = ui.interact(area, ui.scope_id().with("graph"), Sense::click_and_drag());
    back.named(egui::Role::Canvas, "Graph");
    let mut did = Did::default();
    if g.nodes.is_empty() {
        return did;
    }
    let all = g.bounds();
    if v.zoom <= 0.0 {
        let fit = (area.width() - 40.0) / all.width().max(1.0);
        let fit = fit.min((area.height() - 40.0) / all.height().max(1.0));
        let part = v.zoom == 0.0 && fit < 0.6;
        v.zoom = if part { 0.75 } else { fit.clamp(0.2, 1.0) };
        let left = (area.width() / v.zoom - all.width()).max(40.0) / 2.0;
        // Passt nicht alles hinein, zählt der Anfang
        let mid = if part { g.rect(0).center().y } else { all.center().y };
        v.pan = vec2(all.left() - left, mid - area.height() / v.zoom / 2.0);
    }
    if let Some(i) = v.seek.take().filter(|i| *i < g.nodes.len()) {
        v.pan = g.rect(i).center().to_vec2() - area.size() / v.zoom / 2.0;
    }
    let hit = |s: &Screen, m: Pos2| {
        let q = s.back(m);
        let i = (0..g.nodes.len()).rev().find(|i| g.rect(*i).contains(q))?;
        let row = ((q.y - g.rect(i).top() - HEAD) / ROW).floor();
        Some((i, (row >= 0.0).then_some(row as usize).filter(|r| *r < g.nodes[i].rows.len())))
    };
    let key = back.id.with("wire");
    let mut wire: Option<(usize, Option<usize>)> = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    if back.drag_started() {
        let s = Screen { area, pan: v.pan, zoom: v.zoom };
        wire = ui.input(|i| i.pointer.press_origin()).filter(|_| g.wires).and_then(|m| hit(&s, m));
    }
    if back.dragged() && wire.is_none() {
        v.pan -= back.drag_delta() / v.zoom;
    }
    if let Some(m) = ui.input(|i| i.pointer.hover_pos()).filter(|_| back.hovered()) {
        let (wheel, pinch) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
        let by = (wheel * 0.004).exp() * pinch;
        if by != 1.0 {
            let new = (v.zoom * by).clamp(0.2, 2.0);
            v.pan += (m - area.min) * (1.0 / v.zoom - 1.0 / new);
            v.zoom = new;
        }
    }
    let s = Screen { area, pan: v.pan, zoom: v.zoom };
    let over = back.hover_pos().and_then(|m| hit(&s, m));
    if back.drag_stopped() {
        did.link = wire.take().zip(over).filter(|(a, b)| a.0 != b.0).map(|(a, b)| [a, b]);
    }
    ui.data_mut(|d| d.insert_temp(key, wire));
    draw::all(ui, g, s, pick, over.map(|o| o.0), v.lit, mood);
    let told = ui.ctx().has_accesskit_node(back.id);
    for (i, n) in g.nodes.iter().enumerate().filter(|_| told) {
        let r = s.rect(g.rect(i)).intersect(area);
        let title = format!("{}{}", n.title, n.rows.iter().map(|r| format!(". {}", r.text)).collect::<String>());
        ui.interact(r, back.id.with(&n.key), Sense::hover())
            .named(egui::Role::GraphicsSymbol, &title)
            .on(pick == Some(i));
    }
    if let Some(((i, _), m)) = wire.filter(|w| w.0 < g.nodes.len()).zip(back.interact_pointer_pos()) {
        let r = s.rect(g.rect(i));
        let from = pos2(r.right(), r.top() + HEAD * s.zoom / 2.0);
        draw::curve(&ui.painter_at(area), s, (from, m), crate::theme::ACCENT, true);
    }
    if back.clicked() {
        did.click = over;
        did.away = over.is_none();
    }
    if back.double_clicked() {
        did.double = over.map(|o| o.0);
    }
    if let Some((i, Some(r))) = over
        && v.zoom < 0.7
        && let Some(row) = g.nodes[i].rows.get(r)
    {
        back.on_hover_text_at_pointer(&row.text);
    }
    did
}
/// Umrechnung zwischen Blatt und Fenster
#[derive(Clone, Copy)]
struct Screen {
    area: Rect,
    pan: Vec2,
    zoom: f32,
}
impl Screen {
    fn at(&self, p: Pos2) -> Pos2 {
        self.area.min + (p.to_vec2() - self.pan) * self.zoom
    }
    fn back(&self, p: Pos2) -> Pos2 {
        pos2(0.0, 0.0) + (p - self.area.min) / self.zoom + self.pan
    }
    fn rect(&self, r: Rect) -> Rect {
        Rect::from_min_max(self.at(r.min), self.at(r.max))
    }
}
