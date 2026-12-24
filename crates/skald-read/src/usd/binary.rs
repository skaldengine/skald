//! Die binäre Form (`.usdc`): sechs Tabellen, die aufeinander zeigen. Texte, Felder, Gruppen von Feldern, Pfade, und
//! welche Gruppe zu welchem Pfad gehört. Kleine Werte stecken im Verweis selbst, große irgendwo in der Datei.
use super::{DEEP, Layer, MOST, Prim, Prop, Ref, Spec, squeeze::numbers, squeeze::unpack};
use anyhow::{Context, Result, ensure};
use std::{collections::HashMap, rc::Rc};

mod value;

/// Ende einer Gruppe
const END: i64 = -1;
/// Pfade einer Datei, Dinge und Eigenschaften zusammen
const PATHS: usize = 20 * MOST;

/// Stelle in der Datei, an der gerade gelesen wird
#[derive(Clone, Copy)]
struct In<'a> {
    b: &'a [u8],
    at: usize,
}
impl<'a> In<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).context("a length in the file is impossible")?;
        let v = self.b.get(self.at..end).context("the file ends too early. Download or export it again")?;
        self.at = end;
        Ok(v)
    }
    fn four(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn eight(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into()?))
    }
    /// Eine Anzahl. Mehr als `most` gibt es nicht
    fn count(&mut self, most: usize) -> Result<usize> {
        let n = self.eight()?;
        ensure!(n <= most as u64, "a list in the file claims to have {n} entries, more than {most} are not possible");
        Ok(n as usize)
    }
    fn packed(&mut self) -> Result<&'a [u8]> {
        let n = self.count(self.b.len())?;
        self.take(n)
    }
    fn numbers(&mut self, n: usize) -> Result<Vec<i64>> {
        numbers(self.packed()?, n, 4)
    }
    /// Weiter an einer Stelle, die von hier aus gezählt ist
    fn jump(self) -> Result<Self> {
        let mut i = self;
        let way = i.eight()? as i64;
        let at = (self.at as i64).checked_add(way).and_then(|a| usize::try_from(a).ok());
        Ok(Self { at: at.context("a link in the file points nowhere")?, ..self })
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Root,
    Prim,
    Prop,
    /// `{farbe=rot}`
    Variant,
}
#[derive(Clone, Copy)]
struct Way {
    up: usize,
    token: usize,
    kind: Kind,
    deep: usize,
}
struct Crate<'a> {
    b: &'a [u8],
    /// Fassung, die zweite Zahl. Die erste ist immer 0
    age: u8,
    tokens: Vec<&'a str>,
    strings: Vec<u32>,
    /// Name und Verweis auf den Wert
    fields: Vec<(usize, u64)>,
    groups: Vec<i64>,
    ways: Vec<Option<Way>>,
    /// Pfade so, dass Eltern vor Kindern stehen
    order: Vec<usize>,
}

