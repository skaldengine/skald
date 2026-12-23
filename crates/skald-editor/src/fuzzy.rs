//! Suche, die auch halbe Wörter findet: `brk wl` findet `Broken wall`.

/// Wie gut `text` zu `query` passt, `None` = gar nicht. Größer ist besser
pub fn score(query: &str, text: &str) -> Option<i32> {
    let low = text.to_lowercase();
    let mut sum = 0;
    for w in query.to_lowercase().split_whitespace() {
        sum += word(w, &low)?;
    }
    Some(sum - text.len() as i32 / 8)
}
fn word(w: &str, text: &str) -> Option<i32> {
    if let Some(i) = text.find(w) {
        let start = i == 0 || !text.as_bytes()[i - 1].is_ascii_alphanumeric();
        return Some(100 + if start { 60 } else { 0 } + if text.len() == w.len() { 80 } else { 0 } - i as i32);
    }
    // Sonst die Buchstaben der Reihe nach, Wortanfänge und Folgen zählen mehr
    let (mut sum, mut last, mut from) = (0, None, 0);
    for c in w.chars() {
        let i = from + text[from..].find(c)?;
        let start = i == 0 || !text.as_bytes()[i - 1].is_ascii_alphanumeric();
        sum += if last.is_some_and(|l| l + 1 == i) { 8 } else { 1 } + if start { 10 } else { 0 };
        last = Some(i);
        from = i + c.len_utf8();
    }
    (sum > w.len() as i32 * 4).then_some(sum)
}

#[cfg(test)]
mod tests {
    use super::score;
    #[test]
    fn finds_and_ranks() {
        assert!(score("brk wl", "Broken wall").is_some());
        assert!(score("xyz", "Broken wall").is_none());
        assert!(score("save", "Save").unwrap() > score("save", "Autosave now").unwrap());
        assert!(score("", "anything").is_some());
    }
}
