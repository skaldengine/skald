use super::super::{R, TOPICS, code, component, parts, require, store, vm::PRELUDE};
use mlua::{Lua, Value};
use skald_packages::Packages;

pub(super) fn names(packs: &Packages) -> R<Vec<String>> {
    let (plain, lua) = (Lua::new(), Lua::new());
    TOPICS.iter().try_for_each(|register| register(&lua))?;
    let files = require::Read::default();
    require::register(&lua, packs, &Default::default(), &files)?;
    parts::register(&lua, packs)?;
    component::register(&lua, packs, &files)?;
    code::chunk(&lua, "skald/prelude.luau", PRELUDE).exec()?;
    store::wake(&lua)?;
    let mut all = vec![];
    for pair in lua.globals().pairs::<String, Value>() {
        let name = pair?.0;
        if !name.starts_with('_') && !plain.globals().contains_key(name.as_str())? {
            all.push(name);
        }
    }
    all.sort();
    Ok(all)
}
