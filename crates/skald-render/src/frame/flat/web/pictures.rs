use crate::{Art, Levels};
use skald_wgpu::{
    Card, Image,
    wgpu::{TextureFormat, TextureUsages},
};
use std::{collections::HashMap, sync::Arc};

const KEEP: u64 = 1200;

struct Here {
    page: [Image; 3],
    has: [bool; 2],
    used: u64,
}
#[derive(Default)]
pub struct Gallery {
    here: HashMap<u64, Here>,
}
impl Gallery {
    pub fn fetch(&mut self, card: &Card, list: &[Arc<Art>], n: u64) -> Vec<([Image; 3], [bool; 2])> {
        let page = |a: &Arc<Art>| {
            let h = self.here.entry(a.id).or_insert_with(|| hang(card, a));
            h.used = n;
            (h.page.clone(), h.has)
        };
        let pages = list.iter().map(page).collect();
        if self.here.len() > list.len() {
            self.here.retain(|_, h| n < h.used + KEEP);
        }
        pages
    }
}
fn hang(card: &Card, a: &Art) -> Here {
    let put = |l: &Levels, format| {
        let name = format!("sprite {}", a.name);
        let image = card.image(&name, format, a.size, l.offsets.len() as u32, TextureUsages::empty());
        card.fill(&image, &l.px, &l.offsets);
        image
    };
    let color = put(&a.color, TextureFormat::Rgba8UnormSrgb);
    let normal = a.normal.as_ref().map(|l| put(l, TextureFormat::Rgba8Unorm));
    let glow = a.glow.as_ref().map(|l| put(l, TextureFormat::Rgba8UnormSrgb));
    let has = [normal.is_some(), glow.is_some()];
    let or_blank = |i: Option<Image>| i.unwrap_or_else(|| card.blank.clone());
    Here { page: [color, or_blank(normal), or_blank(glow)], has, used: 0 }
}
