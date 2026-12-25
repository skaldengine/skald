//! Der Text eines Skripts oder Shaders mit Zeilennummern, Suche und den Stellen, an denen etwas nicht stimmt.
use super::{errors::Errors, ink::Ink};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, icons, widgets},
};
use egui::{
    Align, Align2, FontId, Frame, Key, Label, Layout, Margin, Rect, RichText, ScrollArea, Sense, TextBuffer, TextEdit,
    Ui, pos2,
    text::{CCursor, CCursorRange},
    vec2,
};

/// Platz links für die Nummern
const GUTTER: i8 = 50;
const STEP: &str = "    ";

/// Eine Stelle, gezählt in Zeichen, die gleich zu sehen sein soll
struct Go {
    from: usize,
    to: usize,
    write: bool,
}
#[derive(Default)]
pub struct Sheet {
    ink: Ink,
    errors: Errors,
    find: String,
    /// Hinter dem letzten Fund, in Bytes
    found: usize,
    go: Option<Go>,
    /// Zuletzt gesucht oder angesprungen
    mark: Option<(usize, usize)>,
    /// Nur zum Lesen, z. B. aus einem Paket
    fixed: bool,
}
impl Sheet {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, file: &str) {
        let before = cx.ed.docs.p.text(file).unwrap_or_default();
        self.errors.look(ui, cx, file, &before);
        let line = cx.ed.code.line.take();
        self.all(ui, cx, file, &before, line);
    }
    /// Ein Shader. `wrong`: Zeile und Meldung, nach Zeilen sortiert. `fixed`: Er lässt sich hier nicht ändern
    pub fn shader(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        (file, text): (&str, &str),
        (wrong, line): (Vec<(u32, String)>, Option<u32>),
        fixed: bool,
    ) {
        (self.ink.slang, self.fixed, self.errors.all) = (true, fixed, wrong);
        self.all(ui, cx, file, text, line);
    }
    fn all(&mut self, ui: &mut Ui, cx: &mut Cx, file: &str, before: &str, line: Option<u32>) {
        if let Some(n) = line {
            self.line(before, n);
        }
        self.head(ui, cx, file, before);
        self.wrong(ui, before);
        let mut text = before.to_string();
        self.area(ui, file, &mut text);
        if text != before && !self.fixed {
            self.mark = None;
            cx.ed.step(ui.ctx(), &format!("Edit {file}"), |p| p.set_text(file, &text));
            // Solange der Cursor im Text steht, ist der Schritt offen und meldet sich noch nicht als Änderung
            if self.ink.slang {
                cx.ed.shaders.proof.touch();
            }
        }
    }
    fn line(&mut self, text: &str, n: u32) {
        let (from, to) = span(text, n);
        self.go = Some(Go { from, to: from, write: true });
        self.mark = Some((from, to));
    }
    fn head(&mut self, ui: &mut Ui, cx: &mut Cx, file: &str, text: &str) {
        let dirty = cx.ed.docs.p.unsaved_files().iter().any(|f| f == file);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let room = (ui.available_width() - 290.0).max(60.0);
            let name = if dirty { format!("{file}  ●") } else { file.to_string() };
            let t = widgets::cut(ui, &name, 13.0, theme::BRIGHT, room);
            let (r, resp) = ui.allocate_exact_size(vec2(t.size().x + 6.0, 26.0), Sense::hover());
            resp.says(file);
            ui.painter().galley(r.left_center() + vec2(2.0, -t.size().y / 2.0), t, theme::BRIGHT);
            if dirty {
                let more = if self.ink.slang { "The picture shows it already" } else { "The game reads scripts then" };
                resp.on_hover_text(format!("Not saved yet. {more}"));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::mini(ui, icons::ARROW_SQUARE_OUT, "Open it in your text editor").clicked() {
                    cx.ed.open_file(file);
                }
                if widgets::mini(ui, icons::FLOPPY_DISK, "Save, a running game takes it over at once").clicked() {
                    cx.ed.run("file.save");
                }
                let next = widgets::mini(ui, icons::CARET_DOWN, "Next place").clicked();
                ui.allocate_ui(vec2(190.0, 26.0), |ui| {
                    let r = widgets::field(ui, &mut self.find, "Find in this text");
                    if r.changed() {
                        self.found = 0;
                    }
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if enter {
                        r.request_focus();
                    }
                    if enter || next || r.changed() {
                        self.next(text);
                    }
                });
            });
        });
        ui.add_space(3.0);
    }
    fn next(&mut self, text: &str) {
        self.mark = None;
        let Some((a, b)) = seek(text, &self.find, self.found) else { return };
        self.found = b;
        let chars = |to: usize| text[..to].chars().count();
        let (from, to) = (chars(a), chars(b));
        self.go = Some(Go { from, to, write: false });
        self.mark = Some((from, to));
    }
    /// Die ersten Fehler als Zeilen, ein Klick führt hin
    fn wrong(&mut self, ui: &mut Ui, text: &str) {
        let mut go = None;
        for (n, t) in self.errors.all.iter().take(3) {
            let t = RichText::new(format!("{}  line {n}: {t}", icons::WARNING)).size(12.0).color(theme::BAD);
            if ui.add(Label::new(t).truncate().sense(Sense::click())).clicked() {
                go = Some(*n);
            }
        }
        if let Some(n) = go {
            self.line(text, n);
        }
    }
    fn area(&mut self, ui: &mut Ui, file: &str, text: &mut String) {
        let id = ui.scope_id().with(("script", file));
        let go = self.go.take();
        if let Some(g) = go.as_ref().filter(|g| g.write) {
            put_cursor(ui, id, g.from);
            ui.memory_mut(|m| m.request_focus(id));
        }
        let high = ui.available_height();
        let before = text.clone();
        ScrollArea::vertical().auto_shrink(false).id_salt(("code", file)).show(ui, |ui| {
            let ink = &mut self.ink;
            let mut paint = |ui: &Ui, t: &dyn TextBuffer, w: f32| ink.layout(ui, t.as_str(), w);
            let edit = TextEdit::multiline(text).id(id).code_editor().desired_width(f32::INFINITY);
            let edit = edit.desired_rows((high / 18.0) as usize).layouter(&mut paint);
            let frame = Frame::NONE.inner_margin(Margin { left: GUTTER, right: 6, top: 4, bottom: 4 });
            let out = edit.frame(frame).show(ui);
            let at = |c: usize| out.galley.pos_from_cursor(CCursor::new(c)).translate(out.galley_pos.to_vec2());
            if let Some((a, b)) = self.mark.filter(|_| !out.response.changed()) {
                let (a, b) = (at(a), at(b));
                let end = if b.top() > a.top() { out.response.rect.right() } else { b.left() };
                let r = Rect::from_min_max(a.min, pos2(end.max(a.left() + 3.0), a.bottom()));
                ui.painter().rect_filled(r, 2.0, theme::ACCENT.gamma_multiply(0.22));
            }
            if let Some(g) = &go {
                ui.scroll_to_rect(at(g.from).union(at(g.to)), Some(Align::Center));
            }
            // Nummern, und rot, wo etwas nicht stimmt
            let (left, seen) = (out.response.rect.left(), ui.clip_rect());
            let (mut n, mut begins) = (1, true);
            for row in &out.galley.rows {
                let r = row.rect().translate(out.galley_pos.to_vec2());
                if begins && r.bottom() >= seen.top() && r.top() <= seen.bottom() {
                    let bad = self.errors.all.iter().find(|e| e.0 == n);
                    let place = pos2(left + f32::from(GUTTER) - 14.0, r.center().y);
                    let color = if bad.is_some() { theme::BAD } else { theme::FAINT };
                    let font = FontId::monospace(11.0);
                    ui.painter().text(place, Align2::RIGHT_CENTER, n.to_string(), font, color);
                    if let Some((_, t)) = bad {
                        let whole =
                            Rect::from_min_max(pos2(left, r.top()), pos2(out.response.rect.right(), r.bottom()));
                        ui.painter().rect_filled(whole, 0.0, theme::BAD.gamma_multiply(0.12));
                        let edge = whole.with_max_x(left + f32::from(GUTTER));
                        ui.interact(edge, id.with(n), Sense::hover()).on_hover_text(t);
                    }
                }
                begins = row.ends_with_newline;
                n += u32::from(begins);
            }
            if let Some(c) = out.cursor_range.filter(|_| out.response.changed())
                && let Some((new, to)) = help(&before, text, c.primary.index.0, self.ink.slang)
            {
                *text = new;
                put_cursor(ui, id, to);
            }
        });
    }
}
fn put_cursor(ui: &Ui, id: egui::Id, to: usize) {
    let mut s = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    s.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(to))));
    s.store(ui.ctx(), id);
}
/// Anfang und Ende einer Zeile in Zeichen, ab 1 gezählt. Hinter dem Ende gilt die letzte
fn span(text: &str, n: u32) -> (usize, usize) {
    let mut from = 0;
    let mut last = (0, 0);
    for l in text.split_inclusive('\n').take(n.max(1) as usize) {
        last = (from, from + l.trim_end_matches('\n').chars().count());
        from += l.chars().count();
    }
    last
}
/// Nächste Stelle ab `from`, danach wieder von vorn. Groß und klein ist gleich
fn seek(text: &str, what: &str, from: usize) -> Option<(usize, usize)> {
    if what.is_empty() {
        return None;
    }
    let (hay, want) = (text.to_ascii_lowercase(), what.to_ascii_lowercase());
    let later = hay.get(from..).and_then(|h| h.find(&want)).map(|i| i + from);
    let a = later.or_else(|| hay.find(&want))?;
    Some((a, a + want.len()))
}
/// Nach der Eingabetaste rückt die neue Zeile ein wie die davor, in einem Block eine Stufe weiter. Tab sind vier
/// Leerzeichen, außer der Text benutzt schon Tabulatoren. `at`: Zeichen hinter dem eben getippten
fn help(before: &str, text: &str, at: usize, slang: bool) -> Option<(String, usize)> {
    if text.chars().count() != before.chars().count() + 1 {
        return None;
    }
    let end = text.char_indices().nth(at).map_or(text.len(), |c| c.0);
    let (head, tail) = text.split_at(end);
    if let Some(h) = head.strip_suffix('\t').filter(|_| !before.contains('\t')) {
        return Some((format!("{h}{STEP}{tail}"), at - 1 + STEP.len()));
    }
    // Eine Klammer, die schließt, rückt wieder aus
    if slang && let Some(h) = head.strip_suffix('}').and_then(|h| h.strip_suffix(STEP)) {
        let alone = h.rsplit('\n').next().is_some_and(|l| l.trim().is_empty());
        return alone.then(|| (format!("{h}}}{tail}"), at - STEP.len()));
    }
    let line = head.strip_suffix('\n')?.rsplit('\n').next()?;
    let lead = &line[..line.len() - line.trim_start().len()];
    let code = line.split(if slang { "//" } else { "--" }).next().unwrap_or_default().trim();
    let word = code.rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or_default();
    let block = matches!(word, "then" | "do" | "else" | "repeat")
        || code.ends_with(['{', '('])
        || code.contains("function") && code.ends_with(')');
    let more = if !block {
        ""
    } else if lead.contains('\t') {
        "\t"
    } else {
        STEP
    };
    if lead.is_empty() && more.is_empty() {
        return None;
    }
    let to = at + lead.chars().count() + more.len();
    Some((format!("{head}{lead}{more}{tail}"), to))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines_are_found() {
        let t = "ab\nüö\n\nx";
        assert_eq!(span(t, 2), (3, 5));
        assert_eq!(span(t, 3), (6, 6));
        assert_eq!(span(t, 4), (7, 8));
        assert_eq!(span(t, 99), (7, 8));
        assert_eq!(span("", 1), (0, 0));
    }
    #[test]
    fn a_search_begins_again_at_the_top() {
        let t = "Boss = boss";
        assert_eq!(seek(t, "boss", 0), Some((0, 4)));
        assert_eq!(seek(t, "boss", 4), Some((7, 11)));
        assert_eq!(seek(t, "boss", 11), Some((0, 4)));
        assert_eq!(seek(t, "x", 0), None);
    }
    #[test]
    fn new_lines_go_on_where_the_last_began() {
        let any = |a: &str, c: char, b: &str, slang| {
            help(&format!("{a}{b}"), &format!("{a}{c}{b}"), a.chars().count() + 1, slang)
        };
        let typed = |a: &str, c: char, b: &str| any(a, c, b, false);
        assert_eq!(typed("if a then", '\n', "\nend"), Some(("if a then\n    \nend".into(), 14)));
        assert_eq!(typed("  local ä = 1", '\n', ""), Some(("  local ä = 1\n  ".into(), 16)));
        assert_eq!(typed("a = 1", '\n', ""), None);
        assert_eq!(typed("local undo", '\n', ""), None);
        assert_eq!(typed("on(function(a)", '\n', ""), Some(("on(function(a)\n    ".into(), 19)));
        assert_eq!(typed("x", '\t', "y"), Some(("x    y".into(), 5)));
        assert_eq!(typed("\tx", '\t', ""), None);
        assert_eq!(typed("\tx", 'y', ""), None);
        // Eingefügt statt getippt
        assert_eq!(help("a", "a\n\n", 3, false), None);
        let slang = |a: &str, c: char| any(a, c, "", true);
        assert_eq!(slang("  for (;;i--) { // so", '\n'), Some(("  for (;;i--) { // so\n      ".into(), 28)));
        assert_eq!(slang("{\n    ", '}'), Some(("{\n}".into(), 3)));
        assert_eq!(slang("a    ", '}'), None);
    }
}
