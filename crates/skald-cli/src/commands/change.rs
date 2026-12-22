//! `change`: auf die letzte Dateiänderung warten und ihren Bericht zeigen.
use super::{Command, args::Args};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::{Value, json};
use std::time::Duration;

pub const CHANGE: Command = Command::new(
    "change",
    "Wait for the last file change and report it: comparison picture, changed area, errors with line, \
     GPU cost before and after.",
    &[],
    change,
);

fn change(d: &mut Dev, s: &mut Session, _: &Args) -> Result<Value> {
    d.settle_files(s, Duration::from_millis(400))?;
    Ok(d.last.clone().unwrap_or(json!({"id": 0, "note": "No file has changed since the start"})))
}