pub fn read(b: &[u8]) -> Result<Layer> {
    let mut i = In { b, at: 8 };
    let age = i.take(8)?[1];
    ensure!((4..=30).contains(&age), "this version of .usdc cannot be read. Save it again with a newer program");
    i.at = usize::try_from(i.eight()?)?;
    let mut parts: HashMap<&[u8], In> = HashMap::new();
    for _ in 0..i.count(64)? {
        let name = i.take(16)?;
        let at = usize::try_from(i.eight()?)?;
        i.eight()?;
        parts.insert(name.split(|c| *c == 0).next().unwrap_or_default(), In { b, at });
    }
    let part = |n: &str| parts.get(n.as_bytes()).copied().with_context(|| format!("its table {n} is missing"));
    let mut i = part("TOKENS")?;
    let (n, long) = (i.count(PATHS)?, i.count(1 << 30)?);
    let text = unpack(i.packed()?, long)?;
    let tokens: Vec<&str> = text.split(|c| *c == 0).take(n).map(|t| std::str::from_utf8(t).unwrap_or("")).collect();
    let mut i = part("STRINGS")?;
    let n = i.count(b.len() / 4)?;
    let strings = i.take(n * 4)?.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let mut i = part("FIELDS")?;
    let n = i.count(PATHS)?;
    let names = i.numbers(n)?;
    let reps = unpack(i.packed()?, n * 8)?;
    let reps = reps.chunks_exact(8).map(|c| u64::from_le_bytes(std::array::from_fn(|k| c[k])));
    let fields = names.iter().map(|x| *x as usize).zip(reps).collect();
    let mut i = part("FIELDSETS")?;
    let n = i.count(10 * PATHS)?;
    let groups = i.numbers(n)?;
    let mut c = Crate { b, age, tokens, strings, fields, groups, ways: vec![], order: vec![] };
    c.paths(part("PATHS")?)?;
    c.layer(part("SPECS")?)
}
impl Crate<'_> {
    fn paths(&mut self, mut i: In) -> Result<()> {
        let (all, n) = (i.count(PATHS)?, i.count(PATHS)?);
        let (own, tokens, jumps) = (i.numbers(n)?, i.numbers(n)?, i.numbers(n)?);
        self.ways = vec![None; all];
        let broken = "its table of paths is damaged. Export it again";
        let mut todo = vec![(0usize, None::<usize>)];
        while let Some((mut k, mut up)) = todo.pop() {
            loop {
                ensure!(k < n && self.order.len() < n, broken);
                let (at, token, jump) = (own[k] as usize, tokens[k], jumps[k]);
                let deep = up.and_then(|u| self.ways[u]).map_or(0, |w| w.deep + 1);
                ensure!(deep <= DEEP, "more than {DEEP} things hang below each other. The file is damaged");
                let name = self.tokens.get(token.unsigned_abs() as usize).copied().unwrap_or_default();
                let kind = match up {
                    None => Kind::Root,
                    _ if token < 0 => Kind::Prop,
                    _ if name.starts_with('{') => Kind::Variant,
                    _ => Kind::Prim,
                };
                let slot = self.ways.get_mut(at).filter(|s| s.is_none()).context(broken)?;
                *slot = Some(Way { up: up.unwrap_or(at), token: token.unsigned_abs() as usize, kind, deep });
                self.order.push(at);
                // Über 0: So weit weg steht das nächste Geschwister, dazwischen die Kinder. −1: nur Kinder. 0: nur
                // ein Geschwister gleich danach. −2: nichts davon
                if jump > 0 {
                    todo.push((k.saturating_add(jump as usize), up));
                }
                if jump > 0 || jump == -1 {
                    up = Some(at);
                } else if jump != 0 {
                    break;
                }
                k += 1;
            }
        }
        Ok(())
    }
    fn token(&self, k: usize) -> &str {
        self.tokens.get(k).copied().unwrap_or_default()
    }
    fn string(&self, k: usize) -> &str {
        self.strings.get(k).map_or("", |k| self.token(*k as usize))
    }
    /// Ganzer Pfad als Text
    fn path(&self, mut k: usize) -> String {
        let mut parts = vec![];
        while let Some(w) = self.ways.get(k).copied().flatten().filter(|w| w.kind != Kind::Root) {
            let sign = match w.kind {
                Kind::Prop => ".",
                Kind::Variant => "",
                _ => "/",
            };
            parts.push(format!("{sign}{}", self.token(w.token)));
            k = w.up;
        }
        if parts.is_empty() { "/".into() } else { parts.into_iter().rev().collect() }
    }
    /// Felder eines Eintrags: Name und Verweis auf den Wert
    fn group(&self, at: i64) -> Vec<(&str, u64)> {
        let own = usize::try_from(at).ok().and_then(|a| self.groups.get(a..)).unwrap_or_default();
        let own = own.iter().take_while(|g| **g != END);
        let field = |g: &i64| self.fields.get(usize::try_from(*g).ok()?).map(|(n, r)| (self.token(*n), *r));
        own.filter_map(field).collect()
    }
    fn layer(&self, mut i: In) -> Result<Layer> {
        let n = i.count(PATHS)?;
        let (paths, groups) = (i.numbers(n)?, i.numbers(n)?);
        let group: HashMap<usize, i64> = paths.iter().map(|p| *p as usize).zip(groups).collect();
        let mut l = Layer::default();
        // Kinder vor ihren Eltern, dann ist jedes fertig, wenn es hineinkommt
        let mut open: HashMap<usize, Prim> = HashMap::new();
        for at in self.order.iter().rev() {
            let Some(w) = self.ways[*at] else { continue };
            let g = group.get(at).copied();
            let name = self.token(w.token);
            if w.kind == Kind::Prop {
                if let Some(g) = g {
                    let p = self.prop(name, g).with_context(|| self.path(*at))?;
                    open.entry(w.up).or_default().props.insert(name.into(), p);
                }
                continue;
            }
            let mut p = open.remove(at).unwrap_or_default();
            p.children.reverse();
            if let Some(g) = g {
                self.prim(&mut p, g).with_context(|| self.path(*at))?;
            }
            match w.kind {
                Kind::Root => {
                    if let Some(g) = g {
                        self.head(&mut l, g)?;
                    }
                    l.root = p;
                }
                Kind::Variant => {
                    let Some((set, own)) = name.trim_matches(['{', '}']).split_once('=') else { continue };
                    if !own.is_empty() {
                        let up = open.entry(w.up).or_default();
                        up.variants.entry(set.into()).or_default().insert(own.into(), p);
                    }
                }
                _ => {
                    p.name = name.into();
                    // Ein Pfad ohne Eintrag ist nur das Ziel eines Verweises
                    if g.is_some() {
                        open.entry(w.up).or_default().children.push(p);
                    }
                }
            }
        }
        Ok(l)
    }
    /// Was für die ganze Datei gilt
    fn head(&self, l: &mut Layer, g: i64) -> Result<()> {
        for (n, r) in self.group(g) {
            match n {
                "upAxis" => l.z_up = self.val(r)?.text().map(|t| t == "Z"),
                "metersPerUnit" => l.meters = self.val(r)?.num(),
                "timeCodesPerSecond" => l.rate = self.val(r)?.num(),
                "framesPerSecond" => l.rate = l.rate.or(self.val(r)?.num()),
                "documentation" => l.about = self.val(r)?.text().unwrap_or_default().into(),
                "defaultPrim" => l.first = self.val(r)?.text().unwrap_or_default().into(),
                "subLayers" => l.subs = self.texts(r)?,
                _ => {}
            }
        }
        Ok(())
    }
    fn prim(&self, p: &mut Prim, g: i64) -> Result<()> {
        for (n, r) in self.group(g) {
            match n {
                "specifier" => {
                    p.spec = match self.val(r)?.num() {
                        Some(0.0) => Spec::Def,
                        Some(2.0) => Spec::Class,
                        _ => Spec::Over,
                    }
                }
                "typeName" => p.kind = self.val(r)?.text().unwrap_or_default().into(),
                "active" => p.on = self.val(r)?.num().map(|x| x != 0.0),
                "references" | "payload" => p.refs.extend(self.refs(r)?),
                "inheritPaths" | "specializes" => {
                    p.refs.extend(self.links(r)?.into_iter().map(|prim| Ref { prim, ..Ref::default() }));
                }
                "variantSelection" => p.chosen = self.choices(r)?,
                _ => {}
            }
        }
        Ok(())
    }
    fn prop(&self, name: &str, g: i64) -> Result<Prop> {
        let mut p = Prop::default();
        for (n, r) in self.group(g) {
            match n {
                "typeName" => p.kind = self.val(r)?.text().unwrap_or_default().into(),
                "default" => p.value = Some(Rc::new(self.val(r)?)),
                "timeSamples" => p.samples = Rc::new(self.samples(r, super::place::moves(name))?),
                "targetPaths" | "connectionPaths" => p.links = self.links(r)?,
                "interpolation" => p.spread = self.val(r)?.text().unwrap_or_default().into(),
                "elementSize" => p.each = self.val(r)?.num().unwrap_or(0.0).max(0.0) as usize,
                _ => {}
            }
        }
        Ok(p)
    }
    /// Stelle hinter einem Verweis
    fn at(&self, rep: u64) -> In<'_> {
        In { b: self.b, at: (rep & ((1 << 48) - 1)) as usize }
    }
}
