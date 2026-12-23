//! Zahlenfelder, die nicht in der Datei stehen, sondern aus ihr entpackt oder umgerechnet sind.
use super::Doc;
use serde_json::{Value, json};
use std::path::Path;

impl Doc {
    /// Eine leere Datei, die erst noch gefüllt wird
    pub(crate) fn fresh() -> Self {
        Self::new(json!({"asset": {"version": "2.0"}}), Path::new(""))
    }
    /// Ein Eintrag mehr in einer Liste der Datei. Zurück kommt seine Nummer
    pub(crate) fn add(&mut self, list: &str, v: Value) -> usize {
        let l = &mut self.j[list];
        if let Some(a) = l.as_array_mut() {
            a.push(v);
            return a.len() - 1;
        }
        *l = json!([v]);
        0
    }
    /// Ein Abschnitt für sich, zum Beispiel ein gepacktes Bild
    pub(crate) fn add_bytes(&mut self, data: Vec<u8>) -> usize {
        let n = data.len();
        self.buffers.push(data.into());
        self.add("bufferViews", json!({"buffer": self.buffers.len() - 1, "byteLength": n}))
    }
    fn add_field(&mut self, data: Vec<u8>, kind: u32, width: usize, count: usize) -> usize {
        let view = self.add_bytes(data);
        let shape = match width {
            1 => "SCALAR",
            2 => "VEC2",
            3 => "VEC3",
            4 => "VEC4",
            _ => "MAT4",
        };
        self.add("accessors", json!({"bufferView": view, "componentType": kind, "type": shape, "count": count}))
    }
    /// Kommazahlen, `width` je Eintrag (1 bis 4 oder 16)
    pub(crate) fn add_floats(&mut self, width: usize, v: &[f32]) -> usize {
        self.add_field(v.iter().flat_map(|x| x.to_le_bytes()).collect(), 5126, width, v.len() / width.max(1))
    }
    /// Ganze Zahlen: Ecken der Dreiecke oder, zu viert, Knochen
    pub(crate) fn add_numbers(&mut self, width: usize, v: &[u32]) -> usize {
        self.add_field(v.iter().flat_map(|x| x.to_le_bytes()).collect(), 5125, width, v.len() / width.max(1))
    }
}
