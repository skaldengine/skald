use crate::script::all_std;
use std::collections::HashMap;

struct Row<'a> {
    of: String,
    under: Vec<&'a str>,
    help: String,
}
type Rows<'a> = HashMap<&'a str, Vec<Row<'a>>>;

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
fn named(title: &str) -> Vec<&str> {
    let all = title.match_indices("skald/").map(|(at, _)| &title[at..]);
    all.map(|rest| &rest[..rest.find(|c| !is_word(c) && c != '/').unwrap_or(rest.len())]).collect()
}
fn calls(cell: &str) -> impl Iterator<Item = (&str, &str)> {
    let code = cell.split('`').skip(1).step_by(2);
    code.flat_map(|code| {
        code.match_indices('(').filter_map(move |(at, _)| {
            let before = &code[..at];
            let from = before.rfind(|c| !is_word(c)).map_or(0, |i| i + 1);
            let of = before[..from].strip_suffix(['.', ':']).unwrap_or("");
            let start = of.rfind(|c| !is_word(c) && c != '/').map_or(0, |i| i + 1);
            (from < at).then_some((&of[start..], &before[from..]))
        })
    })
}
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("](") {
        out += &before.rsplit_once('[').map_or(before.into(), |(a, b)| format!("{a}{b}"));
        rest = after.split_once(')').map_or("", |(_, r)| r);
    }
    (out + rest).replace("\\|", "|").trim_end_matches(['|', ' ']).trim().into()
}
fn rows<'a>(pages: &[&'a str]) -> Rows<'a> {
    let mut all = Rows::new();
    for page in pages {
        let mut under = vec![];
        for line in page.lines() {
            if line.starts_with('#') {
                let new = named(line);
                if !new.is_empty() || line.starts_with("## ") {
                    under = new;
                }
            }
            let Some((cell, help)) = line.strip_prefix("| ").and_then(|l| l.split_once(" | ")) else { continue };
            for (of, name) in calls(cell) {
                all.entry(name).or_default().push(Row { of: of.into(), under: under.clone(), help: plain(help) });
            }
        }
    }
    all
}
fn function(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("function ")?.split('(').next()?;
    rest.split_once(['.', ':']).map(|(_, name)| name)
}
fn helped(module: &str, text: &str, rows: &Rows) -> String {
    let first = module.split('/').nth(1).unwrap_or_default();
    let last = module.rsplit('/').next().unwrap_or_default();
    let head = format!("skald/{first}");
    let help = |line: &str| {
        let all = rows.get(function(line)?)?;
        let near = |r: &&Row| r.of == last || r.under.contains(&module);
        let good = |r: &&Row| r.of == first || r.under.contains(&head.as_str());
        let row = all.iter().find(near).or_else(|| all.iter().find(good))?;
        (!row.help.is_empty()).then(|| format!(" --- {}", row.help))
    };
    let mut lines = text.lines().peekable();
    let mut out = String::with_capacity(text.len() * 11 / 10);
    while let Some(line) = lines.next() {
        out += line;
        out += &lines.peek().and_then(|next| help(next)).unwrap_or_default();
        out.push('\n');
    }
    out
}

pub fn modules(pages: &[&str]) -> Vec<(String, String)> {
    let rows = rows(pages);
    let all: Vec<_> = all_std().filter(|m| !m.0.starts_with("skald/words/")).collect();
    let one = |(name, text): &&(&str, &str)| {
        let folder = format!("{name}/");
        let inside = all.iter().any(|m| m.0.starts_with(&folder));
        (if inside { folder + "init.luau" } else { format!("{name}.luau") }, helped(name, text, &rows))
    };
    all.iter().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "# Doors\n\n## `skald/door`\n\n| Function | |\n|---|---|\n\
        | `open(e)`, `door.close(e)` | Opens [a door](x.md#y), or closes it |\n\n## Others\n\n\
        | `open(x)` | Something else |\n| `door.lock(e)` | Locks `it` |\n";

    #[test]
    fn functions_of_a_module_get_the_help_of_the_guide_and_keep_their_lines() {
        let text = "local M = {}\n\nfunction M.open(e)\nend\nfunction M.close(e) end\nfunction M.lock(e) end\n\
                    function M.own() end\nreturn M\n";
        let new = helped("skald/door", text, &rows(&[PAGE]));
        let wanted = "local M = {}\n --- Opens a door, or closes it\nfunction M.open(e)\n\
                      end --- Opens a door, or closes it\nfunction M.close(e) end --- Locks `it`\n\
                      function M.lock(e) end\nfunction M.own() end\nreturn M\n";
        assert_eq!(new, wanted);
        assert_eq!(new.lines().count(), text.lines().count());
        assert_eq!(helped("skald/window", text, &rows(&[PAGE])), text);
    }
    #[test]
    fn every_module_has_one_file() {
        let all = modules(&[]);
        let files: std::collections::BTreeSet<&str> = all.iter().map(|m| m.0.as_str()).collect();
        assert_eq!(files.len(), all.len());
        assert!(files.contains("skald/menu/init.luau") && files.contains("skald/menu/base.luau"));
        assert!(!files.contains("skald/menu.luau") && files.contains("skald/crowd.luau"));
    }
}
