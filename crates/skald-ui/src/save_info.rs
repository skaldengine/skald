use serde::Deserialize;

#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct SaveInfo {
    pub version: u32,
    pub slots: u32,
    pub autos: u32,
    pub remember: Remember,
}
#[derive(Clone, Copy, Deserialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Remember {
    #[default]
    None,
    Zones,
    All,
}
impl Default for SaveInfo {
    fn default() -> Self {
        Self { version: 1, slots: 10, autos: 3, remember: Remember::None }
    }
}
