//! Tabelle für Tabellenprogramme und Übersetzungsbüros: key, note, source, translation, state.
use super::file::Entry;
use anyhow::{Context, Result, ensure};

const HEAD: [&str; 5] = ["key", "note", "source", "translation", "state"];
fn cell(t: &str) -> String {
    if t.contains([',', '"', '\n', '\r', ';']) { format!("\"{}\"", t.replace('"', "\"\"")) } else { t.into() }
}
/// Mit BOM, sonst liest Excel die Umlaute falsch
pub fn write(all: &[Entry]) -> String {
    let mut out = format!("\u{feff}{}\n", HEAD.join(","));
    for e in all.iter().filter(|e| e.used) {
        let state = if e.text.is_empty() {
            "missing"
        } else if e.is_old() {
            "changed"
        } else {
            ""
        };
        let row = [&e.key[..], &e.note, &e.now, &e.text, state].map(cell);
        out += &row.join(",");
        out.push('\n');
    }
    out
}
/// Schlüssel und Übersetzung. Komma, Semikolon und Tabulator trennen
pub fn read(t: &str) -> Result<Vec<(String, String)>> {
    let t = t.trim_start_matches('\u{feff}');
    let first = t.lines().next().unwrap_or("");
    let comma = [',', ';', '\t'].into_iter().max_by_key(|c| first.matches(*c).count()).unwrap_or(',');
    let rows = rows(t, comma);
    let head = rows.first().context("the file is empty")?;
    let col = |n: &str| head.iter().position(|h| h == n).with_context(|| format!("the column '{n}' is missing"));
    let (k, v) = (col("key")?, col("translation")?);
    let mut out = vec![];
    for (i, r) in rows.iter().enumerate().skip(1).filter(|r| r.1.iter().any(|c| !c.is_empty())) {
        ensure!(r.len() > k.max(v), "row {} has only {} columns", i + 1, r.len());
        out.push((r[k].clone(), r[v].clone()));
    }
    Ok(out)
}
fn rows(t: &str, comma: char) -> Vec<Vec<String>> {
    let (mut out, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if quoted && it.peek() == Some(&'"') => {
                it.next();
                cell.push('"');
            }
            '"' if quoted || cell.is_empty() => quoted = !quoted,
            c if quoted => cell.push(c),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut cell));
                out.push(std::mem::take(&mut row));
            }
            c if c == comma => row.push(std::mem::take(&mut cell)),
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        out.push(row);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        let e = |k: &str, t: &str| Entry {
            key: k.into(),
            text: t.into(),
            now: "x".into(),
            used: true,
            ..Default::default()
        };
        let all = [e("a", "Er sagte: \"Ja, gut\"\nund ging"), e("b", "")];
        let back = read(&write(&all)).unwrap();
        assert_eq!(back, [("a".into(), all[0].text.clone()), ("b".into(), String::new())]);
        assert_eq!(read("key;translation\na;1,5\n").unwrap(), [("a".to_string(), "1,5".to_string())]);
        assert!(read("a,b\n1,2").unwrap_err().to_string().contains("'key'"));
    }
}
