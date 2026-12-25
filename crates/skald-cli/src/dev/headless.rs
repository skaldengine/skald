//! Dev-Modus ohne Fenster: rechnet nur, wenn ein Befehl oder eine Datei kommt, und mit anderen verbunden ohne Pause.
use super::{By, Dev};
use crate::{
    boot, crash,
    engine::{Ahead, Engine, Eye, idle},
    link::Link,
    session::Session,
    window,
};
use anyhow::{Error, Result};
use serde_json::json;
use skald_core::files::Workspace;
use std::time::{Duration, Instant};

pub fn headless(
    root: &Workspace,
    game: &str,
    scene: Option<&str>,
    size: [u32; 2],
    validate: bool,
    link: &Link,
) -> Result<()> {
    crash::watch(&boot::notes_dir(root).join("crash"));
    let mut d = Dev::start(root, game, By::Dev)?;
    let gpu = boot::gpu(None, validate, root)?;
    log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
    let mut s = loop {
        let r = Ahead::new(root, game, scene, None)
            .and_then(|a| Engine::load(&gpu, root, a.lenient(true), size, Duration::MAX))
            .inspect(|l| l.open_saves(&window::saves_dir(root, game, true)))
            .and_then(|l| Engine::new(gpu.clone(), l, size, Default::default()));
        match r {
            Ok(e) => break Session::new(e),
            Err(e) => {
                // Was schon auf der Karte lag, gehört niemandem mehr. Ohne Bilder räumt es sonst keiner weg
                gpu.flush();
                log::info!("Graphics memory after cleaning up: {} MB", gpu.memory().0 >> 20);
                if d.wait_for_fix(&e) {
                    return Ok(());
                }
            }
        }
    };
    s.paused = true;
    s.auto_scale = false;
    link.apply(&s.e.game)?;
    s.advance(idle(), 2, &Eye::default())?;
    log::info!("Ready. Try: skald look, skald state, skald docs commands");
    while !d.pump(&mut s)? {
        s.live();
        std::thread::sleep(Duration::from_millis(8));
    }
    s.store(true);
    Ok(())
}

impl Dev {
    /// Warten, bis sich eine Datei ändert. Befehle bekommen so lange den Ladefehler als Antwort. Rückgabe: beenden.
    fn wait_for_fix(&mut self, e: &Error) -> bool {
        log::error!("{e:#}");
        log::info!("Waiting for a fix …");
        while !self.touched() {
            for r in self.asked() {
                let t = Instant::now();
                let answer = self.act(None, &r);
                r.answer(answer, t);
            }
            for r in self.others() {
                if r.cmd == "quit" {
                    r.reply.send(json!({"ok": true})).ok();
                    return true;
                }
                r.reply.send(json!({"error": format!("Loading failed: {e:#}")})).ok();
            }
            std::thread::sleep(Duration::from_millis(60));
        }
        false
    }
}
