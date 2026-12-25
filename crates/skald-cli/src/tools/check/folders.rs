use super::Errors;
use skald_core::{assets::Assets, scene::object::closest};
use skald_packages::folders::{Form, Key, Part, Shape, Want};
use toml::{Table, Value};

pub fn folders(a: &Assets, err: &mut Errors) {
    let (forms, wrong) = a.packs.folders();
    err.extend(wrong);
    for form in &forms {
        for name in a.list(&form.dir, "toml") {
            let file = format!("{}/{name}.toml", form.dir);
            match a.toml::<Table>(&file) {
                Ok(t) => err.extend(mistakes(form, &file, &t)),
                Err(e) => {
                    err.insert(format!("{e:#}"));
                }
            }
        }
    }
}
fn mistakes(form: &Form, file: &str, all: &Table) -> Vec<String> {
    let mut out = vec![];
    let below = |k: &str| form.below().iter().any(|p| p.name == k);
    let rest: Table = all.iter().filter(|(k, _)| !below(k)).map(|(k, v)| (k.clone(), v.clone())).collect();
    let names: Vec<&str> = form.below().iter().map(|p| p.name.as_str()).collect();
    table(form, form.top(), file, &rest, &names, &mut out);
    for part in form.below() {
        let Some(v) = all.get(&part.name) else { continue };
        let name = &part.name;
        match (part.shape, v) {
            (Shape::List, Value::Array(rows)) if rows.iter().all(Value::is_table) => {
                for (i, t) in rows.iter().enumerate() {
                    let at = format!("{file}, [[{name}]] no. {}", i + 1);
                    table(form, part, &at, t.as_table().unwrap_or(&Table::new()), &[], &mut out);
                }
            }
            (Shape::Named, Value::Table(own)) if own.values().all(Value::is_table) => {
                for (k, t) in own {
                    let at = format!("{file}, [{name}.{k}]");
                    table(form, part, &at, t.as_table().unwrap_or(&Table::new()), &[], &mut out);
                }
            }
            (Shape::Table, Value::Table(t)) => table(form, part, &format!("{file}, [{name}]"), t, &[], &mut out),
            _ => {
                let label = part.label().replace('*', "<name>");
                out.push(format!("{file}: '{name}' has to be written as a table with the heading {label}"));
            }
        }
    }
    out
}
fn table(form: &Form, part: &Part, at: &str, have: &Table, more: &[&str], out: &mut Vec<String>) {
    for (k, v) in have {
        match part.keys.iter().find(|w| w.name == *k) {
            Some(key) => out.extend(value(key, v).map(|why| format!("{at}: {why}"))),
            None if form.open => {}
            None => {
                let known = || part.keys.iter().map(|w| w.name.as_str()).chain(more.iter().copied());
                let help = match closest(k, known()) {
                    Some(near) => format!("did you mean '{near}'?"),
                    None => format!("possible are {}", known().collect::<Vec<_>>().join(", ")),
                };
                out.push(format!("{at}: there is no key '{k}', {help}"));
            }
        }
    }
    for key in part.keys.iter().filter(|w| w.need && !have.contains_key(&w.name)) {
        out.push(format!("{at}: '{}' is missing, it has to be {}", key.name, key.want.said()));
    }
}
fn value(key: &Key, v: &Value) -> Option<String> {
    let name = &key.name;
    if !key.want.takes(v) {
        return Some(format!("{name} = {v} has to be {}", key.want.said()));
    }
    if key.want == Want::Choice && !v.as_str().is_some_and(|t| key.choice.iter().any(|c| c == t)) {
        return Some(format!("{name} = {v}: possible are {}", key.choice.join(", ")));
    }
    let number = v.as_float().or_else(|| v.as_integer().map(|n| n as f64));
    match (key.range, number) {
        (Some([a, b]), Some(n)) if !(a..=b).contains(&n) => Some(format!("{name} = {v}: possible are {a} to {b}")),
        _ => None,
    }
}
