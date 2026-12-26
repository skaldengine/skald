use super::{begin, create, example::Wanted, kinds};
use crate::client::pretty;
use anyhow::Result;
use std::path::Path;

#[derive(clap::Args)]
pub struct Opts {
    #[arg(
        required_unless_present_any = ["list", "example"],
        help = "Name of the new game and its folder: a–z, digits, _ and -"
    )]
    name: Option<String>,
    #[arg(long, default_value = skald_start::DEFAULT, help = "Which kind of game, see the list below")]
    kind: String,
    #[arg(
        long,
        conflicts_with = "kind",
        help = "Begin with a whole game from the internet instead, or with one in a folder: ../examples/puzzle"
    )]
    example: Option<String>,
    #[arg(long, requires = "example", help = "Also take an example that was made for another Skald than this one")]
    untested: bool,
    #[arg(long, help = "List the kinds of games and the examples as JSON")]
    list: bool,
}

pub fn run(home: &Path, at: &Path, o: &Opts) -> Result<()> {
    if o.list {
        println!("{}", pretty(&kinds(home)));
        return Ok(());
    }
    match &o.example {
        Some(what) => begin(home, at, o.name.as_deref(), &Wanted { what, untested: o.untested }),
        None => create(home, at, o.name.as_deref().unwrap_or_default(), &o.kind),
    }
}
