use anyhow::{Context, Result};
use std::{collections::BTreeSet, path::Path};

const LONG: usize = 45;
const SAME: usize = 2;
const OBJECTS: usize = 8;

pub struct Excerpt {
    pub about: String,
    name: String,
    scenes: Vec<(String, String)>,
    materials: String,
    shaders: Vec<(String, String)>,
    calls: Vec<String>,
    script: String,
    keys: BTreeSet<String>,
}
impl Excerpt {
    pub fn read(home: &Path, name: &str, base: &str) -> Result<Self> {
        let read = |p: String| std::fs::read_to_string(home.join(&p)).unwrap_or_default();
        let scene = std::fs::read_to_string(home.join(format!("scenes/{name}.toml")))
            .with_context(|| format!("There is no recipe '{name}'"))?;
        let mut files = vec![(format!("{name}.toml"), scene.clone())];
        more(&home.join("scenes"), name, &mut files);
        if let Ok(t) = std::fs::read_to_string(home.join(format!("lands/{name}.toml"))) {
            files.push((format!("../lands/{name}.toml"), t));
            let first = files.len();
            more(&home.join("lands"), name, &mut files);
            files[first..].iter_mut().for_each(|f| f.0.insert_str(0, "../lands/"));
        }
        let script = read(format!("scripts/{name}.luau"));
        effects(home, &script, &mut files);
        let known = keys(&read(format!("scenes/{base}.toml")));
        let known_mats = keys(&read("materials.toml".into()));
        let old: BTreeSet<String> = calls(&read(format!("scripts/{base}.luau"))).into_iter().collect();
        let materials = read(format!("materials/{name}.toml"));
        let named: BTreeSet<&str> =
            files.iter().map(|f| &f.1).chain([&materials, &script]).flat_map(|t| shaders(t)).collect();
        let text = |n: &&str| std::fs::read_to_string(home.join(format!("shaders/{n}.slang"))).ok();
        let shaders = named.iter().filter_map(|n| Some((n.to_string(), text(n)?))).collect();
        Ok(Self {
            about: header(&scene, '#'),
            name: name.into(),
            keys: files.iter().flat_map(|f| keys(&f.1)).filter(|k| !known.contains(k)).collect(),
            scenes: files.iter().map(|(n, t)| (n.clone(), special(&short(t), &known, false))).collect(),
            materials: special(&materials, &known_mats, true),
            shaders,
            calls: calls(&script).into_iter().filter(|c| !old.contains(c)).collect(),
            script: header(&script, '-'),
        })
    }
    pub fn mentions(&self, word: &str) -> bool {
        let w = word.to_lowercase();
        self.name.contains(&w)
            || self.about.to_lowercase().contains(&w)
            || self.shaders.iter().any(|s| s.0.contains(&w))
            || self.keys.iter().any(|k| k.contains(&w))
            || self.calls.iter().any(|c| c.to_lowercase().contains(&w))
    }
    pub fn text(&self, from: &str) -> String {
        let n = &self.name;
        let mut t = format!("# {n}\n{}\n", self.about);
        for (file, text) in self.scenes.iter().filter(|s| !s.1.is_empty()) {
            let file = file.strip_prefix("../").map_or(format!("scenes/{file}"), String::from);
            t += &format!("## {from}/{file}, what is special in it\n{}\n", text.trim_end());
        }
        if !self.materials.is_empty() {
            t += &format!("## {from}/materials/{n}.toml\n{}\n", self.materials.trim_end());
        }
        for (name, text) in &self.shaders {
            let text = if text.lines().count() > LONG { header(text, '/') } else { text.trim_end().into() };
            t += &format!("## {from}/shaders/{name}.slang\n{text}\n");
        }
        if !self.calls.is_empty() {
            t += &format!("## {from}/scripts/{n}.luau\n{}\nCalls: {}\n", self.script, self.calls.join(", "));
        }
        t
    }
}
fn shaders(t: &str) -> Vec<&str> {
    t.split("shader = \"").skip(1).filter_map(|r| r.split_once('"')).map(|r| r.0).collect()
}
fn header(t: &str, mark: char) -> String {
    let lines = t.lines().take_while(|l| l.starts_with(mark)).map(|l| l.trim_start_matches(mark).trim());
    lines.collect::<Vec<_>>().join(" ")
}
fn more(scenes: &Path, dir: &str, out: &mut Vec<(String, String)>) {
    let Ok(list) = std::fs::read_dir(scenes.join(dir)) else { return };
    let mut names: Vec<String> = list.filter_map(|f| f.ok()?.file_name().into_string().ok()).collect();
    names.sort();
    for n in names {
        let at = format!("{dir}/{n}");
        if !n.ends_with(".toml") {
            more(scenes, &at, out);
        } else if let Ok(t) = std::fs::read_to_string(scenes.join(&at)) {
            out.push((at, t));
        }
    }
}
fn effects(home: &Path, script: &str, out: &mut Vec<(String, String)>) {
    let Ok(list) = std::fs::read_dir(home.join("effects")) else { return };
    let mut names: Vec<String> =
        list.filter_map(|f| Some(f.ok()?.file_name().to_str()?.strip_suffix(".toml")?.to_string())).collect();
    names.sort();
    for n in names {
        let word = format!("\"{n}\"");
        if script.contains(&word) || out.iter().any(|f| f.1.contains(&word)) {
            let text = std::fs::read_to_string(home.join(format!("effects/{n}.toml"))).unwrap_or_default();
            out.push((format!("../effects/{n}.toml"), text));
        }
    }
}
fn short(t: &str) -> String {
    let (mut out, mut inside) = (String::new(), None);
    for l in t.lines() {
        let marks = l.matches("\"\"\"").count();
        match &mut inside {
            Some(n) if marks == 0 => {
                *n += 1;
                if *n > SAME {
                    continue;
                }
            }
            Some(n) => {
                if *n > SAME {
                    out += &format!("# … {} more rows\n", *n - SAME);
                }
                inside = None;
            }
            None if marks == 1 => inside = Some(0),
            None => {}
        }
        out += &format!("{l}\n");
    }
    out
}
fn blocks(t: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = vec![];
    for l in t.lines() {
        if l.starts_with('[') {
            let name = l.split('#').next().unwrap_or(l).trim().trim_matches(['[', ']']);
            let name = name.strip_prefix("entity").map_or(name.into(), |rest| format!("object{rest}"));
            out.push((name, vec![l]));
        } else if let Some(b) = out.last_mut() {
            b.1.push(l);
        }
    }
    out
}
fn key(l: &str) -> Option<&str> {
    let (k, _) = l.split_once('=')?;
    let k = k.trim();
    (!k.is_empty() && k.chars().all(|c| c.is_alphanumeric() || "_.".contains(c))).then_some(k)
}
fn parts(l: &str) -> Vec<String> {
    let Some((k, value)) = key(l).zip(l.split_once('=').map(|p| p.1)) else { return vec![] };
    let mut out = vec![k.to_string()];
    if value.trim_start().starts_with('{') {
        let inner = value.split('=').rev().skip(1).filter_map(|p| p.split(['{', ',', ' ']).rfind(|w| !w.is_empty()));
        out.extend(inner.map(|p| format!("{k}.{p}")));
    }
    out
}
fn keys(t: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (name, lines) in blocks(t) {
        out.extend(lines.iter().flat_map(|l| parts(l)).map(|k| format!("{name}.{k}")));
        out.extend(lines.iter().flat_map(|l| parts(l)).map(|k| format!("*.{k}")));
        out.insert(name);
    }
    out
}
fn special(t: &str, known: &BTreeSet<String>, free: bool) -> String {
    let mut out = String::new();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let mut left = seen.clone();
    for (name, lines) in blocks(t) {
        let at = if free { "*" } else { name.as_str() };
        let new = |l: &&&str| parts(l).iter().any(|k| !known.contains(&format!("{at}.{k}")));
        let some = lines.iter().any(|l| new(&l));
        if !some && (known.contains(&name) || free) {
            continue;
        }
        let mut again = |k: String, most: usize| {
            let n = seen.entry(k).or_default();
            *n += 1;
            *n > most
        };
        let mut dull = name == "object";
        for k in lines.iter().filter(|_| dull).flat_map(|l| parts(l)).collect::<Vec<_>>() {
            let k = format!("object.{k}");
            dull &= known.contains(&k) || again(k, SAME);
        }
        if dull || again(name.clone(), if name == "object" { OBJECTS } else { SAME }) {
            let written = lines[0].split(['[', ']']).find(|w| !w.is_empty()).unwrap_or(&name);
            *left.entry(written.to_string()).or_default() += 1;
            continue;
        }
        let own: Vec<&&str> = if name == "env" { lines.iter().skip(1).filter(new).collect() } else { vec![] };
        let body = if name == "env" { own.into_iter().copied().collect() } else { lines[1..].to_vec() };
        out += lines[0];
        out.push('\n');
        let last = body
            .iter()
            .rposition(|l| key(l).is_some() || l.contains(['{', '}']) || l.contains("\"\"\""))
            .map_or(0, |k| k + 1);
        body[..last].iter().for_each(|l| out += &format!("{l}\n"));
    }
    for (name, n) in left {
        out += &format!("# … {n} more [{name}]\n");
    }
    out
}
fn calls(t: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for l in t.lines() {
        let l = l.split("--").next().unwrap_or("");
        for (i, _) in l.match_indices('(') {
            let word: String = l[..i].chars().rev().take_while(|c| c.is_alphanumeric() || "_:.".contains(*c)).collect();
            let word: String = word.chars().rev().collect();
            let word = word.trim_matches(['.', ':']);
            if word.contains([':', '.'])
                && !["math.", "table.", "string.", "vector."].iter().any(|m| word.starts_with(m))
            {
                out.insert(word.to_string());
            }
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE: &str = "[env]\nfog = 1\n[[entity]]\nname = \"a\"\npos = [1, 2, 3]\n";
    #[test]
    fn only_what_the_base_lacks_remains() {
        let new = "# Shows mist.\n# Two of them.\n[env]\nfog = 2\nhaze = 3\n[[entity]]\nname = \"b\"\n\n# next\n[[mist]]\nsize = 4\n\
                   [[mist]]\nsize = 5\n[[mist]]\nsize = 6\n";
        let s = special(new, &keys(BASE), false);
        assert_eq!(s, "[env]\nhaze = 3\n[[mist]]\nsize = 4\n[[mist]]\nsize = 5\n# … 1 more [mist]\n");
        assert_eq!(header(new, '#'), "Shows mist. Two of them.");
    }
    #[test]
    fn objects_are_shown_for_what_is_new_about_them() {
        let lamp = |n: &str, light: &str| format!("[[object]]\nname = \"{n}\"\nlight = {{ {light} }}\n");
        let plain = ["a", "b", "c"].map(|n| lamp(n, "power = 3")).concat();
        let t = format!("{plain}{}[[object]]\nlight.kind = \"tube\"\n", lamp("d", "power = 3, size = [1, 2]"));
        let s = special(&t, &keys(BASE), false);
        let shown = ["\"a\"", "\"b\"", "\"c\"", "\"d\"", "light.kind"].map(|w| s.contains(w));
        assert_eq!(shown, [true, true, false, true, true], "{s}");
        assert!(s.ends_with("# … 1 more [object]\n"), "{s}");
        assert!(keys(&t).contains("object.light.size"));
    }
    #[test]
    fn long_rows_are_cut() {
        let t = "[[place]]\nmodel = \"a\"\nrows = \"\"\"\n1 0 1\n2 0 2\n3 0 3\n\"\"\"\n\n[[place]]\nmodel = \"b\"\n";
        let s = special(&short(t), &keys(BASE), false);
        assert!(
            s.starts_with("[[place]]\nmodel = \"a\"\nrows = \"\"\"\n1 0 1\n2 0 2\n# … 1 more rows\n\"\"\"\n[[place]]"),
            "{s}"
        );
    }
    #[test]
    fn shaders_are_found_by_their_name() {
        assert_eq!(shaders("shader = \"ink\"\nfx:ring{ life = 1, shader = \"wave\" }\nshader = 3"), ["ink", "wave"]);
    }
    #[test]
    fn calls_are_found() {
        let t = "local x = fx:burst({}) -- fx:no(1)\nmath.sin(2) cam:shake(0.5) foo(3)";
        assert_eq!(calls(t), ["cam:shake", "fx:burst"]);
    }
}
