use super::{
    At, Components, Fault, Object, Path, Stated,
    block::{Block, Part, Rows},
    closest,
    finish::finish,
    form::{Form, check_rest, form},
    order::in_order,
    sheet::{Sheet, table_in},
};
use crate::{EntityDesc, PlaceDesc, Scale, ThingKind, file::File};
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::{BTreeMap, HashMap},
    rc::Rc,
    sync::Arc,
};
use toml::de::DeTable;

type Text<'a> = &'a dyn Fn(&str) -> Option<String>;
pub(super) const ROOT: &str = "root";

pub fn read(files: &[&str], text: Text, known: &Components) -> Result<Vec<Object>, Fault> {
    let mut sheets = vec![];
    for name in files {
        let Some(text) = text(name) else { return At::new(name, 1).fail("this file is missing") };
        let file = File::new(name, &text);
        let mut table = table_in(&file, &text)?;
        if form(&file, &table)? == Form::Old {
            return At::new(name, 1).fail("this file is still in the old form. Write its things as [[object]]");
        }
        let sheet = Sheet::take(&file, &mut table, known)?;
        check_rest(&file, &table, false)?;
        sheets.push(sheet);
    }
    Reader::new(text, known).scene(sheets)
}

#[derive(Clone)]
pub(super) struct Node {
    pub path: String,
    pub named: bool,
    pub prefab: Option<String>,
    pub part: Part,
    pub at: At,
    pub by: At,
}
#[derive(Default)]
pub(super) struct Model {
    nodes: Vec<Node>,
    pub places: Vec<Rows>,
    pub base: Option<String>,
    pub old: bool,
    flat: bool,
}
pub(super) struct Reader<'a> {
    text: Text<'a>,
    known: &'a Components,
    done: BTreeMap<String, Rc<Model>>,
    open: Vec<String>,
    marks: HashMap<At, (ThingKind, u32)>,
    pub places: Vec<Rows>,
}
type Count = BTreeMap<String, u32>;

