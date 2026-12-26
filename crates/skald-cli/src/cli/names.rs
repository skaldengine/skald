use super::Cli;

pub fn names() -> Vec<String> {
    let all = <Cli as clap::CommandFactory>::command();
    let visible = |c: &clap::Command| c.get_subcommands().filter(|c| !c.is_hide_set()).cloned().collect::<Vec<_>>();
    let one = |c: &clap::Command| match visible(c) {
        below if below.is_empty() => vec![c.get_name().to_string()],
        below => below.iter().map(|b| format!("{} {}", c.get_name(), b.get_name())).collect(),
    };
    visible(&all).iter().flat_map(one).collect()
}

fn doubled(c: &clap::Command, above: &[&clap::Arg], at: &str) -> Vec<String> {
    let at = format!("{at} {}", c.get_name());
    let hides = |a: &clap::Arg| above.iter().any(|g| g.get_id() == a.get_id() || g.get_long() == a.get_long());
    let own = c.get_arguments().filter(|a| a.get_long().is_some() && hides(a));
    let mut out: Vec<String> = own.map(|a| format!("{at} --{}", a.get_long().unwrap_or_default())).collect();
    let all: Vec<&clap::Arg> = above.iter().copied().chain(c.get_arguments().filter(|a| a.is_global_set())).collect();
    out.extend(c.get_subcommands().flat_map(|c| doubled(c, &all, &at)));
    out
}
#[test]
fn no_command_takes_a_name_that_every_command_has() {
    let all = <Cli as clap::CommandFactory>::command();
    assert_eq!(doubled(&all, &[], "").join("\n"), "");
}
