//! Szenenwechsel: Altes entladen und den Nachschub für die nächste Szene holen, während das Spiel wartet.
use super::{Engine, Slots};
use anyhow::Result;
use rayon::prelude::*;
use skald_asset::{Mesh, Texture};
use skald_core::assets::{Load, Needs};
use skald_gpu::Swapchain;
use skald_render::View;
use std::{
    sync::mpsc::{Receiver, sync_channel},
    time::{Duration, Instant},
};

enum Piece {
    Set(String, Box<[Texture; 3]>),
    Mesh(String, Box<Mesh>),
}
/// Nachschub für die nächste Szene: andere Threads lesen, jedes Bild wandert ein Teil auf die Karte
pub struct Stream {
    rx: Receiver<Result<Piece>>,
    done: usize,
    total: usize,
    begin: Instant,
}

impl Engine {
    /// Hat die Szene gewechselt und lädt das Spiel szenenweise: Altes entladen, Fehlendes holen.
    pub(super) fn follow_scene(&mut self) -> Result<()> {
        let now = self.game.world.borrow().scene_name.clone();
        if now == self.scene {
            return Ok(());
        }
        self.scene = now;
        if self.a.info.load != Load::Scene {
            return Ok(());
        }
        let need = self.a.needs(Some(&self.scene))?;
        self.gpu.wait_idle();
        self.slots = Slots::default();
        self.r.res.drop_skinned();
        self.a.evict(&mut self.r, &need);
        let Needs { models, sets } = need;
        let sets: Vec<_> = sets.into_iter().filter(|s| !self.r.res.sets.contains_key(s)).collect();
        let models: Vec<_> = models.into_iter().filter(|m| !self.r.res.mesh_ids.contains_key(m)).collect();
        let (tx, rx) = sync_channel(4);
        self.stream = Some(Stream { rx, done: 0, total: sets.len() + models.len(), begin: Instant::now() });
        let cook = self.a.cook.clone();
        std::thread::Builder::new().name("nachladen".into()).spawn(move || {
            let send = |p: Result<Piece>| tx.send(p).ok();
            sets.par_iter().try_for_each(|n| send(cook.set(n).map(|t| Piece::Set(n.clone(), Box::new(t)))))?;
            models.par_iter().try_for_each(|n| send(cook.mesh(n).map(|m| Piece::Mesh(n.clone(), Box::new(m)))))
        })?;
        if !self.gentle {
            self.pump(Duration::MAX)?;
        }
        Ok(())
    }
    /// Nachschub auf die Karte bringen, höchstens so lange.
    pub(super) fn pump(&mut self, limit: Duration) -> Result<()> {
        let t = Instant::now();
        while let Some(s) = &mut self.stream {
            if s.done == s.total {
                let begin = s.begin;
                return self.arrive(begin);
            }
            let Some(rest) = limit.checked_sub(t.elapsed()) else { break };
            match if limit == Duration::MAX { s.rx.recv().ok() } else { s.rx.recv_timeout(rest).ok() } {
                Some(p) => {
                    match p? {
                        Piece::Set(n, t) => self.r.res.set(&n, &t)?,
                        Piece::Mesh(n, m) => {
                            self.r.res.mesh(&n, &m)?;
                        }
                    }
                    s.done += 1;
                }
                None if limit == Duration::MAX => anyhow::bail!("Loading the scene '{}' stopped halfway", self.scene),
                None => break,
            }
        }
        Ok(())
    }
    /// Alles da: Materialien neu verbinden und die Szene mit einem Schnitt beginnen.
    fn arrive(&mut self, begin: Instant) -> Result<()> {
        self.stream = None;
        self.r.res.set_materials(&self.a.materials()?)?;
        self.r.res.commit()?;
        self.game.world.borrow_mut().cut = true;
        self.r.trail_fresh = true;
        let (used, total) = self.gpu.memory();
        log::info!(
            "Scene '{}' loaded after {:.1} s, graphics memory {} of {} MB",
            self.scene,
            begin.elapsed().as_secs_f32(),
            used >> 20,
            total >> 20
        );
        Ok(())
    }
    /// Schwarzbild mit einem schmalen Balken, die alte Szene gibt es nicht mehr
    pub(super) fn draw_waiting(&mut self, swap: Option<&Swapchain>) -> Result<bool> {
        let Some(s) = &self.stream else { return Ok(false) };
        let mut w = self.game.world.borrow_mut();
        let (k, x) = (s.done as f32 / s.total.max(1) as f32, w.ui.width / 2.0 - 160.0);
        let show = (s.begin.elapsed().as_secs_f32() - 0.6).clamp(0.0, 1.0);
        let old = std::mem::take(&mut w.ui.items);
        w.ui.rect(x, 1000.0, 320.0, 2.0, [0.5, 0.5, 0.5, 0.25 * show], 1.0, 0.0);
        w.ui.rect(x, 1000.0, (320.0 * k).max(2.0), 2.0, [0.93, 0.85, 0.7, 0.9 * show], 1.0, 0.0);
        let v = View {
            fade: 0.0,
            cut: true,
            dt: 1.0 / 60.0,
            ui: std::mem::replace(&mut w.ui.items, old),
            ..Default::default()
        };
        self.r.render(&v, self.size, swap)
    }
}
