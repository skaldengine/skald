//! Die Textform (`.usda`).
use super::{DEEP, Layer, MOST, Prim, Prop, Ref, Spec, Val, place::moves, token::Token, token::Tokens};
use anyhow::{Context, Result, bail, ensure};
use std::rc::Rc;

/// Wie eine Angabe eine schwächere ergänzt. Bis auf das Streichen läuft alles auf dasselbe hinaus
const HOW: [&str; 6] = ["prepend", "append", "add", "delete", "reorder", "explicit"];

struct Text<'a> {
    t: Tokens<'a>,
    /// Dinge bisher
    count: usize,
}

pub fn read(b: &[u8]) -> Result<Layer> {
    let s = String::from_utf8_lossy(b);
    let mut x = Text { t: Tokens::new(&s), count: 0 };
    let l = x.layer();
    let line = x.t.line();
    l.with_context(|| format!("line {line} cannot be read. Export the file again"))
}
impl Text<'_> {
    fn layer(&mut self) -> Result<Layer> {
        let mut l = Layer::default();
        if self.t.take(b'(')? {
            self.head(&mut l)?;
        }
        self.body(&mut l.root, 0)?;
        Ok(l)
    }
    /// Name der nächsten Angabe und ob sie etwas streicht. `None` am Ende der Klammer
    fn key(&mut self) -> Result<Option<(String, bool)>> {
        loop {
            match self.t.next()? {
                Token::Sign(b')') => return Ok(None),
                Token::Text(_) | Token::Sign(b';' | b',') => {}
                Token::Word(w) => {
                    let how = HOW.contains(&w);
                    let key = if how { self.t.word()? } else { w };
                    self.t.need(b'=')?;
                    return Ok(Some((key.into(), w == "delete" || w == "reorder")));
                }
                t => bail!("{t:?} does not belong here"),
            }
        }
    }
    fn head(&mut self, l: &mut Layer) -> Result<()> {
        // Eine Bemerkung ohne Namen steht immer am Anfang
        if let Token::Text(s) = self.t.peek()? {
            l.about = s.clone();
        }
        while let Some((key, _)) = self.key()? {
            match key.as_str() {
                "subLayers" => l.subs = self.refs()?.into_iter().map(|r| r.file).collect(),
                "upAxis" => l.z_up = self.value()?.text().map(|t| t == "Z"),
                "metersPerUnit" => l.meters = self.value()?.num(),
                "timeCodesPerSecond" => l.rate = self.value()?.num(),
                "framesPerSecond" => l.rate = l.rate.or(self.value()?.num()),
                "defaultPrim" => l.first = self.value()?.text().unwrap_or_default().into(),
                "doc" | "documentation" => l.about = self.value()?.text().unwrap_or_default().into(),
                _ => drop(self.value()?),
            }
        }
        Ok(())
    }
    /// Inhalt eines Dings bis zur Klammer, ganz außen bis zum Ende der Datei
    fn body(&mut self, p: &mut Prim, deep: usize) -> Result<()> {
        ensure!(deep <= DEEP, "more than {DEEP} things are inside each other");
        loop {
            match self.t.next()? {
                Token::End if deep == 0 => return Ok(()),
                Token::Sign(b'}') if deep > 0 => return Ok(()),
                Token::Sign(b';') => {}
                Token::Word("def") => self.prim(p, Spec::Def, deep)?,
                Token::Word("over") => self.prim(p, Spec::Over, deep)?,
                Token::Word("class") => self.prim(p, Spec::Class, deep)?,
                Token::Word("variantSet") => self.variants(p, deep)?,
                Token::Word(w) => self.prop(p, w.into())?,
                t => bail!("{t:?} does not belong here"),
            }
        }
    }
    fn prim(&mut self, up: &mut Prim, spec: Spec, deep: usize) -> Result<()> {
        self.count += 1;
        ensure!(self.count <= MOST, "more than {MOST} things are in the file. Split it");
        let mut p = Prim { spec, ..Prim::default() };
        p.name = match self.t.next()? {
            Token::Text(s) => s,
            Token::Word(w) => {
                p.kind = w.into();
                self.t.text()?
            }
            t => bail!("a name in quotes is missing before {t:?}"),
        };
        self.inside(&mut p, deep)?;
        up.children.push(p);
        Ok(())
    }
    /// Angaben in runden Klammern, dann der Inhalt in geschweiften
    fn inside(&mut self, p: &mut Prim, deep: usize) -> Result<()> {
        if self.t.take(b'(')? {
            self.about(p)?;
        }
        self.t.need(b'{')?;
        self.body(p, deep + 1)
    }
    fn variants(&mut self, p: &mut Prim, deep: usize) -> Result<()> {
        let set = self.t.text()?;
        self.t.need(b'=')?;
        self.t.need(b'{')?;
        while !self.t.take(b'}')? {
            let name = self.t.text()?;
            let mut v = Prim::default();
            self.inside(&mut v, deep)?;
            p.variants.entry(set.clone()).or_default().insert(name, v);
        }
        Ok(())
    }
    fn about(&mut self, p: &mut Prim) -> Result<()> {
        while let Some((key, gone)) = self.key()? {
            match key.as_str() {
                "references" | "payload" | "inherits" | "specializes" => {
                    let new = self.refs()?;
                    p.refs.extend(new.into_iter().filter(|_| !gone));
                }
                "active" => p.on = self.value()?.num().map(|x| x != 0.0),
                "variants" => {
                    self.t.need(b'{')?;
                    while !self.t.take(b'}')? {
                        // Art, Name der Gruppe, Wahl
                        self.t.word()?;
                        let set = match self.t.next()? {
                            Token::Word(w) => w.to_string(),
                            Token::Text(s) => s,
                            t => bail!("a name is missing before {t:?}"),
                        };
                        self.t.need(b'=')?;
                        p.chosen.insert(set, self.t.text()?);
                        self.t.take(b';')?;
                    }
                }
                _ => drop(self.value()?),
            }
        }
        Ok(())
    }
    /// Verweise auf Dinge, einzeln oder als Liste
    fn refs(&mut self) -> Result<Vec<Ref>> {
        let (many, mut out) = (self.t.take(b'[')?, vec![]);
        loop {
            match self.t.next()? {
                Token::File(file) => {
                    let mut r = Ref { file, prim: String::new() };
                    if let Token::Path(p) = self.t.peek()? {
                        r.prim = p.clone();
                        self.t.next()?;
                    }
                    out.push(r);
                }
                Token::Path(prim) => out.push(Ref { file: String::new(), prim }),
                Token::Word("None") => {}
                Token::Sign(b']') if many => return Ok(out),
                t => bail!("a file or a path is missing before {t:?}"),
            }
            // Verschiebung der Zeit und Bemerkungen
            if self.t.take(b'(')? {
                while self.key()?.is_some() {
                    self.value()?;
                }
            }
            if !many {
                return Ok(out);
            }
            self.t.take(b',')?;
        }
    }
    fn prop(&mut self, p: &mut Prim, first: String) -> Result<()> {
        let (mut kind, mut gone) = (first, false);
        while HOW.contains(&kind.as_str()) || ["custom", "uniform", "varying"].contains(&kind.as_str()) {
            gone |= kind == "delete" || kind == "reorder";
            kind = self.t.word()?.into();
        }
        // `reorder nameChildren = […]`: Die Reihenfolge ist egal
        if self.t.take(b'=')? {
            return self.value().map(drop);
        }
        if self.t.take(b'[')? {
            self.t.need(b']')?;
            kind.push_str("[]");
        }
        let own = self.t.word()?;
        let (name, part) = own.rsplit_once('.').unwrap_or((own, ""));
        let mut new = Prop::default();
        if self.t.take(b'=')? {
            match part {
                "connect" => new.links = self.value()?.texts,
                "timeSamples" => new.samples = Rc::new(self.samples(moves(name))?),
                _ if kind == "rel" => new.links = self.value()?.texts,
                "" | "default" => new.value = Some(Rc::new(self.value()?)),
                _ => drop(self.value()?),
            }
        }
        if self.t.take(b'(')? {
            while let Some((key, _)) = self.key()? {
                let v = self.value()?;
                match key.as_str() {
                    "interpolation" => new.spread = v.text().unwrap_or_default().into(),
                    "elementSize" => new.each = v.num().unwrap_or(0.0).max(0.0) as usize,
                    _ => {}
                }
            }
        }
        if !gone {
            new.kind = if kind == "rel" { String::new() } else { kind };
            p.props.entry(name.into()).or_default().join(new);
        }
        Ok(())
    }
    /// Werte zu Zeiten. Ohne `all` genügt der erste
    fn samples(&mut self, all: bool) -> Result<Vec<(f64, Val)>> {
        let mut out: Vec<(f64, Val)> = vec![];
        self.t.need(b'{')?;
        loop {
            match self.t.next()? {
                Token::Sign(b'}') => {
                    out.sort_by(|a, b| a.0.total_cmp(&b.0));
                    return Ok(out);
                }
                Token::Sign(b',') => {}
                Token::Num(t) => {
                    self.t.need(b':')?;
                    let v = self.value()?;
                    if all || out.is_empty() {
                        out.push((t, v));
                    }
                }
                t => bail!("a time is missing before {t:?}"),
            }
        }
    }
    /// Irgendein Wert: Zahl, Text, Klammern voller Zahlen, eine Liste davon. Ein Wörterbuch bleibt leer
    fn value(&mut self) -> Result<Val> {
        let (mut v, mut deep, mut items) = (Val::default(), 0, 0);
        let list = *self.t.peek()? == Token::Sign(b'[');
        loop {
            match self.t.next()? {
                Token::Sign(b'[' | b'(') => {
                    deep += 1;
                    continue;
                }
                Token::Sign(b',') if deep > 0 => continue,
                Token::Sign(b']' | b')') if deep > 0 => deep -= 1,
                Token::Sign(b'{') => self.skip()?,
                Token::Num(x) => v.nums.push(x),
                Token::Text(s) | Token::File(s) | Token::Path(s) => v.texts.push(s),
                Token::Word("true" | "True") => v.nums.push(1.0),
                Token::Word("false" | "False") => v.nums.push(0.0),
                Token::Word("inf") => v.nums.push(f64::INFINITY),
                Token::Word("nan") => v.nums.push(f64::NAN),
                Token::Word("None") => {}
                Token::Word(w) => v.texts.push(w.into()),
                t => bail!("a value is missing before {t:?}"),
            }
            if deep == 0 {
                break;
            }
            items += usize::from(deep == 1);
        }
        v.wide = if list { v.nums.len() / items.max(1) } else { v.nums.len() };
        Ok(v)
    }
    /// Alles bis zur schließenden Klammer
    fn skip(&mut self) -> Result<()> {
        let mut deep = 1;
        while deep > 0 {
            match self.t.next()? {
                Token::Sign(b'{') => deep += 1,
                Token::Sign(b'}') => deep -= 1,
                Token::End => bail!("a }} is missing"),
                _ => {}
            }
        }
        Ok(())
    }
}
