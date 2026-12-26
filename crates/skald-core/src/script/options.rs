use super::R;
use mlua::{Lua, LuaSerdeExt, Table, Value};
use serde::{
    Deserialize,
    de::{DeserializeSeed, Deserializer, Error, IntoDeserializer, MapAccess, SeqAccess, Visitor},
};

const DEPTH: u8 = 16;

pub(super) fn read<T: for<'a> Deserialize<'a>>(lua: &Lua, t: Table) -> R<T> {
    T::deserialize(Plain(Value::Table(t.clone()), DEPTH)).or_else(|_| lua.from_value(Value::Table(t)))
}
fn the_long_way<T>() -> R<T> {
    Err(Error::custom("this is read by mlua"))
}

struct Plain(Value, u8);
impl<'de> Deserializer<'de> for Plain {
    type Error = mlua::Error;

    #[allow(clippy::useless_conversion, reason = "a whole number of Luau has 32 bits in a browser")]
    fn deserialize_any<V: Visitor<'de>>(self, v: V) -> R<V::Value> {
        match &self.0 {
            Value::Nil => v.visit_unit(),
            Value::Boolean(b) => v.visit_bool(*b),
            Value::Integer(i) => v.visit_i64((*i).into()),
            Value::Number(n) => v.visit_f64(*n),
            Value::String(s) => v.visit_str(&s.to_str()?),
            Value::Vector(_) => self.deserialize_seq(v),
            Value::Table(t) if t.metatable().is_some() => the_long_way(),
            Value::Table(t) if t.raw_len() > 0 => self.deserialize_seq(v),
            Value::Table(_) => self.deserialize_map(v),
            _ => the_long_way(),
        }
    }
    fn deserialize_option<V: Visitor<'de>>(self, v: V) -> R<V::Value> {
        match self.0 {
            Value::Nil => v.visit_none(),
            Value::LightUserData(_) => the_long_way(),
            _ => v.visit_some(self),
        }
    }
    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _: &'static str, v: V) -> R<V::Value> {
        v.visit_newtype_struct(self)
    }
    fn deserialize_seq<V: Visitor<'de>>(self, v: V) -> R<V::Value> {
        let mut row = match &self.0 {
            Value::Vector(p) => Row { of: Of::Vector([p.x(), p.y(), p.z()]), at: 0, len: 3, depth: self.1 },
            Value::Table(t) if self.1 > 0 => Row { of: Of::Table(t), at: 0, len: t.raw_len(), depth: self.1 - 1 },
            _ => return the_long_way(),
        };
        let all = v.visit_seq(&mut row)?;
        if row.at == row.len { Ok(all) } else { the_long_way() }
    }
    fn deserialize_tuple<V: Visitor<'de>>(self, _: usize, v: V) -> R<V::Value> {
        self.deserialize_seq(v)
    }
    fn deserialize_tuple_struct<V: Visitor<'de>>(self, _: &'static str, _: usize, v: V) -> R<V::Value> {
        self.deserialize_seq(v)
    }
    fn deserialize_map<V: Visitor<'de>>(self, v: V) -> R<V::Value> {
        let Value::Table(t) = &self.0 else { return the_long_way() };
        if self.1 == 0 {
            return the_long_way();
        }
        let mut fields = Fields { rest: t.pairs::<Value, Value>(), value: Value::Nil, depth: self.1 - 1 };
        let all = v.visit_map(&mut fields)?;
        if fields.rest.next().is_none() { Ok(all) } else { the_long_way() }
    }
    fn deserialize_struct<V: Visitor<'de>>(self, _: &'static str, _: &'static [&'static str], v: V) -> R<V::Value> {
        self.deserialize_map(v)
    }
    fn deserialize_enum<V: Visitor<'de>>(self, _: &'static str, _: &'static [&'static str], v: V) -> R<V::Value> {
        let Value::String(s) = &self.0 else { return the_long_way() };
        let name = s.to_str()?;
        v.visit_enum(IntoDeserializer::<mlua::Error>::into_deserializer(&*name))
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit unit_struct
        identifier ignored_any
    }
}

