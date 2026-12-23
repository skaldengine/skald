//! Ergebnisse als Text für die Konsole.
use super::{
    count::{Sum, share},
    plan::Plan,
};
use serde_json::Value;
use std::fmt::Write;

fn pc(x: f32) -> String {
    format!("{:3.0} %", x * 100.0)
}
pub fn report(p: &Plan, s: &Sum, label: &str, played: f32, secs: f32, wrong: &[String]) -> String {
    let mut o = String::new();
    let hours = if played > 5400.0 { format!("{:.1} h", played / 3600.0) } else { format!("{:.0} min", played / 60.0) };
    if p.duels() {
        let _ = writeln!(o, "{}{label}: {} fights, {hours} of play in {secs:.1} s", p.name, s.fights);
        duels(&mut o, p, s);
    } else {
        let _ = writeln!(o, "{}{label}: {} matches, {hours} of play in {secs:.1} s", p.name, s.games);
        for (side, n) in &s.sides {
            let k = share(*n, s.games);
            let _ = writeln!(o, "  {side:<16} wins {}  ({} to {})", pc(k.at), pc(k.low), pc(k.high));
        }
        let _ = writeln!(o, "  A match takes {:.0} s on average", s.game_secs / s.games.max(1.0));
        matches(&mut o, s);
    }
    for w in wrong {
        let _ = writeln!(o, "  WRONG {w}");
    }
    o
}
fn duels(o: &mut String, p: &Plan, s: &Sum) {
    let _ = write!(o, "  {:<14}{:>7}  {:<16}", "", "wins", "95 % certain");
    for d in &p.distance {
        let _ = write!(o, "{:>8}", format!("{d} m"));
    }
    let _ = writeln!(o, "{:>9}{:>8}{:>8}", "time", "hits", "head");
    let mut all: Vec<_> = s.weapons.iter().collect();
    all.sort_by(|a, b| (b.1.wins / b.1.fights.max(1.0)).total_cmp(&(a.1.wins / a.1.fights.max(1.0))));
    for (n, w) in all {
        let k = share(w.wins, w.fights);
        let _ = write!(o, "  {n:<14}{:>7}  {:<16}", pc(k.at), format!("{} to {}", pc(k.low), pc(k.high)));
        for d in &p.distance {
            let x = w.by_dist.get(&((d * 100.0) as u32)).filter(|x| x.1 > 0.0);
            let _ = write!(o, "{:>8}", x.map_or("-".into(), |x| pc(x.0 / x.1)));
        }
        let time = if w.time.at().is_nan() { "-".into() } else { format!("{:.2} s", w.time.at()) };
        let (hits, head) = (w.hits / w.shots.max(1.0), w.head / w.kills.max(1.0));
        let _ = writeln!(o, "{time:>9}{:>8}{:>8}", pc(hits), pc(head));
    }
    let _ = writeln!(o, "  One against the other:");
    for ((a, b), (won, n)) in &s.pairs {
        let _ = writeln!(o, "  {a:>14} {} : {} {b}", pc(won / n.max(1.0)), pc(1.0 - won / n.max(1.0)));
    }
    if s.draws > 0.0 {
        let _ = writeln!(o, "  Undecided after {} s: {}", p.limit, pc(s.draws / s.fights.max(1.0)).trim());
    }
}
fn matches(o: &mut String, s: &Sum) {
    let total: f32 = s.weapons.values().map(|w| w.kills).sum();
    let _ = writeln!(o, "  {:<14}{:>9}{:>8}{:>8}{:>10}", "", "kills", "hits", "head", "distance");
    let mut all: Vec<_> = s.weapons.iter().collect();
    all.sort_by(|a, b| b.1.kills.total_cmp(&a.1.kills));
    for (n, w) in all {
        let k = w.kills.max(1.0);
        let (kills, far) = (pc(w.kills / total.max(1.0)), format!("{:.0} m", w.far / k));
        let _ = writeln!(o, "  {n:<14}{kills:>9}{:>8}{:>8}{far:>10}", pc(w.hits / w.shots.max(1.0)), pc(w.head / k));
    }
}
/// `--table`: Sekunden und Treffer bis zum Sieg, wenn alles trifft
pub fn table(v: &Value) -> String {
    let mut o =
        String::from("Seconds from the first to the last necessary shot if every shot hits the body, and hits\n  ");
    let none = vec![];
    let (far, rows) = (v["distance"].as_array().unwrap_or(&none), v["rows"].as_array().unwrap_or(&none));
    let _ = write!(o, "{:<14}", "");
    for d in far {
        let _ = write!(o, "{:>13}", format!("{d} m"));
    }
    for r in rows {
        let _ = write!(o, "\n  {:<14}", r["name"].as_str().unwrap_or(""));
        for c in r["cells"].as_array().unwrap_or(&none) {
            let t = c[0].as_f64().filter(|t| *t >= 0.0);
            let _ = write!(o, "{:>13}", t.map_or("-".into(), |t| format!("{t:.2} s /{:>2}", c[1])));
        }
    }
    o
}
