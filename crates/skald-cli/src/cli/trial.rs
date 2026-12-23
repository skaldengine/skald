//! `skald check` und `skald test`: Ergebnis zeigen und sagen, ob es reicht.
use crate::tools;
use anyhow::{Result, ensure};
use skald_core::files::Workspace;

pub fn check(root: &Workspace, game: &str, all: bool) -> Result<()> {
    let e = tools::check(root, game, all)?;
    tools::hints(root, game)?.iter().for_each(|h| println!("{h}"));
    e.iter().for_each(|e| println!("{e}"));
    ensure!(e.is_empty(), "{} error{} found", e.len(), if e.len() == 1 { "" } else { "s" });
    println!("Everything is fine");
    Ok(())
}
pub fn test(root: &Workspace, game: &str, o: tools::TestOpts) -> Result<()> {
    let one = o.bot.is_some();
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
