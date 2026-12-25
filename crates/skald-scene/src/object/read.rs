use super::{
    At, Components, Fault, Object, Path, Values,
    block::{Block, Part},
    closest,
    sheet::Sheet,
};
use crate::Scale;
use glam::Vec3;
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    rc::Rc,
};

type Text<'a> = &'a dyn Fn(&str) -> Option<String>;

pub fn read(files: &[&str], text: Text, known: &Components) -> Result<Vec<Object>, Fault> {
    let mut reader = Reader { text, known, done: BTreeMap::new(), open: vec![] };
    let (mut nodes, mut count) = (vec![], BTreeMap::new());
    for file in files {
        let Some(text) = text(file) else { return At::new(file, 1).fail("this file is missing") };
        let sheet = Sheet::read(file, &text, known)?;
        if let Some(root) = sheet.root {
            return root.at.fail("[root] only makes sense in a prefab, a scene has [[object]]");
        }
        reader.stand_all(sheet.blocks, &mut nodes, &mut count)?;
    }
    let mut out: Vec<Object> = Vec::with_capacity(nodes.len());
    let mut places: HashMap<String, usize> = HashMap::new();
    for node in in_order(nodes)? {
        let parent = node.path.rsplit_once('/').and_then(|(p, _)| places.get(p).copied());
        places.insert(node.path.clone(), out.len());
        out.push(finish(node, parent, known)?);
    }
    Ok(out)
}

#[derive(Clone)]
struct Node {
    path: String,
    named: bool,
    prefab: Option<String>,
    part: Part,
    at: At,
    by: At,
}
struct Reader<'a> {
    text: Text<'a>,
    known: &'a Components,
    done: BTreeMap<String, Rc<Vec<Node>>>,
    open: Vec<String>,
}
impl Reader<'_> {
    fn prefab(&mut self, name: &str, at: &At) -> Result<Rc<Vec<Node>>, Fault> {
        if let Some(done) = self.done.get(name) {
            return Ok(done.clone());
        }
        if self.open.iter().any(|o| o == name) {
            return at.fail(format!("the prefab contains itself: {} → {name}", self.open.join(" → ")));
        }
        let file = format!("prefabs/{name}.toml");
        let Some(text) = (self.text)(&file) else {
            return at.fail(format!("there is no prefab '{name}', the file {file} is missing"));
        };
        let sheet = Sheet::read(&file, &text, self.known)?;
        let root = sheet.root.unwrap_or_else(|| Block::new(At::new(&file, 1)));
        if root.name.is_some() {
            return root.at.fail("[root] cannot have a name, every copy brings its own");
        }
        self.open.push(name.into());
        let mut nodes = self.stand(root, String::new())?;
        self.stand_all(sheet.blocks, &mut nodes, &mut BTreeMap::new())?;
        self.open.pop();
        let nodes = Rc::new(in_order(nodes)?);
        self.done.insert(name.into(), nodes.clone());
        Ok(nodes)
    }
    fn stand_all(
        &mut self,
        blocks: Vec<Block>,
        nodes: &mut Vec<Node>,
        count: &mut BTreeMap<String, u32>,
    ) -> Result<(), Fault> {
        for block in blocks {
            let named = block.name.is_some();
            let path = match &block.name {
                Some(name) => name.text().to_string(),
                None => {
                    let word = kind(&block);
                    let n = count.entry(word.clone()).or_default();
                    *n += 1;
                    format!("{word}#{n}")
                }
            };
            let first = nodes.len();
            nodes.extend(self.stand(block, path)?);
            nodes[first].named = named;
        }
        Ok(())
    }
    fn stand(&mut self, block: Block, path: String) -> Result<Vec<Node>, Fault> {
        let Block { at, prefab, part, set, without, .. } = block;
        let Some((name, said)) = prefab else {
            if let Some(at) = set.first().map(|s| &s.1).or(without.first().map(|w| &w.1)) {
                return at.fail("set and without only make sense together with prefab");
            }
            return Ok(vec![Node { path, named: true, prefab: None, part, at: at.clone(), by: at }]);
        };
        let mut nodes = (*self.prefab(&name, &said)?).clone();
        let find = |nodes: &[Node], child: &Path, at: &At| {
            let place = nodes.iter().position(|n| n.path == child.text());
            place.ok_or_else(|| at.fault(no_child(&name, child.text(), nodes)))
        };
        nodes[0].part.lay(part);
        nodes[0].at = at.clone();
        for (child, at, change) in set {
            let place = find(&nodes, &child, &at)?;
            nodes[place].part.lay(change);
        }
        for (child, at) in without {
            find(&nodes, &child, &at)?;
            let below = format!("{child}/");
            nodes.retain(|n| n.path != child.text() && !n.path.starts_with(&below));
        }
        for node in &mut nodes {
            node.by = at.clone();
            node.path = match (path.is_empty(), node.path.is_empty()) {
                (true, _) => std::mem::take(&mut node.path),
                (_, true) => path.clone(),
                _ => format!("{path}/{}", node.path),
            };
        }
        nodes[0].prefab = Some(name);
        Ok(nodes)
    }
}
fn kind(block: &Block) -> String {
    let model = block.part.components.get("model").and_then(|m| m.as_ref()?.get("name")?.value.as_str());
    let word = block.prefab.as_ref().map(|p| p.0.as_str()).or(model).unwrap_or("object");
    word.rsplit('/').next().unwrap_or(word).to_string()
}
fn no_child(prefab: &str, child: &str, nodes: &[Node]) -> String {
    let names: Vec<&str> = nodes.iter().map(|n| n.path.as_str()).filter(|p| !p.is_empty()).collect();
    let near = closest(child, names.iter().copied()).map(|n| format!(", did you mean '{n}'?"));
    format!("'{prefab}' has no '{child}'{}", near.unwrap_or_else(|| format!(", it has {}", names.join(", "))))
}

