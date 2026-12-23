//! `sim`: zählen, suchen und Zeitreihen lesen.
use super::{
    R,
    error::{bad, err},
    sim::{SimU, living},
};
use crate::sim::{Living, code};
use mlua::UserDataMethods;
use skald_sim::Ask;

pub(super) fn questions<M: UserDataMethods<SimU>>(m: &mut M) {
    m.add_method("count", |lua, _, (kind, when): (String, Option<String>)| {
        living(lua, |l, _| ask(l, "count", &kind, None, when.as_deref()))
    });
    for how in ["sum", "mean", "most", "least"] {
        m.add_method(how, move |lua, _, (kind, value, when): (String, String, Option<String>)| {
            living(lua, |l, _| ask(l, how, &kind, Some(&value), when.as_deref()))
        });
    }
    // Eine ganze Frage als Text, wie in [series]
    m.add_method("ask", |lua, _, text: String| {
        living(lua, |l, _| {
            let a = Ask::read(&l.sim.stage, &text).map_err(err)?;
            Ok(l.sim.stage.ask(&a))
        })
    });
    m.add_method("find", |lua, _, (kind, when, n): (String, Option<String>, Option<usize>)| {
        living(lua, |l, _| {
            let a = Ask::new(&l.sim.stage, "count", &kind, None, when.as_deref()).map_err(err)?;
            let s = &mut l.sim.stage;
            let rows = s.find(&a, n.unwrap_or(100));
            Ok(rows.into_iter().map(|r| code(a.table, s.tables[a.table].id(r))).collect::<Vec<_>>())
        })
    });
    m.add_method("last", |lua, _, n: String| living(lua, |l, _| Ok(l.sim.series.last(&n))));
    // Werte, Stunden zwischen zweien und wie viele ältere fehlen
    m.add_method("series", |lua, _, (n, most): (String, Option<usize>)| {
        living(lua, |l, _| match l.sim.series.get(&n) {
            Some(v) => {
                let skip = v.len().saturating_sub(most.unwrap_or(usize::MAX));
                Ok((v[skip..].to_vec(), l.sim.series.hours(), skip))
            }
            // Vor der ersten vollen Stunde steht noch nichts da
            None if l.sim.series.names().next().is_none() => Ok((vec![], 1, 0)),
            None => {
                let all = l.sim.series.names().cloned().collect::<Vec<_>>().join(", ");
                bad(format!("there is no series '{n}'. Known: {all}"))
            }
        })
    });
}
fn ask(l: &mut Living, how: &str, kind: &str, value: Option<&str>, when: Option<&str>) -> R<f64> {
    // Alle zählen: Das weiß die Tabelle, und jede Anzeige fragt es in jedem Bild
    if let ("count", None) = (how, when) {
        let t = l.sim.table(kind).map_err(err)?;
        return Ok(l.sim.stage.tables[t].count() as f64);
    }
    let a = Ask::new(&l.sim.stage, how, kind, value, when).map_err(err)?;
    Ok(l.sim.stage.ask(&a))
}
