//! `perf savings`: was jede Ersparnis des Renderers wert ist. Jede wird einmal abgeschaltet, alles andere bleibt.
use super::super::{args::Args, view::view};
use crate::{
    dev::Dev,
    engine::{
        Engine, Eye,
        measure::{Times, measure, r2},
    },
    session::Session,
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_render::{SAVINGS, Saving, all_savings};

/// So viele Bilder, bis sich Verläufe nach einer Änderung beruhigt haben
const SETTLE: u32 = 40;

/// Bits zu Namen. `all`: alle
pub fn bits(names: &[String]) -> Result<u64> {
    let known = || SAVINGS.iter().map(|s| s.name).collect::<Vec<_>>().join(", ");
    let mut all = 0;
    for n in names {
        let one = SAVINGS.iter().find(|s| s.name == *n).map(|s| s.bit);
        let some = if n == "all" { Some(all_savings()) } else { one };
        ensure!(some.is_some(), "Saving '{n}' does not exist. Available: all, {}", known());
        all |= some.unwrap_or(0);
    }
    Ok(all)
}
/// Etwas tun, solange diese Ersparnisse aus sind
pub fn without<T>(s: &mut Session, off: u64, work: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
    let was = s.e.r.tests;
    s.e.r.tests |= off;
    let done = work(s);
    s.e.r.tests = was;
    done
}

/// Zeiten mit diesen Ersparnissen aus
fn once(e: &mut Engine, eye: &Eye, frames: u32, off: u64) -> Result<Times> {
    let was = e.r.tests;
    e.r.tests |= off;
    let t = measure(e, eye, SETTLE).and_then(|_| measure(e, eye, frames));
    e.r.tests = was;
    t
}
fn group(s: &Saving) -> &str {
    s.name.split('_').next().unwrap_or(s.name)
}
/// Zeit der Abschnitte, um die es bei einer Gruppe geht. `None`: Keiner davon lief
fn share(t: &Times, group: &str) -> Option<f32> {
    // Die Wellen rechnet ein eigener Abschnitt
    let ours = |n: &str| n.starts_with(group) || group == "water" && n == "waves";
    let mut own = t.passes.iter().filter(|p| ours(&p.0)).map(|p| p.1).peekable();
    own.peek().is_some().then(|| own.sum())
}

/// `of`: nur Ersparnisse, deren Name so beginnt
pub fn savings(d: &mut Dev, s: &mut Session, a: &Args, frames: u32) -> Result<Value> {
    let eye = view(&s.e, a)?.unwrap_or(d.eye);
    let q = &s.e.r.quality;
    ensure!(q.samples <= 1 && !q.reference, "This quality saves nothing. Use skald settings graphics.preset high");
    let of = a.text("of").unwrap_or("");
    let every: &'static [Saving] = &SAVINGS;
    let asked: Vec<&Saving> = every.iter().filter(|x| x.name.starts_with(of)).collect();
    let mut groups: Vec<&str> = every.iter().map(group).collect();
    groups.dedup();
    ensure!(!asked.is_empty(), "No saving starts with '{of}'. Available: {}", groups.join(", "));
    let e = &mut s.e;
    let base = once(e, &eye, frames, 0)?;
    // Was in diesem Bild gar nicht läuft, muss niemand messen
    let (here, idle): (Vec<_>, Vec<_>) = asked.into_iter().partition(|x| share(&base, group(x)).is_some());
    let mut rows = vec![];
    for x in &here {
        let t = once(e, &eye, frames, x.bit)?;
        let (own, was) = (share(&t, group(x)).unwrap_or(0.0), share(&base, group(x)).unwrap_or(0.0));
        rows.push(json!([x.name, r2(own), r2(own - was), r2(t.total - base.total), x.text]));
    }
    let none = once(e, &eye, frames, here.iter().fold(0, |all, x| all | x.bit))?;
    // Noch einmal wie am Anfang: So weit streuen die Zahlen
    let again = once(e, &eye, frames, 0)?;
    let ms = |t: &Times, g: &str| r2(share(t, g).unwrap_or(0.0));
    groups.retain(|g| here.iter().any(|x| group(x) == *g));
    let groups: Vec<_> = groups.iter().map(|g| json!([g, ms(&base, g), ms(&again, g), ms(&none, g)])).collect();
    Ok(json!({
        "scene": e.game.world.borrow().scene_name, "render": e.r.render_size(), "output": e.size,
        "frame_ms": r2(base.total), "frame_ms_again": r2(again.total), "frame_ms_without_all": r2(none.total),
        "group_columns": ["passes", "ms", "ms_again", "ms_without_all"], "groups": groups,
        "columns": ["without", "ms", "saves_ms", "saves_frame_ms", "what it does"], "savings": rows,
        "not_running": idle.iter().map(|x| x.name).collect::<Vec<_>>(),
        "hint": "Differences smaller than between ms and ms_again are chance. The picture without one of them: \
                 skald look --without NAME",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_become_bits() {
        assert_eq!(bits(&[]).unwrap(), 0);
        assert_eq!(bits(&["all".into()]).unwrap(), all_savings());
        assert_eq!(bits(&[SAVINGS[0].name.into(), SAVINGS[1].name.into()]).unwrap(), SAVINGS[0].bit | SAVINGS[1].bit);
        assert!(bits(&["glass".into()]).unwrap_err().to_string().contains("glass_half"));
    }
    #[test]
    fn a_group_knows_its_passes() {
        let passes = [("waves", 1.0), ("water", 2.0), ("glass find", 3.0), ("glass", 4.0)];
        let t = Times { passes: passes.map(|p| (p.0.to_string(), p.1)).to_vec(), total: 10.0 };
        assert_eq!(share(&t, "water"), Some(3.0));
        assert_eq!(share(&t, "glass"), Some(7.0));
        assert_eq!(share(&t, "fog"), None);
        // Gleiche Gruppen stehen beieinander, sonst zählte `savings` sie doppelt
        let every: &'static [Saving] = &SAVINGS;
        let mut all: Vec<&str> = every.iter().map(group).collect();
        all.dedup();
        let known: std::collections::BTreeSet<&str> = all.iter().copied().collect();
        assert_eq!(known.len(), all.len());
    }
}
