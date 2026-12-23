//! Einen Vorschlag in die Szenendatei schreiben. Alles andere darin bleibt, wie es ist, auch die Kommentare.
use anyhow::{Context, Result, ensure};
use glam::Vec3;

fn n(v: f32) -> String {
    let t = format!("{:.3}", v as f64);
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}
pub fn list(v: Vec3) -> String {
    format!("[{}, {}, {}]", n(v.x), n(v.y), n(v.z))
}

/// Neues Ding als Abschnitt einer Szene
pub struct New<'a> {
    pub name: &'a str,
    pub model: &'a str,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: Vec3,
    /// `pos.y` zählt ab dem Gelände
    pub ground: bool,
    /// Halbe Kanten und Mitte eines Quaders als Festkörper, bei Größe 1
    pub solid: Option<(Vec3, Vec3)>,
}
impl New<'_> {
    pub fn toml(&self) -> String {
        let mut t = "[[entity]]\n".to_string();
        if !self.name.is_empty() {
            t += &format!("name = \"{}\"\n", self.name);
        }
        t += &format!("model = \"{}\"\npos = {}\n", self.model, list(self.pos));
        if self.yaw != 0.0 {
            t += &format!("rot = [{}, 0, 0]\n", n(self.yaw));
        }
        if self.scale != Vec3::ONE {
            let s = self.scale;
            t += &if s.x == s.y && s.y == s.z {
                format!("scale = {}\n", n(s.x))
            } else {
                format!("scale = {}\n", list(s))
            };
        }
        if self.ground {
            t += "ground = true\n";
        }
        if let Some((half, mid)) = self.solid {
            t += &format!("collider = {{ shape = \"box\", size = {}, offset = {} }}\n", list(half), list(mid));
        }
        t
    }
}
/// Abschnitt anhängen
pub fn append(file: &str, block: &str) -> String {
    format!("{}\n\n{block}", file.trim_end())
}
/// Ein benanntes Ding umsetzen: nur `pos` und die erste Zahl von `rot` ändern sich
pub fn shift(file: &str, name: &str, pos: Vec3, yaw: f32) -> Result<String> {
    let mut lines: Vec<String> = file.lines().map(String::from).collect();
    let is = |l: &str, k: &str| l.trim_start().strip_prefix(k).is_some_and(|r| r.trim_start().starts_with('='));
    let wanted = |l: &str| is(l, "name") && l.split('"').nth(1) == Some(name);
    let at = lines.iter().position(|l| wanted(l)).with_context(|| {
        format!("'{name}' is not in the scene file. A script or a zone creates it, so write the position there")
    })?;
    let table = |l: &String| l.trim_start().starts_with('[');
    let from = lines[..at].iter().rposition(table).context("the scene file has no [[entity]] before that name")?;
    ensure!(lines[from].trim_start().starts_with("[[entity]]"), "'{name}' is not an [[entity]] of the scene file");
    let to = lines[at..].iter().position(table).map_or(lines.len(), |k| at + k);
    let find = |lines: &[String], k: &str| (from..to).find(|i| is(&lines[*i], k));
    let comment = |l: &str| l.split_once('#').map_or(String::new(), |c| format!("  #{}", c.1));
    // Neigung und Rollen bleiben
    let rest = find(&lines, "rot").and_then(|i| {
        let l = lines[i].split('#').next()?;
        let v: Vec<f32> =
            l.split_once('[')?.1.split(']').next()?.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        (v.len() == 3).then(|| (v[1], v[2]))
    });
    let (pitch, roll) = rest.unwrap_or_default();
    let new = [("pos", list(pos)), ("rot", list(Vec3::new(yaw, pitch, roll)))];
    let mut more = vec![];
    for (k, v) in new {
        match find(&lines, k) {
            Some(i) => {
                ensure!(lines[i].contains(']'), "'{k}' of '{name}' spans several lines, write it in one line first");
                lines[i] = format!("{k} = {v}{}", comment(&lines[i]));
            }
            None => more.push(format!("{k} = {v}")),
        }
    }
    more.into_iter().rev().for_each(|l| lines.insert(at + 1, l));
    Ok(lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    const FILE: &str = "[env]\nfog = 1\n\n[[entity]]\nname = \"a\"\nmodel = \"x\"\npos = [1, 2, 3] # here\nrot = [5, 6, 7]\n\n\
                        [[entity]]\nname = \"b\"\nmodel = \"y\"\n";
    #[test]
    fn only_the_position_changes() {
        let t = shift(FILE, "a", Vec3::new(4.0, 0.5, -1.25), 90.0).unwrap();
        assert!(t.contains("pos = [4, 0.5, -1.25]  # here\nrot = [90, 6, 7]\n"), "{t}");
        let t = shift(FILE, "b", Vec3::X, 0.0).unwrap();
        assert!(t.ends_with("name = \"b\"\npos = [1, 0, 0]\nrot = [0, 0, 0]\nmodel = \"y\"\n"), "{t}");
        assert!(t.starts_with("[env]\nfog = 1\n") && shift(FILE, "c", Vec3::X, 0.0).is_err());
    }
    #[test]
    fn new_things_become_valid_toml() {
        let half = Some((Vec3::splat(0.5), Vec3::Y * 0.5));
        let new =
            New { name: "c", model: "z", pos: Vec3::X, yaw: 30.0, scale: Vec3::splat(2.0), ground: true, solid: half };
        let t: toml::Table = toml::from_str(&append(FILE, &new.toml())).unwrap();
        let e = &t["entity"].as_array().unwrap()[2];
        assert_eq!((e["scale"].as_integer(), e["ground"].as_bool()), (Some(2), Some(true)));
    }
}
