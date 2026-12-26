use super::super::object::NESTED;
use super::words::{luau, params, result};
use mlua::{FromLua, FromLuaMulti, IntoLua, IntoLuaMulti, UserData, UserDataFields, UserDataMethods};
use std::{any::type_name, collections::BTreeMap};

#[derive(Default)]
pub(super) struct Field {
    pub read: Option<String>,
    pub write: Option<String>,
}
#[derive(Default)]
pub(super) struct Members {
    pub fields: BTreeMap<String, Field>,
    pub calls: BTreeMap<String, String>,
    pub open: bool,
}
impl Members {
    pub fn of<T: UserData>() -> Self {
        let mut all = Self::default();
        T::add_fields(&mut all);
        T::add_methods(&mut all);
        all
    }
    pub fn is_call(&self, name: &str) -> bool {
        self.calls.contains_key(name) && self.fields.get(name).is_none_or(|f| f.read.is_none())
    }
    fn read(&mut self, name: impl Into<String>, rust: &str) {
        self.fields.entry(name.into()).or_default().read = Some(luau(rust));
    }
    fn write(&mut self, name: impl Into<String>, rust: &str) {
        self.fields.entry(name.into()).or_default().write = Some(luau(rust));
    }
    fn call(&mut self, name: impl Into<String>, given: &str, back: &str) {
        self.calls.insert(name.into(), format!("({}): {}", params(given), result(back)));
    }
    fn meta(&mut self, name: impl Into<String>) {
        self.open |= name.into() == "__index";
    }
}
fn after_self<'a, T>(given: &'a str) -> &'a str {
    let inner = given.strip_prefix('(').and_then(|r| r.strip_suffix(')')).and_then(|r| r.split_once(", "));
    match inner {
        Some((one, rest)) if one == type_name::<T>() || one.ends_with("::AnyUserData") => rest,
        _ => given,
    }
}
impl Field {
    pub fn line(&self, name: &str) -> String {
        let known = |kind: &&String| *kind != "any";
        let kind = [&self.read, &self.write].into_iter().flatten().find(known);
        let access = if self.write.is_none() { "read " } else { "" };
        format!("{access}{name}: {}", kind.map_or("any", |kind| kind))
    }
}
impl<T> UserDataFields<T> for Members {
    fn add_field<V: IntoLua + 'static>(&mut self, name: impl Into<String>, _: V) {
        self.read(name, type_name::<V>());
    }
    fn add_field_method_get<M, R: IntoLua>(&mut self, name: impl Into<String>, _: M) {
        self.read(name, type_name::<R>());
    }
    fn add_field_method_set<M, A: FromLua>(&mut self, name: impl Into<String>, _: M) {
        self.write(name, type_name::<A>());
    }
    fn add_field_function_get<F, R: IntoLua>(&mut self, name: impl Into<String>, _: F) {
        self.read(name, type_name::<R>());
    }
    fn add_field_function_set<F, A: FromLua>(&mut self, name: impl Into<String>, _: F) {
        self.write(name, type_name::<A>());
    }
    fn add_meta_field<V: IntoLua + 'static>(&mut self, _: impl Into<String>, _: V) {}
    fn add_meta_field_with<F, R: IntoLua>(&mut self, _: impl Into<String>, _: F) {}
}
impl<T> UserDataMethods<T> for Members {
    fn add_method<M, A: FromLuaMulti, R: IntoLuaMulti>(&mut self, name: impl Into<String>, _: M) {
        self.call(name, type_name::<A>(), type_name::<R>());
    }
    fn add_method_mut<M, A: FromLuaMulti, R: IntoLuaMulti>(&mut self, name: impl Into<String>, _: M) {
        self.call(name, type_name::<A>(), type_name::<R>());
    }
    fn add_function<F, A: FromLuaMulti, R: IntoLuaMulti>(&mut self, name: impl Into<String>, _: F) {
        self.call(name, after_self::<T>(type_name::<A>()), type_name::<R>());
    }
    fn add_function_mut<F, A: FromLuaMulti, R: IntoLuaMulti>(&mut self, name: impl Into<String>, _: F) {
        self.call(name, after_self::<T>(type_name::<A>()), type_name::<R>());
    }
    fn add_meta_method<M, A: FromLuaMulti, R: IntoLuaMulti>(&mut self, name: impl Into<String>, _: M) {
        self.meta(name);
    }
    fn add_meta_method_mut<M, A: FromLuaMulti, R: IntoLuaMulti>(&mut self, name: impl Into<String>, _: M) {
        self.meta(name);
    }
    fn add_meta_function<F, A: FromLuaMulti, R: IntoLuaMulti>(&mut self, name: impl Into<String>, _: F) {
        let name = name.into();
        for one in NESTED.iter().filter(|_| name == "__newindex") {
            let field = self.fields.entry(one.to_string()).or_default();
            field.write = field.read.clone();
        }
        self.meta(name);
    }
    fn add_meta_function_mut<F, A: FromLuaMulti, R: IntoLuaMulti>(&mut self, name: impl Into<String>, _: F) {
        self.meta(name);
    }
}
