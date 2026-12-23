//! Persönliches aus dem Bericht nehmen: Benutzername, Name des Rechners und alle Pfade, die ihn enthalten.
use std::env::var;

/// Umgebungsvariablen, in denen so etwas steht
const NAMES: [&str; 7] = ["USERPROFILE", "HOME", "USERNAME", "USER", "LOGNAME", "COMPUTERNAME", "HOSTNAME"];

pub fn scrub(text: &str) -> String {
    let mut words: Vec<String> = NAMES.iter().filter_map(|n| var(n).ok()).collect();
    if let Some(h) = std::env::home_dir() {
        words.push(h.to_string_lossy().into_owned());
    }
    without(text, words)
}
fn without(text: &str, mut words: Vec<String>) -> String {
    // Kurze Namen stecken in gewöhnlichen Wörtern, sie gelten nur als Teil eines Pfads
    let (long, short): (Vec<_>, Vec<_>) = words.drain(..).filter(|w| !w.is_empty()).partition(|w| w.len() > 3);
    let mut all: Vec<(String, String)> = vec![];
    for w in long {
        // Dasselbe mit Schrägstrichen und so, wie JSON es schreibt
        for form in [w.clone(), w.replace('\\', "/"), w.replace('\\', "\\\\")] {
            all.push((form, "<user>".into()));
        }
    }
    for w in short {
        for s in ["/", "\\", "\\\\"] {
            all.push((format!("{s}{w}{s}"), format!("{s}<user>{s}")));
        }
    }
    all.sort_by_key(|a| std::cmp::Reverse(a.0.len()));
    all.dedup();
    all.iter().fold(text.to_string(), |t, (w, by)| replace(&t, w, by))
}
/// Ohne Rücksicht auf Groß- und Kleinschreibung, denn Windows schreibt Pfade mal so, mal so
fn replace(text: &str, what: &str, by: &str) -> String {
    let (low, find) = (text.to_ascii_lowercase(), what.to_ascii_lowercase());
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(i) = low[at..].find(&find) {
        out += &text[at..at + i];
        out += by;
        at += i + find.len();
    }
    out + &text[at..]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_paths_disappear() {
        let w = || vec!["C:\\Users\\Maria".to_string(), "Maria".into(), "DESKTOP-77".into(), "al".into()];
        let t = r#"{"p":"C:\\Users\\Maria\\skald","q":"c:/users/maria/x"} on desktop-77, /home/al/x, metal"#;
        let s = without(t, w());
        assert!(!s.to_lowercase().contains("maria") && !s.contains("77"), "{s}");
        assert!(s.contains("/home/<user>/x") && s.contains("metal"), "{s}");
    }
}
