//! Mehrzahlformen nach CLDR: welche Form eine Zahl in einer Sprache braucht.

/// Formen in fester Reihenfolge
pub const FORMS: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// Grundzahl: `one`, `few` … Unbekannte Sprachen zählen wie Englisch
pub fn cardinal(lang: &str, n: f64) -> &'static str {
    let n = n.abs();
    let whole = n.fract() == 0.0;
    let i = n as u64;
    let (d, h) = (i % 10, i % 100);
    let million = whole && i != 0 && i.is_multiple_of(1_000_000);
    let few = whole && (2..=4).contains(&d) && !(12..=14).contains(&h);
    match base(lang) {
        "ja" | "zh" | "ko" | "vi" | "th" | "id" | "ms" => "other",
        "fr" | "pt" => {
            if i < 2 {
                "one"
            } else if million {
                "many"
            } else {
                "other"
            }
        }
        "es" | "it" | "ca" => {
            if n == 1.0 {
                "one"
            } else if million {
                "many"
            } else {
                "other"
            }
        }
        "hi" | "fa" | "bn" => {
            if i == 0 || n == 1.0 {
                "one"
            } else {
                "other"
            }
        }
        "ru" | "uk" | "be" => match () {
            _ if !whole => "other",
            _ if d == 1 && h != 11 => "one",
            _ if few => "few",
            _ => "many",
        },
        "hr" | "sr" | "bs" => match () {
            _ if whole && d == 1 && h != 11 => "one",
            _ if few => "few",
            _ => "other",
        },
        "pl" => match () {
            _ if !whole => "other",
            _ if i == 1 => "one",
            _ if few => "few",
            _ => "many",
        },
        "cs" | "sk" => match () {
            _ if !whole => "many",
            _ if i == 1 => "one",
            _ if (2..=4).contains(&i) => "few",
            _ => "other",
        },
        "ro" => match () {
            _ if whole && i == 1 => "one",
            _ if !whole || i == 0 || (1..=19).contains(&h) => "few",
            _ => "other",
        },
        "sl" => match (whole, h) {
            (true, 1) => "one",
            (true, 2) => "two",
            (true, 3 | 4) | (false, _) => "few",
            _ => "other",
        },
        "lt" => match () {
            _ if !whole => "many",
            _ if d == 1 && !(11..=19).contains(&h) => "one",
            _ if d >= 2 && !(11..=19).contains(&h) => "few",
            _ => "other",
        },
        "lv" => match () {
            _ if whole && (d == 0 || (11..=19).contains(&h)) => "zero",
            _ if whole && d == 1 && h != 11 => "one",
            _ => "other",
        },
        "ar" => match () {
            _ if !whole => "other",
            _ if i == 0 => "zero",
            _ if i == 1 => "one",
            _ if i == 2 => "two",
            _ if (3..=10).contains(&h) => "few",
            _ if h >= 11 => "many",
            _ => "other",
        },
        "he" => match (whole, i) {
            (true, 1) | (false, 0) => "one",
            (true, 2) => "two",
            _ => "other",
        },
        _ => {
            if n == 1.0 {
                "one"
            } else {
                "other"
            }
        }
    }
}
/// Ordnungszahl: 1st, 2nd …
pub fn ordinal(lang: &str, n: f64) -> &'static str {
    let i = n.abs() as u64;
    match (base(lang), i % 10, i % 100) {
        ("en", _, 11..=13) => "other",
        ("en", 1, _) => "one",
        ("en", 2, _) => "two",
        ("en", 3, _) => "few",
        ("fr", _, _) if i == 1 => "one",
        ("sv", 1 | 2, h) if h != 11 && h != 12 => "one",
        ("it", _, _) if [8, 11, 80, 800].contains(&i) => "many",
        _ => "other",
    }
}
/// Formen, die eine Sprache für ganze Zahlen unterscheidet
pub fn needed(lang: &str) -> Vec<&'static str> {
    let used: Vec<_> = (0..=120).map(|n| cardinal(lang, n as f64)).collect();
    FORMS.into_iter().filter(|f| used.contains(f) || *f == "other").collect()
}
pub fn base(lang: &str) -> &str {
    lang.split(['-', '_']).next().unwrap_or(lang)
}
/// Zahl mit Tausenderpunkten und Komma der Sprache
pub fn number(lang: &str, n: f64) -> String {
    let (group, comma) = match base(lang) {
        "de" | "es" | "it" | "nl" | "pt" | "id" | "tr" | "da" | "el" | "sl" | "hr" | "sr" | "ro" => (".", ","),
        "fr" | "ru" | "uk" | "pl" | "cs" | "sk" | "sv" | "fi" | "nb" | "hu" | "bg" | "lt" | "lv" => ("\u{202f}", ","),
        _ => (",", "."),
    };
    let s = plain(n.abs());
    let (whole, rest) = s.split_once('.').unwrap_or((&s, ""));
    let mut out = String::from(if n < 0.0 && s != "0" { "\u{2212}" } else { "" });
    for (k, c) in whole.chars().enumerate() {
        // Vier Stellen bleiben zusammen, wie es die meisten Sprachen halten
        if k > 0 && (whole.len() - k).is_multiple_of(3) && whole.len() > 4 {
            out += group;
        }
        out.push(c);
    }
    if !rest.is_empty() {
        out += comma;
        out += rest;
    }
    out
}
/// Kürzeste Schreibweise, höchstens drei Stellen hinter dem Komma
pub fn plain(n: f64) -> String {
    let s = format!("{n:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_like_cldr() {
        let of = |l: &str, n: &[u32]| n.iter().map(|n| cardinal(l, *n as f64)).collect::<Vec<_>>().join(" ");
        assert_eq!(of("en", &[0, 1, 2]), "other one other");
        assert_eq!(of("fr", &[0, 1, 2]), "one one other");
        assert_eq!(of("ru", &[1, 3, 5, 11, 21, 22, 112]), "one few many many one few many");
        assert_eq!(of("pl", &[1, 3, 5, 21, 22]), "one few many many few");
        assert_eq!(of("ar", &[0, 1, 2, 5, 11, 100, 103]), "zero one two few many other few");
        assert_eq!(of("ja", &[1, 2]), "other other");
        assert_eq!(ordinal("en", 22.0), "two");
        assert_eq!(needed("ru"), ["one", "few", "many", "other"]);
        assert_eq!((number("de", 1234567.5), number("en", 1234.0)), ("1.234.567,5".into(), "1234".into()));
        // Was gerundet nichts ist, hat kein Vorzeichen
        assert_eq!((number("en", -0.0004), plain(-0.0004), plain(-10.0)), ("0".into(), "0".into(), "-10".into()));
    }
}
