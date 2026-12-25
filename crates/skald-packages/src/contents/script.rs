use super::NETWORK;

const MODULE: &[u8] = b"skald/";
const OPEN: &[u8] = b"_net";

pub fn asks_for_network(kind: &str, bytes: &[u8]) -> bool {
    if kind == "luau" {
        return names_network(&code(bytes));
    }
    let named = |text: &[u8]| names_network(text) || names_network(&unescaped(text));
    let table =
        std::str::from_utf8(bytes).ok().filter(|_| kind == "toml").and_then(|t| toml::from_str::<toml::Table>(t).ok());
    match table {
        Some(table) => any_text(&toml::Value::Table(table), &|text| named(text.as_bytes())),
        None => named(bytes),
    }
}
fn any_text(value: &toml::Value, asks: &dyn Fn(&str) -> bool) -> bool {
    match value {
        toml::Value::String(text) => asks(text),
        toml::Value::Array(all) => all.iter().any(|v| any_text(v, asks)),
        toml::Value::Table(all) => all.iter().any(|(key, v)| asks(key) || any_text(v, asks)),
        _ => false,
    }
}
fn names_network(code: &[u8]) -> bool {
    let word = |b: Option<&u8>| b.is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
    let mut named =
        code.windows(MODULE.len()).enumerate().filter(|(_, w)| *w == MODULE).map(|(i, w)| &code[i + w.len()..]);
    let module = |rest: &[u8]| {
        let name = rest.split(|b| !word(Some(b)) && *b != b'/').next().unwrap_or_default();
        name.starts_with(b"net/") || NETWORK.iter().any(|m| m.as_bytes() == name)
    };
    let opened = || {
        code.windows(OPEN.len())
            .enumerate()
            .any(|(i, w)| w == OPEN && !word(code.get(i + w.len())) && !(i > 0 && word(code.get(i - 1))))
    };
    named.any(module) || opened()
}
pub fn code(script: &[u8]) -> Vec<u8> {
    let (mut code, mut i) = (vec![], 0);
    let mut braces: Vec<u8> = vec![];
    while i < script.len() {
        let (rest, sign) = (&script[i..], script[i]);
        let long = |from: usize| long(&rest[from..]);
        if rest.starts_with(b"--") {
            code.push(b' ');
            let line = || rest.iter().position(|b| b"\r\n".contains(b)).unwrap_or(rest.len());
            i += long(2).map_or_else(line, |(_, n)| n + 2);
        } else if sign == b'"' || sign == b'\'' {
            let n = 1 + quoted(&rest[1..], &[sign]);
            put(&mut code, &unescaped(&rest[1..n]));
            i += n + usize::from(rest.get(n) == Some(&sign));
        } else if let Some((text, n)) = long(0) {
            put(&mut code, text);
            i += n;
        } else if sign == b'`' || sign == b'}' && braces.last() == Some(&b'`') {
            if sign == b'}' {
                braces.pop();
            }
            code.push(sign);
            let n = 1 + quoted(&rest[1..], b"`{");
            put(&mut code, &unescaped(&rest[1..n]));
            let end = rest.get(n).filter(|b| b"`{".contains(b));
            if end == Some(&b'{') {
                braces.push(b'`');
            }
            i += n + usize::from(end.is_some());
        } else {
            match sign {
                b'{' if !braces.is_empty() => braces.push(sign),
                b'}' => drop(braces.pop()),
                _ => {}
            }
            code.push(sign);
            i += 1;
        }
    }
    code
}
fn put(code: &mut Vec<u8>, text: &[u8]) {
    code.push(b' ');
    code.extend_from_slice(text);
    code.push(b' ');
}
fn spaces(text: &[u8]) -> usize {
    text.iter().take_while(|b| b" \t\r\n\x0b\x0c".contains(b)).count()
}
fn quoted(text: &[u8], ends: &[u8]) -> usize {
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        i += match rest[0] {
            b'\\' if rest.starts_with(b"\\z") => 2 + spaces(&rest[2..]),
            b'\\' if rest.starts_with(b"\\\r\n") || rest.starts_with(b"\\u{") => 3,
            b'\\' if rest.len() > 1 => 2,
            b'\\' | b'\r' | b'\n' => return i,
            sign if ends.contains(&sign) => return i,
            _ => 1,
        };
    }
    text.len()
}
fn long(text: &[u8]) -> Option<(&[u8], usize)> {
    let rest = text.strip_prefix(b"[")?;
    let level = rest.iter().take_while(|b| **b == b'=').count();
    let inside = rest[level..].strip_prefix(b"[")?;
    let close = format!("]{}]", "=".repeat(level));
    match inside.windows(close.len()).position(|w| w == close.as_bytes()) {
        Some(end) => Some((&inside[..end], level + 2 + end + close.len())),
        None => Some((inside, text.len())),
    }
}
fn unescaped(text: &[u8]) -> Vec<u8> {
    let (mut out, mut i) = (vec![], 0);
    while i < text.len() {
        if text[i] == b'\\' && i + 1 < text.len() {
            let (meant, n) = escape(&text[i + 1..]);
            out.extend(meant);
            i += 1 + n;
        } else {
            out.push(text[i]);
            i += 1;
        }
    }
    out
}
fn escape(rest: &[u8]) -> (Option<u8>, usize) {
    let hex = |from: usize, n: usize| {
        let digits = rest.get(from..from + n).filter(|d| d.iter().all(u8::is_ascii_hexdigit))?;
        u64::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()
    };
    let sign = |code: u64| (code < 0x11_0000).then(|| u8::try_from(code).unwrap_or(b'?'));
    if rest[0] == b'x'
        && let Some(code) = hex(1, 2)
    {
        return (sign(code), 3);
    }
    if rest.starts_with(b"u{") {
        let n = rest[2..].iter().take_while(|b| b.is_ascii_hexdigit()).count();
        if let Some(code) = hex(2, n).filter(|_| rest.get(2 + n) == Some(&b'}')) {
            return (sign(code), n + 3);
        }
    }
    let digits = rest.iter().take(3).take_while(|b| b.is_ascii_digit());
    let (code, n) = digits.fold((0, 0), |(code, n), b| (code * 10 + u64::from(b - b'0'), n + 1));
    if n > 0 {
        return (sign(code), n);
    }
    match rest[0] {
        b'z' => (None, 1 + spaces(&rest[1..])),
        b'\r' if rest.get(1) == Some(&b'\n') => (Some(b'\n'), 2),
        b'\r' => (Some(b'\n'), 1),
        letter => {
            let known = b"abfnrtv".iter().position(|b| *b == letter);
            (Some(known.map_or(letter, |i| b"\x07\x08\x0c\n\r\t\x0b"[i])), 1)
        }
    }
}
