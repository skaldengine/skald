//! Woran hakt es? Eine Stadt und eine Fabrik sagen es selbst. Ohne sie zählt, welche Art verschwindet
//! oder an ihre Grenze stößt, und welche Regel das meiste davon tat.
use super::tip;
use crate::{Sim, sim::Kind};

/// Ein Satz: Engpass, Ursache, Vorschlag. `None` = nichts fällt auf
pub fn stuck(s: &Sim) -> Option<String> {
    let town = s.town.as_ref().and_then(|t| t.stuck(&s.stage)).map(|w| w.to_string());
    let factory = || s.factory.as_ref().and_then(|f| f.stuck(&s.stage)).map(|w| w.to_string());
    town.or_else(factory).or_else(|| fading(s)).or_else(|| full(s))
}
fn name<'a>(s: &'a Sim, k: &Kind) -> &'a str {
    &s.stage.tables[k.table].name
}
fn fading(s: &Sim) -> Option<String> {
    let count = |k: &Kind| s.stage.tables[k.table].count();
    let most = |k: &Kind| s.series.get(name(s, k)).map_or(0.0, |v| v.iter().copied().fold(0.0, f32::max));
    let fell = tip(s).and_then(|t| s.kinds.iter().find(|k| name(s, k) == t.what));
    let k = fell.or_else(|| s.kinds.iter().find(|k| count(k) == 0 && most(k) > 0.0))?;
    let (n, now) = (name(s, k), count(k));
    let gone: u64 = s.rules.iter().filter(|r| r.takes() == Some(k.table)).map(|r| r.gone).sum();
    let born: u64 = s.rules.iter().filter(|r| r.bears() == Some(k.table)).map(|r| r.born).sum();
    let worst = s.rules.iter().filter(|r| r.takes() == Some(k.table) && r.gone > 0).max_by_key(|r| r.gone);
    let why = worst.map_or("a script removed them".into(), |r| {
        format!("the rule '{}' took {} of the {gone} that are gone, while {born} were born", r.name, r.gone)
    });
    // Ein Wert, den es gibt, und seine Hälfte und sein Doppeltes: So lässt es sich gleich ausprobieren
    let (key, v) = match s.stage.params.first() {
        Some((p, v)) => (format!("param.{p}"), *v),
        None => (format!("kind.{n}.start"), k.desc.start.max(2) as f32),
    };
    let all = [v * 0.5, v, v * 2.0].map(|v| format!("{v}")).join(",");
    let help = format!("change that rule, or see what saves them with skald sim balance --try {key}={all}");
    let what = if now == 0 { format!("There is no {n} left") } else { format!("Of {:.0} {n} {now} are left", most(k)) };
    Some(format!("{what} because {why}: {help}"))
}
fn full(s: &Sim) -> Option<String> {
    let k = s.kinds.iter().find(|k| k.desc.start > 0 && s.stage.tables[k.table].count() >= k.desc.most)?;
    let (n, most) = (name(s, k), k.desc.most);
    Some(format!(
        "There is no room for another {n} because most in [kind.{n}] is {most}: raise it, or let a rule take some"
    ))
}
