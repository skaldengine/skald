use crate::{Kind, Screen, What};
use std::collections::BTreeMap;
use toml::Value;

fn is_word(name: &str) -> bool {
    let mut all = name.chars();
    all.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && all.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
fn field(name: &str, value: &Value) -> String {
    let value = written(value);
    if is_word(name) { format!("{name} = {value}") } else { format!("[{name:?}] = {value}") }
}
fn written(v: &Value) -> String {
    let braces = |all: Vec<String>| if all.is_empty() { "{}".into() } else { format!("{{ {} }}", all.join(", ")) };
    match v {
        Value::Array(all) => braces(all.iter().map(written).collect()),
        Value::Table(all) => braces(all.iter().map(|(k, v)| field(k, v)).collect()),
        Value::String(t) => format!("{t:?}"),
        v => v.to_string(),
    }
}

impl Screen {
    fn is_in_a_list(&self, block: usize) -> bool {
        let up = self.blocks[block].up;
        up.is_some_and(|up| self.blocks[up].kind == Kind::List || self.is_in_a_list(up))
    }
    pub fn script(&self) -> String {
        let mut calls: BTreeMap<String, String> = BTreeMap::new();
        for u in self.uses().into_iter().filter(|u| u.what == What::Function && u.name != "close") {
            let mut args = match u.key {
                "turned" | "page" => vec!["by"],
                "draw" => vec!["x", "y", "w", "h"],
                _ => vec![],
            };
            if u.block.is_some_and(|b| self.is_in_a_list(b)) {
                args.extend(["item", "index"]);
            }
            calls.entry(u.name).or_insert_with(|| args.join(", "));
        }
        let samples = self.samples(true);
        let name = &self.name;
        if calls.is_empty() && samples.is_empty() {
            return format!("local U = require(\"skald/ui\")\nU.show({name:?}, U.screen({name:?}))\n");
        }
        let mut out = format!("local U = require(\"skald/ui\")\nU.show({name:?}, U.screen({name:?}, {{\n");
        if !samples.is_empty() {
            out += "    values = function()\n        return {\n";
            samples.iter().for_each(|(k, v)| out += &format!("            {},\n", field(k, v)));
            out += "        }\n    end,\n";
        }
        for (name, args) in &calls {
            out += &format!("    {name} = function({args}) end,\n");
        }
        out + "}))\n"
    }
}

#[cfg(test)]
mod tests {
    use crate::read;

    const TEXT: &str = r#"
[screen]
modal = true
page = "turn"

[[block]]
name = "a"
kind = "column"

[[block]]
name = "a/all"
kind = "list"
each = "things"

[[block]]
name = "a/all/one"
kind = "button"
text = "{title}"
on = "take"

[[block]]
name = "a/leave"
kind = "button"
text = "Leave"
on = "close"

[preview]
things = [{ title = "Rope" }]
"#;
    #[test]
    fn a_script_has_every_value_and_function_of_the_file() {
        let out = read("screens/a.toml", TEXT).unwrap().script();
        let want = r#"local U = require("skald/ui")
U.show("a", U.screen("a", {
    values = function()
        return {
            things = { { title = "Rope" } },
        }
    end,
    take = function(item, index) end,
    turn = function(by) end,
}))
"#;
        assert_eq!(out, want);
        let bare = read("screens/b.toml", "[[block]]\nname = \"b\"\nkind = \"rule\"\n").unwrap().script();
        assert_eq!(bare, "local U = require(\"skald/ui\")\nU.show(\"b\", U.screen(\"b\"))\n");
    }
}
