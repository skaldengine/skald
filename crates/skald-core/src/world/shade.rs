//! Werte für Shader des Spiels, die ein Skript setzt: für ein Ding oder für ein Material überall. Geprüft wird sofort,
//! auch ohne Grafikkarte.
use super::World;
use crate::{assets::Assets, effects::EffectDesc};
use anyhow::{Context, Result, ensure};
use skald_render::{Does, Hook, MaterialDesc, OwnShader, Shade, Shelf};
use std::{collections::BTreeMap, sync::Arc};

/// Material des Modells → anderes Material
type Paint = BTreeMap<String, String>;

#[derive(Default)]
pub struct Shades {
    pub(super) shelf: Shelf,
    /// Material → sein Shader und dessen Werte
    of: BTreeMap<String, (String, Shade)>,
    /// Material → Werte aus Skripten
    pub all: Arc<BTreeMap<String, Shade>>,
    /// Gewässer → Werte aus Skripten
    pub waters: Arc<BTreeMap<String, Shade>>,
}
impl Shades {
    pub(super) fn load(a: &Assets, mats: &[(String, MaterialDesc)]) -> Self {
        let mut s = Self { shelf: Shelf::load(&a.shaders()), ..Default::default() };
        s.wear(mats);
        s
    }
    /// Andere Shader oder Materialien, dieselben Werte aus Skripten
    pub(super) fn renew(&mut self, a: &Assets, mats: &[(String, MaterialDesc)]) -> Result<()> {
        let new = Self::load(a, mats);
        new.shelf.newly(&self.shelf)?;
        (self.shelf, self.of) = (new.shelf, new.of);
        Ok(())
    }
    /// Nur andere Materialien
    fn wear(&mut self, mats: &[(String, MaterialDesc)]) {
        let of = mats.iter().filter_map(|(n, d)| Some((n.clone(), (d.shader.clone()?, d.values.clone()))));
        self.of = of.collect();
    }
    /// Kennt einer dieser Shader jeden dieser Werte?
    pub(super) fn known<'a>(&self, shaders: impl Iterator<Item = &'a String>, new: &Shade) -> Result<()> {
        if new.is_empty() {
            return Ok(());
        }
        let shaders: Vec<_> = shaders.collect();
        if shaders.iter().any(|s| self.shelf.is_broken(s)) {
            return Ok(());
        }
        let mine: Vec<_> = shaders.into_iter().filter_map(|s| Some(self.shelf.find(s)?.1)).collect();
        let first = mine.first().context("none of its particles has a shader of the game that could take values")?;
        new.iter().try_for_each(|(k, g)| mine.iter().find(|s| s.value(k).is_ok()).unwrap_or(first).fits(k, g))
    }
    /// Hat dieses Material einen Shader, der gerade kaputt ist? Seine Werte prüft dann niemand
    fn is_broken(&self, material: &str) -> bool {
        self.of.get(material).is_some_and(|m| self.shelf.is_broken(&m.0))
    }
    fn shader(&self, material: &str) -> Option<(&OwnShader, &Shade)> {
        let (name, given) = self.of.get(material)?;
        Some((self.shelf.find(name)?.1, given))
    }
}
/// Neue Werte zu den alten. `None`: keine, es gelten wieder die des Materials
fn merged(old: Option<&Shade>, new: Shade) -> Option<Shade> {
    if new.is_empty() {
        return None;
    }
    let mut all = old.cloned().unwrap_or_default();
    all.extend(new);
    Some(all)
}
pub(super) fn put(all: &mut Arc<BTreeMap<String, Shade>>, name: &str, new: Shade) {
    let all = Arc::make_mut(all);
    match merged(all.get(name), new) {
        Some(s) => all.insert(name.into(), s),
        None => all.remove(name),
    };
}

