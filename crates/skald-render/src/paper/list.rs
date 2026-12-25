use super::{
    diff::patch,
    engine,
    state::{Frame, Line},
    submit::full,
};
use anyhow::{Context, Result, ensure};

fn text(f: &Frame, whole: bool) -> String {
    let (mut out, mut depth) = (String::new(), 0);
    let mut put = |depth: usize, line: &str| out += &format!("{}{line}\n", "  ".repeat(depth));
    for l in &f.lines {
        match l {
            Line::Begin(q) => {
                put(depth, &f.scopes.get(q).map_or(format!("[query {q}]"), |n| format!("[{n}]")));
                depth += 1;
            }
            Line::End(_) => depth = depth.saturating_sub(1),
            Line::Work { text, more } if whole => put(depth, &format!("{text}{more}")),
            Line::Work { text, .. } => put(depth, text),
            Line::Fine(text) if whole => put(depth, text),
            Line::Fine(_) => {}
        }
    }
    out
}
fn sheet(frames: &[(usize, &Frame)], whole: bool) -> String {
    frames.iter().map(|(n, f)| format!("frame {n}\n{}", text(f, whole))).collect::<Vec<_>>().join("\n")
}

pub(super) fn check(name: &str, all: &[Frame], show: &[usize]) -> Result<()> {
    if let Some(to) = full() {
        std::fs::create_dir_all(&to)?;
        let every: Vec<_> = all.iter().enumerate().collect();
        std::fs::write(to.join(format!("{name}.txt")), sheet(&every, true))?;
    }
    if show.is_empty() {
        return Ok(());
    }
    let shown: Vec<_> = show.iter().map(|n| (*n, &all[*n])).collect();
    let new = sheet(&shown, false);
    let path = format!("crates/skald-render/tests/frames/{name}.txt");
    let file = engine().join(&path);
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
