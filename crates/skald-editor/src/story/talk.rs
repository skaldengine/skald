//! Ein Gespräch als Graph. Gelesen wird nachsichtig, Zeile für Zeile: Auch mit einem Fehler im Text bleibt das Bild
//! stehen. Ob das Spiel den Text annimmt, sagt [`check`].
use crate::{
    graph::{Edge, Graph, Node, Row},
    theme::{self, icons},
};
use skald_core::story::Talk;
use skald_edit::Project;

/// So viele gesprochene Zeilen zeigt ein Kasten
const SPOKEN: usize = 5;

/// Knoten eines Gesprächs: Name und Text
pub fn nodes(p: &Project, file: &str) -> Vec<(String, String)> {
    let all = p.list(file).into_iter().filter(|i| !i.key.is_empty());
    all.map(|i| (i.key, p.source(i.id).unwrap_or_default())).collect()
}
/// Nimmt das Spiel diesen Text an? `cast` leer: noch unbekannt, dann wird nicht geprüft
pub fn check(name: &str, text: &str, cast: &[String]) -> Option<String> {
    let e = Talk::parse(name, text, cast).err().filter(|_| !cast.is_empty())?;
    Some(e.chain().skip(1).map(|c| c.to_string()).collect::<Vec<_>>().join(": ")).filter(|t| !t.is_empty())
}
/// Ein Sprung: aus welcher Zeile, wohin
type Way = (Option<usize>, String);

