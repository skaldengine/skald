use super::{
    members::Members,
    told::{All, Said, say},
};
use std::fmt::Write;

pub(super) fn engine(name: &str, all: &Members, said: &All, own: &[(String, String)]) -> String {
    let told = |word: &str| said.get(&(name, word)).copied();
    let mut out = format!("declare extern type {name} with\n\n");
    let mut put = |told: Option<Said>, line: String| {
        for line in say(told.map_or("", |t| t.help)).lines().chain(line.lines()) {
            let _ = writeln!(out, "    {line}");
        }
    };
    for (field, known) in all.fields.iter().filter(|f| !f.0.starts_with('_') && !all.is_call(f.0)) {
        let told = told(field);
        let access = if known.write.is_none() { "read " } else { "" };
        let line = match told {
            _ if all.calls.contains_key(field) => format!("{field}: any"),
            Some(t) => format!("{access}{field}{}", t.kind),
            None => known.line(field),
        };
        put(told, line);
    }
    for (call, known) in all.calls.iter().filter(|c| !c.0.starts_with('_') && all.is_call(c.0)) {
        let told = told(call);
        if name == "Object" && matches!(call.as_str(), "get" | "add") {
            put(told, reached(call, own));
            continue;
        }
        let known = told.map_or(known.as_str(), |t| t.kind);
        let gap = if known.starts_with("()") { "" } else { ", " };
        put(told, format!("function {call}(self{gap}{}", &known[1..]));
    }
    if all.open {
        out += "    [string]: any\n";
    }
    out + "end\n\n"
}
fn reached(call: &str, own: &[(String, String)]) -> String {
    let more = if call == "add" { ", values: any?" } else { "" };
    let one = |(word, kind): &(String, String)| format!("function {call}(self, name: \"{word}\"{more}): {kind}\n");
    own.iter().map(one).collect::<String>() + &format!("function {call}(self, name: string{more}): any")
}
