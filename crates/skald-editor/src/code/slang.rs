use crate::theme;
use egui::Color32;

const WORDS: [&str; 26] = [
    "return",
    "if",
    "else",
    "for",
    "while",
    "do",
    "break",
    "continue",
    "discard",
    "switch",
    "case",
    "default",
    "struct",
    "static",
    "const",
    "inout",
    "in",
    "out",
    "let",
    "var",
    "func",
    "typedef",
    "namespace",
    "true",
    "false",
    "uniform",
];
const KINDS: [&str; 35] = [
    "void", "float", "float2", "float3", "float4", "float3x3", "float4x4", "half", "half2", "half3", "half4", "int",
    "int2", "int3", "int4", "uint", "uint2", "uint3", "uint4", "bool", "bool2", "bool3", "bool4", "Values", "Image",
    "Grid", "Surface", "Point", "Particle", "Ribbon", "Cell", "Speck", "Pixel", "Water", "Ui",
];

fn letter(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
pub(super) fn pieces(text: &str, put: &mut impl FnMut(&str, Color32)) {
    let (mut at, mut plain) = (0, 0);
    let mut fresh = true;
    while let Some(c) = text[at..].chars().next() {
        let Some((n, ink)) = token(&text[at..], fresh, text[..at].chars().next_back()) else {
            fresh = c == '\n' || fresh && c.is_whitespace();
            at += c.len_utf8();
            continue;
        };
        fresh = false;
        if ink != theme::text() {
            if plain < at {
                put(&text[plain..at], theme::text());
            }
            put(&text[at..at + n], ink);
            plain = at + n;
        }
        at += n;
    }
    if plain < text.len() {
        put(&text[plain..], theme::text());
    }
}
fn token(t: &str, fresh: bool, before: Option<char>) -> Option<(usize, Color32)> {
    let c = t.chars().next()?;
    let line = t.find('\n').unwrap_or(t.len());
    let run = |ok: fn(char) -> bool| t.find(|c: char| !ok(c)).unwrap_or(t.len());
    if t.starts_with("//") {
        return Some((line, theme::faint()));
    }
    if let Some(rest) = t.strip_prefix("/*") {
        return Some((rest.find("*/").map_or(t.len(), |n| n + 4), theme::faint()));
    }
    if fresh && c == '#' {
        return Some((t[..line].find("//").unwrap_or(line), theme::weak()));
    }
    if let Some(rest) = t.strip_prefix('"') {
        let end = rest.find(['"', '\n']).map_or(t.len(), |n| n + 1 + usize::from(rest[n..].starts_with('"')));
        return Some((end, theme::good()));
    }
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    if c.is_ascii_digit() || c == '.' && digit(t[1..].chars().next()) && !before.is_some_and(letter) {
        return Some((run(|c| letter(c) || c == '.'), theme::code()));
    }
    if !letter(c) {
        return None;
    }
    let n = run(letter);
    let w = &t[..n];
    let ink = match () {
        _ if before == Some('.') => theme::text(),
        _ if WORDS.contains(&w) => theme::accent(),
        _ if KINDS.contains(&w) => theme::link(),
        _ if t[n..].starts_with('(') => theme::bright(),
        _ => theme::text(),
    };
    Some((n, ink))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn all(t: &str) -> Vec<(String, Color32)> {
        let mut out = vec![];
        pieces(t, &mut |t, c| out.push((t.to_string(), c)));
        out
    }
    #[test]
    fn every_letter_stays() {
        let t = "// ä\n#include \"a.slang\" // x\n/* b\n c */ float3 f(Point p) { return .5 * p.uv.x2 + 1e3; } \"ü\"“\n\t…/*";
        for i in (0..=t.len()).filter(|i| t.is_char_boundary(*i)) {
            assert_eq!(all(&t[..i]).into_iter().map(|p| p.0).collect::<String>(), t[..i]);
        }
    }
    #[test]
    fn words_have_their_colours() {
        let p = all("  #if MOSS // why\nfloat3 c = noise(p.world * .5) + v.light(2.0);\nreturn c; // done");
        let of = |w: &str| p.iter().find(|p| p.0 == w).map(|p| p.1);
        assert_eq!(of("#if MOSS "), Some(theme::weak()));
        assert_eq!(of("// why"), Some(theme::faint()));
        assert_eq!(of("float3"), Some(theme::link()));
        assert_eq!(of("noise"), Some(theme::bright()));
        assert_eq!((of(".5"), of("2.0")), (Some(theme::code()), Some(theme::code())));
        assert_eq!(of("return"), Some(theme::accent()));
        assert_eq!(of("light"), None);
    }
}
