//! Zahlen als Tabelle: eine Spalte je Reihe, höchstens so viele Zeilen, wie man lesen mag.
use anyhow::{Result, ensure};
use skald_sim::Sim;
use std::fmt::Write;

/// Reihen, die genannt sind. `price.*` steht für alle mit diesem Anfang. Ohne Angabe: was am meisten sagt
pub fn columns(s: &Sim, show: &[String]) -> Result<Vec<String>> {
    let all: Vec<&String> = s.series.names().collect();
    if show.is_empty() {
        let first = ["people", "mood", "idle", "beds", "money", "purse", "wage", "sick"];
        let own = s.kinds.iter().map(|k| s.stage.tables[k.table].name.clone()).chain(s.desc.series.keys().cloned());
        let town = first.iter().filter(|n| s.town.is_some() && s.series.get(n).is_some()).map(|n| n.to_string());
        let made = ["busy", "power", "money"].map(String::from).into_iter();
        let made = made.filter(|n| s.factory.is_some() && s.series.get(n).is_some());
        let price = all.iter().filter(|n| n.starts_with("price.") || n.starts_with("rate.")).map(|n| n.to_string());
        return Ok(town.chain(made).chain(own).chain(price).take(14).collect());
    }
    let mut v = vec![];
    for n in show {
        let hit: Vec<String> = match n.strip_suffix('*') {
            Some(p) => all.iter().filter(|a| a.starts_with(p)).map(|a| a.to_string()).collect(),
            None => all.iter().filter(|a| **a == n).map(|a| a.to_string()).collect(),
        };
        let known = || all.iter().map(|n| &n[..]).collect::<Vec<_>>().join(", ");
        ensure!(!hit.is_empty(), "there are no numbers '{n}'. Known: {}", known());
        v.extend(hit);
    }
    Ok(v)
}
pub fn number(v: f32) -> String {
    match v.abs() {
        _ if !v.is_finite() => "-".into(),
        a if a >= 1000.0 || a.fract() < 1e-4 => format!("{v:.0}"),
        a if a >= 10.0 => format!("{v:.1}"),
        _ => format!("{v:.2}"),
    }
}
/// Erste Spalte: Tag
pub fn table(s: &Sim, cols: &[String], rows: usize) -> String {
    let n = s.series.len;
    let step = n.saturating_sub(1).max(1) as f32 / rows.min(n).saturating_sub(1).max(1) as f32;
    let at: Vec<usize> = (0..rows.min(n)).map(|k| ((k as f32 * step).round() as usize).min(n - 1)).collect();
    let mut lines = vec![std::iter::once("day".to_string()).chain(cols.iter().cloned()).collect::<Vec<_>>()];
    for i in at {
        let day = i as f32 * s.series.hours() as f32 / 24.0;
        let vals = cols.iter().map(|c| number(s.series.get(c).map_or(f32::NAN, |v| v[i])));
        lines.push(std::iter::once(format!("{day:.1}")).chain(vals).collect());
    }
    grid(&lines)
}
/// Rechtsbündig, so breit wie nötig
pub fn grid(lines: &[Vec<String>]) -> String {
    let n = lines.iter().map(Vec::len).max().unwrap_or(0);
    let wide: Vec<usize> =
        (0..n).map(|c| lines.iter().filter_map(|l| l.get(c)).map(|t| t.chars().count()).max().unwrap_or(0)).collect();
    let mut out = String::new();
    for l in lines {
        let mut row = String::new();
        l.iter().zip(&wide).for_each(|(t, w)| _ = write!(row, "{t:>w$}  "));
        out += row.trim_end();
        out.push('\n');
    }
    out
}
/// Je Ware einer Fabrik, Stück in der Minute: was entsteht, was verschwindet, was ginge, was gebraucht würde
pub fn goods(s: &Sim) -> String {
    let Some(f) = &s.factory else { return String::new() };
    let mut rows = vec![["per minute", "made", "used", "could be", "needed", "sold so far"].map(String::from).to_vec()];
    for (g, n) in f.list.goods.iter().enumerate() {
        let r = f.rate(&s.stage, g);
        let v = [r.made, r.used, r.could, r.needs, f.books.sold[g] as f32];
        rows.push(std::iter::once(n.clone()).chain(v.map(number)).collect());
    }
    grid(&rows)
}
pub fn csv(s: &Sim, cols: &[String]) -> String {
    let mut t = format!("day,{}\n", cols.join(","));
    for i in 0..s.series.len {
        let _ = write!(t, "{}", i as f32 * s.series.hours() as f32 / 24.0);
        cols.iter().for_each(|c| _ = write!(t, ",{}", s.series.get(c).map_or(f32::NAN, |v| v[i])));
        t.push('\n');
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_line_up() {
        assert_eq!([12345.6, 12.34, 0.5, 3.0].map(number), ["12346", "12.3", "0.50", "3"]);
        let t = grid(&[vec!["day".into(), "a".into()], vec!["1".into(), "1000".into()]]);
        assert_eq!(t, "day     a\n  1  1000\n");
    }
}
