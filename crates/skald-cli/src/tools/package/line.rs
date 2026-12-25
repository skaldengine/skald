use super::table::ALL;
use clap::{
    ArgAction, ArgMatches, Command, Error, FromArgMatches, Subcommand, builder::PossibleValuesParser, value_parser,
};
use skald_edit::{
    Value,
    actions::{Action, Arg, Args, Kind},
    json,
};

pub struct Cmd {
    pub name: &'static str,
    pub args: Args,
}
fn short<C>(action: &Action<C>) -> &'static str {
    action.name.split_once('.').map_or(action.name, |(_, name)| name)
}
fn argument(arg: &Arg) -> clap::Arg {
    let out = clap::Arg::new(arg.name).help(arg.help).required(arg.must);
    let out = if arg.flag { out.long(arg.name) } else { out };
    match arg.kind {
        Kind::YesNo => out.action(ArgAction::SetTrue),
        Kind::Texts => out.num_args(1..).action(ArgAction::Append),
        Kind::Number => out.value_parser(value_parser!(f64)).allow_negative_numbers(true),
        Kind::Choice(all) => out.value_parser(PossibleValuesParser::new(all.iter().copied())),
        _ => out,
    }
}
fn given(arg: &Arg, found: &ArgMatches) -> Option<Value> {
    match arg.kind {
        Kind::YesNo => found.get_flag(arg.name).then_some(json!(true)),
        Kind::Texts => Some(json!(found.get_many::<String>(arg.name)?.collect::<Vec<_>>())),
        Kind::Number => Some(json!(found.get_one::<f64>(arg.name)?)),
        _ => Some(json!(found.get_one::<String>(arg.name)?)),
    }
}
impl Subcommand for Cmd {
    fn augment_subcommands(all: Command) -> Command {
        ALL.iter().fold(all, |all, action| {
            let args = action.all_args().map(argument);
            all.subcommand(Command::new(short(action)).about(action.help).args(args))
        })
    }
    fn augment_subcommands_for_update(all: Command) -> Command {
        Self::augment_subcommands(all)
    }
    fn has_subcommand(name: &str) -> bool {
        ALL.iter().any(|a| short(a) == name)
    }
}
impl FromArgMatches for Cmd {
    fn from_arg_matches(found: &ArgMatches) -> Result<Self, Error> {
        let action = found.subcommand().and_then(|(name, on)| Some((ALL.iter().find(|a| short(a) == name)?, on)));
        let Some((action, on)) = action else {
            return Err(Error::new(clap::error::ErrorKind::MissingSubcommand));
        };
        let args = action.all_args().filter_map(|a| Some((a.name.to_string(), given(a, on)?)));
        Ok(Self { name: action.name, args: Args(args.collect()) })
    }
    fn update_from_arg_matches(&mut self, found: &ArgMatches) -> Result<(), Error> {
        *self = Self::from_arg_matches(found)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Cmd, Error> {
        let all = Cmd::augment_subcommands(Command::new("package").subcommand_required(true));
        Cmd::from_arg_matches(&all.try_get_matches_from(line.split(' '))?)
    }
    #[test]
    fn the_line_becomes_the_arguments_of_the_table() {
        Cmd::augment_subcommands(Command::new("package")).debug_assert();
        for (line, name, args) in [
            ("package list", "package.list", json!({})),
            (
                "package add racing lamps@1.2 --yes",
                "package.add",
                json!({"what": ["racing", "lamps@1.2"], "yes": true}),
            ),
            ("package add ../fog --dry", "package.add", json!({"what": ["../fog"], "dry": true})),
            (
                "package search street lamp --kind example",
                "package.search",
                json!({
                    "text": ["street", "lamp"], "kind": "example"
                }),
            ),
            ("package update", "package.update", json!({})),
            ("package own cars --back", "package.own", json!({"name": "cars", "back": true})),
        ] {
            let cmd = read(line).unwrap_or_else(|e| panic!("{line}: {e}"));
            assert_eq!((cmd.name, cmd.args), (name, Args::from(args)), "{line}");
        }
    }
    #[test]
    fn what_the_table_does_not_know_is_an_error() {
        for line in ["package", "package add", "package remove", "package clean --dry", "package search --kind game"] {
            assert!(read(line).is_err(), "{line}");
        }
    }
}
