const TAKEN: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];
const PORTS: [char; 13] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '¹', '²', '³'];
const LONGEST: usize = 512;
const DEEPEST: usize = 32;

pub(crate) fn safe(name: &str) -> bool {
    let name = name.strip_suffix('/').unwrap_or(name);
    let odd = |c: char| c.is_control() || r#"\:<>"|?*"#.contains(c);
    if name.is_empty() || name.len() > LONGEST || name.chars().any(odd) {
        return false;
    }
    name.split('/').count() <= DEEPEST && name.split('/').all(plain)
}

fn plain(part: &str) -> bool {
    if part.is_empty() || part.ends_with(['.', ' ']) {
        return false;
    }
    let stem = part.split('.').next().unwrap_or(part).trim_end().to_lowercase();
    let port = |kind: &str| {
        let mut rest = stem.strip_prefix(kind).unwrap_or_default().chars();
        rest.next().is_some_and(|c| PORTS.contains(&c)) && rest.next().is_none()
    };
    !TAKEN.contains(&stem.as_str()) && !port("com") && !port("lpt")
}

pub(super) fn is_hidden(name: &str) -> bool {
    name.split('/').any(|part| part.starts_with('.'))
}

pub(super) fn bends(rules: &str) -> bool {
    let changes = |word: &str| {
        let (name, value) = word.split_once('=').unwrap_or((word, ""));
        match name {
            "eol" => value != "lf",
            "crlf" | "export-ignore" | "export-subst" | "filter" | "ident" | "working-tree-encoding" => true,
            _ => false,
        }
    };
    let lines = rules.lines().map(str::trim).filter(|l| !l.starts_with('#'));
    lines.flat_map(|l| l.split_whitespace().skip(1)).any(changes)
}