impl World {
    /// Shader oder Materialien des Spiels haben sich geändert
    pub fn know_shaders(&mut self, a: &Assets) -> Result<()> {
        self.shades.renew(a, &a.materials()?)?;
        self.check_effects()
    }
    /// Nur die Materialien sind andere: Eines hat im Editor einen Shader oder neue Werte bekommen
    pub fn know_materials(&mut self, mats: &[(String, MaterialDesc)]) {
        self.shades.wear(mats);
    }
    /// Passen die Effekte des Spiels und die Schritte dieser Szene zu seinen Shadern?
    pub(super) fn check_effects(&self) -> Result<()> {
        self.effects.fit(&self.shades.shelf)?;
        self.check_waters()?;
        let steps = self.steps.fit(&self.shades.shelf).and_then(|()| self.screens.fit(&self.shades.shelf));
        steps.with_context(|| format!("scenes/{}.toml", self.scene_name))
    }
    /// Einen Effekt im laufenden Spiel ersetzen
    pub fn put_effect(&mut self, name: &str, d: EffectDesc) -> Result<()> {
        d.fit(&self.shades.shelf).with_context(|| format!("effects/{name}.toml"))?;
        self.effects.put(name, d)
    }
    /// Taugt dieser Shader für ein Band aus `fx:trail`, `fx:bolt` und ihren Geschwistern?
    pub fn check_ribbon(&self, shader: &str, values: &Shade) -> Result<()> {
        self.shades.shelf.fits(Hook::Ribbon, shader, values)
    }
    /// Taugt dieser Shader für ein Stück der Oberfläche, und passen die Werte zu ihm?
    pub fn check_ui(&self, shader: &str, values: &Shade) -> Result<()> {
        ensure!(!shader.is_empty(), "it needs the name of a shader");
        self.shades.shelf.fits(Hook::Ui, shader, values)
    }
    /// Werte nur für dieses Ding. Genannte ändern sich, leer gibt die des Materials zurück
    pub fn shade(&mut self, id: u32, new: Shade) -> Result<()> {
        let Some(e) = self.get(id) else { return Ok(()) };
        self.check_shade(&e.model, e.paint.as_deref(), &new)?;
        let all = merged(e.shade.as_deref(), new).map(Arc::new);
        self.get_mut(id).unwrap().shade = all;
        Ok(())
    }
    /// Materialien dieses Modells, nachdem `paint` manche getauscht hat
    fn worn<'a>(&'a self, model: &str, paint: Option<&'a Paint>) -> Vec<&'a String> {
        let names = self.materials_of(model).iter();
        names.map(|m| paint.and_then(|p| p.get(m)).unwrap_or(m)).collect()
    }
    /// Die Shader des Spiels an den Materialien dieses Modells, mit den Werten aus `materials.toml`
    pub fn shaders_of(&self, model: &str, paint: Option<&Paint>) -> Vec<(&OwnShader, &Shade)> {
        self.worn(model, paint).into_iter().filter_map(|m| self.shades.shader(m)).collect()
    }
    /// Die Shader des Spiels an den Teilchen dieses Effekts, mit den Werten aus seiner Datei
    pub fn shaders_in(&self, effect: &str) -> Vec<(&OwnShader, &Shade)> {
        let all = self.effects.get(effect).map(|e| e.emitter.as_slice()).unwrap_or_default();
        all.iter().filter_map(|e| Some((self.shades.shelf.find(&e.shader)?.1, &e.values))).collect()
    }
    /// Der Shader dieses Materials, wenn er vom Spiel ist
    pub fn shader_of(&self, material: &str) -> Option<(&OwnShader, &Shade)> {
        self.shades.shader(material)
    }
    /// Namen aller Shader des Spiels, die dafür taugen
    pub fn shaders(&self, fits: impl Fn(Does) -> bool) -> impl Iterator<Item = &String> {
        self.shades.shelf.shaders.iter().filter(move |s| fits(s.does)).map(|s| &s.name)
    }
    pub fn shader(&self, name: &str) -> Option<&OwnShader> {
        Some(self.shades.shelf.find(name)?.1)
    }
    /// Kennt ein Shader an diesem Modell diese Werte?
    pub(super) fn check_shade(&self, model: &str, paint: Option<&Paint>, new: &Shade) -> Result<()> {
        if new.is_empty() || self.worn(model, paint).iter().any(|m| self.shades.is_broken(m)) {
            return Ok(());
        }
        let mine: Vec<_> = self.shaders_of(model, paint).into_iter().map(|s| s.0).collect();
        let first = mine.first().with_context(|| {
            format!(
                "'{model}' has no material with a shader of the game. Add `shader = \"name\"` to one of {:?} in \
                 materials.toml",
                self.materials_of(model)
            )
        })?;
        new.iter().try_for_each(|(k, g)| mine.iter().find(|s| s.value(k).is_ok()).unwrap_or(first).fits(k, g))
    }
    /// Werte für dieses Material, wo immer es vorkommt
    pub fn shade_material(&mut self, name: &str, new: Shade) -> Result<()> {
        ensure!(self.materials.contains(name), "material '{name}' is missing in materials.toml");
        if !self.shades.is_broken(name) {
            let s = self.shades.shader(name).with_context(|| {
                format!("material '{name}' has no shader of the game. Add `shader = \"name\"` to it in materials.toml")
            })?;
            s.0.check(&new)?;
        }
        put(&mut self.shades.all, name, new);
        Ok(())
    }
}
