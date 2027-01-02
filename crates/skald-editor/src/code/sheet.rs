use super::{
    errors::Errors,
    ink::Ink,
    typing::{help, put_cursor},
    words::Words,
};
use crate::{
    debug::Gutter,
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{
    Align, Align2, FontId, Frame, Key, Label, Layout, Margin, Rect, RichText, Role, ScrollArea, Sense, TextBuffer,
    TextEdit, Ui, pos2, text::CCursor, vec2,
};

const GUTTER: i8 = 50;

struct Go {
    from: usize,
    to: usize,
    write: bool,
}
#[derive(Default)]
pub struct Sheet {
    ink: Ink,
    errors: Errors,
    words: Words,
    find: String,
    found: usize,
    go: Option<Go>,
    mark: Option<(usize, usize)>,
    fixed: bool,
}
impl Sheet {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, file: &str) {
        let before = cx.ed.docs.p.text(file).unwrap_or_default();
        self.errors.look(ui, cx, file, &before);
        self.words.look(ui, cx, file, &before);
        let line = cx.ed.code.line.take();
        self.all(ui, cx, file, &before, line);
    }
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
        let mut gutter = Gutter::of(cx, file, before);
        if let Some(n) = gutter.go.take() {
            let (from, to) = span(before, n);
            self.go = Some(Go { from, to, write: false });
        }
        self.head(ui, cx, file, before);
        self.wrong(ui, before);
        let mut text = before.to_string();
        self.area(ui, file, &mut text, &mut gutter);
        gutter.done(cx, file, before);
        if text != before && !self.fixed {
            self.mark = None;
            cx.ed.step(ui.ctx(), &format!("Edit {file}"), |p| p.set_text(file, &text));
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
            let t = widgets::cut(ui, &name, 13.0, theme::bright(), room);
            let (r, resp) = ui.allocate_exact_size(vec2(t.size().x + 6.0, 26.0), Sense::hover());
            resp.says(file);
            ui.painter().galley(r.left_center() + vec2(2.0, -t.size().y / 2.0), t, theme::bright());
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
    fn wrong(&mut self, ui: &mut Ui, text: &str) {
        let mut go = None;
        for (n, t) in self.errors.all.iter().take(3) {
            let t = RichText::new(format!("{}  line {n}: {t}", icons::WARNING)).size(12.0).color(theme::bad());
            if ui.add(Label::new(t).truncate().sense(Sense::click())).clicked() {
                go = Some(*n);
            }
        }
        if let Some(n) = go {
            self.line(text, n);
        }
    }
    fn area(&mut self, ui: &mut Ui, file: &str, text: &mut String, gutter: &mut Gutter) {
        let id = ui.scope_id().with(("script", file));
        let go = self.go.take();
        if let Some(g) = go.as_ref().filter(|g| g.write) {
            put_cursor(ui, id, g.from);
            ui.memory_mut(|m| m.request_focus(id));
        }
        if !self.ink.slang {
            self.words.keys(ui, id, text);
        }
        let high = ui.available_height();
        let before = text.clone();
        ScrollArea::vertical().auto_shrink(false).id_salt(("code", file)).show(ui, |ui| {
            let ink = &mut self.ink;
            let mut paint = |ui: &Ui, t: &dyn TextBuffer, w: f32| ink.layout(ui, t.as_str(), w);
            let edit = TextEdit::multiline(text).id(id).code_editor().desired_width(f32::INFINITY);
            let edit = edit.desired_rows((high / 18.0) as usize).layouter(&mut paint);
            let edit = edit.event_filter(self.words.filter());
            let frame = Frame::NONE.inner_margin(Margin { left: GUTTER, right: 6, top: 4, bottom: 4 });
            let out = edit.frame(frame).show(ui);
            out.response.named(Role::MultilineTextInput, file);
            let at = |c: usize| out.galley.pos_from_cursor(CCursor::new(c)).translate(out.galley_pos.to_vec2());
            if let Some((a, b)) = self.mark.filter(|_| !out.response.changed()) {
                let (a, b) = (at(a), at(b));
                let end = if b.top() > a.top() { out.response.rect.right() } else { b.left() };
                let r = Rect::from_min_max(a.min, pos2(end.max(a.left() + 3.0), a.bottom()));
                ui.painter().rect_filled(r, 2.0, theme::accent().gamma_multiply(0.22));
            }
            if let Some(g) = &go {
                ui.scroll_to_rect(at(g.from).union(at(g.to)), Some(Align::Center));
            }
            gutter.cursor = out.cursor_range.map(|c| c.primary.index.0);
            let seen = ui.clip_rect();
            let (mut n, mut begins) = (1, true);
            for row in &out.galley.rows {
                let r = row.rect().translate(out.galley_pos.to_vec2());
                if begins && r.bottom() >= seen.top() && r.top() <= seen.bottom() {
                    let (left, right) = (out.response.rect.left(), out.response.rect.right());
                    let whole = Rect::from_min_max(pos2(left, r.top()), pos2(right, r.bottom()));
                    gutter.row(ui, id, whole, f32::from(GUTTER), n);
                    let bad = self.errors.all.iter().find(|e| e.0 == n);
                    let place = pos2(left + f32::from(GUTTER) - 14.0, r.center().y);
                    let color = if bad.is_some() { theme::bad() } else { theme::faint() };
                    let font = FontId::monospace(11.0);
                    ui.painter().text(place, Align2::RIGHT_CENTER, n.to_string(), font, color);
                    if let Some((_, t)) = bad {
                        ui.painter().rect_filled(whole, 0.0, theme::bad().gamma_multiply(0.12));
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
            if !self.ink.slang {
                let place = out.cursor_range.map(|c| (c.primary.index.0, at(c.primary.index.0)));
                self.words.follow(ui, id, text, place, out.response.changed());
            }
        });
    }
}
fn span(text: &str, n: u32) -> (usize, usize) {
    let mut from = 0;
    let mut last = (0, 0);
    for l in text.split_inclusive('\n').take(n.max(1) as usize) {
        last = (from, from + l.trim_end_matches('\n').chars().count());
        from += l.chars().count();
    }
    last
}
fn seek(text: &str, what: &str, from: usize) -> Option<(usize, usize)> {
    if what.is_empty() {
        return None;
    }
    let (hay, want) = (text.to_ascii_lowercase(), what.to_ascii_lowercase());
    let later = hay.get(from..).and_then(|h| h.find(&want)).map(|i| i + from);
    let a = later.or_else(|| hay.find(&want))?;
    Some((a, a + want.len()))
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
}
