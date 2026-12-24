//! `skald net token`: Eintrittskarten ausstellen, wie es sonst der eigene Anmeldeserver täte.
use anyhow::{Context, Result, ensure};
use skald_net::{
    door::stamp,
    secret::{random, spell},
};
use skald_server::key;
use std::{path::PathBuf, time::SystemTime};

#[derive(clap::Args)]
pub struct Opts {
    /// Make a new key and write it into this file. The server gets it with --tokens
    #[arg(long, value_name = "FILE", conflicts_with = "keys")]
    new_key: Option<PathBuf>,
    /// File with the key
    #[arg(long, value_name = "FILE")]
    keys: Option<PathBuf>,
    /// Name of the player, nobody can change it
    #[arg(long, default_value = "Player")]
    name: String,
    /// Your own text for the server, for example a number from a database
    #[arg(long, default_value = "")]
    note: String,
    /// How long the ticket is valid
    #[arg(long, default_value_t = 5.0)]
    minutes: f64,
}
pub fn run(o: &Opts) -> Result<()> {
    if let Some(p) = &o.new_key {
        ensure!(!p.exists(), "{} already exists, delete it first if nobody needs it", p.display());
        std::fs::write(p, spell(&random::<32>())).with_context(|| format!("{} cannot be written", p.display()))?;
        println!("{} written. Keep it secret: who has it can let anybody in", p.display());
        return Ok(());
    }
    let k = key(o.keys.as_deref().context("--keys FILE is missing, or --new-key FILE to make one")?)?;
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_secs();
    println!("{}", stamp(&k, &o.name, &o.note, now + (o.minutes.clamp(0.1, 1e6) * 60.0) as u64));
    Ok(())
}
