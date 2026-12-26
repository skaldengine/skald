use super::{Entry, Span, Table, scan};
use anyhow::{Result, ensure};

#[derive(Default, Debug)]
pub struct Edits(Vec<(Span, String)>);
impl Edits {
    pub fn put(&mut self, at: Span, text: impl Into<String>) {
        self.0.push((at, text.into()));
    }
    pub fn cut(&mut self, at: Span) {
        self.put(at, "");
    }
    pub fn add(&mut self, at: usize, text: impl Into<String>) {
        self.put(at..at, text);
    }
    pub fn add_lines(&mut self, text: &str, at: usize, lines: &str) {
        if at > 0 && !text[..at].ends_with('\n') {
            self.add(at, format!("\n{}", lines.trim_end_matches('\n')));
        } else {
            self.add(at, lines);
        }
    }
    pub fn drop_entry(&mut self, text: &str, entry: &Entry) {
        match entry.note(text) {
            Some(note) => self.put(entry.lines.clone(), format!("{note}\n")),
            None => self.cut(entry.lines.clone()),
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Page {
    pub text: String,
    notes: Vec<(usize, String)>,
}
impl Page {
    pub fn new(text: &str) -> Self {
        Self { text: text.into(), notes: vec![] }
    }
    pub fn tables(&self) -> Vec<Table> {
        scan(&self.text)
    }
    pub fn note(&mut self, at: usize, why: impl Into<String>) {
        let note = (at, why.into());
        if !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }
    pub fn line(&self, at: usize) -> u32 {
        1 + self.text[..at.min(self.text.len())].matches('\n').count() as u32
    }
    pub fn spots(&self) -> impl Iterator<Item = (usize, &str)> {
        self.notes.iter().map(|(at, why)| (*at, why.as_str()))
    }
    pub fn told(&self) -> impl Iterator<Item = (u32, &str)> {
        self.notes.iter().map(|(at, why)| (self.line(*at), why.as_str()))
    }
    pub fn apply(&mut self, edits: Edits) -> Result<()> {
        let mut all = edits.0;
        all.sort_by_key(|(at, _)| (at.start, at.end));
        let (mut out, mut from) = (String::with_capacity(self.text.len() + 64), 0);
        let mut moved: Vec<(usize, usize, usize)> = vec![];
        for (at, new) in all {
            ensure!(
                at.start >= from,
                "two changes of the upgrade meet in line {}, please report this",
                self.line(from)
            );
            out.push_str(&self.text[from..at.start]);
            moved.push((at.start, at.end, out.len()));
            out.push_str(&new);
            from = at.end;
            moved.push((at.end, at.end, out.len()));
        }
        out.push_str(&self.text[from..]);
        for (at, _) in &mut self.notes {
            let last = moved.iter().rev().find(|(start, _, _)| start <= at);
            if let Some((_, end, new)) = last {
                *at = new + at.saturating_sub(*end);
            }
        }
        self.text = out;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_move_with_the_text() {
        let mut page = Page::new("a\nb\nc\nd\n");
        page.note(4, "c");
        let mut edits = Edits::default();
        edits.cut(0..2);
        edits.add(2, "x\ny\nz\n");
        edits.put(6..7, "e");
        page.apply(edits).unwrap();
        assert_eq!(page.text, "x\ny\nz\nb\nc\ne\n");
        assert_eq!(page.told().collect::<Vec<_>>(), [(5, "c")]);
        let mut twice = Edits::default();
        twice.cut(0..3);
        twice.cut(2..4);
        assert!(page.apply(twice).is_err());
    }
}
