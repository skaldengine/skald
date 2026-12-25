use super::{
    Block, Path,
    lines::{self, Style},
    scan::{Row, line},
};
use crate::{ThingId, schema::equal};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value};

impl Block {
    pub fn write(&mut self, path: &Path, value: Option<&Value>, style: Style) -> Result<()> {
        let want = wanted(self.values(), path.parts(), value);
        let fits = |b: &Self| match value {
            Some(_) => equal(b.values(), &want),
            None => equal(&bare(b.values()), &bare(&want)),
        };
        let mut new = self.clone();
        if let Ok(text) = lines::write(&self.to_text(), path, value, style) {
            new.renew(&text);
        }
        if !fits(&new) {
            new = self.clone();
            new.set(path, value)?;
        }
        ensure!(fits(&new), "'{}' cannot be changed here, change it in the text", path.parts().join("."));
        *self = new;
        Ok(())
    }
    pub fn rename(&mut self, from: &[String], to: &[String]) -> Result<()> {
        let Some(value) = from.iter().try_fold(self.values(), |v, k| v.get(k)).cloned() else { return Ok(()) };
        let want = bare(&wanted(&wanted(self.values(), from, None), to, Some(&value)));
        let mut new = self.clone();
        new.renew(&lines::renamed(&self.to_text(), from, to)?);
        if !equal(&bare(new.values()), &want) {
            new = self.clone();
            new.set(&Path::from(from), None)?;
            new.set(&Path::from(to), Some(&value))?;
        }
        *self = new;
        Ok(())
    }
    pub fn is_object(&self) -> bool {
        !self.is_plain() && (self.list && self.key == "object" || !self.list && self.key == "root")
    }
    pub fn may_copy(&self) -> bool {
        self.is_object() || self.list && matches!(self.key.as_str(), "prefab" | "place")
    }
    pub fn turned(&self, id: ThingId, key: &str, list: bool) -> Result<Self> {
        let text = self.to_text();
        let (mut out, mut at) = (String::with_capacity(text.len()), 0);
        while at < text.len() {
            let (row, end) = line(&text, at);
            let whole = &text[at..end];
            let start = whole.len() - whole.trim_start().len();
            match row {
                Row::Header { path, .. } if Path::parse(path)?.parts().len() == 1 => {
                    let rest = whole[start..].trim_start_matches('[');
                    let rest = rest[path.len()..].trim_start_matches(']');
                    let head = if list { format!("[[{key}]]") } else { format!("[{key}]") };
                    out = format!("{}{head}{rest}", &whole[..start]);
                }
                Row::Header { path, .. } => {
                    let below = path.trim_start().strip_prefix(self.key.as_str()).context("a header with quotes")?;
                    let marks = whole[start..].len() - whole[start..].trim_start_matches('[').len();
                    let front = start + marks;
                    out += &format!("{}{key}{below}{}", &whole[..front], &whole[front + path.len()..]);
                }
                _ => out += whole,
            }
            at = end;
        }
        Ok(Self::new(id, key, list, &out))
    }
    pub fn without_notes(&mut self) {
        let text = self.to_text();
        let (mut out, mut at, mut inside) = (String::with_capacity(text.len()), 0, false);
        while at < text.len() {
            let (row, end) = line(&text, at);
            if !inside || !matches!(row, Row::Comment) {
                out += &text[at..end];
            }
            inside |= matches!(row, Row::Header { .. });
            at = end;
        }
        self.renew(&out);
    }
    pub fn line_of(&self, way: &[String]) -> usize {
        lines::line_of(&self.to_text(), way).unwrap_or_else(|| self.above())
    }
}
fn wanted(old: &Value, way: &[String], new: Option<&Value>) -> Value {
    let Some((first, rest)) = way.split_first() else { return new.cloned().unwrap_or_default() };
    if let Some(mut list) = old.as_array().cloned() {
        let end = list.len();
        match first.parse::<usize>() {
            Ok(i) if i < end && rest.is_empty() && new.is_none() => drop(list.remove(i)),
            Ok(i) if i < end => list[i] = wanted(&old[i], rest, new),
            Ok(i) if i == end => list.push(wanted(&Value::Null, rest, new)),
            _ => {}
        }
        return list.into();
    }
    let mut all = old.as_object().cloned().unwrap_or_default();
    if rest.is_empty() && new.is_none() {
        all.remove(first);
    } else {
        let inner = wanted(all.get(first).unwrap_or(&Value::Null), rest, new);
        all.insert(first.clone(), inner);
    }
    all.into()
}
fn bare(value: &Value) -> Value {
    let Some(all) = value.as_object() else { return value.clone() };
    let all = all.iter().map(|(k, v)| (k.clone(), bare(v)));
    let some = |v: &Value| !v.is_null() && v.as_object().is_none_or(|o| !o.is_empty());
    all.filter(|(_, v)| some(v)).collect::<Map<_, _>>().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn block(text: &str) -> Block {
        Block::new(ThingId(1), "object", true, text)
    }
    fn way(text: &str) -> Path {
        Path::parse(text).unwrap()
    }

    #[test]
    fn what_a_line_cannot_say_is_still_written() {
        let mut b = block("[[object]]\nlight = { power = 3 }\n");
        b.write(&way("light.range"), Some(&json!(7)), Style::default()).unwrap();
        assert_eq!(b.to_text(), "[[object]]\nlight = { power = 3, range = 7 }\n");
        b.write(&way("light.range"), None, Style::default()).unwrap();
        assert_eq!(b.to_text(), "[[object]]\nlight = { power = 3 }\n");
        b.write(&way("light.lens.blur"), Some(&json!(1)), Style::default()).unwrap();
        assert_eq!(b.to_text(), "[[object]]\nlight = { power = 3, lens = { blur = 1 } }\n");
        let mut c = block("[[object]]\n[[object.keys]]\na = 1\n[[object.keys]]\na = 2\n");
        c.write(&way("keys.1.a"), Some(&json!(5)), Style::default()).unwrap();
        assert_eq!(c.values(), &json!({"keys": [{"a": 1}, {"a": 5}]}));
    }
    #[test]
    fn a_name_inside_a_table_changes_too() {
        let mut b = block("[[object]]\nset = { lamp = { glow = 2 }, oven = { glow = 1 } } # both\n");
        let of = |t: &str| way(t).parts().to_vec();
        b.rename(&of("set.lamp"), &of("set.\"arm/lamp\"")).unwrap();
        assert_eq!(b.values(), &json!({"set": {"arm/lamp": {"glow": 2}, "oven": {"glow": 1}}}));
        assert!(b.to_text().ends_with(" # both\n"), "{}", b.to_text());
    }
}
