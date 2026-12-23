//! Aus Zeilen einen Baum machen: Knoten, Blöcke nach Einrückung, Antworten mit dem, was darauf folgt.
use super::{
    Line,
    line::{Raw, Tags, condition, speaker, split, tags},
};
use crate::texts::{line_key, message};
use anyhow::{Context, Result, bail, ensure};

pub struct Node {
    pub name: String,
    pub body: Vec<Item>,
    pub at: usize,
}
pub struct Item {
    pub at: usize,
    pub what: What,
}
pub enum What {
    Line(Line),
    Run(String),
    Go(Way),
    Back,
    /// Fälle der Reihe nach, `None` = sonst
    If(Vec<(Option<String>, usize, Vec<Item>)>),
    Choice(Answer),
    Vary {
        mode: String,
        list: Vec<Vec<Item>>,
    },
    Stage {
        name: String,
        args: Vec<String>,
    },
}
pub struct Answer {
    pub text: String,
    pub say: Option<Line>,
    pub key: String,
    pub sticky: bool,
    pub cond: Option<String>,
    pub tags: Tags,
    pub body: Vec<Item>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    End,
    To { file: Option<String>, node: String, back: bool },
}

struct Reader<'a> {
    l: Vec<Raw<'a>>,
    i: usize,
    cast: &'a [String],
    /// Wer für den Spieler spricht
    hero: &'a str,
}
pub fn read(t: &str, cast: &[String]) -> Result<Vec<Node>> {
    let l = split(t)?;
    let mut r = Reader { l, i: 0, cast, hero: cast.first().map_or("", String::as_str) };
    let mut out: Vec<Node> = vec![];
    while let Some(h) = r.l.get(r.i) {
        let at = h.at;
        let Some(name) = h.text.strip_prefix("==") else {
            bail!("line {at}: text before the first node. Start with a line like '== start'");
        };
        let name = name.trim_matches(['=', ' ']);
        ensure!(
            !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_'),
            "line {at}: a node name consists of letters, digits and _"
        );
        ensure!(name != "end", "line {at}: 'end' is not a node name, '-> end' ends the conversation");
        ensure!(!out.iter().any(|n| n.name == name), "line {at}: there is already a node '{name}'");
        r.i += 1;
        let body = r.block(0)?;
        ensure!(!body.is_empty(), "line {at}: the node '{name}' is empty");
        out.push(Node { name: name.into(), body, at });
    }
    ensure!(!out.is_empty(), "the file is empty. A conversation starts with a line like '== start'");
    Ok(out)
}
impl<'a> Reader<'a> {
    /// Alles, was mindestens so weit eingerückt ist
    fn block(&mut self, indent: usize) -> Result<Vec<Item>> {
        let mut out = vec![];
        let mut own = None;
        while let Some(l) = self.l.get(self.i) {
            if l.indent < indent || l.text.starts_with("==") {
                break;
            }
            let (at, text, now) = (l.at, l.text, l.indent);
            let want = *own.get_or_insert(now);
            ensure!(now == want, "line {at}: indented by {now} spaces, the lines above by {want}");
            self.i += 1;
            let what = self.item(text, now, at).with_context(|| format!("line {at}"))?;
            out.push(Item { at, what });
        }
        Ok(out)
    }
    /// Block, der tiefer steht als seine Kopfzeile
    fn inner(&mut self, head: usize) -> Result<Vec<Item>> {
        self.block(head + 1)
    }
    fn item(&mut self, t: &str, indent: usize, at: usize) -> Result<What> {
        if let Some(r) = t.strip_prefix('~') {
            return Ok(What::Run(r.trim().into()));
        }
        if let Some(r) = t.strip_prefix("->") {
            return way(r).map(What::Go);
        }
        if t == "<-" {
            return Ok(What::Back);
        }
        if let Some(r) = t.strip_prefix('@') {
            let mut w = words(r).into_iter();
            let name = w.next().context("'@' needs a command, for example '@wait 1'")?;
            return Ok(What::Stage { name, args: w.collect() });
        }
        if t.starts_with("* ") || t.starts_with("+ ") {
            return self.answer(t, indent, at).map(What::Choice);
        }
        if let Some((c, same)) = t.strip_prefix("if ").and_then(case) {
            return self.cases(c, same, indent, at);
        }
        ensure!(!t.starts_with("elif ") && t != "else:", "'{t}' without an 'if' above it, or without ':' at its end");
        if let Some(mode) = t.strip_suffix(':').filter(|m| ["random", "cycle", "sequence"].contains(m)) {
            let mut list = vec![];
            while let Some(l) = self.l.get(self.i).filter(|l| l.indent > indent && l.text.starts_with("- ")) {
                let (at, deep, text) = (l.at, l.indent, l.text[2..].trim_start());
                self.i += 1;
                let what = self.item(text, deep, at).with_context(|| format!("line {at}"))?;
                let mut body = vec![Item { at, what }];
                body.extend(self.inner(deep)?);
                list.push(body);
            }
            ensure!(!list.is_empty(), "'{mode}:' needs lines below it that start with '- '");
            return Ok(What::Vary { mode: mode.into(), list });
        }
        self.line(t, at).map(What::Line)
    }
    /// Was hinter dem Doppelpunkt steht, dann alles Eingerückte
    fn then(&mut self, same: &str, indent: usize, at: usize) -> Result<Vec<Item>> {
        let mut out = vec![];
        if !same.is_empty() {
            out.push(Item { at, what: self.item(same, indent, at)? });
        }
        out.extend(self.inner(indent)?);
        Ok(out)
    }
    fn cases(&mut self, first: &str, same: &str, indent: usize, at: usize) -> Result<What> {
        let mut out = vec![(Some(first.to_string()), at, self.then(same, indent, at)?)];
        while let Some(l) = self.l.get(self.i).filter(|l| l.indent == indent) {
            let (at, t) = (l.at, l.text);
            let (cond, same) = match (t.strip_prefix("elif ").and_then(case), t.strip_prefix("else:")) {
                (Some((c, same)), _) => (Some(c.to_string()), same),
                (_, Some(same)) => (None, same.trim_start()),
                _ => break,
            };
            self.i += 1;
            let last = cond.is_none();
            out.push((cond, at, self.then(same, indent, at)?));
            if last {
                break;
            }
        }
        for c in &out {
            ensure!(!c.2.is_empty(), "line {}: nothing is indented below this line", c.1);
        }
        Ok(What::If(out))
    }
    /// `* {bedingung} Kurz | Was er sagt -> knoten #kennzeichen`
    fn answer(&mut self, t: &str, indent: usize, at: usize) -> Result<Answer> {
        let sticky = t.starts_with('+');
        let (cond, rest) = condition(t[2..].trim_start())?;
        let (rest, mut tags) = tags(rest)?;
        let (rest, go) = match rest.rfind("->") {
            Some(k) => (rest[..k].trim_end(), Some(way(&rest[k + 2..])?)),
            None => (rest, None),
        };
        let (short, long) = rest.split_once(" | ").map_or((rest, None), |(a, b)| (a.trim_end(), Some(b.trim())));
        ensure!(!short.is_empty(), "the choice has no text");
        message::parse(short)?;
        let key = tags.remove("id").unwrap_or_else(|| line_key("choice", short));
        let say = long.map(|l| self.spoken(l, at)).transpose()?;
        let mut body = self.inner(indent)?;
        if let Some(w) = go {
            ensure!(body.is_empty(), "either '-> …' at the end of the choice or lines indented below it, not both");
            body.push(Item { at, what: What::Go(w) });
        }
        Ok(Answer { text: short.into(), say, key, sticky, cond, tags, body })
    }
    /// Ohne Namen spricht der Spieler
    fn spoken(&self, t: &str, at: usize) -> Result<Line> {
        let mut l = self.line(t, at)?;
        if l.who.is_empty() {
            l.who = self.hero.into();
            l.key = line_key(self.hero, &l.text);
        }
        Ok(l)
    }
    fn line(&self, t: &str, at: usize) -> Result<Line> {
        let (t, mut tags) = tags(t)?;
        let (who, moods, text) = match t.strip_prefix(':') {
            Some(r) => (String::new(), vec![], r.trim()),
            None => speaker(t, self.cast)?.unwrap_or((String::new(), vec![], t)),
        };
        ensure!(!text.is_empty(), "the line has no text");
        message::parse(text)?;
        let key = tags.remove("id").unwrap_or_else(|| line_key(&who, text));
        Ok(Line { who, text: text.into(), key, moods, tags, at })
    }
}
/// `bedingung:` oder `bedingung: -> knoten`, hinter dem Doppelpunkt nur Sprünge und Anweisungen
fn case(t: &str) -> Option<(&str, &str)> {
    if let Some(c) = t.strip_suffix(':') {
        return Some((c.trim(), ""));
    }
    let of = |sign: &str| t.find(&format!(": {sign}"));
    let k = ["->", "<-", "~", "@"].iter().filter_map(|s| of(s)).min()?;
    Some((t[..k].trim(), t[k + 1..].trim_start()))
}
/// ` knoten`, ` datei/knoten`, ` knoten ->`, ` end`
fn way(t: &str) -> Result<Way> {
    let (t, back) = t.trim().strip_suffix("->").map_or((t.trim(), false), |t| (t.trim(), true));
    if t == "end" {
        return Ok(Way::End);
    }
    let (file, node) = t.rsplit_once('/').map_or((None, t), |(f, n)| (Some(f.to_string()), n));
    let ok = !node.is_empty() && node.chars().all(|c| c.is_alphanumeric() || c == '_');
    ensure!(ok, "'-> {t}' is not a node name. Examples: '-> gate', '-> camp/start', '-> rumours ->', '-> end'");
    Ok(Way::To { file, node: node.into(), back })
}
/// Wörter, Anführungszeichen halten zusammen
fn words(t: &str) -> Vec<String> {
    let (mut out, mut now, mut quoted, mut some) = (vec![], String::new(), false, false);
    for c in t.chars() {
        match c {
            '"' => (quoted, some) = (!quoted, true),
            c if c.is_whitespace() && !quoted => {
                if some {
                    out.push(std::mem::take(&mut now));
                }
                some = false;
            }
            c => {
                now.push(c);
                some = true;
            }
        }
    }
    if some {
        out.push(now);
    }
    out
}
