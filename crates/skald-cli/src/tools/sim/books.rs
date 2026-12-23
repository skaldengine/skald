//! Geld und Waren: Was da ist, muss gleich dem sein, was entstand, minus dem, was verging.
use super::table::{grid, number};
use anyhow::{Result, ensure};
use skald_sim::Sim;

pub fn books(s: &Sim) -> Result<String> {
    let Some(t) = &s.town else { return Ok("Books: only a town has money and goods\n".into()) };
    let all = t.balance(&s.stage);
    let mut rows = vec![["", "there", "expected", "missing"].map(String::from).to_vec()];
    rows.extend(all.iter().map(|f| {
        vec![f.name.clone(), number(f.have as f32), number(f.should as f32), number((f.should - f.have) as f32)]
    }));
    // Spalten sind einfach genau, über Jahre sammelt sich ein kleiner Rest
    let bad: Vec<_> = all
        .iter()
        .filter(|f| (f.have - f.should).abs() > f.have.abs().max(f.should.abs()) * 0.005 + 1.0)
        .map(|f| &f.name[..])
        .collect();
    ensure!(bad.is_empty(), "the books do not balance: {}\n{}", bad.join(", "), grid(&rows));
    let flows: Vec<_> = t.books.flows.iter().map(|(n, v)| format!("{n} {}", number(*v as f32))).collect();
    Ok(format!("\nBooks\n{}Nothing appears or vanishes. Money in and out: {}\n", grid(&rows), flows.join(", ")))
}
