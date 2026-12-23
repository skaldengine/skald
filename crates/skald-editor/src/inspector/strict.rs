//! Eingaben, die nur bestimmte Werte annehmen: ganze Zahlen, und eine Auswahl zwischen Werten verschiedener Art.
use super::{
    form::Change,
    value::{choice, typed},
};
use egui::Ui;
use skald_edit::Value;

/// Nur ganze Zahlen ab `least`, auch in Listen
pub fn whole(c: Change, least: i32) -> Change {
    match c {
        Change::All(v) => Change::All(round(v, least)),
        Change::Each(v) => Change::Each(v.into_iter().map(|v| round(v, least)).collect()),
    }
}
fn round(v: Value, least: i32) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.into_iter().map(|v| round(v, least)).collect()),
        Value::Number(n) => Value::from((n.as_f64().unwrap_or(0.0).round() as i64).max(least as i64)),
        v => v,
    }
}
/// `all`: wie ein Wert heißt und wie er im Text steht
pub fn either(ui: &mut Ui, all: &[(&str, &str)], now: &Value, same: bool) -> Option<Change> {
    let names: Vec<&str> = all.iter().map(|a| a.0).collect();
    let other = now.to_string();
    let name = all.iter().find(|a| typed(a.1) == *now).map_or(other.as_str(), |a| a.0);
    match choice(ui, &names, name, same)? {
        Change::All(Value::String(t)) => all.iter().find(|a| a.0 == t).map(|a| Change::All(typed(a.1))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    #[test]
    fn points_of_a_picture_stay_whole() {
        let one = |v: Value, least| match whole(Change::All(v), least) {
            Change::All(v) => v,
            Change::Each(_) => unreachable!(),
        };
        assert_eq!(one(json!([15.6, -3.2]), 0), json!([16, 0]));
        assert_eq!(one(json!([[1.4, 2], [0, 0.5]]), 0), json!([[1, 2], [0, 1]]));
        assert_eq!((one(json!(-3.7), i32::MIN), one(json!("a"), 0)), (json!(-4), json!("a")));
    }
}
