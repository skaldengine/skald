//! Zwei Stände einer Datei zusammenführen, Ding für Ding und Schlüssel für Schlüssel. Beide gehen vom selben alten aus.
use super::{
    Conflict, Project,
    file::{Blocks, Disk, File, same},
    fresh,
    query::text,
};
use crate::{
    ThingId, Value,
    schema::equal,
    text::{Block, Path, Rows, key},
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

impl Project {
    pub(super) fn merge(&mut self, file: &str, mut theirs: Disk) {
        self.touch(file);
        let f = self.files[file].clone();
        let base = f.disk.as_ref().map(|d| d.blocks.clone()).unwrap_or_default();
        // Wer schon früher einmal dabei war, bekommt seine Nummer wieder
        self.number(&base, &mut theirs.blocks);
        let (f, conflicts) = weave(file, f, theirs);
        self.add_conflicts(conflicts);
        self.files.insert(file.into(), f);
    }
    pub(super) fn add_conflicts(&mut self, new: Vec<Conflict>) {
        for c in new {
            self.conflicts.retain(|x| x.thing != c.thing);
            self.conflicts.push(c);
        }
    }
    /// Stücken von der Platte die Nummern der Dinge geben, die sie einmal waren
    pub(super) fn number(&mut self, base: &Blocks, new: &mut Blocks) {
        let mut open: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, b) in base.iter().enumerate().rev().filter(|b| b.1.is_thing()) {
            open.entry(b.to_text().trim_matches('\n').into()).or_default().push(i);
        }
        let mut of: Vec<Option<usize>> = vec![None; new.len()];
        for (i, b) in new.iter().enumerate().filter(|b| b.1.is_thing()) {
            of[i] = open.get_mut(b.to_text().trim_matches('\n')).and_then(|v| v.pop());
        }
        let mut free: Vec<bool> = base.iter().map(|b| b.is_thing()).collect();
        of.iter().flatten().for_each(|i| free[*i] = false);
        let mut last = None;
        for (i, b) in new.iter().enumerate().filter(|b| b.1.is_thing()) {
            if of[i].is_none() {
                let kin = |k: &usize| free[*k] && base[*k].key == b.key && base[*k].list == b.list;
                let name = text(b, "name");
                let named = || (0..base.len()).find(|k| kin(k) && !name.is_empty() && text(&base[*k], "name") == name);
                let single = || (0..base.len()).find(|k| kin(k) && !b.list);
                let next = || (last.map_or(0, |l: usize| l + 1)..base.len()).find(|k| base[*k].is_thing()).filter(kin);
                of[i] = named().or_else(single).or_else(next);
                of[i].iter().for_each(|k| free[*k] = false);
            }
            last = of[i].or(last);
        }
        for (b, of) in new.iter_mut().zip(of) {
            if !b.is_thing() {
                continue;
            }
            *b = match of.map(|i| &base[i]) {
                Some(old) if old.same(b) => old.clone(),
                Some(old) => {
                    let mut b = b.with_id(old.id);
                    b.adopt_rows(old);
                    Arc::new(b)
                }
                None => Arc::new(b.with_id(fresh(&mut self.next))),
            };
        }
    }
}
pub(super) fn weave(file: &str, f: File, theirs: Disk) -> (File, Vec<Conflict>) {
    let base = f.disk.map(|d| d.blocks).unwrap_or_default();
    if same(&base, &f.blocks) {
        return (File { blocks: theirs.blocks.clone(), disk: Some(theirs) }, vec![]);
    }
    let mut m = Merge { file, out: f.blocks, conflicts: vec![] };
    let new = by_id(&theirs.blocks);
    for b in base.iter().filter(|b| b.is_thing()) {
        m.thing(b, new.get(&b.id).copied());
    }
    let old: BTreeSet<ThingId> = base.iter().map(|b| b.id).collect();
    let notes: BTreeSet<String> = base.iter().filter(|b| !b.is_thing()).map(|b| b.to_text()).collect();
    let mut before = None;
    for b in &theirs.blocks {
        let fresh = if b.is_thing() { !old.contains(&b.id) } else { !notes.contains(&b.to_text()) };
        if fresh {
            m.insert(before, b.clone());
        }
        if b.is_thing() {
            before = Some(b.id);
        }
    }
    // Hier gelöscht und dort weitergeschrieben: Jede Datei beginnt mit ihrer Wurzel
    if m.out.first().is_some_and(|b| !b.is_thing() || !b.key.is_empty()) {
        m.out.insert(0, theirs.blocks[0].clone());
    }
    let kept: BTreeSet<String> = theirs.blocks.iter().filter(|b| !b.is_thing()).map(|b| b.to_text()).collect();
    m.out.retain(|b| b.is_thing() || kept.contains(&b.to_text()) || !notes.contains(&b.to_text()));
    let (blocks, conflicts) = (m.out, m.conflicts);
    (File { blocks, disk: Some(theirs) }, conflicts)
}
struct Merge<'a> {
    file: &'a str,
    out: Blocks,
    conflicts: Vec<Conflict>,
}
impl Merge<'_> {
    fn at(&self, id: ThingId) -> Option<usize> {
        self.out.iter().position(|b| b.id == id && b.is_thing())
    }
    fn conflict(&mut self, thing: ThingId, keys: Vec<String>, theirs: Option<&Arc<Block>>) {
        let theirs = theirs.map(|t| t.to_text());
        self.conflicts.push(Conflict { file: self.file.into(), thing, keys, theirs });
    }
    /// Ein Ding, das es im alten Stand gab
    fn thing(&mut self, old: &Arc<Block>, theirs: Option<&Arc<Block>>) {
        let mine = self.at(old.id);
        let kept = mine.is_some_and(|i| alike(&self.out[i], old));
        match (mine, theirs) {
            (None, None) => {}
            (Some(i), None) if kept => drop(self.out.remove(i)),
            (Some(_), None) => self.conflict(old.id, vec![], None),
            (_, Some(t)) if alike(t, old) => {}
            (None, Some(t)) => self.conflict(old.id, vec![], Some(t)),
            (Some(i), Some(t)) if kept => self.out[i] = t.clone(),
            (Some(i), Some(t)) => {
                let (b, keys) = keys(&self.out[i], old, t);
                self.out[i] = Arc::new(b);
                if !keys.is_empty() {
                    self.conflict(old.id, keys, Some(t));
                }
            }
        }
    }
    fn insert(&mut self, after: Option<ThingId>, b: Arc<Block>) {
        let mut at = after.and_then(|a| self.at(a)).map_or(self.out.len(), |i| i + 1);
        // Mehrere Neue an derselben Stelle bleiben in ihrer Reihenfolge
        while after.is_some() && self.out.get(at).is_some_and(|x| !x.is_thing()) && !b.is_thing() {
            at += 1;
        }
        self.out.insert(at, b);
    }
}
fn by_id(b: &Blocks) -> BTreeMap<ThingId, &Arc<Block>> {
    b.iter().filter(|b| b.is_thing()).map(|b| (b.id, b)).collect()
}
/// Gleich bis auf Leerzeilen am Rand
pub(super) fn alike(a: &Block, b: &Block) -> bool {
    a.same(b) || a.to_text().trim_matches('\n') == b.to_text().trim_matches('\n')
}
/// Beide haben dieses Ding geändert. Rückgabe: der eigene Stand mit allem Fremden, das ihm nicht widerspricht, und die
/// Schlüssel, bei denen es das tut
fn keys(mine: &Block, old: &Block, theirs: &Block) -> (Block, Vec<String>) {
    let (mut out, mut bad) = (mine.clone(), vec![]);
    if mine.is_plain() {
        return (out, vec!["the text".into()]);
    }
    let none = Value::Null;
    let of = |b: &Block, k: &str| b.values().get(k).cloned().unwrap_or(none.clone());
    let all: BTreeSet<&String> =
        [old, theirs].iter().filter_map(|b| b.values().as_object()).flat_map(|o| o.keys()).collect();
    for k in all {
        let (m, o, t) = (of(mine, k), of(old, k), of(theirs, k));
        if equal(&o, &t) || equal(&m, &t) {
            continue;
        }
        let path = Path::parse(&key(k));
        let done = equal(&m, &o) && path.is_ok_and(|p| out.set(&p, Some(&t).filter(|t| !t.is_null())).is_ok());
        if !done {
            bad.push(k.clone());
        }
    }
    if let (Some(m), Some(o), Some(t)) = (mine.rows(), old.rows(), theirs.rows()) {
        let (r, clash) = rows(m, o, t);
        out.set_rows(r);
        if clash {
            bad.push("rows".into());
        }
    }
    // Wurden hier nur Werte anders, gilt der fremde Text mit diesen Werten: So bleiben auch fremde Kommentare
    let rows_of = |b: &Block, from: &Block| {
        let mut b = b.clone();
        from.rows().into_iter().for_each(|r| b.set_rows(r.clone()));
        b
    };
    let only_values = carried(old, old, mine).is_some_and(|b| alike(&rows_of(&b, mine), mine));
    if bad.is_empty()
        && only_values
        && let Some(b) = carried(theirs, old, mine).filter(|b| equal(b.values(), out.values()))
    {
        out = rows_of(&b, &out);
    }
    (out, bad)
}
/// `on` mit allen Werten, die in `new` anders sind als in `old`. Jeder wird so weit innen gesetzt wie möglich
fn carried(on: &Block, old: &Block, new: &Block) -> Option<Block> {
    fn walk(b: &mut Block, path: &str, old: &Value, new: &Value) -> Option<()> {
        let to = |k: &str| if path.is_empty() { k.to_string() } else { format!("{path}.{k}") };
        match (old, new) {
            _ if old == new => Some(()),
            (Value::Object(o), Value::Object(n)) => {
                let all: BTreeSet<&String> = o.keys().chain(n.keys()).collect();
                let of = |v: &serde_json::Map<String, Value>, k: &String| v.get(k).cloned().unwrap_or_default();
                all.into_iter().try_for_each(|k| walk(b, &to(&key(k)), &of(o, k), &of(n, k)))
            }
            (Value::Array(o), Value::Array(n)) if o.len() == n.len() => {
                (0..n.len()).try_for_each(|i| walk(b, &to(&i.to_string()), &o[i], &n[i]))
            }
            _ => b.set(&Path::parse(path).ok()?, Some(new).filter(|v| !v.is_null())).ok(),
        }
    }
    let mut out = on.clone();
    walk(&mut out, "", old.values(), new.values())?;
    Some(out)
}
fn rows(mine: &Rows, old: &Rows, theirs: &Rows) -> (Rows, bool) {
    // Hier unverändert: Es gelten ihre, auch deren Kommentare und Reihenfolge
    if mine.lines().map(|l| &l.text).eq(old.lines().map(|l| &l.text)) {
        return (theirs.clone(), false);
    }
    let was: HashMap<_, _> = old.rows().map(|l| (l.id, l)).collect();
    let is: BTreeSet<_> = theirs.rows().map(|l| l.id).collect();
    let mut out = mine.clone();
    let gone = |id| was.contains_key(&id) && !is.contains(&id);
    let clash = mine.rows().any(|l| gone(l.id) && was[&l.id].text != l.text);
    out.edit(|_| None, |l| gone(l.id) && was[&l.id].text == l.text);
    let (mut before, mut new) = (None, vec![]);
    for l in theirs.rows() {
        if was.contains_key(&l.id) {
            before = Some(l.id);
        } else {
            new.push((before, out.line(&l.text)));
        }
    }
    for (after, l) in new.into_iter().rev() {
        let after = after.filter(|a| out.get(*a).is_some());
        out.insert(after, vec![l]);
    }
    (out, clash)
}
impl Project {
    /// Den Stand `text`, der aus `old` entstand, in eine geöffnete Datei bringen
    pub(super) fn bring(&mut self, file: &str, text: &str, old: Option<&str>) -> anyhow::Result<()> {
        let none = || ThingId(u32::MAX);
        let disk = self.files[file].disk.clone();
        let mut mine = Disk::read(file, text, none)?.blocks;
        let base = match (&disk, old) {
            (Some(d), Some(o)) if *d.text != *o => {
                let mut b = Disk::read(file, o, none)?.blocks;
                self.number(&d.blocks, &mut b);
                b
            }
            (Some(d), _) => d.blocks.clone(),
            (None, _) => self.files[file].blocks.clone(),
        };
        self.number(&base, &mut mine);
        self.touch(file);
        let f = self.files.get_mut(file).unwrap();
        f.blocks = mine;
        if let Some(now) = disk {
            // So tun, als käme das Heutige gerade erst dazu
            f.disk = Some(Disk { blocks: base, ..now.clone() });
            self.merge(file, now);
        }
        Ok(())
    }
}
