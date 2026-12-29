use super::{Land, Sources, cache};
use crate::{
    desc::{LandDesc, LayerDesc},
    line::Line,
};
use anyhow::{Context, Result};
use std::collections::HashMap;
use twox_hash::XxHash3_64;

pub(super) struct Past<'a> {
    old: &'a Land,
    then: HashMap<&'a str, usize>,
    now: HashMap<String, usize>,
}
impl<'a> Past<'a> {
    pub fn new(old: &'a Land, new: &Land) -> Option<Self> {
        let then = old.lines[..old.roads].iter().enumerate().map(|(i, l)| (l.name.as_str(), i)).collect();
        let now = new.lines[..new.roads].iter().enumerate().map(|(i, l)| (l.name.clone(), i)).collect();
        (old.print == new.print).then_some(Self { old, then, now })
    }
    pub fn line(&self, name: &str, print: u64) -> Option<Line> {
        let i = *self.then.get(name).filter(|i| self.old.prints[**i] == print)?;
        let mut l = self.old.lines[i].clone();
        for y in &mut l.yields {
            *y = *self.now.get(&self.old.lines[*y].name)?;
        }
        Some(l)
    }
}
impl Land {
    pub(super) fn soil_print(
        d: &LandDesc,
        late: &[(usize, &LayerDesc)],
        from: &Sources,
        hash: u64,
        ahead: &str,
    ) -> Result<u64> {
        let mut layer: Vec<LayerDesc> = late.iter().map(|l| l.1.clone()).collect();
        layer.iter_mut().for_each(|l| l.water = None);
        let asked = |s: &&crate::SplineDesc| {
            let mut all = layer.iter().flat_map(|l| l.place.near.keys().chain(l.place.away.keys()));
            !s.off && all.any(|k| *k == s.name || k == s.kind.word())
        };
        let spline = d.spline.iter().filter(asked).cloned().collect();
        let own = LandDesc { layer, spline, ..LandDesc::default() };
        let mut text = toml::to_string(&own).context("the late layers cannot be written down")?;
        late.iter().for_each(|l| text.push_str(&format!("#{}", l.0)));
        text.push_str(&format!("#{hash:x} {ahead}{}", cache::images(&own.layer, from)?));
        Ok(XxHash3_64::oneshot(text.as_bytes()))
    }
    pub(super) fn line_text(&self, i: usize) -> Result<u64> {
        let d = &self.lines[i].desc;
        let mut text = toml::to_string(d).with_context(|| format!("[[spline]] '{}'", d.name))?.into_bytes();
        for run in self.runs.get(&d.name).into_iter().flatten() {
            text.extend(b"#");
            text.extend(bytemuck::cast_slice::<_, u8>(&run[..]));
        }
        Ok(XxHash3_64::oneshot(&text))
    }
    pub(super) fn line_print(&self, text: u64, below: &[usize]) -> u64 {
        let all: Vec<u64> = [self.print, text].into_iter().chain(below.iter().map(|j| self.prints[*j])).collect();
        XxHash3_64::oneshot(bytemuck::cast_slice(&all))
    }
}
