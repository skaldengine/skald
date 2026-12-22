//! `variants`: mehrere Werte für einen Schlüssel ausprobieren und nebeneinander zeigen.
use super::{
    Command,
    args::{Args, Kind::*, may, must},
    set::{parse, set},
    view::view,
};
use crate::{
    dev::Dev,
    engine::{Eye, Img},
    session::Session,
};
use anyhow::Result;
use serde_json::{Value, json};

pub const VARIANTS: Command = Command::new(
    "variants",
    "Try several values for one key and show them on one labelled sheet. The old value is restored afterwards.",
    &[
        must("key", Text, "As for set, for example env.fog or material.gold.a.rough"),
        must("values", List, "Values separated by commas. Colours use semicolons: 1;0.8;0.5,1;1;1"),
        may("cols", Num, "Columns"),
        may("out", Text, "Output file"),
    ],
    variants,
)
.with_view();

fn variants(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let view = view(&s.e, a)?;
    let key = a.need_text("key")?;
    let eye = view.unwrap_or(d.eye);
    let old = set(d, s, key, None)?;
    let evals = s.e.game.replay.evals.clone();
    let mut pics = vec![];
    let mut fail = None;
    for v in a.list("values") {
        if let Err(e) = set(d, s, key, Some(parse(&v))) {
            fail = Some(e);
            break;
        }
        pics.push(labelled(s, &eye, &format!("{key} = {v}"))?);
    }
    // Der alte Wert kommt auch nach einem Fehler zurück
    set(d, s, key, Some(old.clone()))?;
    s.e.game.replay.evals = evals;
    if let Some(e) = fail {
        return Err(e);
    }
    anyhow::ensure!(!pics.is_empty(), "variants: 'values' is empty");
    let cols = a.num("cols").map_or(if pics.len() <= 4 { 2 } else { 3 }, |c| c as u32);
    let p = a.out(&d.dir, "variants.png");
    Img::sheet(&pics.iter().map(|i| i.half(2)).collect::<Vec<_>>(), cols).save(&p)?;
    Ok(json!({"images": [p], "key": key, "restored": old}))
}
/// Bild nur mit der Beschriftung, die Oberfläche des Spiels bleibt unberührt
fn labelled(s: &mut Session, eye: &Eye, text: &str) -> Result<Img> {
    let keep = std::mem::take(&mut s.e.game.world.borrow_mut().ui.items);
    s.e.label(text);
    let i = s.e.settle(eye, 28, true);
    s.e.game.world.borrow_mut().ui.items = keep;
    i
}
