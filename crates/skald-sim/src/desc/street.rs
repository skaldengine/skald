//! Straßen, Leitungen, Zonen.
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RoadDesc {
    pub width: f32,
    pub speed: f32,
    pub lanes: u32,
    pub cost: f32,
    /// Material auf dem Boden
    pub look: String,
    /// Radspuren so weit von der Mitte, 0 = keine
    pub rut: f32,
    /// Darf über Wasser führen
    pub bridge: bool,
    /// Modell eines Stückes Brücke, entlang z, Oberkante bei 0, und der Pfeiler darunter
    pub deck: String,
    pub pier: String,
    /// Länge eines Stückes, und wie viele Stücke von Pfeiler zu Pfeiler
    pub piece: f32,
    pub span: u32,
}
impl Default for RoadDesc {
    fn default() -> Self {
        Self {
            width: 5.0,
            speed: 1.0,
            lanes: 1,
            cost: 4.0,
            look: String::new(),
            rut: 0.0,
            bridge: false,
            deck: String::new(),
            pier: String::new(),
            piece: 4.0,
            span: 3,
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SupplyDesc {
    /// "road": verbunden über Straßen, "reach": im Umkreis der Quellen
    pub along: String,
    pub reach: f32,
}
impl Default for SupplyDesc {
    fn default() -> Self {
        Self { along: "road".into(), reach: 60.0 }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ZoneDesc {
    pub build: Vec<String>,
    pub color: [f32; 3],
}
impl Default for ZoneDesc {
    fn default() -> Self {
        Self { build: vec![], color: [0.3, 0.7, 0.3] }
    }
}
