use super::{Fault, closest, read::Node};
use std::collections::HashMap;

pub(super) fn in_order(nodes: Vec<Node>) -> Result<Vec<Node>, Fault> {
    let mut places: HashMap<&str, usize> = HashMap::with_capacity(nodes.len());
    for (i, node) in nodes.iter().enumerate() {
        if let Some(old) = places.insert(&node.path, i) {
            let first = &nodes[old].by;
            return node.by.fail(format!("the name '{}' is used twice, the first time in {first}", node.path));
        }
    }
    let (mut below, mut open) = (vec![vec![]; nodes.len()], vec![]);
    for (i, node) in nodes.iter().enumerate() {
        let parent = node.path.rsplit_once('/').map_or("", |(p, _)| p);
        match places.get(parent) {
            Some(p) if *p != i => below[*p].push(i),
            None if !parent.is_empty() => return node.by.fail(orphan(&node.path, parent, places.keys().copied())),
            _ => open.push(i),
        }
    }
    open.reverse();
    let mut order = Vec::with_capacity(nodes.len());
    while let Some(i) = open.pop() {
        order.push(i);
        open.extend(below[i].iter().rev());
    }
    let mut all: Vec<Option<Node>> = nodes.into_iter().map(Some).collect();
    Ok(order.into_iter().filter_map(|i| all[i].take()).collect())
}
fn orphan<'a>(path: &str, parent: &str, all: impl Iterator<Item = &'a str>) -> String {
    let mut all: Vec<&str> = all.filter(|p| *p != path).collect();
    all.sort_unstable();
    let mut above = std::iter::successors(Some(parent), |p| p.rsplit_once('/').map(|(up, _)| up));
    let above = above.find(|p| all.binary_search(p).is_ok());
    let to = closest(parent, all.iter().copied()).or(above).unwrap_or("OTHER");
    format!(
        "'{path}' has no parent, there is no object '{parent}'. Create it, or run: skald object move {path} --to {to}"
    )
}
