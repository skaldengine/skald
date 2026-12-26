pub fn without_heading(text: &str) -> &str {
    let (mut at, mut cut) = (0, 0);
    for l in text.split_inclusive('\n') {
        let line = l.trim();
        if !line.is_empty() && !line.starts_with('#') {
            break;
        }
        at += l.len();
        if is_heading(line) {
            cut = at;
        }
    }
    &text[cut..]
}
fn is_heading(line: &str) -> bool {
    let bare = line.trim_start_matches('#').trim();
    let rule = |c: &char| "-=~_*\u{2013}\u{2014}\u{2500}\u{2501}\u{2550}".contains(*c);
    let hashes = line.chars().take_while(|c| *c == '#').count();
    hashes > 2 || bare.chars().take_while(rule).count() > 2 || bare.chars().rev().take_while(rule).count() > 2
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_heading_goes_and_what_stands_at_the_thing_stays() {
        let thing = "# the red one\n[[entity]]\nname = \"a\"   # --- mine ---\n# ---- inside\nglow = 1\n";
        for head in [
            "",
            "# ------ Village\n",
            "### Village\n",
            "# == Village ==\n# =======\n",
            "# \u{2500}\u{2500}\u{2500} Village\n",
        ] {
            assert_eq!(without_heading(&format!("{head}{thing}")), thing, "{head}");
        }
        assert_eq!(without_heading("# old\n# -----\n# Village\n# -----\n\n[a]\n"), "\n[a]\n");
        assert_eq!(without_heading("# a - b, see c--\n[a]\n"), "# a - b, see c--\n[a]\n");
        assert_eq!(without_heading(""), "");
    }
}
