use std::ops::Range;

pub type Span = Range<usize>;

#[derive(Clone, PartialEq, Debug)]
pub struct Key {
    pub name: String,
    pub at: Span,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub keys: Vec<Key>,
    pub value: Span,
    pub lines: Span,
}
impl Entry {
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.keys.iter().map(|k| k.name.as_str())
    }
    pub fn key_span(&self) -> Span {
        self.keys[0].at.start..self.keys[self.keys.len() - 1].at.end
    }
    pub fn note<'t>(&self, text: &'t str) -> Option<&'t str> {
        let rest = text[self.value.end..self.lines.end].trim();
        rest.starts_with('#').then_some(rest)
    }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Table {
    pub head: Vec<Key>,
    pub list: bool,
    pub line: Span,
    pub entries: Vec<Entry>,
}
impl Table {
    pub fn end(&self) -> usize {
        self.entries.last().map_or(self.line.end, |e| e.lines.end)
    }
    pub fn below(&self) -> impl Iterator<Item = &str> {
        self.head.iter().skip(1).map(|k| k.name.as_str())
    }
    pub fn way(&self, entry: &Entry) -> Vec<String> {
        self.below().chain(entry.names()).map(String::from).collect()
    }
}

pub fn scan(text: &str) -> Vec<Table> {
    let mut all = vec![Table { head: vec![], list: false, line: 0..0, entries: vec![] }];
    let mut at = 0;
    while at < text.len() {
        let start = at;
        at = blanks(text, at);
        match text.as_bytes().get(at) {
            None => break,
            Some(b'\n' | b'\r' | b'#') => at = line_end(text, at),
            Some(b'[') => {
                let list = text[at..].starts_with("[[");
                let (head, end) = keys(text, at + 1 + usize::from(list));
                at = line_end(text, end);
                all.push(Table { head, list, line: start..at, entries: vec![] });
            }
            Some(_) => {
                let (keys, end) = keys(text, at);
                let from = blanks(text, step(text, end));
                let value = from..value_end(text, from);
                at = line_end(text, value.end).max(step(text, at));
                if let Some(table) = all.last_mut() {
                    table.entries.push(Entry { keys, value, lines: start..at });
                }
            }
        }
    }
    all
}
pub fn items(text: &str, table: &Span) -> Vec<Entry> {
    let (mut at, mut all) = (gap(text, table.start + 1), vec![]);
    while at + 1 < table.end {
        let start = at;
        let (keys, end) = keys(text, at);
        let from = gap(text, step(text, end));
        let value = from..value_end(text, from);
        at = gap(text, value.end).max(step(text, at));
        all.push(Entry { keys, lines: start..value.end, value });
    }
    all
}
pub fn elements(text: &str, list: &Span) -> Vec<Span> {
    let (mut at, mut all) = (gap(text, list.start + 1), vec![]);
    while at + 1 < list.end {
        let end = value_end(text, at);
        all.push(at..end);
        at = gap(text, end).max(step(text, at));
    }
    all
}
pub fn notes(text: &str) -> Vec<Span> {
    let (b, mut at, mut all) = (text.as_bytes(), 0, vec![]);
    while at < b.len() {
        match b[at] {
            b'"' | b'\'' => at = string_end(text, at),
            b'#' => {
                let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
                all.push(at..end);
                at = end;
            }
            _ => at += 1,
        }
    }
    all
}
pub fn above(text: &str, line: usize) -> usize {
    above_with(text, line, "#")
}
pub fn above_with(text: &str, line: usize, mark: &str) -> usize {
    let mut at = line;
    while at > 0 {
        let start = text[..at - 1].rfind('\n').map_or(0, |n| n + 1);
        if !text[start..at].trim_start().starts_with(mark) {
            break;
        }
        at = start;
    }
    at
}

