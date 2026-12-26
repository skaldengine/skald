use super::{shop::Shop, table::ALL};
use crate::tools::table::{self, Table};
use skald_edit::actions::Action;

pub struct Packages;
pub type Cmd = table::Cmd<Packages>;

impl Table for Packages {
    type On = Shop;
    fn all() -> &'static [Action<Shop>] {
        ALL
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{Command, Error, FromArgMatches, Subcommand};
    use skald_edit::{actions::Args, json};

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
