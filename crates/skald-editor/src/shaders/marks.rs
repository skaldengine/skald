//! Von den Meldungen des Übersetzers zu den Zeilen, die sie meinen. Es gibt drei Schreibweisen: `rock.slang(12): error
//! 30015: …` von älteren, `--> rock.slang:12:5` unter der Meldung von neueren, und `rock.slang: line 12: …` von der Engine.

/// Alles, was `texts` über diese Datei sagt, nach Zeilen sortiert und jede Stelle nur einmal
pub fn marks<'a>(file: &str, texts: impl Iterator<Item = &'a str>) -> Vec<(u32, String)> {
    let mut out: Vec<(u32, String)> = vec![];
    for t in texts {
        // Steht die Stelle unter der Meldung, ist es diese
        let mut said = "";
        for l in t.lines() {
            let l = l.trim();
            let Some((line, rest)) = place(l, file) else {
                if grave(l) {
                    said = l;
                }
                continue;
            };
            let below = l.starts_with("-->");
            let text = if below { std::mem::take(&mut said) } else { rest };
            // Hinweise auf andere Stellen sind selbst keine Fehler
            if text.is_empty() || !below && (rest.starts_with("note") || rest.starts_with("warning")) {
                continue;
            }
            let new = (line, plain(text).to_string());
            if !out.contains(&new) {
                out.push(new);
            }
        }
    }
    out.sort_by_key(|m| m.0);
    out
}
/// Eine Zeile für alles, was keine Stelle nennt
pub fn first(t: &str) -> &str {
    let mut all = t.lines().map(str::trim).filter(|l| !l.is_empty());
    let plain_line = all.clone().find(|l| grave(l));
    plain(plain_line.or_else(|| all.next()).unwrap_or_default())
}
fn grave(l: &str) -> bool {
    l.starts_with("error") || l.starts_with("fatal error") || l.starts_with("internal error")
}
/// Zeile in dieser Datei, und was dahinter steht
fn place<'a>(l: &'a str, file: &str) -> Option<(u32, &'a str)> {
    let at = l.match_indices(file).map(|m| m.0).find(|i| {
        // `frost.slang` steckt auch in `permafrost.slang`
        let before = l[..*i].chars().next_back();
        before.is_none_or(|c| ['/', '\\', ' ', '\'', '"'].contains(&c))
    })?;
    let rest = &l[at + file.len()..];
    let number = |t: &'a str| {
        let end = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
        Some((t[..end].parse::<u32>().ok()?, &t[end..]))
    };
    let (n, rest) = match rest.strip_prefix(['(', ':'])? {
        t if t.starts_with(' ') => number(t.trim_start().strip_prefix("line ")?)?,
        t => number(t)?,
    };
    // Dahinter kommt noch die Spalte, eine Klammer und ein Doppelpunkt
    let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit() || [',', '-', ')', ':', ' '].contains(&c));
    Some((n.max(1), rest))
}
/// Ohne `error 30015:` und `error[E30015]:` davor
fn plain(t: &str) -> &str {
    let known = t.trim_start_matches("fatal ").trim_start_matches("internal ").strip_prefix("error");
    let Some(rest) = known else { return t };
    let head = rest.find(':').filter(|n| rest[..*n].chars().all(|c| c.is_ascii_alphanumeric() || " []".contains(c)));
    head.map_or(t, |n| rest[n + 1..].trim())
}

#[test]
fn messages_find_their_line() {
    let of = |t: &str| marks("rock.slang", [t].into_iter());
    let old = "shaders/rock.slang(12): error 30015: undefined identifier 'smothstep'.\n    s.rough = smothstep(0);\n\
               shaders/rock.slang(3): note: see it\nshaders/bedrock.slang(4): error 1: no";
    assert_eq!(of(old), [(12, "undefined identifier 'smothstep'.".to_string())]);
    let new = "error[E30015]: undefined identifier\n --> shaders/rock.slang:7:15\n  |\n7 | a = b;\n  | ^\n\
               warning[E1]: old\n --> shaders/rock.slang:9:1";
    assert_eq!(of(new), [(7, "undefined identifier".to_string())]);
    let own = "shaders/rock.slang: line 2: this function has to be `void surface(inout Surface s, Point p, Values v)`";
    assert_eq!(
        of(own),
        [(2, "this function has to be `void surface(inout Surface s, Point p, Values v)`".to_string())]
    );
    assert_eq!(of("C:\\game\\shaders\\rock.slang(5,3): error: broken")[0].0, 5);
    assert!(of("shaders/rock.slang: a shader for 2D has no variants").is_empty());
    assert_eq!(of(&format!("{old}\n{old}")).len(), 1);
    assert_eq!(first("\nx\nfatal error 1: cannot open file"), "cannot open file");
    assert_eq!(first("a shader for 2D counts once it is saved"), "a shader for 2D counts once it is saved");
}
