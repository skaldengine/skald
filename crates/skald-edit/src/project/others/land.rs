use super::super::Project;
use crate::{ThingId, Value};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, json};
use skald_core::scene::object::closest;
use skald_land::LandDesc;
use std::collections::BTreeSet;

pub(crate) const PIECES: &[&str] = &["river", "lake", "peak", "plateau", "valley", "cliff", "road", "path"];
const LIKE: [&str; 5] = ["width", "paint", "surface", "tile", "bridge"];
const BARE: [&str; 6] = ["gravel", "earth", "dirt", "path", "road", "sand"];

impl Project {
    pub fn land_files(&mut self, land: &str) -> Result<Vec<String>> {
        let main = format!("lands/{land}.toml");
        if !self.has(&main) {
            let all: Vec<String> = self.below("lands").iter().filter_map(|f| own_name(f)).collect();
            let near = closest(land, all.iter().map(String::as_str)).map(|n| format!(", did you mean '{n}'?"));
            bail!("there is no landscape {main}{} 'skald land sketch' writes one", near.unwrap_or(".".into()));
        }
        self.open(&main)?;
        self.open_folder(&format!("lands/{land}"))?;
        let dir = format!("lands/{land}/");
        let more: Vec<String> = self.files().filter(|f| f.starts_with(&dir)).map(String::from).collect();
        Ok(std::iter::once(main).chain(more).collect())
    }
    pub fn add_to_land(
        &mut self,
        files: &[String],
        kind: &str,
        points: &[[f64; 2]],
        name: Option<&str>,
        with: &Map<String, Value>,
    ) -> Result<(ThingId, String)> {
        let one = matches!(kind, "lake" | "peak" | "plateau");
        ensure!(!one || points.len() == 1, "a {kind} has one place, such as -200,40");
        ensure!(one || points.len() > 1, "a {kind} needs at least two places: -200,40 where it starts, 120,-30 …");
        let (first, last) = (json!(points[0]), json!(points[points.len() - 1]));
        let (table, mut v) = match kind {
            "river" => ("layer", json!({ "kind": kind, "from": first, "to": last })),
            "lake" => ("layer", json!({ "kind": kind, "at": first, "radius": 40, "depth": 6 })),
            "peak" => ("layer", json!({ "kind": kind, "at": first, "radius": 200, "height": 90 })),
            "plateau" => ("layer", json!({ "kind": kind, "at": first, "radius": 40, "soft": 25 })),
            "valley" => ("layer", json!({ "kind": kind, "rows": rows(points), "width": 60, "depth": 15 })),
            "cliff" => ("layer", json!({ "kind": kind, "rows": rows(points), "height": 20 })),
            "road" | "path" => ("spline", json!({ "kind": kind, "rows": rows(points) })),
            _ => bail!("a landscape has no '{kind}', only {}", PIECES.join(", ")),
        };
        if kind == "river" && points.len() > 2 {
            v["via"] = json!(points[1..points.len() - 1]);
        }
        if table == "spline" {
            self.like_the_last(files, kind, &mut v);
        }
        let name = match name {
            Some(name) => name.to_string(),
            None => self.free_in(files, kind),
        };
        v["name"] = json!(name);
        for (key, value) in with {
            v[key] = value.clone();
        }
        let has = |f: &&String| self.list(f).iter().any(|i| i.key == table);
        let file = files.iter().rev().find(has).or(files.first()).context("this landscape has no file")?.clone();
        let id = self.add_table(&file, table, true, v)?;
        let texts: Vec<(String, String)> = files.iter().filter_map(|f| Some((f.clone(), self.text(f)?))).collect();
        LandDesc::parse(&texts)?;
        Ok((id, name))
    }
    fn free_in(&self, files: &[String], base: &str) -> String {
        let used: BTreeSet<String> = files.iter().flat_map(|f| self.list(f)).map(|i| i.name).collect();
        let more = (2..).map(|n| format!("{base}{n}"));
        std::iter::once(base.to_string()).chain(more).find(|n| !used.contains(n)).unwrap_or_default()
    }
    fn like_the_last(&self, files: &[String], kind: &str, v: &mut Value) {
        let list: Vec<_> = files.iter().flat_map(|f| self.list(f)).collect();
        let same = |i: &&crate::Info| i.key == "spline" && self.get(i.id, "kind") == Some(json!(kind));
        if let Some(old) = list.iter().rev().find(same) {
            for key in LIKE {
                if let Some(value) = self.get(old.id, key) {
                    v[key] = value;
                }
            }
            return;
        }
        let mut grounds = list.iter().filter(|i| i.key == "ground").map(|i| &i.name);
        if let Some(ground) = grounds.find(|n| BARE.iter().any(|w| n.contains(w))) {
            v["paint"] = json!(ground);
        }
    }
}
fn own_name(file: &str) -> Option<String> {
    let name = file.strip_prefix("lands/")?.strip_suffix(".toml")?;
    (!name.contains('/')).then(|| name.to_string())
}
fn rows(points: &[[f64; 2]]) -> String {
    let tenth = |v: f64| (v * 10.0).round() / 10.0 + 0.0;
    points.iter().map(|p| format!("{:>7} {:>7}\n", tenth(p[0]), tenth(p[1]))).collect()
}

#[test]
fn points_stand_in_columns() {
    let t = rows(&[[-120.04, 3.0], [8.55, -1200.0]]);
    assert_eq!(t.lines().next(), Some("   -120       3"));
    assert!(t.lines().nth(1).unwrap().ends_with("  -1200"));
}
