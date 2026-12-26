use crate::{
    actions,
    buttons::{self, object},
    editor::Cx,
    toast::Tone,
};
use anyhow::{Result, bail, ensure};
use serde_json::{Map, Value, json};
use skald_edit::actions::{self as project, Arg, Args, Effect, Kind};

#[derive(Clone)]
pub struct Known {
    pub name: &'static str,
    pub help: &'static str,
    pub effect: Effect,
    args: Vec<Arg>,
}
impl Known {
    pub fn all() -> impl Iterator<Item = Self> {
        let of_project = project::ALL.iter().map(|a| Self {
            name: a.name,
            help: a.help,
            effect: a.effect,
            args: a.all_args().copied().collect(),
        });
        of_project.chain(actions::ALL.iter().map(|a| Self {
            name: a.name,
            help: a.help,
            effect: a.effect,
            args: a.all_args().copied().collect(),
        }))
    }
    pub fn words(&self) -> String {
        self.name.replace('.', " ")
    }
    pub fn usage(&self) -> String {
        let form = |a: &Arg| match (a.must, a.flag) {
            (true, _) => format!("<{}>", a.name),
            (_, false) => format!("[{}]", a.name),
            _ => String::new(),
        };
        let all: Vec<String> = self.args.iter().map(form).filter(|t| !t.is_empty()).collect();
        all.join(" ")
    }
}

#[derive(Clone)]
pub struct Line {
    pub known: Known,
    pub args: Args,
}
pub fn read(text: &str) -> Option<(Known, Result<Line>)> {
    let words = split(text);
    let name = format!("{}.{}", words.first()?, words.get(1)?);
    let known = Known::all().find(|k| k.name == name)?;
    let args = arguments(&known, &words[2..]);
    Some((known.clone(), args.map(|args| Line { known, args })))
}
fn arguments(known: &Known, words: &[String]) -> Result<Args> {
    let mut out = Map::new();
    let mut open = known.args.iter().filter(|a| !a.flag && a.kind != Kind::Pairs);
    let pairs = known.args.iter().find(|a| a.kind == Kind::Pairs);
    let mut words = words.iter();
    while let Some(word) = words.next() {
        if let Some(flag) = word.strip_prefix("--") {
            let Some(arg) = known.args.iter().find(|a| a.name == flag) else {
                bail!("there is no --{flag}");
            };
            let value = match arg.kind {
                Kind::YesNo => json!(true),
                kind => match words.next() {
                    Some(w) => value(kind, w),
                    None => bail!("--{flag} needs a value: {}", arg.help),
                },
            };
            out.insert(flag.into(), value);
        } else if let (Some(arg), Some((key, text))) = (pairs, word.split_once('=')) {
            let list = out.entry(arg.name).or_insert_with(|| json!({}));
            list[key] = value(Kind::Any, text);
        } else if let Some(arg) = open.next() {
            out.insert(arg.name.into(), value(arg.kind, word));
        } else {
            bail!("'{word}' is one value too many");
        }
    }
    for arg in &known.args {
        match out.get(arg.name) {
            Some(v) => arg.check(v).map_err(anyhow::Error::msg)?,
            None => ensure!(!arg.must, "still needs {}: {}", arg.name, arg.help),
        }
    }
    Ok(Args(out))
}
fn value(kind: Kind, word: &str) -> Value {
    let numbers = || word.split([',', ';']).map(|n| n.trim().parse::<f64>().ok()).collect::<Option<Vec<f64>>>();
    let own = || serde_json::from_str(word).ok();
    match kind {
        Kind::Number | Kind::YesNo => own().unwrap_or_else(|| json!(word)),
        Kind::Vector => numbers().map_or(json!(word), |n| json!(n)),
        Kind::Any | Kind::Pairs => {
            let list = numbers().filter(|n| n.len() > 1).map(|n| json!(n));
            own().or(list).unwrap_or_else(|| json!(word))
        }
        Kind::Several | Kind::Addresses if word.contains(',') => {
            json!(word.split(',').map(str::trim).collect::<Vec<_>>())
        }
        _ => json!(word),
    }
}
fn split(text: &str) -> Vec<String> {
    let (mut out, mut word, mut quote, mut any) = (vec![], String::new(), None, false);
    for c in text.chars() {
        match c {
            _ if quote == Some(c) => quote = None,
            '"' | '\'' if quote.is_none() => (quote, any) = (Some(c), true),
            _ if c.is_whitespace() && quote.is_none() => {
                if any || !word.is_empty() {
                    out.push(std::mem::take(&mut word));
                }
                any = false;
            }
            _ => word.push(c),
        }
    }
    if any || !word.is_empty() {
        out.push(word);
    }
    out
}

