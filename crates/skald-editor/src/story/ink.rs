//! Farben im Text eines Gesprächs: wer spricht, Antworten, Bedingungen, Sprünge.
use crate::theme;
use egui::{Color32, FontId, TextBuffer, TextFormat, Ui, text::LayoutJob};
use std::sync::Arc;

pub fn layout(ui: &Ui, text: &dyn TextBuffer, width: f32) -> Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    for l in text.as_str().split_inclusive('\n') {
        line(l, &mut |t, c| job.append(t, 0.0, TextFormat::simple(FontId::monospace(12.5), c)));
    }
    ui.fonts_mut(|f| f.layout_job(job))
}
fn line(l: &str, put: &mut impl FnMut(&str, Color32)) {
    let t = l.trim_start();
    if t.starts_with("//") {
        return put(l, theme::FAINT);
    }
    if t.starts_with("==") {
        return put(l, theme::ACCENT);
    }
    if t.starts_with(['~', '@']) || t.starts_with("if ") || t.starts_with("elif ") || t.starts_with("else:") {
        let (a, b) = l.split_at(l.find("->").unwrap_or(l.len()));
        put(a, theme::CODE);
        return put(b, theme::LINK);
    }
    if t.starts_with("->") || t.starts_with("<-") {
        return put(l, theme::LINK);
    }
    if t.starts_with("* ") || t.starts_with("+ ") {
        let k = l.find(" | ").or(l.find("->")).or(l.find(" #")).unwrap_or(l.len());
        put(&l[..k], theme::ACCENT);
        return put(&l[k..], theme::TEXT);
    }
    // `Mara (müde): Text #kennzeichen`
    let head = l.find(": ").filter(|k| *k < 48 && !l[..*k].contains(['.', '!', '?'])).map_or(0, |k| k + 1);
    let end = l.rfind(" #").filter(|k| *k >= head).unwrap_or(l.len());
    put(&l[..head], theme::GOOD);
    put(&l[head..end], theme::TEXT);
    put(&l[end..], theme::FAINT);
}

#[cfg(test)]
mod tests {
    /// Es darf kein Zeichen verloren gehen, sonst springt die Schreibmarke
    #[test]
    fn every_letter_stays() {
        let t = "// a\n== b\nMara (x): Hä? #cam:close\n* {k} Ja | Nein -> z\nif a: -> b\n: only\n\n    -> c ->";
        let mut out = String::new();
        t.split_inclusive('\n').for_each(|l| super::line(l, &mut |t, _| out += t));
        assert_eq!(out, t);
    }
}
