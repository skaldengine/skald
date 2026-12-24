//! Eine Figur außerhalb jeder Welt. Der Editor fragt sie, wo in einem Augenblick einer Animation Hände, Füße und Klinge
//! sind, und zeichnet das über das Bild aus dem Studio.
use crate::{
    anim::{Animator, Clip, ClipSet, Input, Rig},
    assets::Assets,
    world::CharDesc,
};
use anyhow::Result;
use glam::{Mat4, Quat, Vec3};
use skald_asset::MeshInfo;
use std::sync::Arc;

#[derive(Clone)]
pub struct Puppet {
    pub desc: Arc<CharDesc>,
    clips: Arc<ClipSet>,
    model: Arc<MeshInfo>,
    anim: Animator,
}
/// Ein Augenblick. Die Figur steht im Ursprung und blickt nach −z, in ihrer wirklichen Größe
#[derive(Clone, Debug)]
pub struct Figure {
    pub bones: Vec<(Quat, Vec3)>,
    /// Links und rechts, was die Hand hält: x entlang des Stabs, z zu den Knöcheln
    pub weapon: [Mat4; 2],
}

impl Puppet {
    /// `old`: dieselbe Figur mit älteren Texten, von ihr bleibt das Modell
    pub fn load(a: &Assets, name: &str, old: Option<&Self>) -> Result<Self> {
        let f = format!("characters/{name}.toml");
        let desc: CharDesc = a.toml(&f)?;
        let clips = desc.clips(a, &f)?;
        let model = match (old.filter(|o| o.desc.model == desc.model), a.models.get(&desc.model)) {
            (Some(o), _) => o.model.clone(),
            (_, Some(m)) => m.clone(),
            _ => Arc::new(a.cook.mesh_info(&desc.model)?),
        };
        let rig = desc.rig(&f, &model)?;
        let own = desc.own(&f, &rig, &clips)?;
        let mut anim = Animator::new(Arc::new(rig), clips.0[&desc.idle].clone());
        anim.breath.deep = desc.breath;
        anim.life.desc = desc.life;
        anim.wear_own(own);
        // Wie in der Welt: Wer Aufnahmen hat, zeigt auch seine Haltungen über die Knochen
        if (desc.moves.is_some() || clips.has_bones()) && anim.rig.human() {
            anim.motion();
            let idle = anim.base.clone();
            anim.rest_on(&idle, 0.0);
        }
        Ok(Self { desc: Arc::new(desc), clips: Arc::new(clips), model, anim })
    }
    pub fn rig(&self) -> &Rig {
        &self.anim.rig
    }
    pub fn clip(&self, name: &str) -> Option<&Arc<Clip>> {
        self.clips.0.get(name)
    }
    /// Meter in der Welt je Meter in einer Haltung
    pub fn unit(&self) -> f32 {
        self.anim.rig.unit() * self.desc.scale
    }
    /// Haltung zur Zeit `t`, gerechnet wie in der Welt, ohne Stoff
    pub fn at(&self, clip: &str, t: f32) -> Option<Figure> {
        const DT: f32 = 1.0 / 60.0;
        let mut a = self.anim.clone();
        a.show(Some((self.clip(clip)?.clone(), t)));
        let d = &self.desc;
        // So tief sinkt sie auch dort in den Boden ein
        let low = -d.print[2] * 0.8 * d.scale;
        let second = d.weapon.as_ref().map_or(0.115, |w| w.second);
        let i = Input { scale: d.scale, second, bare: true, ..Default::default() };
        a.advance(DT);
        a.solve(&i, DT, &|_, _| (low, Vec3::Y), None);
        Some(Figure { bones: a.global, weapon: a.weapon })
    }
    /// Von der Hand in die Welt: Hier gelten `offset` und `rot` der Waffe
    pub fn hand(&self, f: &Figure) -> Mat4 {
        f.weapon[1] * Mat4::from_scale(Vec3::splat(self.desc.scale))
    }
    /// Anfang und Ende der Schneide, und wie dick sie trifft
    pub fn blade(&self, f: &Figure) -> Option<(Vec3, Vec3, f32)> {
        let (w, m) = (self.desc.weapon.as_ref()?, self.hand(f));
        let at = |x: f32| m.transform_point3(w.offset + Vec3::X * x * w.scale);
        Some((at(w.blade[0]), at(w.blade[1]), w.blade[2] * self.desc.scale))
    }
    /// Treffbare Stellen in der Reihenfolge der Datei, `None` bei einem Knochen, den es nicht gibt
    pub fn hurt(&self, f: &Figure) -> Vec<Option<(Vec3, Vec3, f32)>> {
        let at = |n: &str| Some(f.bones[self.rig().bone(n)?].1);
        self.desc.hurt.iter().map(|s| Some((at(&s.0)?, at(&s.1)?, s.2 * self.desc.scale))).collect()
    }
}
