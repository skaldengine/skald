//! Eine Zeile einer Tabelle als lesbare Werte, und die Farben der Übersichten.
use super::{Living, code};
use serde_json::{Map, Value, json};
use skald_sim::{Id, Sim, Table, factory::col as part, table::Type, town::col::*};

/// Alle Felder eines Dings mit Namen. Bezüge werden zu Kennungen
pub fn person(s: &Sim, table: usize, row: usize) -> Map<String, Value> {
    let t = &s.stage.tables[table];
    let mut m = Map::new();
    m.insert("id".into(), json!(code(table, t.id(row))));
    m.insert("kind".into(), json!(t.name));
    for c in 0..t.cols.len() {
        m.insert(t.cols[c].name.clone(), field(s, t, c, row));
    }
    m
}
pub fn field(s: &Sim, t: &Table, c: usize, row: usize) -> Value {
    let col = &t.cols[c];
    match &col.kind {
        Type::Number => json!((col.get(row) as f64 * 1e4).round() / 1e4),
        Type::Flag => json!(t.u(c)[row] != 0),
        Type::Ref(o) => match s.stage.tables[*o].at(Id(t.u(c)[row])) {
            Some(_) => json!(code(*o, Id(t.u(c)[row]))),
            None => Value::Null,
        },
        Type::Choice(w) => json!(w.get(t.u(c)[row] as usize)),
        Type::Whole => match s.factory.as_ref().filter(|_| is_good(s, t, c)) {
            Some(f) => json!((t.u(c)[row] as usize).checked_sub(1).and_then(|g| f.list.goods.get(g))),
            None => json!(t.u(c)[row]),
        },
    }
}
/// Steht hier in einer Fabrik die Nummer einer Ware? Gelesen wird ihr Name
fn is_good(s: &Sim, t: &Table, c: usize) -> bool {
    let parts = &s.stage.tables[part::BELTS..=part::WAGONS];
    parts.iter().any(|p| p.name == t.name) && ["only", "hand", "missing", "good"].contains(&&t.cols[c].name[..])
}
/// Rot über Gelb nach Grün
pub(super) fn ramp(v: f32) -> [f32; 3] {
    let v = v.clamp(0.0, 1.0);
    if v < 0.5 { [0.85, 0.12 + v * 1.3, 0.08] } else { [0.85 - (v - 0.5) * 1.4, 0.75, 0.12] }
}
impl Living {
    /// Farbe eines Hauses in der Übersicht, die gerade offen ist
    pub(super) fn tone(&self, r: usize) -> Option<[f32; 3]> {
        let show = self.show.as_deref()?;
        let (s, t) = (&self.sim.stage, self.sim.town.as_ref()?);
        let h = &s.tables[HOUSES];
        let d = &t.works(s, r).desc;
        const GREY: [f32; 3] = [0.35, 0.35, 0.36];
        Some(match show {
            "mood" => {
                let all = &t.residents[r];
                let sum: f32 = all.iter().map(|p| s.tables[PEOPLE].f(MOOD)[*p as usize]).sum();
                if all.is_empty() { GREY } else { ramp(sum / all.len() as f32) }
            }
            "work" if d.workers > 0 => ramp(h.f(BUSY)[r].min(h.u(STAFF)[r] as f32 / d.workers as f32)),
            "value" => ramp(0.5 + h.f(VALUE)[r]),
            "work" | "traffic" | "zones" => GREY,
            n if n.starts_with("supply:") => {
                let name = &n[7..];
                if d.gives.contains_key(name) {
                    [0.2, 0.5, 1.0]
                } else if d.uses.contains_key(name) {
                    ramp(h.f(SERVED)[r])
                } else {
                    GREY
                }
            }
            _ => return None,
        })
    }
}
