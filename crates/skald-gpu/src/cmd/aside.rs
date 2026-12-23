//! Rechnen neben dem Zeichnen: Ein Abschnitt läuft auf der zweiten Warteschlange, während die erste weitermacht.
//!
//! Aus einem Befehlspuffer werden dafür drei oder mehr: davor, daneben, dahinter. `aside` beginnt den Abschnitt
//! nebenher, `join` wartet auf ihn, bevor jemand sein Ergebnis liest. Dazwischen darf niemand anfassen, was der
//! Abschnitt benutzt. Ohne zweite Warteschlange laufen dieselben Befehle an Ort und Stelle nacheinander.
use super::Cmd;
use crate::{Extra, Gpu};
use anyhow::Result;
use ash::vk;

/// So oft darf ein Bild etwas nebenher rechnen
pub(crate) const ASIDES: usize = 3;
/// Zeichenpuffer je Bild: einer vor jedem Abschnitt nebenher, einer dahinter, einer nach dem Warten
pub(crate) const PARTS: usize = 1 + 2 * ASIDES;

/// Fertig aufgezeichneter Teil eines Bildes
pub(crate) struct Part {
    pub raw: vk::CommandBuffer,
    pub side: bool,
    /// Wartet auf so viele Abschnitte der anderen Warteschlange
    pub after: u64,
}

/// Was ein Bild für die zweite Warteschlange braucht
pub(crate) struct Lanes {
    pub main: Vec<vk::CommandBuffer>,
    pub side_pool: vk::CommandPool,
    pub side: Vec<vk::CommandBuffer>,
}
impl Lanes {
    pub fn new(gpu: &Gpu, pool: vk::CommandPool) -> Result<Self> {
        let of = |pool, n| {
            let ai = vk::CommandBufferAllocateInfo::default().command_pool(pool).command_buffer_count(n as u32);
            unsafe { gpu.dev.allocate_command_buffers(&ai) }
        };
        let Some(side) = &gpu.side else {
            return Ok(Self { main: of(pool, 1)?, side_pool: vk::CommandPool::null(), side: vec![] });
        };
        let ci = vk::CommandPoolCreateInfo::default()
            .queue_family_index(side.family)
            .flags(vk::CommandPoolCreateFlags::TRANSIENT);
        let side_pool = unsafe { gpu.dev.create_command_pool(&ci, None)? };
        Ok(Self { main: of(pool, PARTS)?, side_pool, side: of(side_pool, ASIDES)? })
    }
}

impl Cmd {
    /// Diesen Abschnitt neben dem rechnen, was danach kommt, bis zum nächsten [`Self::join`].
    /// Er darf nur rechnen, kopieren und Raytracing-Netze bauen.
    pub fn aside<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> Result<R> {
        let k = self.sides as usize;
        if self.gpu.side.is_none() || !self.gpu.extras.on(Extra::AsyncCompute) || k == ASIDES {
            return Ok(f(self));
        }
        // Zwei Abschnitte nebenher überholen sich nicht, brauchen untereinander also keine weitere Absprache
        self.cut(false)?;
        self.sides += 1;
        let (main, side) = {
            let d = self.gpu.frames[self.idx].lock();
            (d.lanes.main[self.parts_main], d.lanes.side[k])
        };
        self.gpu.open(side, true)?;
        let before = std::mem::replace(&mut self.raw, side);
        debug_assert!(before == vk::CommandBuffer::null());
        self.on_side = true;
        let r = f(self);
        self.on_side = false;
        self.cut(true)?;
        self.gpu.open(main, false)?;
        self.raw = main;
        self.parts_main += 1;
        Ok(r)
    }
    /// Ab hier liegt vor, was nebenher gerechnet wurde.
    pub fn join(&mut self) -> Result<()> {
        if self.joined == self.sides {
            return Ok(());
        }
        self.cut(false)?;
        self.joined = self.sides;
        let main = self.gpu.frames[self.idx].lock().lanes.main[self.parts_main];
        self.gpu.open(main, false)?;
        self.raw = main;
        self.parts_main += 1;
        Ok(())
    }
    /// Den laufenden Befehlspuffer abschließen und weglegen
    pub(crate) fn cut(&mut self, side: bool) -> Result<()> {
        self.settle();
        let raw = std::mem::replace(&mut self.raw, vk::CommandBuffer::null());
        unsafe { self.gpu.dev.end_command_buffer(raw)? };
        // Ein Teil nebenher wartet auf alles, was vor ihm gezeichnet wurde
        self.parts.push(Part { raw, side, after: if side { 1 } else { self.joined as u64 } });
        Ok(())
    }
}

/// Eine Sendung an eine der beiden Warteschlangen
#[derive(Debug, PartialEq)]
pub(crate) struct Send {
    pub side: bool,
    pub part: usize,
    /// Auf diesen Stand der anderen Warteschlange warten, 0 = auf nichts
    pub wait: u64,
    /// Danach diesen Stand melden, 0 = keinen
    pub tell: u64,
}
/// Aus den Teilen eines Bildes die Sendungen machen. `base`: Stand beider Warteschlangen vor diesem Bild
pub(crate) fn plan(parts: &[(bool, u64)], base: u64) -> Vec<Send> {
    let mut out: Vec<Send> = vec![];
    let (mut told, mut sides) = (0, 0);
    for (i, &(side, after)) in parts.iter().enumerate() {
        if side {
            sides += 1;
            // Das Gezeichnete davor meldet sich, damit dieser Teil beginnen darf
            if let Some(m) = out.last_mut().filter(|m| !m.side && m.tell == 0) {
                told += 1;
                m.tell = base + told;
            }
            out.push(Send { side, part: i, wait: base + told, tell: base + sides });
        } else {
            out.push(Send { side, part: i, wait: if after > 0 { base + after } else { 0 }, tell: 0 });
        }
    }
    out
}

impl Gpu {
    /// Befehlspuffer beginnen und das gemeinsame Set einhängen
    pub(crate) fn open(&self, raw: vk::CommandBuffer, side: bool) -> Result<()> {
        use vk::PipelineBindPoint as P;
        let once = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        if side {
            self.step_side(raw);
        }
        let points = [(P::COMPUTE, true), (P::GRAPHICS, !side), (P::RAY_TRACING_KHR, self.rays.is_some())];
        unsafe {
            self.dev.begin_command_buffer(raw, &once)?;
            for (p, _) in points.into_iter().filter(|p| p.1) {
                self.dev.cmd_bind_descriptor_sets(raw, p, self.layout, 0, &[self.set], &[]);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn send(side: bool, part: usize, wait: u64, tell: u64) -> Send {
        Send { side, part, wait, tell }
    }
    #[test]
    fn one_queue_needs_no_signals() {
        assert_eq!(plan(&[(false, 0)], 40), [send(false, 0, 0, 0)]);
    }
    #[test]
    fn beside_and_joined() {
        // davor, nebenher, gleichzeitig, danach
        let p = plan(&[(false, 0), (true, 1), (false, 0), (false, 1)], 40);
        let want = [send(false, 0, 0, 41), send(true, 1, 41, 41), send(false, 2, 0, 0), send(false, 3, 41, 0)];
        assert_eq!(p, want);
    }
    #[test]
    fn second_section_waits_for_what_was_drawn_before_it() {
        let p = plan(&[(false, 0), (true, 1), (false, 0), (true, 1), (false, 0), (false, 2)], 0);
        assert_eq!(p[2], send(false, 2, 0, 2));
        assert_eq!(p[3], send(true, 3, 2, 2));
        assert_eq!(p[5], send(false, 5, 2, 0));
    }
}
