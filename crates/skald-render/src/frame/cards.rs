//! Bilder in einer 3D-Szene, nach dem Licht der Welt und vor Glas, Wasser und Teilchen. Sie schreiben Tiefe und Bewegung wie alles
//! andere, also verdecken und glätten sie sich von selbst.
use super::{
    Ctx,
    flat::art::Gallery,
    fog::Fog,
    pipes::{F16, MASK, solid, veil},
};
use crate::CardGpu;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Cmd, Image, ImageDesc, Pipe, Pipelines, vk};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    c: u64,
    depth: u32,
    fog: u32,
}
/// Gegenstück: `Save` in shaders/bare.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Save {
    src: u32,
    dst: u32,
    size: [u32; 2],
}
pub struct Cards {
    solid: Pipe,
    add: Pipe,
    keep: Pipe,
    art: Gallery,
    /// Tiefe ohne die Bilder, erst wenn eines zu sehen war
    bare: Option<Image>,
    /// `bare` gehört zum letzten Bild
    fresh: bool,
}
impl Cards {
    pub fn new(pl: &mut Pipelines) -> Self {
        use vk::ShaderStageFlags as S;
        let file = "cards.slang";
        let entries = vec![("vs", S::VERTEX), ("fs", S::FRAGMENT)];
        Self {
            solid: pl.add(solid("cards", file, entries, vec![F16, MASK, vk::Format::R16G16_SFLOAT])),
            add: pl.add(veil("bright cards", file, ["vs", "add_fs"])),
            keep: pl.compute("bare.slang", "bare"),
            art: Gallery::default(),
            bare: None,
            fresh: false,
        }
    }
    /// Tiefe des letzten Bildes für alles, was sich Licht der Welt merkt. Licht wird auch hinter den Bildern gerechnet:
    /// Fragte der Verlauf nach ihrer Tiefe, finge er hinter jedem bewegten Bild von vorn an und rauschte
    pub fn behind<'a>(&'a self, x: &Ctx<'a>) -> &'a Image {
        let bare = self.bare.as_ref().filter(|b| self.fresh && [b.w(), b.h()] == x.t.res);
        bare.unwrap_or(&x.t.depth[x.old])
    }
    fn save(&mut self, cmd: &Cmd, x: &Ctx) -> Result<()> {
        let (depth, [w, h]) = (&x.t.depth[x.cur], x.t.res);
        if self.bare.as_ref().is_none_or(|b| [b.w(), b.h()] != [w, h]) {
            let new = ImageDesc::d2("depth without sprites", vk::Format::R32_SFLOAT, w, h).storage();
            self.bare = Some(cmd.gpu.image(&new)?);
        }
        let Some(bare) = &self.bare else { return Ok(()) };
        cmd.sampled(&[depth]).storage(&[bare]);
        cmd.dispatch_px(x.pl.get(self.keep), &Save { src: depth.tex, dst: bare.rw[0], size: [w, h] }, w, h);
        self.fresh = true;
        Ok(())
    }
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, now: u64) -> Result<()> {
        self.fresh = false;
        let Some(w) = x.v.cards.as_ref().filter(|w| !w.list.is_empty()) else {
            self.art.sweep(now);
            return Ok(());
        };
        cmd.scope("sprites", |cmd| {
            let ids = self.art.fetch(cmd, &w.art, now)?;
            if w.solid > 0 {
                self.save(cmd, x)?;
            }
            let link = |c: &CardGpu| {
                let [color, normal, glow] = ids[c.color as usize];
                CardGpu { color, normal, glow, ..*c }
            };
            let list: Vec<CardGpu> = w.list.iter().map(link).collect();
            let (t, depth) = (x.t, &x.t.depth[x.cur]);
            let p = Push { f: x.f, c: cmd.data(&list), depth: depth.tex, fog: fog.sum().tex };
            let keep = |img| Attach { img, clear: None };
            let hdr = &t.hdr[x.cur];
            cmd.sampled(&[fog.sum()]);
            cmd.render(&[hdr, &t.mask, &t.motion].map(keep), Some(keep(depth)), |c| {
                c.bind(x.pl.get(self.solid), &p);
                c.draw(w.solid * 6, 1);
            });
            cmd.sampled(&[depth]);
            let more = list.len() as u32 - w.solid;
            if more > 0 {
                let from = p.c + w.solid as u64 * size_of::<CardGpu>() as u64;
                cmd.render(&[hdr, &t.mask].map(keep), None, |c| {
                    c.bind(x.pl.get(self.add), &Push { c: from, ..p });
                    c.draw(more * 6, 1);
                });
            }
            // Wie es die Schritte danach vom Zusammensetzen kennen
            cmd.storage(&[hdr, &t.motion, &t.mask]);
            Ok(())
        })
    }
}
