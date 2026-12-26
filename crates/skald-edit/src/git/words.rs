use super::{
    lines,
    now::{Files, How},
    repo::Repo,
};
use crate::{Foreign, KeyChange, project::between};
use anyhow::Result;
use serde_json::{Value, json};
use std::fs;

const READ: usize = 200;
const NAMED: usize = 3;
const OBJECTS: usize = 60;
const TEXTS: [&str; 7] = ["toml", "luau", "talk", "slang", "md", "txt", "json"];

fn is_text(file: &str) -> bool {
    file.rsplit_once('.').is_some_and(|(_, end)| TEXTS.contains(&end))
}
fn read(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).replace("\r\n", "\n")
}
type Pair = [Option<String>; 2];

fn texts(repo: &Repo, old: &str, new: Option<&str>, files: &[&str]) -> Result<Vec<Pair>> {
    let of = |version: &str| -> Result<Vec<Option<String>>> {
        Ok(repo.blobs(version, files)?.into_iter().map(|b| b.map(read)).collect())
    };
    let new = match new {
        Some(version) => of(version)?,
        None => files.iter().map(|f| fs::read(repo.git.dir.join(f)).ok().map(read)).collect(),
    };
    Ok(of(old)?.into_iter().zip(new).map(|(old, new)| [old, new]).collect())
}
pub fn list(repo: &Repo, old: &str, new: Option<&str>, files: &Files) -> Result<Vec<Value>> {
    let readable: Vec<&str> = files.keys().map(String::as_str).filter(|f| is_text(f)).take(READ).collect();
    let mut texts = readable.iter().zip(texts(repo, old, new, &readable)?).peekable();
    let one = |(file, how): (&String, &How)| {
        let mut out = json!({"file": file, "how": how});
        if let Some((_, pair)) = texts.next_if(|(f, _)| ***f == **file) {
            out["what"] = json!(short(file, *how, &pair));
        }
        out
    };
    Ok(files.iter().map(one).collect())
}
fn objects(file: &str, [old, new]: &Pair) -> Option<Vec<Foreign>> {
    if !file.ends_with(".toml") && !file.ends_with(".talk") {
        return None;
    }
    between(file, old.as_deref(), new.as_deref()).ok().filter(|all| !all.is_empty())
}
fn named(f: &Foreign) -> String {
    match f.name() {
        Some(name) => name,
        None if f.key.is_empty() => "the top of the file".into(),
        None => f.key.clone(),
    }
}
fn short(file: &str, how: How, pair: &Pair) -> String {
    if let Some(all) = objects(file, pair) {
        let mut names: Vec<String> = all.iter().take(NAMED).map(named).collect();
        if all.len() > NAMED {
            names.push(format!("{} more", all.len() - NAMED));
        }
        let last = names.pop().unwrap_or_default();
        return if names.is_empty() { last } else { format!("{} and {last}", names.join(", ")) };
    }
    let [old, new] = pair.each_ref().map(|t| t.as_deref().unwrap_or_default());
    let l = lines::compare(old, new);
    let count = |n: usize| if n == 1 { "1 line".into() } else { format!("{n} lines") };
    match (how, l.added, l.removed) {
        (How::New, n, _) | (How::Gone, _, n) => count(n),
        (_, 0, 0) => "only spaces at the ends of lines".into(),
        (_, n, 0) => format!("{} added", count(n)),
        (_, 0, n) => format!("{} removed", count(n)),
        (_, a, b) => format!("{} added, {b} removed", count(a)),
    }
}
pub fn one(repo: &Repo, old: &str, new: Option<&str>, file: &str, how: How) -> Result<Value> {
    let mut out = json!({"file": file, "how": how});
    if !is_text(file) {
        return Ok(out);
    }
    let Some(pair) = texts(repo, old, new, &[file])?.pop() else { return Ok(out) };
    out["what"] = json!(short(file, how, &pair));
    if let Some(all) = objects(file, &pair) {
        out["objects"] = all.iter().take(OBJECTS).map(object).collect();
    }
    let [old, new] = pair.map(Option::unwrap_or_default);
    out["lines"] = json!(lines::compare(&old, &new).text);
    Ok(out)
}
fn object(f: &Foreign) -> Value {
    let how = match (f.added(), f.removed()) {
        (true, _) => How::New,
        (_, true) => How::Gone,
        _ => How::Changed,
    };
    let key = |(key, old, new): KeyChange| json!({"key": key, "old": old, "new": new});
    let keys: Vec<Value> = if how == How::Changed { f.keys().into_iter().map(key).collect() } else { vec![] };
    json!({"object": named(f), "how": how, "keys": keys})
}
