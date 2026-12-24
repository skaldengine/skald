//! Wie trocken eine Rennstrecke gefahren ist, als Karte in ihren Metern. Gerechnet wird das in `skald-drive`, hier ist es
//! nur noch ein Bild.

#[derive(Debug, Default)]
pub struct Drying {
    /// Zeile für Zeile: längs die Strecke, quer von links nach rechts
    pub data: Vec<u8>,
    pub wide: u32,
    pub high: u32,
    /// Meter je Zelle längs. Quer sind es immer 0.25
    pub step: u32,
    /// Zählt mit jeder Fassung, damit nur Neues auf die Karte wandert
    pub version: u64,
}
