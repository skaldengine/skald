//! Figuren aus ihren Dateien laden: Animationen, Skelett, aufgenommene Bewegungen, Gesicht.
use super::{CharDesc, World};
use crate::{
    anim::{Acts, Clip, ClipSet, DollPlan, Own, Rig, motion::Moves, parse_beast},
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
    pub acts: Arc<Acts>,
    pub rig: Arc<Rig>,
    /// Bauplan zum Umfallen
    pub doll: Arc<DollPlan>,
    pub moves: Option<Arc<Moves>>,
    /// Aufnahmen für ein Skelett, das kein Mensch ist
    pub own: Option<Arc<Own>>,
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
    pub(super) fn clips(&self, a: &Assets, f: &str) -> Result<ClipSet> {
        let file = format!("anims/{}.toml", self.anims);
        let human = self.body.is_none() && self.beast.is_none();
        if !human && self.anims.is_empty() {
            return Ok(ClipSet([(self.idle.clone(), Arc::new(Clip::empty()))].into()));
        }
        let text = a.text(&file)?;
        let parse = if human { ClipSet::parse } else { parse_beast };
        let mut clips = parse(&text, &file, &a.libs)?;
        if self.body.is_some() {
            if let Some(c) = clips.0.values().find(|c| c.bones.is_none()) {
                bail!(
                    "{file}, animation '{}': a character with `body` plays only recordings, give it a motion",
                    c.name
                );
            }
            if self.idle.is_empty() {
                clips.0.insert(String::new(), Arc::new(Clip::empty()));
            }
        }
        ensure!(
            clips.0.contains_key(&self.idle),
            "{f}: the idle clip '{}' is missing in {file}. Available: {:?}",
            self.idle,
            clips.0.keys().collect::<Vec<_>>()
        );
        Ok(clips)
    }
    /// Skelett dieser Figur. `f` ist ihre Datei, für Meldungen
    pub(super) fn rig(&self, f: &str, m: &MeshInfo) -> Result<Rig> {
        ensure!(self.body.is_none() || self.beast.is_none(), "{f}: a character has either body or [beast], not both");
        let mut rig = match (&self.body, &self.beast) {
            (Some(body), _) => Rig::creature(&m.bones, body, &self.hair),
            (_, Some(b)) => Rig::beast(&m.bones, b, &self.hair),
            _ => Rig::new(&m.bones),
        }
        .with_context(|| format!("{f}: model '{}'", self.model))?;
        let plain = self.body.is_none() || self.spring.is_empty();
        ensure!(plain, "{f}: [spring] does not work with `body`, use `hair` instead");
        rig.spring(&self.spring).with_context(|| f.to_string())?;
        Ok(rig)
    }
    /// Aufnahmen für ein Skelett, das kein Mensch ist
    pub(super) fn own(&self, f: &str, rig: &Rig, clips: &ClipSet) -> Result<Option<Arc<Own>>> {
        if rig.human() {
            return Ok(None);
        }
        let gaits = self.beast.as_ref().and_then(|b| b.gaits.as_deref());
        Own::new(rig, clips, &self.idle, gaits).with_context(|| f.to_string())
    }
}

impl World {
    pub(super) fn load_char(&mut self, a: &Assets, n: &str) -> Result<()> {
        let f = format!("characters/{n}.toml");
        let d: CharDesc = a.toml(&f)?;
        ensure!((0.0..=89.0).contains(&d.slope), "{f}: slope is an angle from 0 to 89 degrees");
        d.key_light.iter().try_for_each(|k| k.check()).with_context(|| f.clone())?;
        let mut clips = d.clips(a, &f)?;
        let m = self.models.get(&d.model).with_context(|| format!("{f}: model '{}' is not loaded", d.model))?;
        let rig = d.rig(&f, m)?;
        if let Some(s) = &d.seat {
            ensure!(d.body.is_some(), "{f}: [seat] belongs to a character with `body`. An animal has [beast.seat]");
            ensure!(rig.bone(&s.bone).is_some(), "{f}: [seat] names bone '{}', which does not exist", s.bone);
            ensure!(s.reins.is_none(), "{f}: reins work only in [beast.seat]");
        }
        let sheets = rig.cloths();
        if let Some(n) = d.cloth.keys().find(|n| !sheets.contains(n)) {
            bail!("{f}: there are no bones {n}_0_0, {n}_0_1 … for [cloth.{n}]. Available: {sheets:?}");
        }
        let girth = a.girth(&d.model, &rig)?;
        let doll = Arc::new(DollPlan::new(&rig, &d.ragdoll, &girth).with_context(|| f.clone())?);
        let acts = Acts::load(&d.act, &mut clips, rig.human()).with_context(|| f.clone())?;
        let own = d.own(&f, &rig, &clips)?;
        ensure!(
            d.moves.is_none() || rig.human(),
            "{f}: moves needs a human skeleton. Recorded gaits of an animal go into [beast] gaits, see skald docs beasts"
        );
        let moves = d.moves.as_ref().map(|m| Moves::load(a, m, &clips).with_context(|| f.clone())).transpose()?;
        let (face, moves) = (d.face(a, m)?, moves.map(Arc::new));
        let (clips, acts) = (Arc::new(clips), Arc::new(acts));
        let kind = Kind { desc: Arc::new(d), clips, acts, rig: Arc::new(rig), moves, own, face, doll };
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
                (c.clips, c.acts) = (k.clips.clone(), k.acts.clone());
                c.anim.base = k.clips.0[&k.desc.idle].clone();
                c.desc = k.desc.clone();
                if c.anim.rig.names == k.rig.names {
                    c.anim.rig = k.rig.clone();
                    c.anim.wear_own(k.own.clone());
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
