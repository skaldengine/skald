use crate::{
    Kind,
    keys::{Is, Key, owners},
    names, whole,
};
use std::{borrow::Borrow, fmt::Display};
use toml::Value;

fn number(v: &Value) -> bool {
    v.is_integer() || v.is_float()
}
fn grows(t: &str) -> bool {
    let share = t.strip_suffix('%').is_some_and(|n| n.parse::<f64>().is_ok());
    let rest = t.strip_prefix("grow").is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()));
    share || rest
}
pub(crate) fn color(t: &str) -> Option<&str> {
    let (name, share) = t.split_once(' ').unwrap_or((t, "1"));
    let plain = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let digits = share.chars().all(|c| c.is_ascii_digit() || c == '.');
    (plain && digits && share.parse::<f64>().is_ok()).then_some(name)
}
pub(crate) fn or<T: Borrow<str> + Display>(list: &[T]) -> String {
    match list {
        [] => String::new(),
        [one] => one.to_string(),
        [most @ .., last] => format!("{} or {last}", most.join(", ")),
    }
}
fn wanted(is: Is) -> String {
    match is {
        Is::Number => "a number".into(),
        Is::Count => "a whole number from 1".into(),
        Is::Size => "a number, \"50%\" or \"grow\"".into(),
        Is::Flag => "true or false".into(),
        Is::Text => "a text".into(),
        Is::Phrase => "a name in texts/ such as \"menu.back\"".into(),
        Is::Color => "four numbers from 0 to 1 or a color of ui.toml such as \"accent\" or \"accent 0.5\"".into(),
        Is::Call => "the name of a function such as \"buy\"".into(),
        Is::Back => "false or the name of a function such as \"leave\"".into(),
        Is::Each => "the name of a list in values such as \"goods\"".into(),
        Is::Narrow | Is::Table(_) => "a table such as { scale = 1.2 }".into(),
        Is::Word(list) => or(&list.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>()),
        Is::Name(_) => "a name in quotes".into(),
        Is::Numbers(n) => {
            let one = |n: &usize| if *n == 1 { "a number".into() } else { format!("a list of {n}") };
            or(&n.iter().map(one).collect::<Vec<String>>())
        }
    }
}
fn fits(is: Is, v: &Value) -> bool {
    match is {
        Is::Number => number(v),
        Is::Count => v.as_integer().is_some_and(|n| n >= 1),
        Is::Size => number(v) || v.as_str().is_some_and(grows),
        Is::Flag => v.is_bool(),
        Is::Text => v.is_str(),
        Is::Phrase | Is::Name(_) => v.as_str().is_some_and(|t| !t.is_empty()),
        Is::Color => match v {
            Value::Array(a) => a.len() == 4 && a.iter().all(number),
            v => v.as_str().is_some_and(|t| color(t).is_some()),
        },
        Is::Call | Is::Each => v.as_str().is_some_and(|t| whole(&format!("{{{t}}}")).is_some()),
        Is::Back => v.as_bool() == Some(false) || fits(Is::Call, v),
        Is::Narrow | Is::Table(_) => v.is_table(),
        Is::Word(list) => v.as_str().is_some_and(|t| list.contains(&t)),
        Is::Numbers(n) => match v {
            Value::Array(a) => a.len() > 1 && n.contains(&a.len()) && a.iter().all(number),
            v => n.contains(&1) && number(v),
        },
    }
}
pub(crate) fn value(of: &str, key: &Key, v: &Value, bound: bool, out: &mut Vec<String>) {
    let name = key.name;
    let text = v.as_str().filter(|t| t.contains('{'));
    let free = !matches!(key.is, Is::Narrow | Is::Table(_) | Is::Each | Is::Back | Is::Phrase);
    if let Some(t) = text.filter(|_| bound && free) {
        match (key.is, names(t)) {
            (_, Err(e)) => out.push(format!("{name} of {of} {e}")),
            (Is::Text | Is::Name(_), _) => {}
            _ if whole(t).is_none() => {
                out.push(format!("{name} of {of} takes one name in braces and nothing beside it, not {v}"));
            }
            _ => {}
        }
        return;
    }
    if !fits(key.is, v) {
        let more = if bound && free { ", or a name from values such as \"{it}\"" } else { "" };
        out.push(format!("{name} of {of} has to be {}{more}, not {v}", wanted(key.is)));
        return;
    }
    if let (Is::Text, Some(t)) = (key.is, v.as_str())
        && let Err(e) = names(t)
    {
        out.push(format!("{name} of {of} {e}"));
    }
    if let (Is::Table(all), Some(t)) = (key.is, v.as_table()) {
        for (k, v) in t {
            match all.iter().find(|x| x.name == k) {
                Some(x) => value(&format!("{name} of {of}"), x, v, bound && name == "focus", out),
                None => {
                    let all: Vec<&str> = all.iter().map(|k| k.name).collect();
                    out.push(unknown(&format!("{name} of {of}"), k, &all));
                }
            }
        }
    }
}
pub(crate) fn unknown(of: &str, name: &str, all: &[&str]) -> String {
    match near(name, all) {
        Some(n) => format!("{of} has no key '{name}', probably '{n}' is meant"),
        None => format!("{of} has no key '{name}', only {}", all.join(", ")),
    }
}
pub(crate) fn stranger(of: &str, kind: Kind, name: &str, all: &[&str]) -> String {
    let other: Vec<&str> = owners(name).into_iter().map(Kind::name).collect();
    if other.is_empty() {
        return unknown(of, name, all);
    }
    format!("{of} is a {kind}, and '{name}' belongs to {}", or(&other))
}
pub(crate) fn near<'a>(name: &str, all: &[&'a str]) -> Option<&'a str> {
    let far = |a: &str, b: &str| {
        let b: Vec<char> = b.chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, x) in a.chars().enumerate() {
            let mut before = row[0];
            row[0] = i + 1;
            for (j, y) in b.iter().enumerate() {
                let same = before + usize::from(x != *y);
                before = row[j + 1];
                row[j + 1] = same.min(before + 1).min(row[j] + 1);
            }
        }
        row[b.len()]
    };
    let most = match name.chars().count() {
        ..=2 => 0,
        3 => 1,
        _ => 2,
    };
    let best = all.iter().map(|a| (far(name, a), *a)).min_by_key(|d| d.0)?;
    (best.0 <= most).then_some(best.1)
}
