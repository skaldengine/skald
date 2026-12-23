//! Den Baum in eine flache Liste von Schritten übersetzen und dabei alle Sprungziele prüfen.
use super::{
    Choice, Op, Talk,
    tree::{Answer, Item, Node, Way, What},
};
use anyhow::{Result, bail, ensure};

struct Builder {
    ops: Vec<Op>,
    /// Offene Sprünge: Schritt, Knoten, Zeile
    open: Vec<(usize, String, usize)>,
    /// Laufende Nummer für Antworten und Wechselnde ohne eigene Kennung
    node: String,
    timer: Option<(f32, Option<String>, usize)>,
}
pub fn build(file: &str, nodes: &[Node]) -> Result<Talk> {
    let mut b = Builder { ops: vec![], open: vec![], node: String::new(), timer: None };
    let mut t = Talk { name: file.into(), ..Default::default() };
    for n in nodes {
        t.nodes.insert(n.name.clone(), b.next());
        b.node.clone_from(&n.name);
        b.ops.push(Op::Node { name: n.name.clone() });
        b.items(&n.body)?;
        ensure!(b.timer.is_none(), "line {}: '@timer' without choices after it", n.at);
        b.ops.push(Op::Stop);
    }
    for (op, node, at) in std::mem::take(&mut b.open) {
        let Some(&to) = t.nodes.get(&node) else {
            let have: Vec<_> = t.nodes.keys().map(String::as_str).collect();
            bail!("line {at}: there is no node '{node}'. Available: {}", have.join(", "));
        };
        b.aim(op, to);
    }
    t.ops = b.ops;
    Ok(t)
}
impl Builder {
    /// Nummer des nächsten Schritts
    fn next(&self) -> usize {
        self.ops.len() + 1
    }
    fn push(&mut self, o: Op) -> usize {
        self.ops.push(o);
        self.ops.len() - 1
    }
    fn aim(&mut self, op: usize, target: usize) {
        match &mut self.ops[op] {
            Op::Jump { to } | Op::Call { to, .. } | Op::Test { to, .. } => *to = target,
            Op::Choose { late, .. } => *late = Some(target),
            _ => {}
        }
    }
    fn go(&mut self, w: &Way, at: usize) {
        match w {
            Way::End => {
                self.push(Op::Stop);
            }
            Way::To { file: None, node, back } => {
                let o = if *back { Op::Call { to: 0, file: None, node: node.clone() } } else { Op::Jump { to: 0 } };
                let k = self.push(o);
                self.open.push((k, node.clone(), at));
            }
            Way::To { file: Some(f), node, back: true } => {
                self.push(Op::Call { to: 0, file: Some(f.clone()), node: node.clone() });
            }
            Way::To { file: Some(f), node, .. } => {
                self.push(Op::Away { file: f.clone(), node: node.clone() });
            }
        }
    }
    fn items(&mut self, l: &[Item]) -> Result<()> {
        let mut i = 0;
        while i < l.len() {
            let at = l[i].at;
            i += 1;
            match &l[i - 1].what {
                What::Line(l) => {
                    self.push(Op::Line(l.clone()));
                }
                What::Run(code) => {
                    self.push(Op::Run { code: code.clone(), at });
                }
                What::Go(w) => self.go(w, at),
                What::Back => {
                    self.push(Op::Back);
                }
                What::Stage { name, args } if name == "timer" => self.set_timer(args, at)?,
                What::Stage { name, args } => {
                    self.push(Op::Stage { name: name.clone(), args: args.clone(), at });
                }
                What::If(cases) => self.cases(cases)?,
                What::Vary { mode, list } => self.vary(mode, list)?,
                What::Choice(_) => {
                    // Antworten direkt hintereinander gehören zusammen
                    let mut set = vec![];
                    i -= 1;
                    while let Some(Item { at, what: What::Choice(a) }) = l.get(i) {
                        set.push((*at, a));
                        i += 1;
                    }
                    self.choices(&set)?;
                }
            }
        }
        Ok(())
    }
    /// `@timer 6 -> stille`
    fn set_timer(&mut self, args: &[String], at: usize) -> Result<()> {
        let secs = args.first().and_then(|a| a.parse().ok());
        let (Some(secs), true) = (secs, matches!(args.len(), 1 | 3)) else {
            bail!("line {at}: write '@timer 6 -> node', or '@timer 6' to go on without an answer");
        };
        self.timer = Some((secs, args.get(2).cloned(), at));
        Ok(())
    }
    fn cases(&mut self, cases: &[(Option<String>, usize, Vec<Item>)]) -> Result<()> {
        let mut ends = vec![];
        for (cond, at, body) in cases {
            let test = cond.as_ref().map(|c| self.push(Op::Test { code: c.clone(), to: 0, at: *at }));
            self.items(body)?;
            ends.push(self.push(Op::Jump { to: 0 }));
            let next = self.next();
            test.into_iter().for_each(|t| self.aim(t, next));
        }
        let end = self.next();
        ends.into_iter().for_each(|e| self.aim(e, end));
        Ok(())
    }
    fn vary(&mut self, mode: &str, list: &[Vec<Item>]) -> Result<()> {
        let id = format!("{}.{}", self.node, self.ops.len());
        let head = self.push(Op::Vary { mode: mode.into(), id, list: vec![] });
        let (mut starts, mut ends) = (vec![], vec![]);
        for body in list {
            starts.push(self.next());
            self.items(body)?;
            ends.push(self.push(Op::Jump { to: 0 }));
        }
        if let Op::Vary { list, .. } = &mut self.ops[head] {
            *list = starts;
        }
        let end = self.next();
        ends.into_iter().for_each(|e| self.aim(e, end));
        Ok(())
    }
    fn choices(&mut self, set: &[(usize, &Answer)]) -> Result<()> {
        let timer = self.timer.take();
        let secs = timer.as_ref().map(|t| t.0);
        let head = self.push(Op::Choose { list: vec![], timer: secs, late: None, after: 0 });
        if let Some((_, Some(node), at)) = timer {
            self.open.push((head, node, at));
        }
        let (mut out, mut ends): (Vec<Choice>, _) = (vec![], vec![]);
        for (at, a) in set {
            // Die Kennung merkt sich, was schon gewählt wurde. Sie hängt am Text, nicht an der Stelle
            let id = format!("{}.{}", self.node, a.key);
            ensure!(!out.iter().any(|c| c.id == id), "line {at}: this choice stands here twice");
            out.push(Choice {
                text: a.text.clone(),
                key: a.key.clone(),
                say: a.say.clone(),
                sticky: a.sticky,
                cond: a.cond.clone(),
                tags: a.tags.clone(),
                id,
                to: self.next(),
                at: *at,
            });
            self.items(&a.body)?;
            ends.push(self.push(Op::Jump { to: 0 }));
        }
        let end = self.next();
        ends.into_iter().for_each(|e| self.aim(e, end));
        if let Op::Choose { list, after, .. } = &mut self.ops[head] {
            (*list, *after) = (out, end);
        }
        Ok(())
    }
}
