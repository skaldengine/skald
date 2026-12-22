//! Befehle von der Kommandozeile und über MCP an den laufenden Dev-Modus.
use crate::{
    commands::{Arg, COMMANDS, Command, Kind},
    dev,
};
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};
use std::{
    io::{BufRead, Write},
    path::Path,
};

pub fn find(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.name == name)
}
fn value(a: &Arg, v: &str) -> Result<Value> {
    Ok(match a.kind {
        Kind::Num => json!(v.parse::<f64>().with_context(|| format!("{}: '{v}' is not a number", a.name))?),
        Kind::Bool => json!(match v {
            "true" | "yes" | "1" => true,
            "false" | "no" | "0" => false,
            _ => bail!("{}: expected true or false", a.name),
        }),
        // Dateien gelten ab dem Ordner, in dem der Befehl aufgerufen wurde
        Kind::Text if matches!(a.name, "out" | "file") => json!(std::path::absolute(v)?),
        _ => json!(v),
    })
}
/// `--name wert`, `--name=wert`, `name=wert` oder Pflichtangaben der Reihe nach.
pub fn args(c: &Command, words: &[String]) -> Result<Map<String, Value>> {
    let mut m = Map::new();
    let have = || c.args.iter().map(|a| format!("--{}", a.name)).collect::<Vec<_>>().join(", ");
    let mut i = 0;
    let mut place = 0;
    while i < words.len() {
        let w = &words[i];
        i += 1;
        let named =
            w.strip_prefix("--").map(|k| k.split_once('=').map_or((k, None), |(k, v)| (k, Some(v)))).or_else(|| {
                w.split_once('=').filter(|(k, _)| c.args.iter().any(|a| a.name == *k)).map(|(k, v)| (k, Some(v)))
            });
        let (a, v) = match named {
            Some((k, v)) => {
                let a = c
                    .args
                    .iter()
                    .find(|a| a.name == k)
                    .with_context(|| format!("{}: unknown option --{k}. Allowed: {}", c.name, have()))?;
                let v = match v {
                    Some(v) => v.to_string(),
                    None if a.kind == Kind::Bool
                        && !words
                            .get(i)
                            .is_some_and(|w| matches!(w.as_str(), "true" | "false" | "yes" | "no" | "1" | "0")) =>
                    {
                        "true".into()
                    }
                    None => {
                        i += 1;
                        words.get(i - 1).with_context(|| format!("{}: --{k} needs a value", c.name))?.clone()
                    }
                };
                (a, v)
            }
            None => {
                let a = c
                    .args
                    .get(place)
                    .with_context(|| format!("{}: unexpected argument '{w}'. Allowed: {}", c.name, have()))?;
                place += 1;
                (a, w.clone())
            }
        };
        m.insert(a.name.into(), value(a, &v)?);
    }
    Ok(m)
}
pub fn help(c: &Command) -> String {
    let mut s = format!(
        "skald {}{}\n  {}\n",
        c.name,
        c.args.iter().filter(|a| a.need).map(|a| format!(" <{}>", a.name)).collect::<String>(),
        c.help
    );
    for a in c.args {
        let k = match a.kind {
            Kind::Text => "text",
            Kind::Num => "number",
            Kind::Bool => "yes/no",
            Kind::Vec3 => "x,y,z",
            Kind::List => "a,b,c",
        };
        s += &format!("    --{:<8} {:<8} {}{}\n", a.name, k, a.help, if a.need { " (required)" } else { "" });
    }
    s
}
pub fn call(root: &Path, words: &[String]) -> Result<()> {
    let c = find(&words[0])
        .with_context(|| format!("Unknown command '{}'. 'skald docs commands' lists all of them", words[0]))?;
    if words[1..].iter().any(|w| w == "--help" || w == "-h") {
        print!("{}", help(c));
        return Ok(());
    }
    let v = dev::ask(root, c.name, args(c, &words[1..])?)?;
    println!("{}", pretty(&v));
    if v["errors"].as_array().is_some_and(|e| !e.is_empty()) {
        std::process::exit(1);
    }
    Ok(())
}
/// 0.6200000047683716 → 0.62: Rechengenauigkeit der Engine statt Nachkommarauschen
fn tidy(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => json!((n.as_f64().unwrap() * 1e5).round() / 1e5),
        Value::Array(a) => a.iter().map(tidy).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), tidy(v))).collect::<Map<_, _>>().into(),
        v => v.clone(),
    }
}
/// JSON mit einer Zeile je Angabe: gut lesbar und trotzdem kurz.
pub fn pretty(v: &Value) -> String {
    let v = &tidy(v);
    match v {
        Value::Object(o) => {
            let l: Vec<String> = o
                .iter()
                .map(|(k, v)| match v {
                    Value::Array(a) if a.iter().any(|x| x.is_object() || x.as_str().is_some_and(|s| s.len() > 30)) => {
                        format!(
                            "  {k:?}: [\n{}\n  ]",
                            a.iter().map(|x| format!("    {x}")).collect::<Vec<_>>().join(",\n")
                        )
                    }
                    v => format!("  {k:?}: {v}"),
                })
                .collect();
            format!("{{\n{}\n}}", l.join(",\n"))
        }
        v => v.to_string(),
    }
}

