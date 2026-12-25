use crate::RowId;
use std::sync::Arc;

const PACK: usize = 256;

#[derive(Clone, Debug)]
pub struct Line {
    pub id: RowId,
    pub text: Box<str>,
}
impl Line {
    pub fn is_row(&self) -> bool {
        self.id.0 != 0
    }
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.text.split('#').next().unwrap_or_default().split_ascii_whitespace()
    }
    pub fn with(&self, words: &[String]) -> Self {
        let note = self.text.split_once('#').map(|n| format!("  #{}", n.1)).unwrap_or_default();
        Self { id: self.id, text: (words.join(" ") + &note).into() }
    }
}
#[derive(Clone, Default, Debug)]
pub struct Rows {
    packs: Vec<Arc<Vec<Line>>>,
    last: u32,
}
impl Rows {
    pub fn new(text: &str) -> Self {
        let mut r = Self::default();
        let lines: Vec<Line> = text.split_terminator('\n').map(|l| r.line(l)).collect();
        r.packs = lines.chunks(PACK).map(|c| Arc::new(c.to_vec())).collect();
        r
    }
    pub fn line(&mut self, text: &str) -> Line {
        let l = Line { id: RowId(0), text: text.into() };
        if l.words().next().is_none() {
            return l;
        }
        self.last += 1;
        Line { id: RowId(self.last), ..l }
    }
    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.packs.iter().flat_map(|p| p.iter())
    }
    pub fn rows(&self) -> impl Iterator<Item = &Line> {
        self.lines().filter(|l| l.is_row())
    }
    pub fn count(&self) -> usize {
        self.packs.iter().map(|p| p.len()).sum()
    }
    fn at(&self, id: RowId) -> Option<(usize, usize)> {
        self.packs.iter().enumerate().find_map(|(i, p)| Some((i, p.iter().position(|l| l.id == id)?)))
    }
    pub fn get(&self, id: RowId) -> Option<&Line> {
        self.at(id).map(|(i, k)| &self.packs[i][k])
    }
    pub fn index(&self, id: RowId) -> Option<usize> {
        let (i, k) = self.at(id)?;
        Some(self.packs[..i].iter().map(|p| p.len()).sum::<usize>() + k)
    }
    pub fn replace(&mut self, l: Line) {
        if let Some((i, k)) = self.at(l.id) {
            Arc::make_mut(&mut self.packs[i])[k] = l;
        }
    }
    pub fn edit(&mut self, f: impl Fn(&Line) -> Option<Line>, touched: impl Fn(&Line) -> bool) {
        for p in &mut self.packs {
            if p.iter().any(&touched) {
                *p = Arc::new(p.iter().filter_map(|l| if touched(l) { f(l) } else { Some(l.clone()) }).collect());
            }
        }
        self.packs.retain(|p| !p.is_empty());
    }
    pub fn insert(&mut self, after: Option<RowId>, new: Vec<Line>) {
        if let Some((i, k)) = after.and_then(|a| self.at(a)) {
            let mut all = self.packs[i].to_vec();
            all.splice(k + 1..k + 1, new);
            self.packs.splice(i..=i, all.chunks(PACK).map(|c| Arc::new(c.to_vec())));
            return;
        }
        match self.packs.last_mut().filter(|p| p.len() + new.len() <= PACK) {
            Some(p) => Arc::make_mut(p).extend(new),
            None => self.packs.extend(new.chunks(PACK).map(|c| Arc::new(c.to_vec()))),
        }
    }
    pub fn push_text(&self, out: &mut String) {
        for l in self.lines() {
            out.push_str(&l.text);
            out.push('\n');
        }
    }
    pub fn adopt(&mut self, old: &Rows) {
        let mut ids: std::collections::HashMap<&str, Vec<RowId>> = Default::default();
        for l in old.lines().filter(|l| l.is_row()) {
            ids.entry(&l.text).or_default().push(l.id);
        }
        ids.values_mut().for_each(|v| v.reverse());
        let mut last = old.last;
        let mut lines: Vec<Line> = self.lines().cloned().collect();
        let mut open = vec![];
        for (i, l) in lines.iter_mut().enumerate().filter(|l| l.1.is_row()) {
            match ids.get_mut(&*l.text).and_then(|v| v.pop()) {
                Some(id) => l.id = id,
                None => open.push(i),
            }
        }
        for i in open {
            last += 1;
            lines[i].id = RowId(last);
        }
        self.last = last;
        self.packs = lines.chunks(PACK).map(|c| Arc::new(c.to_vec())).collect();
    }
}
