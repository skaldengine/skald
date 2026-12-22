//! Namen, die als Ordner, als Datei und als TOML-Schlüssel taugen.

/// Taugt der Text als Ordner- und Dateiname?
pub fn name_ok(n: &str) -> bool {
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
        assert!(name_ok("mein_spiel-2"));
        for n in ["", "..", "a/b", "a b", "-x", "ä"] {
            assert!(!name_ok(n), "{n}");
        }
    }
}
