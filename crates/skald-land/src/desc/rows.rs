//! Zeilen voller Zahlen in einer Zeichenkette, wie bei `[[place]]`: eine Sache je Zeile, `#` beginnt einen Kommentar.
use anyhow::{Context, Result, bail, ensure};

/// Welche Spalten es gibt und was fehlende bedeuten
pub struct Columns<'a> {
    /// Alle erlaubten Namen
    pub known: &'a [&'a str],
    /// So viele davon muss jede Zeile haben
    pub least: usize,
}

/// Werte in der Reihenfolge von `known`, `None` = nicht angegeben. `columns`: wie die Datei sie anordnet
pub fn parse(rows: &str, columns: &str, c: &Columns) -> Result<Vec<Vec<Option<f32>>>> {
    let order: Vec<usize> = columns
        .split_whitespace()
        .map(|n| {
            let known = || format!("unknown column '{n}'. Allowed: {}", c.known.join(" "));
            c.known.iter().position(|k| *k == n).with_context(known)
        })
        .collect::<Result<_>>()?;
    let mut out = vec![];
    for (nr, line) in rows.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut row = vec![None; c.known.len()];
        for (k, word) in line.split_whitespace().enumerate() {
            let Some(at) = order.get(k) else {
                bail!("row {}: more values than columns ({columns})", nr + 1);
            };
            if word == "-" {
                continue;
            }
            let v: f32 = word.parse().ok().with_context(|| format!("row {}: '{word}' is not a number", nr + 1))?;
            ensure!(v.is_finite(), "row {}: '{word}' is not a number", nr + 1);
            row[*at] = Some(v);
        }
        for (k, v) in row.iter().enumerate().take(c.least) {
            ensure!(v.is_some(), "row {}: '{}' is missing", nr + 1, c.known[k]);
        }
        out.push(row);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    const C: Columns = Columns { known: &["x", "z", "width"], least: 2 };
    #[test]
    fn rows_may_be_short_and_explained() {
        let r = parse("1 2 # Tor\n\n3 4 5", "x z width", &C).unwrap();
        assert_eq!(r, vec![vec![Some(1.0), Some(2.0), None], vec![Some(3.0), Some(4.0), Some(5.0)]]);
        assert_eq!(parse("7 1 2", "width x z", &C).unwrap()[0], vec![Some(1.0), Some(2.0), Some(7.0)]);
        assert!(parse("1", "x z", &C).unwrap_err().to_string().contains("'z' is missing"));
        assert!(parse("1 2 3 4", "x z width", &C).is_err() && parse("1 a", "x z", &C).is_err());
        assert_eq!(parse("1 2 -", "x z width", &C).unwrap()[0][2], None);
    }
}
