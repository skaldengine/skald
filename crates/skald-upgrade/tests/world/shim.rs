use skald_scene::{
    COLUMNS, FLAT_COLUMNS,
    flat2d::de,
    object::{Component, Components, Field, look, own},
};
use std::collections::{BTreeMap, BTreeSet};
use toml::{Table, Value};

pub const VALUE: &str = "value";
type Found = BTreeMap<String, BTreeSet<String>>;

pub fn objects(text: &str) -> Result<Table, String> {
    let mut all: Table = text.parse().map_err(|e| format!("{e}"))?;
    let mut list = match all.remove("object") {
        Some(Value::Array(list)) => list,
        _ => vec![],
    };
    if let Some(Value::Array(places)) = all.remove("place") {
        for place in places {
            list.extend(rows(place.as_table().ok_or("a place is no table")?)?);
        }
    }
    Ok(Table::from_iter([("object".to_string(), Value::Array(list))]))
}
fn rows(place: &Table) -> Result<Vec<Value>, String> {
    let word = |key: &str| place.get(key).and_then(Value::as_str);
    let flat = place.contains_key("sprite") || place.contains_key("body2d");
    let columns = word("columns").unwrap_or(if flat { FLAT_COLUMNS } else { COLUMNS });
    let columns: Vec<&str> = columns.split_whitespace().collect();
    let mut all = vec![];
    for line in word("rows").unwrap_or_default().lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let mut one = place.clone();
        ["rows", "columns", "group"].iter().for_each(|k| drop(one.remove(*k)));
        if let Some(name) = word("name").filter(|n| !n.is_empty()) {
            one.insert("name".into(), format!("{name}{}", all.len() + 1).into());
        }
        let rot = place.get("rot").map(|r| de::turn(r.clone()).map_err(|e| e.to_string())).transpose()?;
        let (mut pos, mut rot, mut scale) = ([0.0f64; 3], rot.unwrap_or_default().map(f64::from), None);
        for (column, value) in columns.iter().zip(line.split_whitespace()) {
            if *column == "model" {
                one.insert("model".into(), value.into());
                continue;
            }
            let v: f64 = value.parse().map_err(|e| format!("{value}: {e}"))?;
            match *column {
                "x" => pos[0] = v,
                "y" => pos[1] = v,
                "z" => pos[2] = v,
                "yaw" => rot[0] = v,
                "pitch" => rot[1] = v,
                "roll" => rot[2] = v,
                "scale" => scale = Some([v; 3]),
                "scale_x" => scale.get_or_insert([1.0; 3])[0] = v,
                "scale_y" => scale.get_or_insert([1.0; 3])[1] = v,
                "scale_z" => scale.get_or_insert([1.0; 3])[2] = v,
                "snow" | "glow" => drop(one.insert((*column).into(), v.into())),
                _ => {}
            }
        }
        let list = |v: [f64; 3]| Value::Array(v.map(Value::from).to_vec());
        one.insert("pos".into(), list(pos));
        one.insert("rot".into(), list(rot));
        if let Some(scale) = scale {
            one.insert("scale".into(), list(scale));
        }
        all.push(Value::Table(one));
    }
    Ok(all)
}

pub fn components<'a>(texts: impl Iterator<Item = &'a Table>) -> Result<Components, String> {
    let mut found = Found::new();
    for list in texts.filter_map(|t| t.get("object")?.as_array()) {
        list.iter().filter_map(Value::as_table).for_each(|o| gather(o, &mut found));
    }
    let mut all = Components::default();
    let field = |name: &String| Field { name: name.clone(), ..Default::default() };
    for one in Components::engine().iter() {
        let mut one = one.clone();
        found.remove(&one.name);
        if one.name == "light" {
            one.fields.push(field(&"pos".into()));
        }
        all.add(one)?;
    }
    for (name, keys) in found {
        let fields = keys.iter().map(field).collect();
        all.add(Component { name, main: Some(VALUE.into()), fields, ..Default::default() })?;
    }
    Ok(all)
}
fn gather(object: &Table, found: &mut Found) {
    for (key, value) in object {
        if key == "set" {
            value.as_table().into_iter().flatten().filter_map(|c| c.1.as_table()).for_each(|c| gather(c, found));
            continue;
        }
        let known = ["name", "prefab", "without"].contains(&key.as_str()) || own().field(key).is_some();
        if known || look().field(key).is_some() {
            continue;
        }
        let keys = found.entry(key.clone()).or_insert_with(|| BTreeSet::from([VALUE.to_string()]));
        keys.extend(value.as_table().into_iter().flat_map(|t| t.keys().cloned()));
    }
}
