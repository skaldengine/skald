//! Figuren aus ihren Dateien laden: Animationen, Skelett, aufgenommene Bewegungen, Gesicht.
use super::{CharDesc, World};
use crate::{
    anim::{Clip, ClipSet, DollPlan, Rig, motion::Moves, parse_beast},
    assets::Assets,
    face::{Controls, FaceDesc, FaceKind},
};
use anyhow::{Context, Result, bail, ensure};
use skald_asset::MeshInfo;
use std::sync::Arc;

/// Geladene Figur: Beschreibung, Animationen, Skelett
#[derive(Clone)]
pub(super) struct Kind {
    pub desc: Arc<CharDesc>,
    pub clips: Arc<ClipSet>,
    pub rig: Arc<Rig>,
    /// Bauplan zum Umfallen
    pub doll: Arc<DollPlan>,
    pub moves: Option<Arc<Moves>>,
    pub face: Option<Arc<FaceKind>>,
}
impl CharDesc {
    /// Suchtabellen aller Figuren bauen, die noch fehlen. Danach liegen sie im Cache
    pub fn cook_moves(a: &Assets) -> Result<()> {
        for n in a.list("characters", "toml") {
            let f = format!("characters/{n}.toml");
            let d: Self = a.toml(&f)?;
            if let Some(m) = &d.moves {
                Moves::load(a, m, &d.clips(a, &f)?).with_context(|| f.clone())?;
            }
        }
        Ok(())
    }
    /// Gesicht dieser Figur, falls ihr Modell oder ihre Datei eines verlangt
    fn face(&self, a: &Assets, m: &MeshInfo) -> Result<Option<Arc<FaceKind>>> {
        if self.face.is_none() && m.morph.is_none() {
            return Ok(None);
        }
        let file = self.face.as_ref().map(|n| format!("faces/{n}.toml"));
        let own = file.as_ref().map(|f| a.text(f)).transpose()?.unwrap_or_default();
        let names = m.morph.iter().flat_map(|m| &m.targets).map(|t| t.name.as_str());
        let kind = FaceDesc::parse(&own).and_then(|d| FaceKind::new(d, Controls::new(names)));
        let at = || file.unwrap_or_else(|| "the built-in face".into());
        Ok(Some(Arc::new(kind.with_context(at)?)))
    }
    /// Animationen dieser Figur. `f` ist ihre Datei, für Meldungen.
    fn clips(&self, a: &Assets, f: &str) -> Result<ClipSet> {
        if self.body.is_some() {
            return Ok(ClipSet([(self.idle.clone(), Arc::new(Clip::empty()))].into()));
        }
        let file = format!("anims/{}.toml", self.anims);
        if self.beast.is_some() && self.anims.is_empty() {
            return Ok(ClipSet([(self.idle.clone(), Arc::new(Clip::empty()))].into()));
        }
        let text = a.text(&file)?;
        let clips =
            if self.beast.is_some() { parse_beast(&text, &file)? } else { ClipSet::parse(&text, &file, &a.libs)? };
        ensure!(
            clips.0.contains_key(&self.idle),
            "{f}: the idle clip '{}' is missing in {file}. Available: {:?}",
            self.idle,
            clips.0.keys().collect::<Vec<_>>()
        );
        Ok(clips)
    }
}

impl World {
    pub(super) fn load_char(&mut self, a: &Assets, n: &str) -> Result<()> {
        let f = format!("characters/{n}.toml");
        let d: CharDesc = a.toml(&f)?;
        ensure!((0.0..=89.0).contains(&d.slope), "{f}: slope is an angle from 0 to 89 degrees");
        let clips = d.clips(a, &f)?;
        let m = self.models.get(&d.model).with_context(|| format!("{f}: model '{}' is not loaded", d.model))?;
        ensure!(d.body.is_none() || d.beast.is_none(), "{f}: a character has either body or [beast], not both");
        let mut rig = match (&d.body, &d.beast) {
            (Some(body), _) => Rig::creature(&m.bones, body, &d.hair),
            (_, Some(b)) => Rig::beast(&m.bones, b, &d.hair),
            _ => Rig::new(&m.bones),
        }
        .with_context(|| format!("{f}: model '{}'", d.model))?;
        ensure!(d.body.is_none() || d.spring.is_empty(), "{f}: [spring] does not work with `body`, use `hair` instead");
        rig.spring(&d.spring).with_context(|| f.clone())?;
        let sheets = rig.cloths();
        if let Some(n) = d.cloth.keys().find(|n| !sheets.contains(n)) {
            bail!("{f}: there are no bones {n}_0_0, {n}_0_1 … for [cloth.{n}]. Available: {sheets:?}");
        }
        let girth = a.girth(&d.model, &rig)?;
        let doll = Arc::new(DollPlan::new(&rig, &d.ragdoll, &girth).with_context(|| f.clone())?);
        let moves = d.moves.as_ref().map(|m| Moves::load(a, m, &clips).with_context(|| f.clone())).transpose()?;
        ensure!(moves.is_none() || rig.free.is_none(), "{f}: moves needs a human skeleton");
        let (face, moves) = (d.face(a, m)?, moves.map(Arc::new));
        let kind = Kind { desc: Arc::new(d), clips: Arc::new(clips), rig: Arc::new(rig), moves, face, doll };
        self.chars.insert(n.into(), kind);
        Ok(())
    }
    /// Animationen und Figuren aus den Dateien neu lesen, ohne das Spiel anzuhalten.
    pub fn reload_anims(&mut self, a: &Assets) -> Result<()> {
        a.libs.forget();
        self.renew_anims(a)
    }
    /// Dasselbe, wenn sich nur Texte geändert haben und keine Aufnahme
    pub fn renew_anims(&mut self, a: &Assets) -> Result<()> {
        self.pairs.renew(super::Pairs::load(a)?);
        let old = std::mem::take(&mut self.chars);
        for n in old.keys() {
            if let Err(e) = self.load_char(a, n) {
                self.chars = old;
                return Err(e);
            }
        }
        for e in &mut self.entities {
            if let Some(c) = &mut e.char
                && let Some(k) = self.chars.get(&c.name)
            {
                c.clips = k.clips.clone();
                c.anim.base = k.clips.0[&k.desc.idle].clone();
                c.desc = k.desc.clone();
                if c.anim.rig.names == k.rig.names {
                    c.anim.rig = k.rig.clone();
                }
                c.anim.dress(&c.desc.cloth);
                c.anim.hang(&c.desc.spring);
                c.anim.breath.deep = c.desc.breath;
                c.anim.life.desc = c.desc.life;
                if let Some(m) = &k.moves {
                    c.anim.set_source(Some(m.start()), 0.2);
                    c.anim.motion().shape(m.body);
                }
                c.face.iter_mut().zip(&k.face).for_each(|(f, k)| f.renew(k.clone()));
            }
        }
        Ok(())
    }
}