impl<'a> Reader<'a> {
    pub fn new(text: Text<'a>, known: &'a Components) -> Self {
        Self { text, known, done: BTreeMap::new(), open: vec![], marks: HashMap::new(), places: vec![] }
    }
    pub fn scene(&mut self, sheets: Vec<Sheet>) -> Result<Vec<Object>, Fault> {
        let (mut nodes, mut count) = (vec![], Count::new());
        for sheet in sheets {
            if let Some(root) = sheet.root {
                return root.at.fail("[root] only makes sense in a prefab, a scene has [[object]]");
            }
            self.stand_all(sheet.blocks, &mut nodes, &mut count)?;
            let rest = self.stand_rows(sheet.places, &mut nodes, &mut count)?;
            self.places.extend(rest);
        }
        self.finish_all(nodes)
    }
    pub fn alone(&mut self, prefab: &str) -> Result<Vec<Object>, Fault> {
        let at = At::new(&format!("prefabs/{prefab}.toml"), 1);
        let block = Block { prefab: Some((prefab.into(), at.clone())), ..Block::new(at) };
        let nodes = self.stand(block, ROOT.into())?;
        self.finish_all(nodes)
    }
    pub fn model(&self, prefab: &str) -> Option<Rc<Model>> {
        self.done.get(prefab).cloned()
    }
    pub fn mark(&self, at: &At) -> (ThingKind, u32) {
        self.marks.get(at).copied().unwrap_or((ThingKind::Object, 0))
    }
    pub fn shared(&self, rows: &Rows) -> Result<Object, Fault> {
        let (part, at) = (rows.block.part.clone(), rows.block.at.clone());
        let node = Node { path: "place".into(), named: false, prefab: None, part, at: at.clone(), by: at };
        finish(node, None, self.known)
    }
    fn finish_all(&self, nodes: Vec<Node>) -> Result<Vec<Object>, Fault> {
        let mut out: Vec<Object> = Vec::with_capacity(nodes.len());
        let mut places: HashMap<String, usize> = HashMap::with_capacity(nodes.len());
        for node in in_order(nodes)? {
            let parent = node.path.rsplit_once('/').and_then(|(p, _)| places.get(p).copied());
            places.insert(node.path.clone(), out.len());
            out.push(finish(node, parent, self.known)?);
        }
        Ok(out)
    }
    fn prefab(&mut self, name: &str, at: &At) -> Result<Rc<Model>, Fault> {
        if let Some(done) = self.done.get(name) {
            return Ok(done.clone());
        }
        if self.open.iter().any(|o| o == name) {
            return at.fail(format!("the prefab contains itself: {} → {name}", self.open.join(" → ")));
        }
        let path = format!("prefabs/{name}.toml");
        let Some(text) = (self.text)(&path) else {
            return at.fail(format!("there is no prefab '{name}', the file {path} is missing"));
        };
        let file = File::new(&path, &text);
        let mut table = table_in(&file, &text)?;
        let model = if form(&file, &table)? == Form::Old {
            let at = At::new(&path, 1);
            let node =
                Node { path: String::new(), named: true, prefab: None, part: Part::default(), at: at.clone(), by: at };
            Model { nodes: vec![node], old: true, flat: is_flat(&table), ..Default::default() }
        } else {
            let sheet = Sheet::take(&file, &mut table, self.known)?;
            check_rest(&file, &table, true)?;
            self.build(name, sheet)?
        };
        let model = Rc::new(model);
        self.done.insert(name.into(), model.clone());
        Ok(model)
    }
    fn build(&mut self, name: &str, sheet: Sheet) -> Result<Model, Fault> {
        let root = sheet.root.unwrap_or_else(|| Block::new(At::new(&format!("prefabs/{name}.toml"), 1)));
        if root.name.is_some() {
            return root.at.fail("[root] cannot have a name, every copy brings its own");
        }
        let (base, mut count) = (root.prefab.as_ref().map(|p| p.0.clone()), Count::new());
        self.open.push(name.into());
        let mut nodes = self.stand(root, String::new())?;
        self.stand_all(sheet.blocks, &mut nodes, &mut count)?;
        let places = self.stand_rows(sheet.places, &mut nodes, &mut count)?;
        self.open.pop();
        let nodes = in_order(nodes)?;
        let is_flat = |n: &Node| ["sprite", "body2d"].iter().any(|c| n.part.components.contains_key(*c));
        Ok(Model { flat: nodes.iter().any(is_flat), nodes, places, base, old: false })
    }
    fn stand_rows(&mut self, all: Vec<Rows>, nodes: &mut Vec<Node>, count: &mut Count) -> Result<Vec<Rows>, Fault> {
        let mut plain = vec![];
        for rows in all {
            self.marks.insert(rows.block.at.clone(), (ThingKind::Place, rows.nr));
            let Some((name, said)) = rows.block.prefab.clone() else {
                if let Some(at) = rows.block.changes_at() {
                    return at.fail("set and without only make sense together with prefab");
                }
                plain.push(rows);
                continue;
            };
            let flat = self.prefab(&name, &said)?.flat;
            let copies = copies(rows, flat, |at, nr| drop(self.marks.insert(at, (ThingKind::Place, nr))))?;
            self.stand_blocks(copies, nodes, count)?;
        }
        Ok(plain)
    }
    fn stand_all(&mut self, blocks: Vec<Block>, nodes: &mut Vec<Node>, count: &mut Count) -> Result<(), Fault> {
        for (nr, block) in blocks.iter().enumerate() {
            self.marks.insert(block.at.clone(), (ThingKind::Object, nr as u32));
        }
        self.stand_blocks(blocks, nodes, count)
    }
    fn stand_blocks(&mut self, blocks: Vec<Block>, nodes: &mut Vec<Node>, count: &mut Count) -> Result<(), Fault> {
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
        if block.prefab.is_none()
            && let Some(at) = block.changes_at()
        {
            return at.fail("set and without only make sense together with prefab");
        }
        let Block { at, prefab, part, set, without, .. } = block;
        let Some((name, said)) = prefab else {
            return Ok(vec![Node { path, named: true, prefab: None, part, at: at.clone(), by: at }]);
        };
        let model = self.prefab(&name, &said)?;
        if let Some(at) = set.first().map(|s| &s.1).or(without.first().map(|w| &w.1)).filter(|_| model.old) {
            return at.fail(format!(
                "'{name}' is still in the old form, so set and without cannot reach into it. Write it with [root]"
            ));
        }
        let mut nodes = model.nodes.clone();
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
fn is_flat(table: &DeTable<'_>) -> bool {
    let lists = ["entity", "place"].iter().filter_map(|k| table.get(*k)?.get_ref().as_array());
    let mut things = lists.flat_map(|l| l.iter()).filter_map(|t| t.get_ref().as_table());
    things.any(|t| t.contains_key("sprite") || t.contains_key("body"))
}
fn copies(rows: Rows, flat: bool, mut mark: impl FnMut(At, u32)) -> Result<Vec<Block>, Fault> {
    let Rows { nr, block, columns, text, first } = rows;
    let own = |key: &str| block.part.own.get(key).map(|s| &s.value);
    if let Some(pos) = block.part.own.get("pos") {
        return pos.at.fail("write either pos or rows, not both");
    }
    let mut base = EntityDesc { ground: own("ground") == Some(&json!(true)), ..Default::default() };
    if let Some(rot) = own("rot") {
        let wrong = |_| block.at.fault("rot has to be [turn, tilt, roll] in degrees");
        base.rot = skald_2d::de::turn(rot).map_err(wrong)?;
    }
    if let Some(scale) = own("scale") {
        base.scale =
            Scale::deserialize(scale).map_err(|_| block.at.fault("scale has to be one number, two or three"))?;
    }
    base.sprite = flat.then(Default::default);
    let list = PlaceDesc::new(base, columns.as_deref(), &text, first);
    let list = list.map_err(|e| block.at.fault(format!("[[place]] {e}")))?;
    let one = |(i, row): (usize, &crate::Row)| {
        let at = At { file: Arc::clone(&block.at.file), line: row.line };
        mark(at.clone(), nr);
        let mut copy = Block { at: at.clone(), ..block.clone() };
        if let Some(name) = &block.name {
            copy.name = Some(Path::new(&format!("{name}{}", i + 1)).map_err(|text| at.fault(text))?);
        }
        let own = [("pos", json!(row.pos)), ("rot", json!(row.rot)), ("scale", json!(row.scale))];
        for (key, value) in own {
            copy.part.own.insert(key.into(), Stated { value, at: at.clone() });
        }
        Ok(copy)
    };
    list.rows.iter().enumerate().map(one).collect()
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
