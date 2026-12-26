use super::{GROUPS, in_group};
use skald_edit::actions::{Action, Arg, Kind};

fn word(kind: Kind) -> String {
    match kind {
        Kind::Address | Kind::Several | Kind::Addresses => "OBJECT".into(),
        Kind::Text | Kind::Texts => "TEXT".into(),
        Kind::Number => "NUMBER".into(),
        Kind::YesNo => "yes|no".into(),
        Kind::Vector => "X;Y;Z".into(),
        Kind::Pairs => "KEY=VALUE".into(),
        Kind::Any => "VALUE".into(),
        Kind::Choice(all) => all.join("|"),
    }
}
fn shown(arg: &Arg) -> String {
    match (arg.flag, arg.kind) {
        (true, Kind::YesNo) => format!("--{}", arg.name),
        (true, kind) => format!("--{} {}", arg.name, word(kind)),
        (false, Kind::Pairs) => "KEY=VALUE …".into(),
        (false, Kind::Addresses | Kind::Texts) => format!("{} …", arg.name.to_uppercase()),
        (false, _) => arg.name.to_uppercase(),
    }
}
pub fn spoken(name: &str) -> String {
    format!("skald {}", name.replacen('.', " ", 1))
}
pub fn usage<C: 'static>(action: &Action<C>) -> String {
    let one = |a: &Arg| if a.must { format!(" {}", shown(a)) } else { format!(" [{}]", shown(a)) };
    spoken(action.name) + &action.all_args().map(one).collect::<String>()
}
pub fn action<C: 'static>(action: &Action<C>) -> String {
    let wide = action.all_args().map(|a| shown(a).chars().count()).max().unwrap_or(0);
    let line = |a: &Arg| {
        let rest = if a.must { " (required)" } else { "" };
        format!("    {:wide$}  {}{rest}\n", shown(a), a.help)
    };
    let lines: String = action.all_args().map(line).collect();
    format!("{}\n  {}\n\n{lines}", usage(action), action.help)
}
pub fn group(group: &str) -> String {
    let line = |a: &Action| format!("  {:10}{}\n", &a.name[group.len() + 1..], a.help);
    let lines: String = in_group(group).map(line).collect();
    format!("skald {group} COMMAND …\n\n{lines}\n'skald {group} COMMAND --help' lists the arguments of one\n")
}
pub fn overview() -> String {
    let one = |group: &&str| {
        let names: Vec<&str> = in_group(group).map(|a| &a.name[group.len() + 1..]).collect();
        format!("  skald {group:10}{}\n", names.join(", "))
    };
    GROUPS.iter().map(one).collect()
}
pub fn signature<C: 'static>(action: &Action<C>) -> String {
    let one = |a: &Arg| if a.must { a.name.to_string() } else { format!("{}?", a.name) };
    let shared = |a: &&Arg| !["scene", "dry", "over"].contains(&a.name);
    let args: Vec<String> = action.all_args().filter(shared).map(one).collect();
    let name = action.name.split_once('.').map_or(action.name, |n| n.1);
    format!("{name}({}): {}", args.join(", "), action.help)
}
