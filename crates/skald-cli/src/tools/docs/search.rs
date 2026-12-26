use std::{cmp::Ordering, fmt::Write};

const SMALL: &str = " a an and are as at be by can do does for from have how i if in into is it like make my of on or out \
                     that the then this to what when which with without you ";
const LINES: usize = 60;
const BEST: usize = 8;

struct Section<'a> {
    page: &'a str,
    title: &'a str,
    lines: Vec<(&'a str, String)>,
}

pub fn search(asked: &str, pages: &[(&str, &str)]) -> Option<String> {
    let asked = asked.to_lowercase();
    let all: Vec<&str> = asked.split_whitespace().map(|w| w.trim_matches(['?', '!', ',', '"', '\''])).collect();
    let is_small = |w: &str| w.is_empty() || SMALL.contains(&format!(" {w} "));
    let words: Vec<&str> = all.iter().copied().filter(|w| !is_small(w)).collect();
    let words = if words.is_empty() { asked.split_whitespace().collect() } else { words };
    let sections: Vec<Section> = pages.iter().flat_map(|(page, text)| sections(page, text)).collect();
    let (lines, count) = lines(&sections, &words);
    let best = if words.len() > 2 || words.len() == 2 && count < 3 { best(&sections, &words) } else { String::new() };
    match (best.is_empty(), count) {
        (true, 0) => None,
        (true, _) => Some(lines),
        (false, 0) => Some(format!("The sections that fit best:\n{best}")),
        (false, _) => Some(format!("The sections that fit best:\n{best}\nLines with all of the words:\n\n{lines}")),
    }
}
fn sections<'a>(page: &'a str, text: &'a str) -> Vec<Section<'a>> {
    let (mut out, mut is_code) = (vec![Section { page, title: "", lines: vec![] }], false);
    for line in text.lines() {
        is_code ^= line.trim_start().starts_with("```");
        if !is_code && line.starts_with('#') {
            out.push(Section { page, title: line.trim_start_matches(['#', ' ']), lines: vec![] });
        }
        out.last_mut().unwrap().lines.push((line, line.to_lowercase()));
    }
    out
}
fn lines(sections: &[Section], words: &[&str]) -> (String, usize) {
    let (mut out, mut n) = (String::new(), 0);
    for s in sections {
        let hits = s.lines.iter().filter(|(_, low)| words.iter().all(|w| low.contains(w)));
        for (k, (line, _)) in hits.enumerate() {
            n += 1;
            if n > LINES {
                return (out + "… more lines match. Add a word to narrow the search.\n", n);
            }
            if k == 0 {
                let gap = if out.is_empty() { "" } else { "\n" };
                writeln!(out, "{gap}{}: {}", s.page, s.title).unwrap();
            }
            if line.trim_start_matches(['#', ' ']) != s.title {
                writeln!(out, "  {}", line.trim()).unwrap();
            }
        }
    }
    (out, n)
}
fn best(sections: &[Section], words: &[&str]) -> String {
    let words: Vec<&str> = words.iter().map(|w| stem(w)).collect();
    let has = |s: &Section, w: &str| s.lines.iter().any(|l| begins(&l.1, w));
    let there: Vec<Vec<bool>> = sections.iter().map(|s| words.iter().map(|w| has(s, w)).collect()).collect();
    let weigh = |k: usize| (sections.len() as f32 / (1 + there.iter().filter(|t| t[k]).count()) as f32).ln();
    let weights: Vec<f32> = (0..words.len()).map(weigh).collect();
    let mut hits: Vec<(f32, &Section)> = vec![];
    for (s, there) in sections.iter().zip(&there) {
        if there.iter().filter(|t| **t).count() < words.len().div_ceil(2) {
            continue;
        }
        let title = s.title.to_lowercase();
        let one = |k: usize| weights[k] * if begins(&title, words[k]) { 2.0 } else { 1.0 };
        let sum: f32 = (0..words.len()).filter(|k| there[*k]).map(one).sum();
        hits.push((sum / (1.0 + 0.15 * (1.0 + s.lines.len() as f32 / 10.0).ln()), s));
    }
    hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
    let mut out = String::new();
    for (_, s) in hits.into_iter().take(BEST) {
        let of = |low: &str| (0..words.len()).filter(|k| begins(low, words[*k])).map(|k| weights[k]).sum::<f32>();
        let body = s.lines.iter().filter(|l| l.0.trim_start_matches(['#', ' ']) != s.title);
        let line = body.map(|l| (of(&l.1), l.0.trim())).fold((0.0, ""), |a, b| if b.0 > a.0 { b } else { a });
        writeln!(out, "\n{}: {}", s.page, s.title).unwrap();
        if !line.1.is_empty() {
            writeln!(out, "  {}", line.1).unwrap();
        }
    }
    out
}
fn stem(word: &str) -> &str {
    word.strip_suffix('s').filter(|w| w.len() > 2 && !w.ends_with('s')).unwrap_or(word)
}
fn begins(low: &str, word: &str) -> bool {
    low.match_indices(word).any(|(at, _)| !low[..at].ends_with(|c: char| c.is_ascii_alphabetic()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGES: [(&str, &str); 2] = [
        (
            "cookbook",
            "# Cookbook\n\n## How do I open a door\n\nA button opens it.\n\n```toml\n# scenes/a.toml\nneeds = 1\n```\n",
        ),
        ("sound", "# Sound\n\nDoors creak.\n\n## Steps\n\nEvery figure has steps, and coins ring.\n"),
    ];

    #[test]
    fn a_whole_question_finds_the_section_about_it() {
        let found = search("How does the door open with three coins?", &PAGES).unwrap();
        assert!(found.starts_with("The sections that fit best:\n\ncookbook: How do I open a door\n"), "{found}");
        assert!(search("nosuchword", &PAGES).is_none());
        assert!(search("the", &PAGES).is_none());
    }
    #[test]
    fn a_word_finds_its_lines_and_code_is_no_heading() {
        assert_eq!(search("coins", &PAGES).unwrap(), "sound: Steps\n  Every figure has steps, and coins ring.\n");
        assert_eq!(search("needs", &PAGES).unwrap(), "cookbook: How do I open a door\n  needs = 1\n");
        assert_eq!(search("steps", &PAGES).unwrap().lines().next(), Some("sound: Steps"));
    }
}
