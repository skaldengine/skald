//! Geld und Waren: Was da ist, muss gleich dem sein, was entstand, minus dem, was verging.
use super::table::{grid, number};
use anyhow::{Result, ensure};
use skald_sim::Sim;

pub fn books(s: &Sim) -> Result<String> {
    if s.factory.is_some() {
        return factory(s);
    }
    let Some(t) = &s.town else { return Ok("Books: only a town and a factory have goods\n".into()) };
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
/// Was auf Bändern, in Maschinen, Rohren und Wagen liegt, gegen das, was entstand und verging. Weniger darf es sein:
/// Wer etwas abreißt, verliert, was darin war
fn factory(s: &Sim) -> Result<String> {
    let all = s.factory.as_ref().map(|f| f.balance(&s.stage)).unwrap_or_default();
    let mut rows = vec![["", "there", "expected", "gone"].map(String::from).to_vec()];
    rows.extend(
        all.iter().map(|(n, have, should)| {
            vec![n.clone(), have.to_string(), should.to_string(), (should - have).to_string()]
        }),
    );
    let bad: Vec<_> = all.iter().filter(|b| b.1 > b.2).map(|b| &b.0[..]).collect();
    ensure!(bad.is_empty(), "goods appear from nothing: {}\n{}", bad.join(", "), grid(&rows));
    Ok(format!(
        "\nBooks\n{}Nothing appears from nothing. What is gone was in parts that were taken down\n",
        grid(&rows)
    ))
}
