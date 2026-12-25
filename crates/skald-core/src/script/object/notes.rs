pub(super) struct Notes<'a> {
    text: &'a str,
    from: usize,
}
impl<'a> Notes<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        Self { text, from: text.find("component(").unwrap_or(0) }
    }
    pub(super) fn place(&self, key: &str) -> usize {
        let is_key = |at: usize| {
            let (before, after) = (&self.text[..at], self.text[at + key.len()..].trim_start());
            let inside = before.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.');
            !inside && after.starts_with('=') && !after.starts_with("==")
        };
        let mut all = self.text[self.from..].match_indices(key).map(|(at, _)| self.from + at);
        all.find(|at| is_key(*at)).unwrap_or(usize::MAX)
    }
    pub(super) fn of(&self, key: &str) -> String {
        let at = self.place(key);
        let Some(before) = self.text.get(..at) else { return String::new() };
        let start = before.rfind('\n').map_or(0, |n| n + 1);
        let line = self.text[start..].lines().next().unwrap_or_default();
        let alone = self.text[start..at].trim().is_empty();
        comment(line).filter(|_| alone).unwrap_or_default().to_string()
    }
    pub(super) fn above(&self) -> String {
        let before = &self.text[..self.from];
        let whole = before.rfind('\n').map_or("", |n| &before[..n]);
        let lines = whole.lines().rev().map(str::trim);
        let mut said: Vec<&str> =
            lines.map_while(|l| l.strip_prefix("--").filter(|l| !l.starts_with('!'))).map(str::trim).collect();
        said.reverse();
        said.join(" ")
    }
}
fn comment(line: &str) -> Option<&str> {
    let mut quote = None;
    let mut last = ' ';
    for (i, c) in line.char_indices() {
        match quote {
            Some(q) if c == q && last != '\\' => quote = None,
            Some(_) => {}
            None if matches!(c, '"' | '\'' | '`') => quote = Some(c),
            None if c == '-' && last == '-' => return Some(line[i + 1..].trim()),
            None => {}
        }
        last = c;
    }
    None
}
