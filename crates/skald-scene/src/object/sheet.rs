use super::{
    At, Components, Fault, Path, Stated, Values,
    block::{Block, Part},
    closest, look, own,
};
use crate::file::File;
use serde::Deserialize;
use serde_json::Value;
use toml::{
    Spanned,
    de::{DeTable, DeValue, ValueDeserializer},
};

type Given<'t> = Spanned<DeValue<'t>>;

pub(super) struct Sheet {
    pub root: Option<Block>,
    pub blocks: Vec<Block>,
}
impl Sheet {
    pub fn read(name: &str, text: &str, known: &Components) -> Result<Self, Fault> {
        let r = Reader { file: File::new(name, text), known };
        let table = DeTable::parse(text).map_err(|e| {
            let start = e.span().map_or(0, |s| s.start);
            r.at(start).fault(e.message())
        })?;
        let mut sheet = Self { root: None, blocks: vec![] };
        for (key, value) in table.into_inner() {
            let at = r.at(key.span().start);
            match &**key.get_ref() {
                "root" => sheet.root = Some(r.block(table_of("[root]", value, &at)?, at)?),
                "object" => {
                    let DeValue::Array(list) = value.into_inner() else {
                        return at.fail("write [[object]] with two brackets, there can be several");
                    };
                    for one in list {
                        let at = r.at(one.span().start);
                        sheet.blocks.push(r.block(table_of("[[object]]", one, &at)?, at)?);
                    }
                }
                other => return at.fail(format!("'{other}' is not an [[object]]")),
            }
        }
        Ok(sheet)
    }
}

struct Reader<'t> {
    file: File<'t>,
    known: &'t Components,
}
impl Reader<'_> {
    fn at(&self, start: usize) -> At {
        At { file: self.file.name.clone(), line: self.file.line(start) }
    }
    fn block(&self, table: DeTable<'_>, at: At) -> Result<Block, Fault> {
        let mut block = Block::new(at);
        for (key, value) in table {
            let (key, at) = (key.get_ref().to_string(), self.at(key.span().start));
            match key.as_str() {
                "name" => block.name = Some(path(&text(&key, value, &at)?, &at)?),
                "prefab" => block.prefab = Some((text(&key, value, &at)?, at)),
                "without" => {
                    let DeValue::Array(list) = value.into_inner() else {
                        return at.fail("without has to be a list of names: without = [\"lamp\"]");
                    };
                    for name in list {
                        block.without.push((path(&text(&key, name, &at)?, &at)?, at.clone()));
                    }
                }
                "set" => {
                    for (name, change) in table_of("set", value, &at)? {
                        let at = self.at(name.span().start);
                        let name = path(name.get_ref(), &at)?;
                        let change = table_of(&format!("set.\"{name}\""), change, &at)?;
                        let part = self.part(&name, change)?;
                        block.set.push((name, at, part));
                    }
                }
                _ => self.key(&mut block.part, key, value, at)?,
            }
        }
        Ok(block)
    }
    fn part(&self, name: &Path, table: DeTable<'_>) -> Result<Part, Fault> {
        let mut part = Part::default();
        for (key, value) in table {
            let (key, at) = (key.get_ref().to_string(), self.at(key.span().start));
            match key.as_str() {
                "set" => return at.fail(format!("write the whole path in one place: set.\"{name}/child\"")),
                "name" | "prefab" | "without" => {
                    return at.fail(format!("set.\"{name}\" cannot change '{key}', only the prefab itself can"));
                }
                _ => self.key(&mut part, key, value, at)?,
            }
        }
        Ok(part)
    }
    fn key(&self, part: &mut Part, key: String, value: Given<'_>, at: At) -> Result<(), Fault> {
        if let Some(field) = own().field(&key).or(look().field(&key)) {
            let value = field.read(&key, plain(value, &at)?).map_err(|text| at.fault(text))?;
            part.own.insert(key, Stated { value, at });
            return Ok(());
        }
        let component = match self.known.find(&key) {
            Ok(component) => component,
            Err(_) if !value.get_ref().is_table() && self.is_new(&key) => return at.fail(self.unknown(&key)),
            Err(text) => return at.fail(text),
        };
        let word = self.known.word(component);
        if !value.get_ref().is_table() {
            let stated = component.read_short(plain(value, &at)?, &at)?;
            part.components.insert(word, stated);
            return Ok(());
        }
        let mut stated = Values::new();
        for (key, value) in table_of(&word, value, &at)? {
            let at = self.at(key.span().start);
            stated.insert(key.get_ref().to_string(), component.read(key.get_ref(), plain(value, &at)?, &at)?);
        }
        part.components.insert(word, Some(stated));
        Ok(())
    }
    fn is_new(&self, key: &str) -> bool {
        self.known.iter().all(|c| c.name != key)
    }
    fn unknown(&self, key: &str) -> String {
        let keys = own().fields.iter().chain(&look().fields).map(|f| f.name.as_str());
        let all = keys.chain(["name", "prefab", "set", "without"]).chain(self.known.iter().map(|c| c.name.as_str()));
        match closest(key, all) {
            Some(near) => format!("an object has no key '{key}', did you mean '{near}'?"),
            None => format!("an object has no key '{key}', and there is no component with this name"),
        }
    }
}
fn table_of<'t>(what: &str, value: Given<'t>, at: &At) -> Result<DeTable<'t>, Fault> {
    match value.into_inner() {
        DeValue::Table(table) => Ok(table),
        _ => at.fail(format!("{what} has to be a table")),
    }
}
fn text(key: &str, value: Given<'_>, at: &At) -> Result<String, Fault> {
    let text = value.get_ref().as_str().map(String::from);
    text.ok_or_else(|| at.fault(format!("{key} has to be a text")))
}
fn path(text: &str, at: &At) -> Result<Path, Fault> {
    Path::new(text).map_err(|text| at.fault(text))
}
fn plain(value: Given<'_>, at: &At) -> Result<Value, Fault> {
    Value::deserialize(ValueDeserializer::from(value)).map_err(|e| at.fault(e.message()))
}
