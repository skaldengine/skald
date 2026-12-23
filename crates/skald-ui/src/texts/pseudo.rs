//! Scheinsprachen zum Testen: `xx` macht jeden Text länger und setzt Akzente, `xr` läuft von rechts nach links.
//! Was im Bild noch normal aussieht, steht fest im Skript und lässt sich nicht übersetzen.
use super::message::{Part, parse};

pub fn is(lang: &str) -> bool {
    lang == "xx" || lang == "xr"
}
pub fn make(lang: &str, source: &str) -> String {
    let Ok(parts) = parse(source) else { return source.into() };
    let body = write(&parts, lang == "xr");
    if lang == "xr" { body } else { format!("[{body}{}]", " ·".repeat(source.chars().count() * 2 / 5 / 2)) }
}
fn write(parts: &[Part], right: bool) -> String {
    let mut out = String::new();
    for p in parts {
        match p {
            Part::Text(t) => out += &dress(t, right),
            Part::Arg(n) => out += &format!("{{{n}}}"),
            Part::Number(n) => out += &format!("{{{n}, number}}"),
            Part::Count => out.push('#'),
            Part::Choose { arg, kind, cases } => {
                out +=
                    &format!("{{{arg}, {}, ", format!("{kind:?}").to_lowercase().replace("ordinal", "selectordinal"));
                for (k, c) in cases {
                    out += &format!("{k} {{{}}} ", write(c, right));
                }
                out.push('}');
            }
        }
    }
    out
}
/// Buchstaben tauschen, Auszeichnungen in spitzen Klammern bleiben
fn dress(t: &str, right: bool) -> String {
    let (mut out, mut tag, mut word) = (String::new(), false, false);
    for c in t.chars() {
        if c == '<' || tag {
            tag = c != '>';
            if word {
                out.push('\u{202c}');
                word = false;
            }
            out.push(c);
            if "{}".contains(c) {
                out.push(c);
            }
            continue;
        }
        if right {
            // Jedes Wort bekommt die umgekehrte Richtung aufgezwungen
            match (c.is_whitespace(), word) {
                (false, false) => out.push('\u{202e}'),
                (true, true) => out.push('\u{202c}'),
                _ => {}
            }
            word = !c.is_whitespace();
            out.push(c);
        } else {
            out.push(accent(c));
        }
        if "{}".contains(c) {
            out.push(c);
        }
    }
    if word {
        out.push('\u{202c}');
    }
    out
}
fn accent(c: char) -> char {
    const FROM: &str = "aceginorsuyzACEINORSUYZ";
    const TO: &str = "áçêğîñöřšüýžÁÇÊÎÑÖŘŠÜÝŽ";
    FROM.chars().position(|f| f == c).and_then(|k| TO.chars().nth(k)).unwrap_or(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placeholders_and_tags_survive() {
        let t = make("xx", "Bring <gold>{n, plural, one {# log} other {# logs}}</gold> now");
        assert!(t.starts_with("[Břîñğ <gold>{n, plural, one {# löğ} other {# löğš} }</gold> ñöw"), "{t}");
        assert!(parse(&t).is_ok());
        assert_eq!(make("xr", "a <b>c"), "\u{202e}a\u{202c} <b>\u{202e}c\u{202c}");
        assert!(make("xx", "{{t}}").starts_with("[{{t}}"));
    }
}
