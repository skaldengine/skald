//! Aus Knoten wird Slang: je Knoten höchstens eine Zeile, in der Reihenfolge, in der sie einander brauchen.
use super::{
    super::defaults::short,
    kinds::{Base, In, Kind, Ty, find},
};
use serde_json::{Map, Value};
use skald_edit::{Project, ThingId};
use std::collections::BTreeMap;

pub struct Node {
    pub id: ThingId,
    pub name: String,
    pub kind: &'static Kind,
    /// Seine Tabelle in der Datei: Zahlen, oder Namen anderer Knoten
    pub v: Map<String, Value>,
}
/// Alle Knoten einer Datei, oder was an ihr nicht stimmt
pub fn read(p: &Project, file: &str) -> Result<Vec<Node>, String> {
    let mut out: Vec<Node> = vec![];
    for i in p.list(file).into_iter().filter(|i| i.key == "node") {
        let v = p.values(i.id).and_then(|v| v.as_object().cloned()).unwrap_or_default();
        let text = |k: &str| v.get(k).and_then(|t| t.as_str()).unwrap_or_default().to_string();
        let (name, kind) = (text("name"), text("kind"));
        if !good(&name) {
            return Err(format!("Line {}: a node needs a name of letters, digits and _, not '{name}'", i.line));
        }
        if out.iter().any(|n| n.name == name) {
            return Err(format!("Line {}: there are two nodes called {name}. Give one another name", i.line));
        }
        let Some(kind) = find(&kind) else {
            let all: Vec<&str> = super::kinds::KINDS.iter().map(|k| k.id).collect();
            return Err(format!("Line {}: there is no node of the kind '{kind}'. Use {}", i.line, all.join(", ")));
        };
        out.push(Node { id: i.id, name, kind, v });
    }
    Ok(out)
}
pub fn good(name: &str) -> bool {
    let first = name.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
    first && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
/// `wood.height`: Knoten und Ausgang
pub fn link(v: &Value) -> Option<(&str, &str)> {
    let t = v.as_str()?;
    Some(t.split_once('.').unwrap_or((t, "")))
}

struct Pen<'a> {
    all: &'a [Node],
    /// Knoten, deren Zeile schon steht, und die Art eines [`Ty::Any`]
    done: BTreeMap<usize, Ty>,
    /// Auf dem Weg hierher. Wer noch einmal vorkommt, steht in einem Kreis
    open: Vec<usize>,
    lines: Vec<String>,
}
impl Pen<'_> {
    /// Was an diesem Eingang ankommt, in der Art, die er haben will. `None`: Das Material entscheidet
    fn arg(&mut self, k: usize, i: &In) -> Result<Option<(String, Ty)>, String> {
        let n = &self.all[k];
        let got = match n.v.get(i.key) {
            Some(v @ Value::String(_)) => {
                let (name, out) = link(v).unwrap_or_default();
                self.out(&n.name, i.key, name, out)?
            }
            Some(Value::Number(x)) => (short(x.as_f64().unwrap_or_default()), Ty::One),
            Some(Value::Array(a)) if a.len() >= 3 => (three(a), Ty::Three),
            Some(_) => {
                return Err(format!("{}: {} has to be a number, three numbers or the name of a node", n.name, i.key));
            }
            None => match i.base {
                Base::Number(x) => (short(x.into()), Ty::One),
                Base::Code(t, _) => (t.into(), i.ty),
                Base::Material => return Ok(None),
            },
        };
        Ok(Some(match i.ty {
            Ty::Any => got,
            want => (turned(got, want), want),
        }))
    }
    fn out(&mut self, who: &str, key: &str, name: &str, out: &str) -> Result<(String, Ty), String> {
        let Some(k) = self.all.iter().position(|n| n.name == name) else {
            return Err(format!(
                "{who}: {key} comes from '{name}', and there is no such node. Connect it to another one"
            ));
        };
        let kind = self.all[k].kind;
        let Some((out, ty)) = kind.outs.iter().find(|o| o.0 == out || out.is_empty()) else {
            let all: Vec<&str> = kind.outs.iter().map(|o| o.0).filter(|o| !o.is_empty()).collect();
            let has = if all.is_empty() { "one result without a name".into() } else { all.join(", ") };
            return Err(format!("{who}: {name} has no result '{out}', it has {has}"));
        };
        self.node(k)?;
        let ty = if *ty == Ty::Any { self.done[&k] } else { *ty };
        let v = format!("n_{name}");
        let code = match (kind.id, *out) {
            ("value" | "color", _) => format!("v.{name}"),
            ("texture", "color") => v + ".rgb",
            ("texture", "height") => v + ".a",
            ("texture", _) => format!("v.{name}.wrap_orm(p, {}).g", self.all_args(k)?[0].0),
            ("place", "local") => "p.local".into(),
            ("place", "world") => "p.world".into(),
            ("place", "height") => "p.world.y".into(),
            ("place", "up") => "p.normal.y".into(),
            ("place", "distance") => "p.distance".into(),
            ("place", _) => "p.seed".into(),
            ("cells", "middle") => v + ".x",
            ("cells", _) => format!("({v}.y - {v}.x)"),
            _ => v,
        };
        Ok((code, ty))
    }
    fn all_args(&mut self, k: usize) -> Result<Vec<(String, Ty)>, String> {
        let ins = self.all[k].kind.ins;
        ins.iter().filter_map(|i| self.arg(k, i).transpose()).collect()
    }
    /// Die Zeile eines Knotens, und vorher alle, die er braucht
    fn node(&mut self, k: usize) -> Result<(), String> {
        if self.done.contains_key(&k) {
            return Ok(());
        }
        let n = &self.all[k];
        if self.open.contains(&k) {
            return Err(format!("{} would need itself. Take one of the lines of this circle away", n.name));
        }
        self.open.push(k);
        let args = self.all_args(k)?;
        self.open.pop();
        let a = |i: usize| args[i].0.as_str();
        let at = |i: usize| format!("{} * {}", a(i), a(i + 1));
        let (mut ty, mut of) = (Ty::One, "float");
        let code = match n.kind.id {
            "texture" => {
                of = "float4";
                format!("v.{}.wrap(p, {})", n.name, a(0))
            }
            "time" => format!("p.time * {}", a(0)),
            "noise" => format!("noise({})", at(0)),
            "clouds" => format!("fbm({}, 5)", at(0)),
            "cells" => {
                of = "float2";
                format!("cells({})", at(0))
            }
            "stripes" => format!(".5 + .5 * sin({} * 6.283)", at(0)),
            "rim" => format!("edge(p, {})", a(0)),
            "mix" => {
                (ty, of) = (Ty::Three, "float3");
                format!("lerp({}, {}, {})", a(0), a(1), a(2))
            }
            "range" => format!("smoothstep({}, {}, {})", a(1), a(2), real(a(0).into())),
            "math" => {
                if args.iter().any(|a| a.1 == Ty::Three) {
                    (ty, of) = (Ty::Three, "float3");
                }
                let [a, b] = [0, 1].map(|i| real(turned(args[i].clone(), ty)));
                match n.v.get("op").and_then(|o| o.as_str()).unwrap_or("add") {
                    "add" => format!("{a} + {b}"),
                    "subtract" => format!("{a} - {b}"),
                    "multiply" => format!("{a} * {b}"),
                    "divide" => format!("{a} / {b}"),
                    "smaller" => format!("min({a}, {b})"),
                    "larger" => format!("max({a}, {b})"),
                    "power" => format!("pow(max({a}, 0), {b})"),
                    o => {
                        let all = super::kinds::OPS.join(", ");
                        return Err(format!("{}: there is no op '{o}'. Use {all}", n.name));
                    }
                }
            }
            // Sie haben keine Zeile, ihr Ausgang sagt alles
            _ => String::new(),
        };
        if !code.is_empty() {
            self.lines.push(format!("    {of} n_{} = {code};\n", n.name));
        }
        self.done.insert(k, ty);
        Ok(())
    }
}
fn turned((code, from): (String, Ty), to: Ty) -> String {
    match (from, to) {
        (Ty::One, Ty::Three) => format!("float3({code})"),
        // So hell, wie das Auge sie sieht
        (Ty::Three, Ty::One) => format!("dot({code}, float3(.3, .6, .1))"),
        _ => code,
    }
}
/// Aus zwei ganzen Zahlen rechnet Slang wieder eine ganze: 1 / 2 wäre 0, und `pow` nimmt sie gar nicht
fn real(code: String) -> String {
    if code.chars().all(|c| c.is_ascii_digit() || c == '-') { code + ".0" } else { code }
}
fn three(a: &[Value]) -> String {
    let all: Vec<String> = a.iter().take(3).map(|x| short(x.as_f64().unwrap_or_default())).collect();
    format!("float3({})", all.join(", "))
}
/// Der ganze Text von `shaders/<name>.slang`
pub fn write(all: &[Node], name: &str) -> Result<String, String> {
    let ends: Vec<usize> = (0..all.len()).filter(|k| all[*k].kind.is_end()).collect();
    let [end] = ends[..] else {
        return Err(format!("There has to be exactly one node of the kind surface, here are {}", ends.len()));
    };
    let has = |k: &str| all[end].v.contains_key(k);
    let mut out =
        format!("// {name}: drawn with nodes. Change {name}.nodes.toml in the Shaders panel, not this text.\n");
    out += &format!("//\n// materials.toml:\n//     [{name}]\n");
    if has("opacity") {
        out += "//     veil = { opacity = 1 }\n";
    }
    if has("push") {
        out += "//     reach = 0.3\n";
    }
    out += &format!("//     shader = \"{name}\"\n");
    out += &values(all);
    let pen = || Pen { all, done: BTreeMap::new(), open: vec![], lines: vec![] };
    let input = |k: &str| all[end].kind.input(k).unwrap();

    let (mut p, mut set) = (pen(), String::new());
    for (key, field) in [
        ("color", "s.color = {};"),
        ("rough", "s.rough = saturate({});"),
        ("metal", "s.metal = saturate({});"),
        ("glow", "s.glow = {};"),
        ("opacity", "s.opacity *= saturate({});"),
    ] {
        if let Some((code, _)) = p.arg(end, input(key))? {
            set += &format!("    {}\n", field.replace("{}", &code));
        }
    }
    let (hole, push) = (has("hole"), has("push"));
    if !set.is_empty() || !hole && !push {
        out += &format!("\nvoid surface(inout Surface s, Point p, Values v) {{\n{}{set}}}\n", p.lines.concat());
    }
    for (on, key, head, end_line) in [
        (hole, "hole", "bool hole(Point p, Values v)", "return {} > .5;"),
        (push, "push", "float3 move(Point p, Values v)", "return p.normal * {};"),
    ] {
        let mut p = pen();
        if let Some((code, _)) = p.arg(end, input(key))?.filter(|_| on) {
            let line = end_line.replace("{}", &format!("({code})"));
            out += &format!("\n{head} {{\n{}    {line}\n}}\n", p.lines.concat());
        }
    }
    Ok(out)
}
/// `struct Values`: jeder Knoten, den jemand einstellen kann
fn values(all: &[Node]) -> String {
    let mut out = String::new();
    for n in all {
        let get = |k: &str| n.v.get(k);
        let number = |k: &str| get(k).and_then(|x| x.as_f64());
        let note = get("note").and_then(|t| t.as_str()).unwrap_or_default().replace(['\n', '\r'], " ");
        let (code, more) = match n.kind.id {
            "value" => {
                let limits = number("from").zip(number("to")).filter(|(a, b)| a < b);
                let limits = limits.map(|(a, b)| format!("{} to {}", short(a), short(b))).unwrap_or_default();
                (format!("float {} = {};", n.name, short(number("value").unwrap_or_default())), limits)
            }
            "color" => {
                let v = get("value").and_then(|v| v.as_array()).filter(|a| a.len() >= 3);
                // Daran erkennt der Editor, dass die drei Zahlen eine Farbe sind
                let said = format!("{} {note}", n.name).to_lowercase();
                let more = if ["color", "colour", "tint"].iter().any(|w| said.contains(w)) { "" } else { "a colour" };
                (format!("float3 {} = {};", n.name, v.map_or("float3(1, 1, 1)".into(), |v| three(v))), more.into())
            }
            "texture" => (format!("Image {};", n.name), "a texture set".into()),
            _ => continue,
        };
        let said: Vec<&str> = [note.trim(), more.as_str()].into_iter().filter(|t| !t.is_empty()).collect();
        out += &format!("    {code}{}{}\n", if said.is_empty() { "" } else { " // " }, said.join(", "));
    }
    if out.is_empty() { out } else { format!("struct Values {{\n{out}}}\n") }
}
