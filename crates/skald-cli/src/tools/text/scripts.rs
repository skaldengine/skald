//! Texte, die in Skripten stehen: `tr("schlüssel", werte, "Ausgangstext")`, auch in den Bausteinen, die sie benutzen.
use skald_core::{assets::Assets, files, script::all_std};

/// Schlüssel, Skript und Text
pub fn texts(a: &Assets) -> Vec<(String, String, String)> {
    let dir = a.game.join("scripts");
    let read = |p: std::path::PathBuf| {
        let name = p.strip_prefix(&dir).unwrap_or(&p).with_extension("").to_string_lossy().replace('\\', "/");
        p.extension().is_some_and(|x| x == "luau").then(|| files::read_to_string(&p).ok().map(|t| (name, t)))?
    };
    let mut all: Vec<_> = files::walk(&dir).into_iter().filter_map(read).collect();
    let mut i = 0;
    while i < all.len() {
        for n in calls(&all[i].1, "require").filter_map(|r| string(r).map(|s| s.0)).collect::<Vec<_>>() {
            if let Some((k, t)) = all_std().find(|(k, _)| *k == n.trim_start_matches('@'))
                && !all.iter().any(|x| x.0 == *k)
            {
                all.push((k.to_string(), t.to_string()));
            }
        }
        i += 1;
    }
    let of = |(n, t): &(String, String)| {
        calls(t, "tr").filter_map(literal).map(|(k, v)| (k, n.clone(), v)).collect::<Vec<_>>()
    };
    all.iter().flat_map(of).collect()
}
/// Was nach jedem `name(` steht
fn calls<'a>(t: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    let apart = |c: char| !c.is_alphanumeric() && !"_.:".contains(c);
    t.match_indices(name).filter_map(move |(i, _)| {
        t[..i].chars().next_back().is_none_or(apart).then_some(())?;
        t[i + name.len()..].strip_prefix('(').map(str::trim_start)
    })
}
/// Zeichenkette am Anfang und was danach kommt
fn string(t: &str) -> Option<(String, &str)> {
    let q = t.chars().next().filter(|q| "\"'".contains(*q))?;
    let (mut out, mut c) = (String::new(), t[1..].char_indices());
    while let Some((i, x)) = c.next() {
        match x {
            '\\' => out.push(match c.next()?.1 {
                'n' => '\n',
                x => x,
            }),
            x if x == q => return Some((out, t[i + 2..].trim_start())),
            x => out.push(x),
        }
    }
    None
}
/// `"schlüssel", …, "text")`. Zusammengesetzte Schlüssel und Texte zählen nicht
fn literal(t: &str) -> Option<(String, String)> {
    let (key, rest) = string(t)?;
    let mut rest = rest.strip_prefix(',')?;
    let mut deep = 0;
    loop {
        rest = rest.trim_start();
        match rest.chars().next()? {
            '"' | '\'' => {
                rest = string(rest)?.1;
                continue;
            }
            '(' | '{' | '[' => deep += 1,
            ')' | '}' | ']' if deep == 0 => return None,
            ')' | '}' | ']' => deep -= 1,
            ',' if deep == 0 => break,
            _ => {}
        }
        rest = &rest[rest.chars().next()?.len_utf8()..];
    }
    let (text, end) = string(rest[1..].trim_start())?;
    end.starts_with([')', ',']).then_some((key, text))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_fixed_texts_are_found() {
        let t = "local a = tr(\"a.b\", nil, \"It's\\nme\")\nU.text(tr('c', { n = f(1, 'x') }, \"{n} wolves\"), 'x')\n\
                 tr(\"d.\" .. x, nil, \"no\") tr(\"e\") str(\"f\", nil, \"no\") tr(\"g\", nil, d.title)";
        let l: Vec<_> = calls(t, "tr").filter_map(literal).collect();
        let want = [("a.b", "It's\nme"), ("c", "{n} wolves")].map(|(a, b)| (a.to_string(), b.to_string()));
        assert_eq!(l, want);
    }
}