pub fn run(cx: &mut Cx, line: &Line) {
    for args in spread(line, &selected(cx)) {
        match buttons::run(cx, line.known.name, &args) {
            Ok(answer) => {
                for text in &answer.warnings {
                    cx.ed.toasts.add(Tone::Info, text.clone());
                }
                if line.known.effect == Effect::Reads {
                    let text = serde_json::to_string_pretty(&answer.more).unwrap_or_default();
                    log::info!("{}\n{text}", line.known.words());
                    cx.ed.bring(&["console"]);
                }
            }
            Err(e) => return cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
        }
    }
}
fn selected(cx: &Cx) -> Vec<String> {
    cx.ed.select.items().iter().filter_map(|i| object::address(cx, *i)).collect()
}
fn spread(line: &Line, selected: &[String]) -> Vec<Args> {
    let is_selected = |a: &&Arg| line.args.text(a.name) == Some("selected");
    let Some(arg) = line.known.args.iter().find(is_selected).filter(|_| !selected.is_empty()) else {
        return vec![line.args.clone()];
    };
    let with = |value: Value| {
        let mut args = line.args.clone();
        args.0.insert(arg.name.into(), value);
        args
    };
    match arg.kind {
        Kind::Several | Kind::Addresses => vec![with(json!(selected))],
        Kind::Address => selected.iter().map(|name| with(json!(name))).collect(),
        _ => vec![line.args.clone()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn good(text: &str) -> Value {
        match read(text) {
            Some((_, Ok(line))) => Value::Object(line.args.0),
            Some((_, Err(e))) => panic!("{text}: {e:#}"),
            None => panic!("{text} is no command"),
        }
    }
    fn bad(text: &str) -> String {
        read(text).and_then(|r| r.1.err()).map(|e| format!("{e:#}")).unwrap_or_default()
    }
    #[test]
    fn a_command_is_written_with_its_values() {
        assert_eq!(
            good("object set selected light.power 9"),
            json!({"what": "selected", "key": "light.power", "value": 9})
        );
        assert_eq!(
            good("object set lamp pos 1,2.5,3"),
            json!({"what": "lamp", "key": "pos", "value": [1.0, 2.5, 3.0]})
        );
        assert_eq!(good("object rename lamp 'old lamp'"), json!({"what": "lamp", "name": "old lamp"}));
        assert_eq!(
            good("object add --name lamp light.power=3 tag=night --dry"),
            json!({"name": "lamp", "with": {"light.power": 3, "tag": "night"}, "dry": true})
        );
        assert_eq!(good("object copy lamp --count 3 --step 1;0;0")["step"], json!([1.0, 0.0, 0.0]));
        assert_eq!(good("object group a,b both")["what"], json!(["a", "b"]));
    }
    #[test]
    fn what_is_missing_or_wrong_is_said() {
        assert!(bad("object rename lamp").contains("still needs name"));
        assert!(bad("object delete lamp --fast").contains("no --fast"));
        assert!(bad("object delete lamp tree").contains("too many"));
        assert!(bad("object copy lamp --count many").contains("a number"));
        assert!(bad("object copy lamp --count").contains("needs a value"));
        assert!(read("object fly lamp").is_none() && read("lamp").is_none());
    }
    #[test]
    fn selected_means_what_is_selected() {
        let names = ["a".to_string(), "b".to_string()];
        let all = |text: &str| spread(&read(text).unwrap().1.unwrap(), &names);
        let one = all("object set selected active false");
        assert_eq!(one.iter().map(|a| a.text("what").unwrap()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(all("object group selected both")[0].get("what"), Some(&json!(["a", "b"])));
        assert_eq!(all("object delete lamp").len(), 1);
    }
}
