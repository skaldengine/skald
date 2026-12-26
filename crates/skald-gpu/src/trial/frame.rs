use super::{
    How,
    change::Change,
    engine::{Engine, Go, KEPT, Way},
    kinds::KINDS,
    report::Report,
};
use anyhow::Result;
use std::{path::Path, time::Duration};

const REST: Duration = Duration::from_secs(20);
const TEXTS: usize = 15;
const PROOF: &str = "proof";

struct Course<'a> {
    e: Engine,
    r: &'a mut Report,
}
impl Course<'_> {
    fn go(&mut self, name: &str, what: Go, real: &dyn Fn(usize) -> bool, way: &Way) -> Result<bool> {
        self.r.begin(name);
        self.e.dress(real, way)?;
        let mut x = self.e.start(what)?;
        let lost = x.lines.iter().find_map(|l| Some(l.split_once("stopped working")?.1.to_string()));
        if let Some(at) = &lost {
            x.how = How::Lost(at.trim_matches([' ', '.', ':']).into());
        }
        let good = self.r.step(name, &x);
        if lost.is_some() || matches!(x.how, How::Slow | How::Died(_)) {
            println!("  Windows restarts the driver of the graphics card now. The next step waits 20 seconds.");
            std::thread::sleep(REST);
        }
        Ok(good)
    }
    fn blame(&mut self, what: Go) -> Result<Vec<usize>> {
        let now = Way::of(&[]);
        self.r.title("The same with some shaders empty");
        if self.go("everything without texts and signs", what, &|x| x != TEXTS, &now)? {
            self.go("only texts and signs", what, &|x| x == TEXTS, &now)?;
            return Ok(vec![TEXTS]);
        }
        self.go("all shaders empty: only loading, copying and clearing", what, &|_| false, &now)?;
        let mut bad = vec![];
        for (i, k) in KINDS.iter().enumerate().filter(|(_, k)| !k.editor || matches!(what, Go::Edit | Go::Test)) {
            if !self.go(&format!("only {}", k.name), what, &|x| x == i, &now)? {
                bad.push(i);
            }
        }
        if bad.is_empty() {
            self.r.line("  No step is to blame alone, so they are added one by one.");
            let (mut good, mut broken) = (0, KINDS.len());
            while broken - good > 1 {
                let half = (good + broken) / 2;
                let name = format!("the steps up to {}", KINDS[half - 1].name);
                match self.go(&name, what, &|x| x < half, &now)? {
                    true => good = half,
                    false => broken = half,
                }
            }
            bad.push(broken - 1);
        }
        let names: Vec<&str> = bad.iter().map(|b| KINDS[*b].name).collect();
        self.go(&format!("everything without {}", names.join(" and ")), what, &|x| !bad.contains(&x), &now)?;
        Ok(bad)
    }
    fn cures(&mut self, what: Go) -> Result<Vec<Way>> {
        self.r.title("Everything, with the shaders written in another way");
        let mut cures = vec![];
        let more = std::mem::take(&mut self.e.ways);
        for w in Change::ALL.iter().map(|c| Way::of(&[*c])).chain(more) {
            if self.go(&w.name, what, &|_| true, &w)? {
                cures.push(w);
            }
        }
        if cures.is_empty() {
            let mut all = Way::of(&Change::ALL);
            all.name = "all changes at once".into();
            if self.go(&all.name, what, &|_| true, &all)? {
                cures.push(all);
            }
        }
        Ok(cures)
    }
}

pub fn frames(home: &Path, window: bool, r: &mut Report) -> Result<()> {
    r.title("A 2D game and the editor of Skald, every line a start of its own");
    let mut c = Course { e: Engine::new(home)?, r };
    let mut bad = vec![];
    let ways: Vec<Go> = Go::ALL.into_iter().filter(|w| window || !w.window()).collect();
    for w in &ways {
        if !c.go(w.name(), *w, &|_| true, &Way::of(&[]))? {
            bad.push(*w);
        }
    }
    let Some(first) = bad.first().copied() else {
        c.r.line("  All of it works.");
        return c.e.keep(&Way::of(&[]));
    };
    let blame = c.blame(first)?;
    c.r.line(&format!("  To blame: {}", blame.iter().map(|b| KINDS[*b].name).collect::<Vec<_>>().join("; ")));
    let cures = c.cures(first)?;
    c.r.line(&format!("  It helps: {}", cures.iter().map(|c| &*c.name).collect::<Vec<_>>().join("; ")));
    let Some(cure) = cures.iter().find(|c| !c.name.starts_with(PROOF)) else {
        c.r.line("  Nothing of this can stay.");
        return Ok(());
    };
    c.r.title(&format!("The game and the editor with: {}", cure.name));
    let mut good = true;
    for w in bad {
        good &= c.go(w.name(), w, &|_| true, cure)?;
    }
    if good {
        c.e.keep(cure)?;
        c.r.line(&format!(
            "  Everything works with it. These shaders are now in the folder {KEPT} beside this program."
        ));
    }
    Ok(())
}
