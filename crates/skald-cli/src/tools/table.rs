use clap::{
    ArgAction, ArgMatches, Command, Error, FromArgMatches, Subcommand, builder::PossibleValuesParser, value_parser,
};
use skald_edit::{
    Value,
    actions::{Action, Arg, Args, Kind},
    json,
};
use std::marker::PhantomData;

pub trait Table {
    type On: 'static;
    fn all() -> &'static [Action<Self::On>];
}

pub struct Cmd<T> {
    pub name: &'static str,
    pub args: Args,
    of: PhantomData<T>,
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
impl<T: Table> Subcommand for Cmd<T> {
    fn augment_subcommands(all: Command) -> Command {
        T::all().iter().fold(all, |all, action| {
            let args = action.all_args().map(argument);
            all.subcommand(Command::new(short(action)).about(action.help).args(args))
        })
    }
    fn augment_subcommands_for_update(all: Command) -> Command {
        Self::augment_subcommands(all)
    }
    fn has_subcommand(name: &str) -> bool {
        T::all().iter().any(|a| short(a) == name)
    }
}
impl<T: Table> FromArgMatches for Cmd<T> {
    fn from_arg_matches(found: &ArgMatches) -> Result<Self, Error> {
        let action = found.subcommand().and_then(|(name, on)| Some((T::all().iter().find(|a| short(a) == name)?, on)));
        let Some((action, on)) = action else {
            return Err(Error::new(clap::error::ErrorKind::MissingSubcommand));
        };
        let args = action.all_args().filter_map(|a| Some((a.name.to_string(), given(a, on)?)));
        Ok(Self { name: action.name, args: Args(args.collect()), of: PhantomData })
    }
    fn update_from_arg_matches(&mut self, found: &ArgMatches) -> Result<(), Error> {
        *self = Self::from_arg_matches(found)?;
        Ok(())
    }
}
