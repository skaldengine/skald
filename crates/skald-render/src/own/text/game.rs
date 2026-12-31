use super::super::{Does, Kind, OwnShader, Shelf, part::Part, variant};
use anyhow::{Result, ensure};
use std::collections::BTreeSet;

#[derive(Default)]
struct Spliced {
    text: String,
    engine: BTreeSet<String>,
    macros: BTreeSet<String>,
}
impl Spliced {
    fn add(&mut self, shelf: &Shelf, text: &str, label: &str, seen: &mut Vec<String>) -> Result<()> {
        self.text += &format!("#line 1 \"{label}\"\n");
        for (n, l) in text.lines().enumerate() {
            let t = l.trim();
            let file = t.strip_prefix("#include").map(|r| r.trim().trim_matches(['"', '<', '>']));
            if let Some(file) = file {
                if let Some((other, name)) = shelf.sources.get(file) {
                    ensure!(seen.len() < 32, "{label}, line {}: a shader can include at most 32 files", n + 1);
                    if !seen.iter().any(|s| s == file) {
                        seen.push(file.into());
                        self.add(shelf, other, name, seen)?;
                    }
                    self.text += &format!("#line {} \"{label}\"\n", n + 2);
                    continue;
                }
                self.engine.insert(file.into());
                self.text += "\n";
                continue;
            }
            if t.starts_with("#pragma once") || variant::is_ours(t) {
                self.text += "\n";
                continue;
            }
            if let Some(m) = t.strip_prefix("#define ") {
                let end = m.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(m.len());
                self.macros.insert(m[..end].into());
            }
            self.text += l;
            self.text += "\n";
        }
        Ok(())
    }
}