fn in_order(nodes: Vec<Node>) -> Result<Vec<Node>, Fault> {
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

fn finish(node: Node, parent: Option<usize>, known: &Components) -> Result<Object, Fault> {
    let Node { path, named, prefab, part, at, by } = node;
    let path = Path::new(&path).map_err(|text| by.fault(text))?;
    let mut components = BTreeMap::new();
    for (word, stated) in part.components {
        let Some(stated) = stated else { continue };
        let component = known.find(&word).map_err(|text| by.fault(text))?;
        if let Some(field) = component.missing(&stated) {
            return by.fail(format!("'{path}': {word} needs '{}'", field.name));
        }
        components.insert(word, stated);
    }
    let mut own = part.own;
    let yes = |own: &mut Values, key: &str, plain: bool| take(own, key).and_then(|s| s.0.as_bool()).unwrap_or(plain);
    let tags = take(&mut own, "tags").map(|(v, at)| {
        let tags = Vec::<String>::deserialize(&v);
        tags.map_err(|_| at.fault("tags has to be a list of words: tags = [\"tree\"]"))
    });
    Ok(Object {
        pos: told(
            &mut own,
            "pos",
            Vec3::ZERO,
            |v| skald_2d::de::point(v).ok(),
            "has to be [x, y, z], or [x, y] in 2D",
        )?,
        rot: told(
            &mut own,
            "rot",
            [0.0; 3],
            |v| skald_2d::de::turn(v).ok(),
            "has to be [turn, tilt, roll] in degrees",
        )?,
        scale: told(&mut own, "scale", Vec3::ONE, scale, "has to be one number, two or three")?,
        socket: take(&mut own, "at").and_then(|(v, _)| v.as_str().map(String::from)),
        ground: yes(&mut own, "ground", false),
        active: yes(&mut own, "active", true),
        visible: yes(&mut own, "visible", true),
        save: yes(&mut own, "save", false),
        tags: tags.transpose()?.unwrap_or_default(),
        looks: own,
        path,
        named,
        parent,
        prefab,
        components,
        at,
        by,
    })
}
fn take(own: &mut Values, key: &str) -> Option<(Value, At)> {
    own.remove(key).map(|s| (s.value, s.at))
}
fn told<T>(own: &mut Values, key: &str, plain: T, read: impl Fn(&Value) -> Option<T>, wrong: &str) -> Result<T, Fault> {
    let Some((value, at)) = take(own, key) else { return Ok(plain) };
    read(&value).ok_or_else(|| at.fault(format!("{key} {wrong}")))
}
fn scale(value: &Value) -> Option<Vec3> {
    Scale::deserialize(value).ok().map(Scale::vec)
}
