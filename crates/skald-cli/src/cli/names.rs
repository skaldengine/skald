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
