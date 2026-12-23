//! `[rig]`: Führungslicht einer Figur. Führung, Kante und Aufhellung wie am Filmset, aber aus dem Licht der Umgebung.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// In `characters/<name>.toml`, darüber `[rig]` der Szene. Stärken sind Anteile des Lichts, das schon da ist
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct RigDesc {
    /// Von der Seite, aus der das stärkste Licht kommt
    pub key: f32,
    /// Von hinten an die Kante
    pub rim: f32,
    /// Von der Kamera in die Schatten
    pub fill: f32,
    /// Farbe statt der des stärksten Lichts und statt der des Himmels
    pub key_color: Option<[f32; 3]>,
    pub rim_color: Option<[f32; 3]>,
    pub fill_color: Option<[f32; 3]>,
    /// So viele Blendenstufen soll sich die Figur vom Hintergrund abheben
    pub contrast: f32,
    /// Höchstens so viele Blendenstufen gibt das Messen dazu oder nimmt es weg
    pub adapt: f32,
    /// Mindestens dieses Umgebungslicht annehmen, damit es auch im Dunkeln wirkt
    pub floor: f32,
    /// Hinter dieser Entfernung zur Kamera ist es aus, in Metern
    pub far: f32,
}
impl Default for RigDesc {
    fn default() -> Self {
        Self {
            key: 0.35,
            rim: 0.9,
            fill: 0.12,
            key_color: None,
            rim_color: None,
            fill_color: None,
            contrast: 0.9,
            adapt: 1.5,
            floor: 0.02,
            far: 22.0,
        }
    }
}
impl RigDesc {
    /// Werte der Figur, darüber die der Szene
    pub fn over(&self, scene: Option<&Value>) -> anyhow::Result<Self> {
        let Some(Value::Object(s)) = scene else { return Ok(self.clone()) };
        let mut all = serde_json::to_value(self)?;
        all.as_object_mut().unwrap().extend(s.clone());
        Ok(serde_json::from_value(all)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn the_scene_changes_only_what_it_names() {
        let own = RigDesc { key: 0.5, ..Default::default() };
        let r = own.over(Some(&json!({"rim": 2.0}))).unwrap();
        assert_eq!((r.key, r.rim, r.fill), (0.5, 2.0, own.fill));
        assert!(own.over(Some(&json!({"rimm": 2.0}))).is_err());
        assert_eq!(own.over(None).unwrap(), own);
    }
}
