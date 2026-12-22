//! Welche Ereignisse die Skripte mit `story.hook` anmelden.

/// Namen aus `story.hook("name", …)`. `None`, wenn das Skript einen Namen erst zur Laufzeit bildet.
pub fn hooks(src: &str) -> Option<Vec<String>> {
    let name = |s: &str| {
        let s = s.trim_start();
        let q = s.chars().next().filter(|c| "\"'".contains(*c))?;
        s[1..].split(q).next().map(String::from)
    };
    src.split("hook(").skip(1).map(name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_hook_names() {
        assert_eq!(hooks("story.hook(\"eis\", f)\nS.hook( 'tor', g)").unwrap(), ["eis", "tor"]);
        assert!(hooks("for n, f in alle do story.hook(n, f) end").is_none());
    }
}
