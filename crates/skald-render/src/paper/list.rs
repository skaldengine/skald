use super::{
    diff::patch,
    engine,
    state::{Frame, Line, MARK},
    submit::full,
};
use anyhow::{Context, Result, ensure};
use std::collections::HashMap;

fn text(f: &Frame, whole: bool) -> String {
    let (mut out, mut depth) = (String::new(), 0);
    let mut put = |depth: usize, line: &str| out += &format!("{}{line}\n", "  ".repeat(depth));
    for l in &f.lines {
        match l {
            Line::Begin(q) => {
                put(depth, &f.scopes.get(q).map_or(format!("[query {q}]"), |n| format!("[{n}]")));
                depth += 1;
            }
            Line::End => depth = depth.saturating_sub(1),
            Line::Work { text, more } if whole => put(depth, &format!("{text}{more}")),
            Line::Work { text, .. } => put(depth, text),
            Line::Fine(text) if whole => put(depth, text),
            Line::Fine(_) => {}
        }
    }
    out
}
fn sheet(frames: &[(usize, &Frame)], whole: bool) -> String {
    let all: Vec<_> = frames.iter().map(|(n, f)| format!("frame {n}\n{}", text(f, whole))).collect();
    numbered(&all.join("\n"))
}
fn numbered(text: &str) -> String {
    let (mut kinds, mut names, mut out) = (HashMap::<&str, u32>::new(), HashMap::<&str, String>::new(), String::new());
    for (k, part) in text.split(MARK).enumerate() {
        if k.is_multiple_of(2) {
            out += part;
            continue;
        }
        let name = names.entry(part).or_insert_with(|| {
            let kind = part.rsplit_once(" #").map_or(part, |p| p.0);
            let n = kinds.entry(kind).or_default();
            *n += 1;
            format!("{kind} #{n}")
        });
        out += name;
    }
    out
}

pub(super) fn check(name: &str, all: &[Frame], show: &[usize]) -> Result<()> {
    if let Some(to) = full() {
        std::fs::create_dir_all(&to)?;
        let every: Vec<_> = all.iter().enumerate().collect();
        std::fs::write(to.join(format!("{name}.txt")), sheet(&every, true))?;
        std::fs::write(to.join(format!("{name}_order.txt")), sheet(&every, false))?;
    }
    if show.is_empty() {
        return Ok(());
    }
    let shown: Vec<_> = show.iter().map(|n| (*n, &all[*n])).collect();
    let new = sheet(&shown, false);
    let path = format!("crates/skald-render/tests/frames/{name}.txt");
    let file = engine().engine(&path);
    if std::env::var("SKALD_FRAMES").is_ok_and(|v| v == "new") {
        file.parent().map(std::fs::create_dir_all).transpose()?;
        return std::fs::write(&file, new).context(path);
    }
    let old = std::fs::read_to_string(&file).unwrap_or_default().replace("\r\n", "\n");
    let change = patch(&path, &old, &new);
    ensure!(
        change.is_none(),
        "The commands of a frame are not those of {path}. If that is intended, apply this patch with git apply, or run \
         the test with SKALD_FRAMES=new:\n{}",
        change.unwrap_or_default()
    );
    Ok(())
}

#[test]
fn images_are_numbered_as_they_appear() {
    let m = MARK;
    let list = format!("draw {m}color #7{m} mip 1, {m}depth #3{m}\nread {m}color #2{m}, {m}color #7{m}");
    assert_eq!(numbered(&list), "draw color #1 mip 1, depth #1\nread color #2, color #1");
}
