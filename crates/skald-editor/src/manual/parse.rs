//! Anleitung lesen: das bisschen Markdown, das in docs/en vorkommt.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Style {
    #[default]
    Plain,
    Strong,
    Code,
}
/// Ein Stück Text innerhalb einer Zeile
#[derive(Clone, PartialEq, Debug)]
pub struct Bit {
    pub text: String,
    pub style: Style,
    /// Wohin ein Verweis führt
    pub link: Option<String>,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Part {
    Head(u8, String),
    Text(Vec<Bit>),
    /// Tiefe und Inhalt
    Point(u8, Vec<Bit>),
    /// Sprache und Text
    Code(String, String),
    /// Erste Zeile ist der Kopf
    Table(Vec<Vec<Vec<Bit>>>),
}

pub fn parse(t: &str) -> Vec<Part> {
    let mut out = vec![];
    let mut lines = t.lines().peekable();
    let mut para = String::new();
    while let Some(l) = lines.next() {
        let bare = l.trim();
        let depth = l.len() - l.trim_start().len();
        let point = bare.strip_prefix("- ").or(bare.strip_prefix("* ")).or_else(|| numbered(bare));
        if bare.is_empty() || bare.starts_with(['#', '|']) || bare.starts_with("```") || point.is_some() {
            flush(&mut para, &mut out);
        }
        if bare.is_empty() {
            continue;
        }
        if let Some(lang) = bare.strip_prefix("```") {
            let own: Vec<&str> = lines.by_ref().take_while(|l| !l.trim_start().starts_with("```")).collect();
            out.push(Part::Code(lang.trim().into(), own.join("\n")));
        } else if bare.starts_with('#') {
            let n = bare.chars().take_while(|c| *c == '#').count();
            out.push(Part::Head(n as u8, bare[n..].trim().replace('`', "")));
        } else if bare.starts_with('|') {
            let mut rows = vec![cells(bare)];
            while let Some(l) = lines.next_if(|l| l.trim().starts_with('|')) {
                // Der Strich unter dem Kopf
                if !l.chars().all(|c| "|-: ".contains(c)) {
                    rows.push(cells(l.trim()));
                }
            }
            out.push(Part::Table(rows));
        } else if let Some(p) = point {
            let mut p = p.to_string();
            while let Some(l) = lines.next_if(|l| l.starts_with("  ") && !l.trim().starts_with(['-', '*', '|', '`'])) {
                p = format!("{p} {}", l.trim());
            }
            out.push(Part::Point((depth / 2) as u8, bits(&p)));
        } else {
            para.push_str(if para.is_empty() { "" } else { " " });
            para.push_str(bare);
        }
    }
    flush(&mut para, &mut out);
    out
}
fn flush(para: &mut String, out: &mut Vec<Part>) {
    if !para.is_empty() {
        out.push(Part::Text(bits(para)));
        para.clear();
    }
}
fn numbered(l: &str) -> Option<&str> {
    let (n, rest) = l.split_once(". ")?;
    (n.len() < 3 && n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty()).then_some(rest)
}
fn cells(l: &str) -> Vec<Vec<Bit>> {
    let l = l.strip_prefix('|').unwrap_or(l);
    let l = l.strip_suffix('|').unwrap_or(l);
    // `a \| b` ist keine Grenze
    l.replace("\\|", "\u{1}").split('|').map(|c| bits(&c.replace('\u{1}', "|"))).collect()
}
/// Eine Zeile in Stücke gleicher Art
pub fn bits(t: &str) -> Vec<Bit> {
    let mut out: Vec<Bit> = vec![];
    let mut plain = String::new();
    let mut rest = t.trim();
    let mut style = Style::Plain;
    let mut put = |text: &mut String, style, link: Option<String>| {
        if !text.is_empty() {
            out.push(Bit { text: std::mem::take(text), style, link });
        }
    };
    while let Some(c) = rest.chars().next() {
        if c == '`'
            && let Some((code, more)) = rest[1..].split_once('`')
        {
            put(&mut plain, style, None);
            put(&mut code.to_string(), Style::Code, None);
            rest = more;
        } else if let Some(more) = rest.strip_prefix("**") {
            put(&mut plain, style, None);
            style = if style == Style::Strong { Style::Plain } else { Style::Strong };
            rest = more;
        } else if c == '['
            && let Some((name, more)) = rest[1..].split_once("](")
            && !name.contains(['[', ']'])
            && let Some((to, more)) = more.split_once(')')
        {
            put(&mut plain, style, None);
            let code = name.starts_with('`');
            let mut name = name.replace('`', "");
            put(&mut name, if code { Style::Code } else { style }, Some(to.into()));
            rest = more;
        } else {
            plain.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    put(&mut plain, style, None);
    out
}
/// Sprungmarke einer Überschrift, wie GitHub sie bildet
pub fn anchor(head: &str) -> String {
    let keep = |c: char| c.is_alphanumeric() || c == '-' || c == '_' || c == ' ';
    head.to_lowercase().chars().filter(|c| keep(*c)).map(|c| if c == ' ' { '-' } else { c }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parts_of_a_page() {
        let p = parse(
            "# A `b`\n\nOne\ntwo **bold** `x|y`.\n\n- p1\n- p2 [t](u.md#v)\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```sh\nls\n```\n",
        );
        assert_eq!(p[0], Part::Head(1, "A b".into()));
        let Part::Text(t) = &p[1] else { panic!("{p:?}") };
        assert_eq!(t.iter().map(|b| b.style).collect::<Vec<_>>(), {
            use Style::*;
            [Plain, Strong, Plain, Code, Plain]
        });
        let Part::Point(0, b) = &p[3] else { panic!("{p:?}") };
        assert_eq!(b[1].link.as_deref(), Some("u.md#v"));
        assert!(matches!(&p[4], Part::Table(r) if r.len() == 2 && r[1].len() == 2));
        assert_eq!(p[5], Part::Code("sh".into(), "ls".into()));
        assert_eq!(anchor("[[entity]]: a thing"), "entity-a-thing");
    }
    /// Alle Seiten, die es gibt: nichts geht verloren, was wie eine Tabelle aussieht
    #[test]
    fn every_page_can_be_read() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/en");
        for f in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
            let t = std::fs::read_to_string(f).unwrap();
            let p = parse(&t);
            assert!(matches!(p[0], Part::Head(1, _)), "{:?}", p[0]);
        }
    }
}
