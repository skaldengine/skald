//! `perf savings`: was jede Ersparnis des Renderers wert ist. Jede wird einmal abgeschaltet, alles andere bleibt.
use super::super::{args::Args, view::view};
use crate::{
    dev::Dev,
    engine::{
        Engine, Eye,
        measure::{measure, r2},
    },
    session::Session,
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_render::{SAVINGS, Saving, all_savings};

/// So viele Bilder, bis sich Verläufe nach einer Änderung beruhigt haben
const SETTLE: u32 = 40;

/// Bits zu Namen. `all`: alle
pub fn bits(names: &[String]) -> Result<u32> {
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
pub fn without<T>(s: &mut Session, off: u32, work: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
    let was = s.e.r.tests;
    s.e.r.tests |= off;
    let done = work(s);
    s.e.r.tests = was;
    done
}

/// Zeit der Abschnitte, um die es geht, und die des ganzen Bildes
fn once(e: &mut Engine, eye: &Eye, frames: u32, off: u32, group: &str) -> Result<[f32; 2]> {
    let was = e.r.tests;
    e.r.tests |= off;
    let t = measure(e, eye, SETTLE).and_then(|_| measure(e, eye, frames));
    e.r.tests = was;
    let t = t?;
    Ok([t.passes.iter().filter(|p| p.0.starts_with(group)).map(|p| p.1).sum(), t.total])
}
fn group(s: &Saving) -> &str {
    s.name.split('_').next().unwrap_or(s.name)
}

pub fn savings(d: &mut Dev, s: &mut Session, a: &Args, frames: u32) -> Result<Value> {
    let eye = view(&s.e, a)?.unwrap_or(d.eye);
    let q = &s.e.r.quality;
    ensure!(q.samples <= 1 && !q.reference, "This quality saves nothing. Use skald settings graphics.preset high");
    let e = &mut s.e;
    let head = group(&SAVINGS[0]);
    let base = once(e, &eye, frames, 0, head)?;
    let mut rows = vec![];
    for x in &SAVINGS {
        let t = once(e, &eye, frames, x.bit, group(x))?;
        rows.push(json!([x.name, r2(t[0]), r2(t[0] - base[0]), r2(t[1] - base[1]), x.text]));
    }
    let none = once(e, &eye, frames, all_savings(), head)?;
    // Noch einmal wie am Anfang: So weit streuen die Zahlen
    let again = once(e, &eye, frames, 0, head)?;
    Ok(json!({
        "scene": e.game.world.borrow().scene_name, "render": e.r.render_size(), "output": e.size,
        "passes": head, "ms": r2(base[0]), "ms_again": r2(again[0]), "ms_without_all": r2(none[0]),
        "frame_ms": r2(base[1]), "frame_ms_without_all": r2(none[1]),
        "columns": ["without", "ms", "saves_ms", "saves_frame_ms", "what it does"], "savings": rows,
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
}
