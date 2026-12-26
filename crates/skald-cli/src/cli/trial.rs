use crate::tools;
use anyhow::{Result, ensure};
use skald_core::files::Workspace;

#[derive(clap::Args)]
pub struct Opts {
    #[arg(help = "Only this bot")]
    pub bot: Option<String>,
    #[arg(
        long,
        help = "At most this many at the same time. Without it as many as there are cores and free memory for"
    )]
    pub jobs: Option<usize>,
    #[arg(
        long,
        help = "Keep the last 600 steps of every bot and its slow steps in cache/perf, for skald perf stutters --file"
    )]
    pub record: bool,
}

pub fn check(root: &Workspace, game: &str, all: bool) -> Result<()> {
    let e = tools::check(root, game, all)?;
    tools::hints(root, game)?.iter().for_each(|h| println!("{h}"));
    e.iter().for_each(|e| println!("{e}"));
    ensure!(e.is_empty(), "{} error{} found", e.len(), if e.len() == 1 { "" } else { "s" });
    println!("Everything is fine");
    Ok(())
}
pub fn test(root: &Workspace, game: &str, o: &Opts) -> Result<()> {
    let one = o.bot.is_some();
    let o = tools::TestOpts { bot: o.bot.as_deref(), jobs: o.jobs, record: o.record };
    let r = tools::test(root, game, o, |r| println!("{}", r.line()))?;
    let bad = r.iter().filter(|r| !r.ok).count();
    ensure!(bad == 0, "{bad} of {} bots failed", r.len());
    if !one {
        let mut wrong = vec![];
        for r in tools::balance::all(root, game)? {
            println!("{}  balance/{} in {:.1} s", if r.wrong.is_empty() { "OK    " } else { "FAILED" }, r.name, r.secs);
            wrong.extend(r.wrong);
        }
        ensure!(wrong.is_empty(), "Weapons are out of balance:\n  {}", wrong.join("\n  "));
    }
    Ok(())
}
