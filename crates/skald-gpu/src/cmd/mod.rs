//! Befehle eines Bildes: Daten hochladen und Zeit messen. Jede Art von Befehl hat ihre eigene Datei.
mod aside;
mod compute;
mod copy;
mod data;
mod draw;
mod patch;
mod rays;
mod submit;
mod sync;

pub(crate) use aside::Lanes;
pub use draw::Attach;
pub(crate) use sync::{ANY, SIDE, transition, transition_on};

use crate::Gpu;
use ash::vk;
use data::Room;
use std::{
    cell::{Cell, RefCell},
    sync::{Arc, atomic::AtomicBool},
};
use sync::Due;

/// Befehle eines Frames. Bild-Übergänge laufen über [`Cmd::using`].
pub struct Cmd {
    pub gpu: Arc<Gpu>,
    raw: vk::CommandBuffer,
    /// Barrieren, die vor der nächsten Arbeit gemeinsam hineinkommen, siehe `sync.rs`
    due: RefCell<Due>,
    pub(crate) idx: usize,
    queries: vk::QueryPool,
    next_query: u32,
    room: RefCell<Room>,
    /// So viele Stücke von `FrameData::more` benutzt dieses Bild
    more: Cell<usize>,
    scopes: Vec<(String, u32, u32)>,
    /// Fertige Teile des Bildes und wie viele Puffer dafür schon vergeben sind, siehe `aside.rs`
    parts: Vec<aside::Part>,
    parts_main: usize,
    /// Abschnitte nebenher: begonnen und abgewartet
    sides: u32,
    joined: u32,
    on_side: bool,
    /// Wahr, sobald die Karte dieses Bild hat, siehe [`Self::sent`]
    pub(crate) sent: Arc<AtomicBool>,
}

impl Cmd {
    /// Hier steht später, ob dieses Bild abgeschickt wurde. Scheitert vorher etwas, kam nichts von dem an, was darin
    /// hochgeladen und gebaut werden sollte
    pub fn sent(&self) -> Arc<AtomicBool> {
        self.sent.clone()
    }
    /// Der Befehlspuffer für eigene Befehle. Alles davor Verlangte ist dann schon darin
    pub fn raw(&self) -> vk::CommandBuffer {
        self.settle();
        self.raw
    }
    fn push<P: bytemuck::NoUninit>(&self, p: &P) {
        let b = bytemuck::bytes_of(p);
        assert!(b.len() <= 128);
        unsafe { self.gpu.dev.cmd_push_constants(self.raw, self.gpu.layout, vk::ShaderStageFlags::ALL, 0, b) };
    }
    /// Unser Descriptor-Set wieder einhängen, nachdem eine fremde Bibliothek Befehle in dieses Bild geschrieben hat
    pub fn rebind(&self) {
        for bp in [vk::PipelineBindPoint::COMPUTE, vk::PipelineBindPoint::GRAPHICS] {
            unsafe { self.gpu.dev.cmd_bind_descriptor_sets(self.raw, bp, self.gpu.layout, 0, &[self.gpu.set], &[]) };
        }
    }
    /// Zeit eines Abschnitts messen: auf der Karte und beim Aufschreiben auf diesem Thread.
    pub fn scope<R>(&mut self, name: &'static str, f: impl FnOnce(&mut Self) -> R) -> R {
        skald_work::part!(name);
        self.scope_as(name, f)
    }
    /// Dasselbe mit einem Namen, den das Spiel gibt. Gemessen wird nur auf der Karte
    pub fn scope_as<R>(&mut self, name: &str, f: impl FnOnce(&mut Self) -> R) -> R {
        let q = self.next_query;
        self.next_query += 2;
        let on = q + 1 < 256;
        self.gpu.step(self.raw, name);
        unsafe {
            if on {
                self.gpu.dev.cmd_write_timestamp2(self.raw, vk::PipelineStageFlags2::ALL_COMMANDS, self.queries, q);
            }
            let r = f(self);
            if on {
                self.gpu.dev.cmd_write_timestamp2(self.raw, vk::PipelineStageFlags2::ALL_COMMANDS, self.queries, q + 1);
                self.scopes.push((name.to_string(), q, q + 1));
            }
            r
        }
    }
}