pub(super) fn game(shelf: &Shelf, part: Part) -> Result<String> {
    let (mut top, mut all) = (BTreeSet::new(), String::new());
    for (_, s) in shelf.of(part) {
        let mut one = Spliced::default();
        for (word, v) in &s.switches {
            one.text += &format!("#define {word} {v}\n");
            one.macros.insert(word.clone());
        }
        one.add(shelf, &s.text, &s.label, &mut vec![format!("{}.slang", s.parts().0)])?;
        top.append(&mut one.engine);
        all += &format!("namespace own {{ namespace {} {{\n", s.space());
        if s.values.is_empty() {
            all += "struct Values { int none; };\n";
        }
        all += &one.text;
        all += "#line default\n";
        all += &load(s);
        all += "} }\n";
        one.macros.iter().for_each(|m| all += &format!("#undef {m}\n"));
    }
    top.insert("own_api.slang".into());
    let any = |f: fn(Does) -> bool| shelf.of(part).any(|s| f(s.1.does));
    let more = any(|d| d.particle || d.ribbon);
    if more {
        top.insert("own_more.slang".into());
    }
    let cell = any(|d| d.cell);
    if cell {
        top.insert("own_cell.slang".into());
    }
    let speck = any(|d| d.speck);
    if speck {
        top.insert("own_speck.slang".into());
    }
    let screen = any(|d| d.screen || d.draw);
    if screen {
        top.insert("own_screen.slang".into());
    }
    let light = any(|d| d.light);
    if light {
        top.insert("own_light.slang".into());
    }
    let ui = any(|d| d.ui);
    if ui {
        top.insert("own_ui.slang".into());
    }
    if any(|d| d.water) {
        top.insert("own_pool.slang".into());
    }
    let mut out: String = top.iter().map(|f| format!("#include \"{f}\"\n")).collect();
    out += &all;
    let spots: [(&str, &dyn Fn(&OwnShader) -> bool); 4] = [
        ("surface", &|s| part.shows(s)),
        ("ground", &|s| part.dresses() && s.on.terrain),
        ("thing", &|s| part.dresses() && s.is_thing()),
        ("land", &|s| (part.dresses() || part == Part::Land) && s.on.land),
    ];
    for (name, there) in spots {
        let cases = shelf.of(part).filter(|(_, s)| s.does.surface && there(s));
        let cases =
            cases.map(|(nr, s)| (nr, format!("own::{0}::surface(s, p, own::{0}::load_values(f, at));", s.space())));
        out += &pick(
            &format!("void own_{name}_of(Frame* f, uint nr, uint at, inout own::Surface s, own::Point p)"),
            &cases.collect::<Vec<_>>(),
            name == "land",
        );
    }
    let switch = |head: &str, case: &dyn Fn(&OwnShader) -> Option<String>| switch(shelf, part, head, case);
    out += &switch("void own_decal_of(Frame* f, uint nr, uint at, inout own::Surface s, own::Point p)", &|s| {
        s.does.decal.then(|| format!("own::{0}::decal(s, p, own::{0}::load_values(f, at)); break;", s.space()))
    });
    if any(|d| d.water) {
        out += &switch("void own_water_of(Frame* f, uint nr, uint at, inout own::Water w, own::Point p)", &|s| {
            s.does.water.then(|| format!("own::{0}::water(w, p, own::{0}::load_values(f, at)); break;", s.space()))
        });
    }
    out += &format!("bool own_plain(uint nr) {{\n    return nr > {};\n}}\n", shelf.seen());
    out += &switch("float3 own_move_of(Frame* f, uint nr, uint at, own::Point p)", &|s| {
        (s.does.moves && part.pierces(s))
            .then(|| format!("return own::{0}::move(p, own::{0}::load_values(f, at));", s.space()))
    });
    out += &switch("bool own_hole_of(Frame* f, uint nr, uint at, own::Point p)", &|s| {
        (s.does.holes && part.pierces(s))
            .then(|| format!("return own::{0}::hole(p, own::{0}::load_values(f, at));", s.space()))
    });
    let drawn = |has: fn(Does) -> bool, kind: &str, name: &str| {
        let head = format!("float4 own_{name}_of(Frame* f, uint nr, uint at, own::{kind} p)");
        switch(&head, &|s| {
            has(s.does).then(|| format!("return own::{0}::{name}(p, own::{0}::load_values(f, at));", s.space()))
        })
    };
    if more {
        out += &drawn(|d| d.particle, "Particle", "particle");
        out += &drawn(|d| d.ribbon, "Ribbon", "ribbon");
    }
    if cell {
        out += &drawn(|d| d.cell, "Cell", "cell");
    }
    if speck {
        out += &switch("void own_speck_of(Frame* f, uint nr, uint at, inout own::Speck p)", &|s| {
            s.does.speck.then(|| format!("own::{0}::speck(p, own::{0}::load_values(f, at)); break;", s.space()))
        });
    }
    if screen {
        out += &switch("float3 own_screen_of(Frame* f, uint nr, uint at, own::Pixel p)", &|s| {
            s.does.screen.then(|| format!("return own::{0}::screen(p, own::{0}::load_values(f, at));", s.space()))
        });
        out += &drawn(|d| d.draw, "Pixel", "draw");
    }
    if ui {
        out += &drawn(|d| d.ui, "Ui", "ui");
    }
    if light {
        out += &switch("float3 own_light_of(Frame* f, uint nr, uint at, own::Lit p)", &|s| {
            s.does.light.then(|| format!("return own::{0}::light(p, own::{0}::load_values(f, at));", s.space()))
        });
    }
    Ok(out)
}
fn pick(head: &str, all: &[(usize, String)], plain: bool) -> String {
    let gaps = all.windows(2).any(|w| w[1].0 != w[0].0 + 1);
    if plain || gaps {
        let all: String = all.iter().map(|(nr, does)| format!("    if (nr == {nr}) {does}\n")).collect();
        return format!("{head} {{\n{all}}}\n");
    }
    let all: String = all.iter().map(|(nr, does)| format!("    case {nr}: {does} break;\n")).collect();
    format!("{head} {{\n    switch (nr) {{\n{all}    default: break;\n    }}\n}}\n")
}
fn switch(shelf: &Shelf, part: Part, head: &str, case: &dyn Fn(&OwnShader) -> Option<String>) -> String {
    let mut t = format!("{head} {{\n    switch (nr) {{\n");
    for (nr, s) in shelf.of(part) {
        if let Some(c) = case(s) {
            t += &format!("    case {nr}: {c}\n");
        }
    }
    t += "    default: break;\n    }\n";
    t += if head.starts_with("bool") {
        "    return false;\n}\n"
    } else if head.starts_with("float3") {
        "    return float3(0);\n}\n"
    } else if head.starts_with("float4") {
        "    return float4(0);\n}\n"
    } else {
        "}\n"
    };
    t
}
fn load(s: &OwnShader) -> String {
    let mut t = String::from("Values load_values(Frame* f, uint at) {\n    Values v;\n    float4 r;\n");
    if s.values.is_empty() {
        t += "    v.none = 0;\n";
    }
    for (k, v) in s.values.iter().enumerate() {
        let n = &v.name;
        t += &format!("    r = f->own[at + {k}];\n    ");
        t += &match v.kind {
            Kind::Float(n4) => format!("v.{n} = r.{};\n", &"xyzw"[..n4]),
            Kind::Int => format!("v.{n} = int(r.x);\n"),
            Kind::Bool => format!("v.{n} = r.x != 0;\n"),
            Kind::Image => {
                format!("v.{n}.color_id = int(r.x);\n    v.{n}.normal_id = int(r.y);\n    v.{n}.orm_id = int(r.z);\n")
            }
            Kind::Grid => format!(
                "v.{n}.data = f->grids + uint(r.x);\n    v.{n}.size = int3(int(r.y), int(r.z), int(abs(r.w)));\n    \
                 v.{n}.wrap = r.w < 0;\n"
            ),
            Kind::Picture => format!("v.{n}.id = int(r.x);\n    v.{n}.size = int2(int(r.y), int(r.z));\n"),
        };
    }
    t + "    return v;\n}\n"
}
