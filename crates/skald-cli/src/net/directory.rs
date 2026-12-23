//! `skald directory`: die Liste offener Spiele, für alle, die einen eigenen kleinen Rechner im Netz haben.
use anyhow::{Context, Result};
use serde_json::json;
use skald_net::{
    directory::{Directory, PORT},
    line::Udp,
};
use std::time::{Duration, Instant};

#[derive(clap::Args)]
pub struct Opts {
    #[arg(long, default_value_t = PORT)]
    port: u16,
    /// Only for programs on this computer
    #[arg(long)]
    local: bool,
    /// Stop after this many seconds
    #[arg(long)]
    seconds: Option<f32>,
}
pub fn run(o: &Opts) -> Result<()> {
    let mut u = Udp::open(o.port, o.local)
        .with_context(|| format!("UDP port {} cannot be opened, another program uses it", o.port))?;
    println!("{}", json!({ "event": "open", "port": o.port }));
    let (mut d, t, mut old) = (Directory::default(), Instant::now(), 0);
    while o.seconds.is_none_or(|s| t.elapsed().as_secs_f32() < s) {
        d.pump(&mut u, t.elapsed().as_micros() as u64 + 1);
        if d.len() != old {
            old = d.len();
            println!("{}", json!({ "games": old }));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}
