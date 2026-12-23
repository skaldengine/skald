//! Namen, die als Ordner, als Datei und als TOML-Schlüssel taugen.

/// So darf unter Windows keine Datei heißen, auch nicht mit Endung
const TAKEN: [&str; 4] = ["con", "prn", "aux", "nul"];

/// Taugt der Text als Ordner- und Dateiname?
pub fn name_ok(n: &str) -> bool {
    let low = n.to_ascii_lowercase();
    let port = |d: &str| low.strip_prefix(d).is_some_and(|r| r.len() == 1 && r.as_bytes()[0].is_ascii_digit());
    if TAKEN.contains(&low.as_str()) || port("com") || port("lpt") {
        return false;
    }
    n.starts_with(|c: char| c.is_ascii_alphanumeric())
        && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Kleinbuchstaben, Ziffern und _: geht als Dateiname und als TOML-Schlüssel
pub fn slug(s: &str) -> String {
    let mut o = String::new();
    for c in s.to_lowercase().chars() {
        match c {
            'ä' => o += "ae",
            'ö' => o += "oe",
            'ü' => o += "ue",
            'ß' => o += "ss",
            c if c.is_ascii_alphanumeric() => o.push(c),
            _ if !o.is_empty() && !o.ends_with('_') => o.push('_'),
            _ => {}
        }
    }
    o.trim_end_matches('_').into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert!(name_ok("mein_spiel-2") && name_ok("common") && name_ok("com10"));
        for n in ["", "..", "a/b", "a b", "-x", "ä", "CON", "com1"] {
            assert!(!name_ok(n), "{n}");
        }
        assert_eq!(slug(" Übles Tal (2) "), "uebles_tal_2");
    }
}