// ---- MCP über Standard-Ein-/Ausgabe: eine JSON-Nachricht je Zeile
pub fn mcp(root: &Path, game: &str) -> Result<()> {
    let mut out = std::io::stdout();
    for l in std::io::stdin().lock().lines() {
        let l = l?;
        let Ok(j) = serde_json::from_str::<Value>(&l) else { continue };
        // Benachrichtigungen haben keine id und bekommen keine Antwort
        let Some(id) = j.get("id").filter(|i| !i.is_null()) else { continue };
        let r = match j["method"].as_str().unwrap_or("") {
            "initialize" => Ok(
                json!({"protocolVersion": j["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": "skald", "version": env!("CARGO_PKG_VERSION")},
                "instructions": "Skald is a game engine without an editor: a game is a folder of text files in games/<name>. Change a file, then call 'change': it returns a comparison picture, errors and GPU cost. 'look' shows the picture, 'docs' explains scripts and file formats."}),
            ),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": tools()})),
            "tools/call" => Ok(tool(
                root,
                game,
                j["params"]["name"].as_str().unwrap_or(""),
                j["params"]["arguments"].as_object().cloned().unwrap_or_default(),
            )),
            m => Err(json!({"code": -32601, "message": format!("Unknown method '{m}'")})),
        };
        let a = match r {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
        };
        writeln!(out, "{a}")?;
        out.flush()?;
    }
    Ok(())
}
fn tools() -> Vec<Value> {
    let mut v: Vec<Value> = COMMANDS
        .iter()
        .map(|c| {
            let p: Map<String, Value> = c
                .args
                .iter()
                .map(|a| {
                    let t = match a.kind {
                        Kind::Num => json!({"type": "number", "description": a.help}),
                        Kind::Bool => json!({"type": "boolean", "description": a.help}),
                        Kind::Vec3 => json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": a.help}),
                        Kind::List => json!({"type": "array", "items": {"type": "string"}, "description": a.help}),
                        Kind::Text => json!({"type": "string", "description": a.help}),
                    };
                    (a.name.to_string(), t)
                })
                .collect();
            json!({"name": c.name, "description": c.help, "inputSchema": {"type": "object", "properties": p, "required": c.args.iter().filter(|a| a.need).map(|a| a.name).collect::<Vec<_>>(), "additionalProperties": false}})
        })
        .collect();
    v.push(json!({"name": "check", "description": "Check all files of the game without a graphics card: scenes, scripts, materials, animations, cutscenes.", "inputSchema": {"type": "object", "properties": {}}}));
    v.push(json!({"name": "test", "description": "Let the bots in bots/ play the game without a picture.", "inputSchema": {"type": "object", "properties": {"bot": {"type": "string", "description": "Only this bot"}}}}));
    v.push(json!({"name": "docs", "description": "Read the reference. Without a topic: getting-started.", "inputSchema": {"type": "object", "properties": {"topic": {"type": "string", "description": format!("{}, commands. Any other text is searched for", crate::tools::DOCS.iter().map(|d| d.0).collect::<Vec<_>>().join(", "))}}}}));
    v
}
fn tool(root: &Path, game: &str, name: &str, args: Map<String, Value>) -> Value {
    let r = match name {
        "docs" => crate::tools::docs(args.get("topic").and_then(|t| t.as_str())).map(Value::String),
        "check" => crate::tools::check(root, game)
            .map(|e| if e.is_empty() { json!("Everything is fine") } else { json!(e.join("\n")) }),
        "test" => crate::tools::test(root, game, args.get("bot").and_then(|t| t.as_str()))
            .map(|r| json!(r.iter().map(|x| x.line()).collect::<Vec<_>>().join("\n"))),
        _ => dev::ensure(root, game).and_then(|_| dev::ask(root, name, args)),
    };
    match r {
        Ok(v) => {
            let mut c = vec![json!({"type": "text", "text": v.as_str().map_or_else(|| pretty(&v), String::from)})];
            for p in v["images"].as_array().into_iter().flatten().filter_map(|p| p.as_str()).take(1) {
                if let Ok(d) = jpeg(Path::new(p)) {
                    c.push(json!({"type": "image", "data": base64(&d), "mimeType": "image/jpeg"}));
                }
            }
            json!({"content": c})
        }
        Err(e) => json!({"content": [{"type": "text", "text": format!("{e:#}")}], "isError": true}),
    }
}
fn jpeg(p: &Path) -> Result<Vec<u8>> {
    let i = image::open(p)?.to_rgb8();
    let mut b = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 88).encode_image(&i)?;
    Ok(b)
}
fn base64(d: &[u8]) -> String {
    const C: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len().div_ceil(3) * 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { C[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base64_matches_rfc() {
        assert_eq!(
            ["", "f", "fo", "foo", "foob"].map(|s| base64(s.as_bytes())),
            ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]
        );
    }
    #[test]
    fn arguments() {
        let w = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let c = find("look").unwrap();
        let m = args(c, &w("--at boss --side front --fov 40 --ui false")).unwrap();
        assert_eq!((m["at"].as_str(), m["fov"].as_f64(), m["ui"].as_bool()), (Some("boss"), Some(40.0), Some(false)));
        let m = args(find("variants").unwrap(), &w("env.fog 0.1,0.2 cols=2")).unwrap();
        assert_eq!(
            (m["key"].as_str(), m["values"].as_str(), m["cols"].as_f64()),
            (Some("env.fog"), Some("0.1,0.2"), Some(2.0))
        );
        assert!(args(c, &w("--nosuchoption 1")).is_err());
    }
}
