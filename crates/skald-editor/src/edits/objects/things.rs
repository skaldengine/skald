use skald_edit::{Item, Project, Value};

pub const SEEN: [&str; 4] = ["model", "character", "sprite", "car"];

pub fn component(p: &Project, item: Item, name: &str) -> Option<Value> {
    let (all, i) = p.object_at(item)?;
    p.object_values(&all, i).components().get(name).cloned().map(Value::Object)
}
pub fn has(p: &Project, item: Item, name: &str) -> bool {
    p.object_at(item).is_some_and(|(all, i)| p.object_values(&all, i).has(name))
}
pub fn wheels_below(p: &Project, item: Item) -> Vec<Item> {
    let Some((all, i)) = p.object_at(item) else { return vec![] };
    if !p.object_values(&all, i).has("vehicle") {
        return vec![];
    }
    let (mut open, mut out) = (vec![i], vec![]);
    while let Some(at) = open.pop() {
        open.extend(all.below(at).iter().rev());
        if p.object_values(&all, at).has("wheel") {
            out.extend(p.object_item(&all, at));
        }
    }
    out
}
pub fn shows(p: &Project, item: Item) -> bool {
    let Some((all, i)) = p.object_at(item) else { return false };
    let mut open = vec![i];
    while let Some(at) = open.pop() {
        let values = p.object_values(&all, at);
        if SEEN.iter().any(|k| values.has(k)) {
            return true;
        }
        open.extend(all.below(at));
    }
    false
}
pub fn is_empty(p: &Project, item: Item) -> bool {
    p.object_at(item)
        .is_some_and(|(all, i)| all.below(i).is_empty() && p.object_values(&all, i).components().is_empty())
}
pub fn seen_and_lit(p: &Project, file: &str) -> (Vec<Item>, Vec<(Item, String, Value)>) {
    let (mut seen, mut lit) = (vec![], vec![]);
    let Some(all) = p.objects(file).filter(|all| !all.is_old()) else { return (seen, lit) };
    for i in 0..all.len() {
        let values = p.object_values(&all, i);
        let Some(item) = p.object_item(&all, i) else { continue };
        if SEEN.iter().any(|k| values.has(k)) {
            seen.push(item);
        }
        if let Some(light) = values.components().get("light") {
            lit.push((item, all.path(i).to_string(), Value::Object(light.clone())));
        }
    }
    (seen, lit)
}
