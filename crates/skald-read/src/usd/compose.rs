use super::{DEEP, Layer, MOST, Prim, Prop, Ref, Spec, below, files::Files};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

pub struct Whole {
    pub z_up: bool,
    pub meters: Option<f64>,
    pub rate: f64,
    pub about: String,
    pub root: Prim,
}
struct Work<'f> {
    f: &'f mut Files,
    layers: HashMap<String, Rc<Layer>>,
    count: usize,
}

pub fn stage(f: &mut Files) -> Result<Whole> {
    let main = f.main.clone();
    let mut w = Work { f, layers: HashMap::new(), count: 0 };
    let l = w.layer(&main, &mut vec![])?;
    let mut root = l.root.clone();
    w.solve(&mut root, "/", 0)?;
    let rate = l.rate.filter(|r| (1e-3..1e6).contains(r)).unwrap_or(24.0);
    Ok(Whole { z_up: l.z_up == Some(true), meters: l.meters, rate, about: l.about.clone(), root })
}
impl Work<'_> {
    fn layer(&mut self, file: &str, open: &mut Vec<String>) -> Result<Rc<Layer>> {
        if let Some(l) = self.layers.get(file) {
            return Ok(l.clone());
        }
        let mut l = super::read(&self.f.read(file)?).with_context(|| format!("'{file}' cannot be read"))?;
        let n = size(&l.root);
        ensure!(n <= MOST, "'{file}' has {n} things, more than {MOST} are not possible. Split it");
        self.tidy(&mut l.root, file, "/");
        open.push(file.into());
        for s in std::mem::take(&mut l.subs) {
            let Some(name) = self.f.resolve(file, &s) else {
                self.miss(&s);
                continue;
            };
            if open.contains(&name) {
                continue;
            }
            match self.layer(&name, open) {
                Ok(sub) => {
                    merge(&mut l.root, sub.root.clone());
                    if l.first.is_empty() {
                        l.first = sub.first.clone();
                    }
                    (l.z_up, l.meters, l.rate) = (l.z_up.or(sub.z_up), l.meters.or(sub.meters), l.rate.or(sub.rate));
                }
                Err(e) => self.f.lost.push(("These files cannot be read and are left out", format!("{e:#}"))),
            }
        }
        open.pop();
        let l = Rc::new(l);
        self.layers.insert(file.into(), l.clone());
        Ok(l)
    }
    fn miss(&mut self, name: &str) {
        let what = "These files are missing or outside of the folder of the model, copy them next to it";
        self.f.lost.push((what, name.into()));
    }
    fn tidy(&mut self, p: &mut Prim, file: &str, path: &str) {
        for mut r in std::mem::take(&mut p.refs) {
            if r.file.is_empty() {
                r.file = file.into();
            } else if let Some(f) = self.f.resolve(file, &r.file) {
                r.file = f;
            } else {
                self.miss(&r.file);
                continue;
            }
            if !r.prim.is_empty() {
                r.prim = whole(path, &r.prim);
            }
            p.refs.push(r);
        }
        for a in p.props.values_mut() {
            a.links.iter_mut().for_each(|l| *l = whole(path, l));
            let Some(v) = a.value.as_mut().filter(|_| a.kind.starts_with("asset")) else { continue };
            for t in Rc::make_mut(v).texts.iter_mut() {
                *t = self.f.resolve(file, t).unwrap_or_else(|| std::mem::take(t));
            }
        }
        for v in p.variants.values_mut().flat_map(|s| s.values_mut()) {
            self.tidy(v, file, path);
        }
        for c in &mut p.children {
            let at = below(path, &c.name);
            self.tidy(c, file, &at);
        }
    }
    fn solve(&mut self, p: &mut Prim, path: &str, deep: usize) -> Result<()> {
        ensure!(deep <= DEEP, "more than {DEEP} things hang below each other. Does a file contain itself?");
        let mut seen: HashSet<Ref> = HashSet::new();
        loop {
            if let Some((set, mut all)) = p.variants.pop_first() {
                if let Some(v) = p.chosen.get(&set).and_then(|c| all.remove(c)) {
                    merge(p, v);
                }
                continue;
            }
            if p.refs.is_empty() {
                break;
            }
            let r = p.refs.remove(0);
            if seen.insert(r.clone())
                && let Some(new) = self.target(&r, path)?
            {
                merge(p, new);
            }
        }
        let gone = |c: &Prim| c.on == Some(false) || c.spec == Spec::Class;
        for mut c in std::mem::take(&mut p.children) {
            if gone(&c) {
                continue;
            }
            let at = below(path, &c.name);
            self.solve(&mut c, &at, deep + 1)?;
            if !gone(&c) && c.spec == Spec::Def {
                p.children.push(c);
            }
        }
        Ok(())
    }
    fn target(&mut self, r: &Ref, to: &str) -> Result<Option<Prim>> {
        let l = match self.layer(&r.file, &mut vec![]) {
            Ok(l) => l,
            Err(e) => {
                self.f.lost.push(("These files cannot be read and are left out", format!("{e:#}")));
                return Ok(None);
            }
        };
        let first = || l.root.children.iter().find(|c| c.spec == Spec::Def).map(|c| c.name.as_str());
        let from = match r.prim.as_str() {
            "" if l.first.is_empty() => whole("/", first().unwrap_or_default()),
            "" => whole("/", &l.first),
            p => p.into(),
        };
        let mut at = Some(&l.root).filter(|_| from != "/");
        for part in from.split('/').filter(|p| !p.is_empty()) {
            at = at.and_then(|a| a.children.iter().find(|c| c.name == part));
        }
        let Some(p) = at else {
            self.f.lost.push(("These parts of other files do not exist", format!("{from} in {}", r.file)));
            return Ok(None);
        };
        self.count += size(p);
        ensure!(self.count <= MOST, "its references make more than {MOST} things. Split it");
        let mut p = p.clone();
        rebase(&mut p, &from, to);
        Ok(Some(p))
    }
}
fn size(p: &Prim) -> usize {
    1 + p.children.iter().chain(p.variants.values().flat_map(|s| s.values())).map(size).sum::<usize>()
}
fn whole(at: &str, path: &str) -> String {
    let mut out = if path.starts_with('/') { String::new() } else { at.trim_end_matches('/').to_string() };
    let mut plain = String::new();
    for part in path.split('{') {
        let rest = part.split_once('}').map_or(part, |p| p.1);
        if !plain.is_empty() && !rest.is_empty() && !rest.starts_with(['/', '.']) {
            plain.push('/');
        }
        plain.push_str(rest);
    }
    if plain.starts_with('.') && !plain.starts_with("..") {
        return out + &plain;
    }
    for p in plain.split('/').filter(|p| !p.is_empty()) {
        if let Some(rest) = p.strip_prefix("..") {
            out.truncate(out.rfind('/').unwrap_or(0));
            out.push_str(rest);
        } else if p.starts_with('.') {
            out.push_str(p);
        } else {
            out.push('/');
            out.push_str(p);
        }
    }
    if out.is_empty() { "/".into() } else { out }
}
fn rebase(p: &mut Prim, from: &str, to: &str) {
    for l in p.props.values_mut().flat_map(|a| a.links.iter_mut()) {
        if let Some(rest) = l.strip_prefix(from).filter(|r| r.is_empty() || r.starts_with(['/', '.'])) {
            *l = format!("{to}{rest}");
        }
    }
    let variants = p.variants.values_mut().flat_map(|s| s.values_mut());
    p.children.iter_mut().chain(variants).for_each(|c| rebase(c, from, to));
}
fn merge(p: &mut Prim, weak: Prim) {
    if p.kind.is_empty() {
        p.kind = weak.kind;
    }
    if p.spec == Spec::Over {
        p.spec = weak.spec;
    }
    p.on = p.on.or(weak.on);
    for (n, w) in weak.props {
        p.props.entry(n).or_insert_with(Prop::default).fill(w);
    }
    p.refs.extend(weak.refs);
    for (set, c) in weak.chosen {
        p.chosen.entry(set).or_insert(c);
    }
    for (set, all) in weak.variants {
        let own = p.variants.entry(set).or_default();
        for (n, v) in all {
            join(own.entry(n), v);
        }
    }
    let known: HashMap<String, usize> = p.children.iter().enumerate().map(|(i, c)| (c.name.clone(), i)).collect();
    for c in weak.children {
        match known.get(&c.name) {
            Some(i) => merge(&mut p.children[*i], c),
            None => p.children.push(c),
        }
    }
}
fn join(e: std::collections::btree_map::Entry<String, Prim>, weak: Prim) {
    use std::collections::btree_map::Entry::{Occupied, Vacant};
    match e {
        Vacant(e) => {
            e.insert(weak);
        }
        Occupied(mut e) => merge(e.get_mut(), weak),
    }
}

#[cfg(test)]
mod tests {
    use super::whole;
    #[test]
    fn paths_start_at_the_top() {
        for (at, path, want) in [
            ("/A", "/B/C.x", "/B/C.x"),
            ("/A/B", "../C.x", "/A/C.x"),
            ("/A/B", "C", "/A/B/C"),
            ("/A/B", ".x", "/A/B.x"),
            ("/A/B", "../../..", "/"),
            ("/A/B", "../.x", "/A.x"),
            ("/", "A{v=red}B{w=}.x", "/A/B.x"),
            ("/", "/A{v=red}/B", "/A/B"),
        ] {
            assert_eq!(whole(at, path), want, "{at} {path}");
        }
    }
}
