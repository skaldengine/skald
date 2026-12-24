//! Eigene Bilder der Schritte, `picture` in der Szene. Jedes gibt es zweimal: Aus dem vorderen lesen alle, in das hintere
//! schreibt der Schritt. Ist er fertig, liegt das Ergebnis vorn, auch noch im nächsten Bild.
use super::watch::{Watch, title};
use crate::{
    ScreenAt, View,
    own::{Grids, PictureDesc, row_name},
};
use anyhow::Result;
use skald_gpu::{Cmd, Image, ImageDesc};

pub struct Picture {
    name: String,
    desc: PictureDesc,
    pub front: Image,
    pub back: Image,
    /// Es steht noch nichts darin
    pub fresh: bool,
}
#[derive(Default)]
pub struct Pictures(Vec<Picture>);

impl Pictures {
    pub fn get(&mut self, name: &str) -> Option<&mut Picture> {
        self.0.iter_mut().find(|p| p.name == name)
    }
    /// Anlegen, was dieses Bild braucht, und seine Zeilen für die Tabelle der Werte eintragen. Was niemand mehr schreibt,
    /// wird frei. `whole`: Größe des Bildes in Renderauflösung und am Ende
    pub fn plan(&mut self, cmd: &Cmd, v: &View, whole: [[u32; 2]; 2], watch: &Watch, rows: &mut Grids) -> Result<()> {
        self.0.retain(|p| v.screens.iter().any(|s| s.name == p.name && s.picture.is_some()));
        for s in v.screens.iter() {
            let Some(d) = s.picture else { continue };
            let size = d.pixels(whole[(s.at == ScreenAt::After) as usize], watch.thin(&title("screen", &s.name)));
            let old = self.0.iter().position(|p| p.name == s.name);
            let fits = |p: &Picture| [p.front.w(), p.front.h()] == size && p.desc.format == d.format;
            let k = match old {
                Some(k) if fits(&self.0[k]) => {
                    self.0[k].desc = d;
                    k
                }
                _ => {
                    let new = |n: &str| cmd.gpu.image(&ImageDesc::d2(n, d.format.vk(), size[0], size[1]).storage());
                    let mut p = Picture {
                        name: s.name.clone(),
                        desc: d,
                        front: new("picture of the game")?,
                        back: new("picture of the game, back")?,
                        fresh: true,
                    };
                    cmd.clear(&p.front);
                    // Eine andere Auflösung ist kein Grund, alles zu vergessen
                    if let Some(o) = old.map(|k| self.0.swap_remove(k)).filter(|o| o.desc.format == d.format) {
                        cmd.blit(&o.front, &p.front);
                        p.fresh = o.fresh;
                    }
                    self.0.push(p);
                    self.0.len() - 1
                }
            };
            let p = &mut self.0[k];
            if v.cut && !p.fresh {
                cmd.clear(&p.front);
                p.fresh = true;
            }
            cmd.sampled(&[&p.front]);
            let row = [p.front.tex as f32, size[0] as f32, size[1] as f32, 0.0];
            rows.insert(row_name(&s.name), [row; 2]);
        }
        Ok(())
    }
}
impl Picture {
    pub fn is_wide(&self) -> bool {
        self.desc.format.is_wide()
    }
    /// Liegt nach diesen Durchgängen das Ergebnis hinten, kommt es nach vorn. Danach darf jeder wieder lesen
    pub fn settle(&mut self, cmd: &Cmd, turns: u32) {
        if turns % 2 == 1 {
            cmd.blit(&self.back, &self.front);
        }
        cmd.sampled(&[&self.front]);
        self.fresh = false;
    }
}