enum Of<'a> {
    Vector([f32; 3]),
    Table(&'a Table),
}
struct Row<'a> {
    of: Of<'a>,
    at: usize,
    len: usize,
    depth: u8,
}
impl<'de> SeqAccess<'de> for Row<'_> {
    type Error = mlua::Error;
    fn next_element_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> R<Option<S::Value>> {
        if self.at == self.len {
            return Ok(None);
        }
        self.at += 1;
        let one = match &self.of {
            Of::Vector(p) => Value::Number(p[self.at - 1] as f64),
            Of::Table(t) => t.raw_get(self.at)?,
        };
        if one.is_nil() { the_long_way() } else { seed.deserialize(Plain(one, self.depth)).map(Some) }
    }
}
struct Fields<I> {
    rest: I,
    value: Value,
    depth: u8,
}
impl<'de, I: Iterator<Item = R<(Value, Value)>>> MapAccess<'de> for Fields<I> {
    type Error = mlua::Error;
    fn next_key_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> R<Option<S::Value>> {
        let Some(pair) = self.rest.next() else { return Ok(None) };
        let (key, value) = pair?;
        self.value = value;
        seed.deserialize(Plain(key, self.depth)).map(Some)
    }
    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> R<S::Value> {
        seed.deserialize(Plain(std::mem::take(&mut self.value), self.depth))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Deserialize, Debug, Default, PartialEq)]
    #[serde(rename_all = "snake_case")]
    enum Kind {
        #[default]
        Plain,
        Round(f32),
    }
    #[derive(Deserialize, Debug, PartialEq)]
    #[serde(untagged)]
    enum Edge {
        All(f32),
        Each([f32; 4]),
    }
    #[derive(Deserialize, Debug, Default, PartialEq)]
    #[serde(default, deny_unknown_fields)]
    struct Strict {
        size: Option<f32>,
        color: Option<[f32; 4]>,
        name: String,
        on: bool,
        rows: Option<u16>,
        far: i64,
        kind: Kind,
        edge: Option<Edge>,
        many: Vec<f32>,
        named: BTreeMap<String, f32>,
        any: serde_json::Value,
        inside: Option<Box<Strict>>,
    }
    #[derive(Deserialize, Debug, Default, PartialEq)]
    #[serde(default)]
    struct Loose {
        size: f32,
    }
    const GOOD: [&str; 14] = [
        "{}",
        "{ size = 18, color = { 1, 0.5, 0, 1 }, name = 'ä', on = true }",
        "{ size = 0.1, rows = 7, far = -3, kind = 'plain' }",
        "{ size = 1e300, far = 2^40 }",
        "{ size = 0 / 0 }",
        "{ size = -0.0 }",
        "{ edge = 3 }",
        "{ edge = { 1, 2, 3, 4 } }",
        "{ many = { 3, 2, 1.5 } }",
        "{ many = {} }",
        "{ many = vector.create(1, 2, 3) }",
        "{ named = { a = 1, b = 2.5 } }",
        "{ any = { 1, 'two', { three = true, four = vector.create(0.1, 0, -1) }, {} } }",
        "{ inside = { size = 3, inside = { name = 'deep' } } }",
    ];
    const ODD: [&str; 24] = [
        "{ sise = 18 }",
        "{ size = '18' }",
        "{ size = {} }",
        "{ size = print }",
        "{ color = { 1, 2, 3 } }",
        "{ color = { 1, 2, 3, 4, 5 } }",
        "{ color = { 1, 2, 3, 4, more = 5 } }",
        "{ color = { 1, '2', 3, 4 } }",
        "{ color = vector.create(1, 2, 3) }",
        "{ rows = -1 }",
        "{ rows = 1.5 }",
        "{ rows = 70000 }",
        "{ far = -0.0 }",
        "{ far = 2^70 }",
        "{ on = 1 }",
        "{ name = 7 }",
        "{ name = '\\255' }",
        "{ kind = { round = 2 } }",
        "{ kind = 'round' }",
        "{ kind = 'square' }",
        "{ 5, size = 3 }",
        "{ any = setmetatable({ a = 1 }, {}) }",
        "{ many = { 1, nil, 3 } }",
        "(function() local t = {} t.any = { t } t.inside = t return t end)()",
    ];

    fn both<T: for<'a> Deserialize<'a> + std::fmt::Debug>(lua: &Lua, code: &str) {
        let t: Table = lua.load(format!("return {code}")).eval().unwrap();
        let told = |r: R<T>| r.map(|v| format!("{v:?}")).map_err(|e| e.to_string());
        assert_eq!(told(read(lua, t.clone())), told(lua.from_value(Value::Table(t))), "{code}");
    }

    #[test]
    fn options_are_read_like_mlua_reads_them() {
        let lua = Lua::new();
        for code in GOOD.into_iter().chain(ODD) {
            both::<Strict>(&lua, code);
            both::<Loose>(&lua, code);
            both::<serde_json::Value>(&lua, code);
        }
    }

    #[test]
    fn what_is_right_needs_no_second_look() {
        let lua = Lua::new();
        for code in GOOD {
            let t: Value = lua.load(format!("return {code}")).eval().unwrap();
            let read = Strict::deserialize(Plain(t, DEPTH));
            assert!(read.is_ok(), "{code}: {read:?}");
        }
    }
}
