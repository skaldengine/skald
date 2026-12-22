//! `quit`: Dev-Modus beenden.
use super::{Command, args::Args};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::{Value, json};

pub const QUIT: Command = Command::new("quit", "End the dev mode.", &[], quit);

fn quit(d: &mut Dev, _: &mut Session, _: &Args) -> Result<Value> {
    d.quit = true;
    Ok(json!({"note": "Dev mode ended"}))
}