fn keys(text: &str, mut at: usize) -> (Vec<Key>, usize) {
    let (b, mut all) = (text.as_bytes(), vec![]);
    loop {
        at = blanks(text, at);
        let start = at;
        let name = if matches!(b.get(at), Some(b'"' | b'\'')) {
            at = string_end(text, at);
            super::plain(&text[start..at]).unwrap_or_default()
        } else {
            let bare = |c: &u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-');
            at += b[at..].iter().take_while(|c| bare(c)).count();
            text[start..at].to_string()
        };
        let next = blanks(text, at);
        all.push(Key { name, at: start..at });
        if at == start || b.get(next) != Some(&b'.') {
            return (all, next);
        }
        at = next + 1;
    }
}
fn step(text: &str, at: usize) -> usize {
    at + text[at..].chars().next().map_or(1, char::len_utf8)
}
fn blanks(text: &str, at: usize) -> usize {
    let at = at.min(text.len());
    at + text.as_bytes()[at..].iter().take_while(|c| matches!(c, b' ' | b'\t')).count()
}
fn gap(text: &str, mut at: usize) -> usize {
    let b = text.as_bytes();
    while at < b.len() {
        match b[at] {
            b' ' | b'\t' | b'\r' | b'\n' | b',' => at += 1,
            b'#' => at = line_end(text, at),
            _ => break,
        }
    }
    at
}
fn line_end(text: &str, at: usize) -> usize {
    text[at..].find('\n').map_or(text.len(), |n| at + n + 1)
}
fn value_end(text: &str, at: usize) -> usize {
    let b = text.as_bytes();
    match b.get(at) {
        None => at,
        Some(b'"' | b'\'') => string_end(text, at),
        Some(b'[' | b'{') => {
            let (mut i, mut depth) = (at, 0);
            while i < b.len() {
                match b[i] {
                    b'[' | b'{' => depth += 1,
                    b']' | b'}' => depth -= 1,
                    b'"' | b'\'' => {
                        i = string_end(text, i);
                        continue;
                    }
                    b'#' => {
                        i = line_end(text, i);
                        continue;
                    }
                    _ => {}
                }
                i += 1;
                if depth == 0 {
                    break;
                }
            }
            i
        }
        Some(_) => {
            let stop = |c: char| matches!(c, ',' | ']' | '}' | '#' | '\n');
            let end = text[at..].find(stop).map_or(text.len(), |n| at + n);
            at + text[at..end].trim_end().len()
        }
    }
}
fn string_end(text: &str, at: usize) -> usize {
    let b = text.as_bytes();
    let quote = b[at];
    let long = b[at..].starts_with(&[quote; 3]);
    let mut i = at + if long { 3 } else { 1 };
    while i < b.len() {
        if quote == b'"' && b[i] == b'\\' {
            i += 2;
        } else if long && b[i..].starts_with(&[quote; 3]) {
            return i + 3 + b[i + 3..].iter().take(2).take_while(|c| **c == quote).count();
        } else if !long && (b[i] == quote || b[i] == b'\n') {
            return i + 1;
        } else {
            i += 1;
        }
    }
    b.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# top\nheight = \"a # b\" # why\n\n# lamp\n[[light]]\npos = [1, # x\n 2, 3]\n\"a b\".c = '''\n[no]\n''' \
                        \n[light.curve]\nat = { x = 1, \"y z\" = [2, 3] }\n";

    #[test]
    fn everything_knows_its_place() {
        let all = scan(TEXT);
        assert_eq!(all.len(), 3);
        let first = &all[0].entries[0];
        assert_eq!((&TEXT[first.value.clone()], first.note(TEXT)), ("\"a # b\"", Some("# why")));
        let [pos, odd] = &all[1].entries[..] else { panic!() };
        assert_eq!(&TEXT[pos.value.clone()], "[1, # x\n 2, 3]");
        assert_eq!((odd.names().collect::<Vec<_>>(), &TEXT[odd.value.clone()]), (vec!["a b", "c"], "'''\n[no]\n'''"));
        assert_eq!(all[2].way(&all[2].entries[0]), ["curve", "at"]);
        let inside = items(TEXT, &all[2].entries[0].value);
        assert_eq!(inside.iter().map(|i| &TEXT[i.lines.clone()]).collect::<Vec<_>>(), ["x = 1", "\"y z\" = [2, 3]"]);
        assert_eq!(elements(TEXT, &pos.value).len(), 3);
        assert_eq!(&TEXT[above(TEXT, all[1].line.start)..all[1].line.start], "# lamp\n");
        assert_eq!(notes(TEXT).len(), 4);
    }
    #[test]
    fn empty_and_unfinished_texts_end() {
        for text in ["", "a", "a =", "[", "[[x", "a = [1", "a = {", "a = \"b", "=", "é = 1"] {
            scan(text);
            notes(text);
        }
    }
}
