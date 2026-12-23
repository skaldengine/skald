//! Auszeichnungen im Text: `<gold>Wort</gold>` wechselt den Stil, `<icon:kompass>` und `<key:use>` setzen Zeichen ein,
//! `<<` steht für eine spitze Klammer.

/// Ein Stück Text mit den Stilen, die dort gelten, die innersten zuletzt
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text { text: String, styles: Vec<String> },
    Icon { name: String, styles: Vec<String> },
    Key { action: String, styles: Vec<String> },
}

pub fn parse(t: &str) -> Vec<Piece> {
    let (mut out, mut open, mut text) = (vec![], vec![], String::new());
    let mut rest = t;
    while let Some(k) = rest.find('<') {
        text += &rest[..k];
        rest = &rest[k + 1..];
        if let Some(r) = rest.strip_prefix('<') {
            text.push('<');
            rest = r;
            continue;
        }
        let Some((tag, after)) = rest.split_once('>').filter(|(t, _)| is_tag(t)) else {
            // Eine einzelne Klammer bleibt stehen
            text.push('<');
            continue;
        };
        flush(&mut out, &mut text, &open);
        rest = after;
        if let Some(name) = tag.strip_prefix('/') {
            // `</>` schließt den innersten Stil
            let k = if name.is_empty() { open.len().checked_sub(1) } else { open.iter().rposition(|o| o == name) };
            open.truncate(k.unwrap_or(open.len()));
        } else if let Some(n) = tag.strip_prefix("icon:") {
            out.push(Piece::Icon { name: n.into(), styles: open.clone() });
        } else if let Some(n) = tag.strip_prefix("key:") {
            out.push(Piece::Key { action: n.into(), styles: open.clone() });
        } else {
            open.push(tag.to_string());
        }
    }
    text += rest;
    flush(&mut out, &mut text, &open);
    out
}
fn is_tag(t: &str) -> bool {
    let t = t.strip_prefix('/').unwrap_or(t);
    t.len() < 40 && t.chars().all(|c| c.is_alphanumeric() || "_-:".contains(c))
}
fn flush(out: &mut Vec<Piece>, text: &mut String, open: &[String]) {
    if !text.is_empty() {
        out.push(Piece::Text { text: std::mem::take(text), styles: open.to_vec() });
    }
}
/// Nur der Text, ohne Auszeichnungen
pub fn plain(t: &str) -> String {
    parse(t).into_iter().map(|p| if let Piece::Text { text, .. } = p { text } else { String::new() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn styles_nest_and_symbols_stand_alone() {
        let t =
            |s: &str, st: &[&str]| Piece::Text { text: s.into(), styles: st.iter().map(|s| s.to_string()).collect() };
        assert_eq!(parse("a <b>c <i>d</i></b> e"), [t("a ", &[]), t("c ", &["b"]), t("d", &["b", "i"]), t(" e", &[])]);
        assert_eq!(parse("3 < 4 <<x>"), [t("3 < 4 <x>", &[])]);
        assert_eq!(parse("<key:use>"), [Piece::Key { action: "use".into(), styles: vec![] }]);
        assert_eq!(plain("<gold>Drei</> Tage"), "Drei Tage");
    }
}
