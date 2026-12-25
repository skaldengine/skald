use crate::log::{Level, Line, Origin};
use std::collections::HashMap;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Want {
    pub search: String,
    pub hide: Vec<Level>,
    pub who: Option<Origin>,
    pub merge: bool,
}
impl Want {
    fn fits(&self, l: &Line, search: &str) -> bool {
        !self.hide.contains(&l.level)
            && self.who.as_ref().is_none_or(|w| *w == l.who)
            && (search.is_empty() || l.text.to_lowercase().contains(search))
    }
    pub fn pick<'a>(&self, lines: impl IntoIterator<Item = &'a Line>) -> Vec<(usize, u32)> {
        let search = self.search.trim().to_lowercase();
        let all = lines.into_iter().enumerate().filter(|(_, l)| self.fits(l, &search));
        if !self.merge {
            return all.map(|(nr, l)| (nr, l.times)).collect();
        }
        let mut last: HashMap<(Level, &str), (usize, u32)> = HashMap::new();
        for (nr, l) in all {
            let seen = last.entry((l.level, l.text.as_str())).or_default();
            *seen = (nr, seen.1 + l.times);
        }
        let mut out: Vec<(usize, u32)> = last.into_values().collect();
        out.sort_unstable();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;
    fn line(level: Level, text: &str, times: u32) -> Line {
        Line { level, text: text.into(), at: SystemTime::now(), times, who: Origin::of(text) }
    }
    fn lines() -> Vec<Line> {
        vec![
            line(Level::Warn, "The river has no source", 1),
            line(Level::Info, "[script] hit", 2),
            line(Level::Info, "Saved", 1),
            line(Level::Info, "[script] hit", 3),
        ]
    }
    #[test]
    fn equal_lines_become_one_with_a_count() {
        let all = lines();
        assert_eq!(Want::default().pick(&all), [(0, 1), (1, 2), (2, 1), (3, 3)]);
        assert_eq!(Want { merge: true, ..Default::default() }.pick(&all), [(0, 1), (2, 1), (3, 5)]);
    }
    #[test]
    fn levels_words_and_who_sort_out() {
        let all = lines();
        assert_eq!(Want { hide: vec![Level::Info], ..Default::default() }.pick(&all), [(0, 1)]);
        assert_eq!(Want { search: " RIVER".into(), ..Default::default() }.pick(&all), [(0, 1)]);
        let who = Some(Origin::Script);
        assert_eq!(Want { who, merge: true, ..Default::default() }.pick(&all), [(3, 5)]);
    }
}