pub fn graph(all: &[(String, String)]) -> Graph {
    let mut out = vec![];
    let mut ways = vec![];
    for (i, (name, text)) in all.iter().enumerate() {
        let (rows, to) = scan(text);
        ways.extend(to.into_iter().map(|w| (i, w)));
        out.push(Node {
            key: name.clone(),
            icon: if i == 0 { icons::FLAG } else { icons::CHAT_TEXT },
            title: name.clone(),
            tail: String::new(),
            rows,
        });
    }
    let mut edges: Vec<Edge> = vec![];
    for (from, (row, to)) in ways {
        let known = out.iter().position(|n| n.key == to);
        let to = known.unwrap_or_else(|| {
            let away = to.contains('/');
            let icon = if away { icons::ARROW_SQUARE_OUT } else { icons::WARNING };
            let tail = if away { "" } else { "missing" }.into();
            out.push(Node { title: to.clone(), key: to, icon, tail, rows: vec![] });
            out.len() - 1
        });
        let e = Edge { from, to, row, into: None, maybe: false };
        if !edges.contains(&e) {
            edges.push(e);
        }
    }
    Graph::new(out, edges)
}
fn scan(text: &str) -> (Vec<Row>, Vec<Way>) {
    let (mut rows, mut ways): (Vec<Row>, Vec<Way>) = (vec![], vec![]);
    // Antwort oder Bedingung, unter der man gerade steht: Einrückung und Zeile
    let mut under: Vec<(usize, usize)> = vec![];
    let (mut spoken, mut more) = (0, 0);
    let mut last_spoken = 0;
    for l in text.lines() {
        let t = l.trim_start();
        let indent = l.len() - t.len();
        let t = t.split(" //").next().unwrap_or(t).trim();
        if t.is_empty() || t.starts_with("//") || t.starts_with("==") {
            continue;
        }
        while under.last().is_some_and(|u| u.0 >= indent) {
            under.pop();
        }
        let from = under.last().map(|u| u.1);
        let (body, to) = jump(t);
        let mut row = |icon, text: String, ink| {
            rows.push(Row { icon, text, ink });
            rows.len() - 1
        };
        let new = match t.chars().next().unwrap() {
            '*' | '+' => {
                let (cond, short) = answer(body);
                let icon = if t.starts_with('+') { icons::ARROW_CLOCKWISE } else { icons::HAND_POINTING };
                let k = row(icon, short, theme::ACCENT);
                if !cond.is_empty() {
                    row(icons::KEY, format!("only if {cond}"), theme::CODE);
                }
                Some(k)
            }
            '-' if t.starts_with("->") => None,
            '-' => from,
            '~' => {
                row(icons::LIGHTNING, t[1..].trim().into(), theme::CODE);
                None
            }
            '@' => {
                let name = body.trim_start_matches('@').trim();
                Some(row(icons::FILM_SLATE, name.into(), theme::LINK))
            }
            _ if t == "<-" => {
                row(icons::ARROW_U_UP_LEFT, "back to where it came from".into(), theme::WEAK);
                None
            }
            _ if condition(t) => Some(row(icons::GIT_BRANCH, body.trim_end_matches(':').into(), theme::CODE)),
            _ => {
                spoken += 1;
                if spoken <= SPOKEN {
                    last_spoken = row(icons::CHAT_CIRCLE, speech(t), theme::TEXT);
                } else {
                    more += 1;
                }
                None
            }
        };
        if let Some(to) = to {
            if to == "end" {
                if new.is_none() && from.is_none() {
                    row(icons::STOP_CIRCLE, "ends the conversation".into(), theme::WEAK);
                }
            } else {
                ways.push((new.or(from), to.into()));
            }
        }
        if let Some(k) = new {
            under.push((indent, k));
        }
    }
    if more > 0 {
        rows[last_spoken].text += &format!("  (+{more} more)");
    }
    (rows, ways)
}
/// `…: -> knoten` in den Teil davor und das Ziel. Auch `-> knoten ->`, das zurückkommt
fn jump(t: &str) -> (&str, Option<&str>) {
    // In gesprochenem Text darf ein Pfeil vorkommen: Er zählt nur am Anfang, nach Antworten, Bedingungen und Befehlen
    let may = t.starts_with("->") || t.starts_with(['*', '+', '@', '-']) || condition(t);
    let Some(k) = t.find("->").filter(|_| may) else { return (t, None) };
    let to = t[k + 2..].trim().trim_end_matches("->").trim();
    let to = to.split(" #").next().unwrap_or(to).trim();
    (t[..k].trim(), Some(to).filter(|t| !t.is_empty()))
}
fn condition(t: &str) -> bool {
    let word = |w: &str| t.starts_with(w);
    let cases = ["random:", "cycle:", "sequence:", "else:"];
    (word("if ") || word("elif ")) && t.contains(':') || cases.iter().any(|c| word(c))
}
/// `{bedingung} Kurz | Lang #kennzeichen` → Bedingung und kurzer Text
fn answer(t: &str) -> (String, String) {
    let t = t[1..].trim_start();
    let (cond, rest) = match t.strip_prefix('{').and_then(|r| r.split_once('}')) {
        Some((c, r)) => (c.trim(), r.trim_start()),
        None => ("", t),
    };
    (cond.into(), untagged(rest.split(" | ").next().unwrap_or(rest)).into())
}
/// Stimmung und Kennzeichen gehören zur Regie, gelesen wird der Satz
fn speech(t: &str) -> String {
    let t = untagged(t);
    match t.split_once(": ") {
        Some(("", said)) => said.into(),
        Some((who, said)) => format!("{}: {}", who.split('(').next().unwrap_or(who).trim(), said.trim()),
        None => t.trim_start_matches(':').trim().into(),
    }
}
fn untagged(t: &str) -> &str {
    let tag = |w: &str| w.starts_with('#') && w[1..].starts_with(char::is_alphabetic);
    let mut t = t.trim_end();
    while let Some((a, b)) = t.rsplit_once(' ').filter(|w| tag(w.1)) {
        let _ = b;
        t = a.trim_end();
    }
    t
}
/// Alle Sprünge auf `old` zeigen danach auf `new`, auch der Name des Knotens selbst
pub fn rename(text: &str, old: &str, new: &str) -> String {
    let mut out = String::new();
    for l in text.split_inclusive('\n') {
        let t = l.trim();
        let head = t.strip_prefix("==").map(|n| n.trim_matches(['=', ' ']));
        let line = match (head, jump(t)) {
            (Some(n), _) if n == old => l.replacen(old, new, 1),
            (None, (_, Some(to))) if to == old => {
                let k = l.find("->").unwrap() + 2;
                format!("{}{}", &l[..k], l[k..].replacen(old, new, 1))
            }
            _ => l.into(),
        };
        out += &line;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "== start\nif gate.open: -> gate\nMara (tired, close): You again. #cam:close\n: Wind -> cold.\n\
        * {has(\"key\")} The key | Here is the key. #time:3\n    Mara: At last.\n    -> gate\n+ Rumours -> rumours ->\n\
        * Leave\n    -> end\n@timer 6 -> silence\n\n== gate\nMara: Go.\n~ gate.open = true\n-> camp/start\n";
    fn read() -> Vec<(String, String)> {
        let k = T.find("\n\n== gate").unwrap();
        vec![("start".into(), T[..k].into()), ("gate".into(), T[k + 2..].into())]
    }
    #[test]
    fn answers_and_conditions_lead_on() {
        let g = graph(&read());
        let keys: Vec<&str> = g.nodes.iter().map(|n| n.key.as_str()).collect();
        assert_eq!(keys, ["start", "gate", "rumours", "silence", "camp/start"]);
        assert_eq!(g.nodes[2].tail, "missing");
        let text = |k: usize| g.nodes[0].rows[k].text.as_str();
        assert_eq!((text(0), text(1), text(2)), ("if gate.open", "Mara: You again.", "Wind -> cold."));
        assert_eq!((text(3), text(4)), ("The key", "only if has(\"key\")"));
        let ways: Vec<_> = g.edges.iter().map(|e| (e.from, e.row, e.to)).collect();
        let key = (0, Some(3), 1);
        assert!(ways.contains(&(0, Some(0), 1)) && ways.contains(&key) && ways.contains(&(1, None, 4)), "{ways:?}");
        assert_eq!(ways.len(), 5);
    }
    #[test]
    fn a_new_name_reaches_every_jump() {
        let t = rename(T, "gate", "door");
        assert!(t.contains("if gate.open: -> door\n") && t.contains("== door\n") && t.contains("    -> door\n"));
        assert!(t.contains("~ gate.open = true"), "facts keep their name");
    }
    #[test]
    fn long_talks_stay_short() {
        let (rows, _) = scan(&"A: b\n".repeat(9));
        assert_eq!((rows.len(), rows[4].text.as_str()), (5, "A: b  (+4 more)"));
    }
}
