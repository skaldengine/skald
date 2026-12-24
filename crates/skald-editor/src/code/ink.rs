//! Farben im Text eines Skripts oder Shaders.
use super::slang;
use crate::theme;
use egui::{Color32, FontId, TextFormat, Ui, text::LayoutJob};
use std::sync::Arc;

const WORDS: [&str; 22] = [
    "and", "break", "continue", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local", "nil",
    "not", "or", "repeat", "return", "then", "true", "until", "while",
];

/// Gefärbt wird nur, wenn sich der Text geändert hat
#[derive(Default)]
pub struct Ink {
    /// Es ist ein Shader
    pub slang: bool,
    of: String,
    job: LayoutJob,
}
impl Ink {
    pub fn layout(&mut self, ui: &Ui, text: &str, width: f32) -> Arc<egui::Galley> {
        if self.of != text || self.job.sections.is_empty() {
            self.of = text.into();
            self.job = LayoutJob::default();
            let form = |c| TextFormat::simple(FontId::monospace(12.5), c);
            let mut put = |t: &str, c| self.job.append(t, 0.0, form(c));
            if self.slang { slang::pieces(text, &mut put) } else { pieces(text, &mut put) }
        }
        self.job.wrap.max_width = width;
        let job = self.job.clone();
        ui.fonts_mut(|f| f.layout_job(job))
    }
}
/// Den Text in gleichfarbige Stücke teilen, lückenlos
fn pieces(t: &str, put: &mut impl FnMut(&str, Color32)) {
    let b = t.as_bytes();
    let (mut from, mut i) = (0, 0);
    while i < b.len() {
        let c = b[i];
        let (end, ink) = match c {
            b'-' if b[i..].starts_with(b"--") => (long(t, i + 2).unwrap_or_else(|| line_end(t, i)), theme::FAINT),
            b'"' | b'\'' | b'`' => (string_end(b, i), theme::GOOD),
            b'[' if let Some(end) = long(t, i) => (end, theme::GOOD),
            b'0'..=b'9' => (run(b, i, |c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_'), theme::CODE),
            _ if c.is_ascii_alphabetic() || c == b'_' => {
                let end = run(b, i, |c| c.is_ascii_alphanumeric() || c == b'_');
                let ink = match &t[i..end] {
                    w if WORDS.contains(&w) => theme::ACCENT,
                    _ if t[end..].starts_with(['(', '{']) => theme::LINK,
                    _ => theme::TEXT,
                };
                (end, ink)
            }
            _ => {
                i += 1;
                continue;
            }
        };
        if ink != theme::TEXT {
            if from < i {
                put(&t[from..i], theme::TEXT);
            }
            put(&t[i..end], ink);
            from = end;
        }
        i = end;
    }
    if from < t.len() {
        put(&t[from..], theme::TEXT);
    }
}
fn run(b: &[u8], from: usize, fits: impl Fn(u8) -> bool) -> usize {
    b[from..].iter().position(|c| !fits(*c)).map_or(b.len(), |n| from + n)
}
fn line_end(t: &str, from: usize) -> usize {
    t[from..].find('\n').map_or(t.len(), |n| from + n)
}
/// Hinter dem schließenden Zeichen, sonst am Ende der Zeile. Ein `` ` `` darf über mehrere gehen
fn string_end(b: &[u8], from: usize) -> usize {
    let mut i = from + 1;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2,
            c if c == b[from] => return i + 1,
            b'\n' if b[from] != b'`' => return i,
            _ => i += 1,
        }
    }
    b.len()
}
/// `[[…]]` und `[==[…]==]`
fn long(t: &str, from: usize) -> Option<usize> {
    let rest = t.get(from..)?.strip_prefix('[')?;
    let n = rest.bytes().take_while(|c| *c == b'=').count();
    let body = rest[n..].strip_prefix('[')?;
    let end = format!("]{}]", "=".repeat(n));
    let start = from + n + 2;
    Some(body.find(&end).map_or(t.len(), |k| start + k + end.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn all(t: &str) -> Vec<(String, Color32)> {
        let mut out = vec![];
        pieces(t, &mut |t, c| out.push((t.to_string(), c)));
        out
    }
    /// Es darf kein Zeichen verloren gehen, sonst springt die Schreibmarke
    #[test]
    fn every_letter_stays() {
        for t in [
            "local a = \"hä\\\"?\" -- so\nif a then b:c(1.5e3) end\n",
            "x = [[ zwei\nZeilen ]] y = [==[ ]] ]==] --[[ und\nmehr ]] z",
            "\"offen\nüber = `a {b}\n c`",
            "'\\",
            "--[=[ offen ö",
            "",
        ] {
            assert_eq!(all(t).into_iter().map(|p| p.0).collect::<String>(), t);
        }
    }
    #[test]
    fn words_and_calls_have_their_colours() {
        let p = all("local t = f(2) -- end");
        let has = |t: &str, c: Color32| assert!(p.contains(&(t.to_string(), c)), "{t} {p:?}");
        has("local", theme::ACCENT);
        has("f", theme::LINK);
        has("2", theme::CODE);
        has("-- end", theme::FAINT);
    }
}
