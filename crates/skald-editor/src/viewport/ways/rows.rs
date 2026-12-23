//! Punkte, die als Zeilen in einer Zeichenkette stehen: `points` einer Strecke, `rows` einer Straße oder Höhle. Beim
//! Ziehen ändern sich nur die Zahlen eines Punkts, alles andere im Text bleibt, auch Abstände und Kommentare.
use crate::beside;
use glam::Vec3;
use skald_edit::{Info, Kind, Value};

/// Wo ein Text mit Punkten steht und was seine Spalten bedeuten
#[derive(Clone, Debug, PartialEq)]
pub struct Rows {
    pub key: &'static str,
    columns: Vec<String>,
    /// Steht für „nicht angegeben“
    gap: &'static str,
    /// Ein Punkt der Liste, wie er heißt
    pub name: &'static str,
    /// y zählt ab dem Boden
    pub above: bool,
}
/// Eine Zeile mit einem Punkt
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Nummer der Zeile im Text
    pub line: usize,
    pub x: f32,
    pub y: Option<f32>,
    pub z: f32,
}

impl Rows {
    /// `None`: Diese Tabelle hat keine Punkte als Text
    pub fn of(i: &Info, v: &Value) -> Option<Self> {
        let word = |k: &str| v[k].as_str().filter(|t| !t.trim().is_empty());
        let make = |key, columns: &str, gap, name| {
            let columns = columns.split_whitespace().map(String::from).collect();
            Self { key, columns, gap, name, above: v["above"] == true }
        };
        if beside::track(i) {
            let root = i.kind == Kind::Root;
            return root.then(|| make("points", word("columns").unwrap_or("x z y width bank"), "~", "Point"));
        }
        if !beside::land(i) {
            return None;
        }
        Some(match (i.key.as_str(), v["kind"].as_str().unwrap_or_default()) {
            ("spline", _) => make("rows", word("columns").unwrap_or("x z width bank y"), "-", "Point"),
            ("volume", _) => make("rows", "x y z radius", "-", "Point"),
            ("layer", "valley" | "cliff") => make("rows", "x z", "-", "Point"),
            ("layer", "strokes") => make("rows", "x z radius amount level", "-", "Stroke"),
            _ => return None,
        })
    }
    fn column(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c == name)
    }
    /// Lässt sich eine Höhe angeben?
    pub fn tall(&self) -> bool {
        self.column("y").is_some()
    }
    /// Alle Zeilen mit x und z, `None` für eine Zahl, die fehlt oder keine ist
    pub fn points(&self, text: &str) -> Vec<Point> {
        let (Some(x), Some(z)) = (self.column("x"), self.column("z")) else { return vec![] };
        let y = self.column("y");
        let one = |(line, t): (usize, &str)| {
            let w: Vec<&str> = split(t).0.split_whitespace().collect();
            let n = |k: usize| w.get(k)?.parse::<f32>().ok().filter(|v| v.is_finite());
            Some(Point { line, x: n(x)?, y: y.and_then(n), z: n(z)? })
        };
        text.lines().enumerate().filter_map(one).collect()
    }
    /// Eine Zahl einer Zeile
    pub fn number(&self, text: &str, line: usize, column: &str) -> Option<f32> {
        split(text.lines().nth(line)?).0.split_whitespace().nth(self.column(column)?)?.parse().ok()
    }
    /// Einen Punkt verschieben, `y: None` lässt seine Höhe, wie sie ist
    pub fn put(&self, text: &str, line: usize, to: Vec3, y: bool) -> String {
        self.change(text, line, &self.new(to, y))
    }
    /// Ein neuer Punkt hinter einer Zeile, mit deren übrigen Zahlen
    pub fn add(&self, text: &str, line: usize, to: Vec3, y: bool) -> String {
        let mut all: Vec<String> = text.split('\n').map(String::from).collect();
        // Der Kommentar gehört zum alten
        let Some(bare) = all.get(line).map(|l| split(l).0.trim_end().to_string()) else { return text.into() };
        let mut new = self.new(to, y);
        // Seine Höhe gilt nicht für den neuen
        if let Some(k) = self.column("y").filter(|k| !y && bare.split_whitespace().count() > *k) {
            new.push((k, self.gap.into()));
        }
        all.insert(line + 1, self.line(&bare, &new));
        all.join("\n")
    }
    pub fn remove(text: &str, line: usize) -> String {
        let all = text.split('\n').enumerate();
        all.filter(|(k, _)| *k != line).map(|(_, l)| l).collect::<Vec<_>>().join("\n")
    }
    fn new(&self, to: Vec3, y: bool) -> Vec<(usize, String)> {
        let all = [("x", to.x), ("z", to.z), ("y", to.y)];
        let all = all.into_iter().take(if y { 3 } else { 2 });
        all.filter_map(|(c, v)| Some((self.column(c)?, short(v)))).collect()
    }
    fn change(&self, text: &str, line: usize, new: &[(usize, String)]) -> String {
        let mut all: Vec<String> = text.split('\n').map(String::from).collect();
        if let Some(l) = all.get_mut(line) {
            *l = self.line(l, new);
        }
        all.join("\n")
    }
    /// Wörter einer Zeile ersetzen. Was rechts davon steht, bleibt möglichst in seiner Spalte
    fn line(&self, old: &str, new: &[(usize, String)]) -> String {
        let (body, rest) = split(old);
        let mut words: Vec<(&str, String)> = vec![];
        let mut left = body;
        while let Some(start) = left.find(|c: char| !c.is_whitespace()) {
            let end = left[start..].find(char::is_whitespace).map_or(left.len(), |e| start + e);
            words.push((&left[..start], left[start..end].into()));
            left = &left[end..];
        }
        let most = new.iter().map(|n| n.0 + 1).max().unwrap_or(0);
        while words.len() < most {
            words.push((if words.is_empty() { "" } else { " " }, self.gap.into()));
        }
        let (mut out, mut over) = (String::new(), 0i32);
        for (k, (space, word)) in words.iter().enumerate() {
            let now = new.iter().find(|n| n.0 == k).map_or(word, |n| &n.1);
            let (was, is) = (word.chars().count() as i32, now.chars().count() as i32);
            // Rechtsbündig: Ein längeres Wort nimmt sich den Platz davor, eines bleibt zwischen zweien
            let have = space.chars().count() as i32;
            let least = if k == 0 { 0 } else { 1 };
            let want = have - over - (is - was);
            let room = want.max(least.min(have));
            over = room - want;
            if space.contains('\t') {
                (out, over) = (out + space, 0);
            } else {
                out.push_str(&" ".repeat(room.max(0) as usize));
            }
            out.push_str(now);
        }
        out + left + rest
    }
}
/// Zahlen und der Kommentar dahinter
fn split(line: &str) -> (&str, &str) {
    let at = line.find('#').unwrap_or_else(|| line.trim_end_matches('\r').len());
    line.split_at(at)
}
/// Zentimeter reichen
pub fn short(v: f32) -> String {
    let t = format!("{:.2}", v as f64);
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(columns: &str, gap: &'static str) -> Rows {
        let columns = columns.split_whitespace().map(String::from).collect();
        Rows { key: "rows", columns, gap, name: "Point", above: false }
    }
    #[test]
    fn a_point_moves_and_the_text_around_it_stays() {
        let r = rows("x z width y", "-");
        let t = "  10   20  6   # gate\n\n -40   -5  -  3.5\n";
        let p = r.points(t);
        assert_eq!(p.len(), 2);
        assert_eq!((p[0].line, p[0].x, p[0].y, p[0].z), (0, 10.0, None, 20.0));
        assert_eq!((p[1].line, p[1].x, p[1].y, p[1].z), (2, -40.0, Some(3.5), -5.0));
        let n = r.put(t, 0, Vec3::new(100.5, 0.0, -7.0), false);
        assert_eq!(n, "100.5  -7  6   # gate\n\n -40   -5  -  3.5\n");
        assert_eq!(r.put(t, 2, Vec3::new(1.0, 2.0, 3.0), true).lines().nth(2), Some("   1    3  -    2"));
        assert_eq!(r.number(t, 0, "width"), Some(6.0));
    }
    #[test]
    fn a_height_fills_the_gap_before_it() {
        let r = rows("x z width bank y", "-");
        assert_eq!(r.put("1 2", 0, Vec3::new(1.0, 9.0, 2.0), true), "1 2 - - 9");
        assert_eq!(rows("x z", "-").put("1 2", 0, Vec3::new(3.0, 9.0, 4.0), true), "3 4");
    }
    #[test]
    fn a_new_point_takes_the_other_numbers() {
        let r = rows("x z y width bank", "~");
        let t = "0 0 1 12 # start\n50 0 2 10";
        assert_eq!(r.add(t, 0, Vec3::new(9.0, 0.0, 8.0), false), "0 0 1 12 # start\n9 8 ~ 12\n50 0 2 10");
        assert_eq!(r.add(t, 1, Vec3::new(9.0, 3.0, 8.0), true).lines().last(), Some(" 9 8 3 10"));
        assert_eq!(Rows::remove(t, 0), "50 0 2 10");
        assert_eq!(rows("x z width bank y", "-").add("1 2", 0, Vec3::new(5.0, 0.0, 6.0), false), "1 2\n5 6");
    }
    #[test]
    fn numbers_are_short() {
        assert_eq!([12.0, -0.001, 3.456, 0.5].map(short), ["12", "0", "3.46", "0.5"]);
    }
}
