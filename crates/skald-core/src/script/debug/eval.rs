use super::{
    super::{R, error::clean},
    desk,
    probe::Probe,
    stack::{self, At},
    values::{self, Item},
};
use anyhow::{Context, Result, bail};
use mlua::{Function, Lua, MultiValue, Table, Value, chunk::Compiler, thread::ThreadStatus};

const NAME: &str = "=watch";

pub(super) fn fits(text: &str) -> Result<()> {
    let lua = Lua::new();
    lua.load(format!("return {text}")).set_name(NAME).into_function().map(drop).map_err(first)
}
fn first(e: mlua::Error) -> anyhow::Error {
    let text = clean(e).to_string();
    anyhow::anyhow!("{}", text.lines().next().unwrap_or_default().trim_start_matches("watch:1: "))
}
fn compile(p: &Probe, env: &Table, text: &str) -> R<Function> {
    let one = |t: &str| {
        let c = p.lua.load(t).set_name(NAME).set_compiler(Compiler::new().set_optimization_level(0));
        c.set_environment(env.clone()).into_function()
    };
    one(&format!("return {text}")).or_else(|_| one(text))
}
pub(super) fn run(p: &Probe, at: At, text: &str) -> Result<Vec<Value>> {
    desk::with(|d| d.quietly(|| in_frame(p, at, text)))
}
fn in_frame(p: &Probe, at: At, text: &str) -> Result<Vec<Value>> {
    let (vars, known, changed) = tables(p).map_err(clean)?;
    let both = || R::Ok([stack::captured(p, at)?, stack::locals(p, at)?]);
    for (name, v) in both().map_err(clean)?.into_iter().flatten() {
        known.raw_set(name.as_str(), true).and_then(|_| vars.raw_set(name, v)).map_err(clean)?;
    }
    let env = p.scope(&vars, &known, &changed).map_err(clean)?;
    let co = compile(p, &env, text).and_then(|f| p.lua.create_thread(f)).map_err(first)?;
    p.watch.fresh();
    let got: MultiValue = co.resume(()).map_err(first)?;
    if co.status() == ThreadStatus::Resumable {
        bail!("this would have to wait, and nothing goes on while the script is stopped");
    }
    for name in changed.pairs::<String, bool>() {
        let name = name.map_err(clean)?.0;
        let v: Value = vars.raw_get(name.as_str()).map_err(clean)?;
        stack::put(p, at, &name, &v).map_err(clean)?;
    }
    Ok(got.into_iter().collect())
}
fn tables(p: &Probe) -> R<(Table, Table, Table)> {
    Ok((p.lua.create_table()?, p.lua.create_table()?, p.lua.create_table()?))
}
pub(super) fn yes(p: &Probe, at: At, text: &str) -> Result<bool> {
    Ok(run(p, at, text)?.first().is_some_and(|v| !matches!(v, Value::Nil | Value::Boolean(false))))
}
pub(super) fn fill(p: &Probe, at: At, text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some((before, more)) = rest.split_once('{') {
        let Some((code, after)) = more.split_once('}') else { break };
        out.push_str(before);
        match run(p, at, code) {
            Ok(all) => out.push_str(&all.iter().map(|v| values::plain(p, v)).collect::<Vec<_>>().join(", ")),
            Err(e) => out.push_str(&format!("<{e:#}>")),
        }
        rest = after;
    }
    out + rest
}

pub fn evaluate(frame: u32, text: &str) -> Result<Item> {
    let (h, at) = stack::find(frame).context("the script is not stopped")?;
    let mut all = run(&h.probe, at, text)?;
    if all.len() < 2 {
        return Ok(values::item(&h.probe, text.into(), all.pop().unwrap_or(Value::Nil)));
    }
    let texts: Vec<String> = all.iter().map(|v| values::short(&h.probe, v)).collect();
    Ok(Item { name: text.into(), text: texts.join(", "), kind: "several values", inside: 0 })
}
