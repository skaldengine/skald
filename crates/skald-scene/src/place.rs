//! `[[place]]`: viele gleiche Dinge, eins je Zeile. Die Tabelle sagt, was sie gemeinsam haben, die Zeilen, wo sie stehen.
use super::{EntityDesc, Origin, Scale};
use anyhow::{Result, anyhow, bail, ensure};
use glam::Vec3;
use std::sync::Arc;

/// Spalten, wenn `columns` fehlt. Kürzere Zeilen lassen sie von hinten weg.
pub const COLUMNS: &str = "x y z yaw pitch roll scale variation";
/// Dasselbe in 2D: wenn die Dinge ein Bild haben oder einen Körper der Ebene
pub const FLAT: &str = "x y roll scale";

/// Eine Spalte der Zeilen
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Column {
    Model,
    X,
    Y,
    Z,
    Yaw,
    Pitch,
    Roll,
    Scale,
    ScaleX,
    ScaleY,
    ScaleZ,
    Variation,
    Snow,
    Glow,
}
impl Column {
    pub const ALL: [(&'static str, Self); 14] = [
        ("model", Self::Model),
        ("x", Self::X),
        ("y", Self::Y),
        ("z", Self::Z),
        ("yaw", Self::Yaw),
        ("pitch", Self::Pitch),
        ("roll", Self::Roll),
        ("scale", Self::Scale),
        ("scale_x", Self::ScaleX),
        ("scale_y", Self::ScaleY),
        ("scale_z", Self::ScaleZ),
        ("variation", Self::Variation),
        ("snow", Self::Snow),
        ("glow", Self::Glow),
    ];
    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|c| c.1 == self).unwrap().0
    }
    /// Namen durch Leerzeichen getrennt, x y z müssen dabei sein, in 2D nur x y, auf dem Boden nur x z
    pub fn list(text: &str, flat: bool, ground: bool) -> Result<Vec<Self>> {
        let one = |n: &str| Self::ALL.iter().find(|c| c.0 == n).map(|c| c.1);
        let mut v = vec![];
        for n in text.split_whitespace() {
            let c = one(n).ok_or_else(|| {
                anyhow!("columns: '{n}' does not exist. Available: {}", Self::ALL.map(|c| c.0).join(" "))
            })?;
            ensure!(!v.contains(&c), "columns: '{n}' is listed twice");
            v.push(c);
        }
        let (need, names): (&[_], _) = match (flat, ground) {
            (true, _) => (&[Self::X, Self::Y], "x y"),
            (_, true) => (&[Self::X, Self::Z], "x z"),
            _ => (&[Self::X, Self::Y, Self::Z], "x y z"),
        };
        ensure!(need.iter().all(|c| v.contains(c)), "columns: {names} are required");
        Ok(v)
    }
}
/// Eine Zeile: ein Ding
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub pos: Vec3,
    pub rot: [f32; 3],
    pub scale: Vec3,
    pub variation: f32,
    pub snow: f32,
    pub glow: f32,
    /// Nummer in `PlaceDesc::models`
    pub model: u16,
    /// Zeile in der Datei
    pub line: u32,
}
/// Viele gleiche Dinge
#[derive(Clone, Debug)]
pub struct PlaceDesc {
    /// Was alle gemeinsam haben. Lage und Modell stehen in den Zeilen.
    pub base: EntityDesc,
    pub models: Vec<String>,
    pub rows: Vec<Row>,
}
impl PlaceDesc {
    /// `first` ist die Zeile in der Datei, in der `text` beginnt
    pub(super) fn new(base: EntityDesc, columns: Option<&str>, text: &str, first: u32) -> Result<Self> {
        let flat = base.sprite.is_some() || base.body.is_some();
        let columns = Column::list(columns.unwrap_or(if flat { FLAT } else { COLUMNS }), flat, base.ground)?;
        for (is, key) in [(!base.name.is_empty(), "name"), (base.character.is_some(), "character")] {
            ensure!(!is, "[[place]] cannot have a {key}. Use [[entity]] for that");
        }
        let named = columns.contains(&Column::Model);
        ensure!(named == base.model.is_empty() || !named, "either model or the column 'model', not both");
        let mut p = Self { models: vec![], rows: Vec::with_capacity(text.len() / 32), base };
        if !named {
            p.models.push(p.base.model.clone());
        }
        for (i, l) in text.lines().enumerate() {
            let l = l.split_once('#').map_or(l, |l| l.0).trim();
            if !l.is_empty() {
                let line = first + i as u32;
                let r = p.row(&columns, l, line).map_err(|e| anyhow!("line {line}: {e}"))?;
                p.rows.push(r);
            }
        }
        Ok(p)
    }
    fn row(&mut self, columns: &[Column], text: &str, line: u32) -> Result<Row> {
        let b = &self.base;
        let mut r = Row {
            pos: Vec3::ZERO,
            rot: b.rot,
            scale: b.scale.vec(),
            variation: 0.5,
            snow: b.snow,
            glow: b.glow,
            model: 0,
            line,
        };
        let (mut words, mut seen) = (text.split_ascii_whitespace(), 0);
        for c in columns {
            let Some(w) = words.next() else { break };
            seen += 1;
            if *c == Column::Model {
                r.model = self.number(w)?;
                continue;
            }
            let v: f32 = w.parse().map_err(|_| anyhow!("'{w}' is not a number (column {})", c.name()))?;
            ensure!(v.is_finite(), "{w} is not a usable number (column {})", c.name());
            match c {
                Column::Model => {}
                Column::X => r.pos.x = v,
                Column::Y => r.pos.y = v,
                Column::Z => r.pos.z = v,
                Column::Yaw => r.rot[0] = v,
                Column::Pitch => r.rot[1] = v,
                Column::Roll => r.rot[2] = v,
                Column::Scale => r.scale = Vec3::splat(v),
                Column::ScaleX => r.scale.x = v,
                Column::ScaleY => r.scale.y = v,
                Column::ScaleZ => r.scale.z = v,
                Column::Variation => r.variation = v,
                Column::Snow => r.snow = v,
                Column::Glow => r.glow = v,
            }
        }
        let need =
            1 + columns.iter().rposition(|c| matches!(c, Column::Model | Column::X | Column::Y | Column::Z)).unwrap();
        ensure!(seen >= need, "a row needs at least {need} values, this one has {seen}");
        if let Some(w) = words.next() {
            bail!("'{w}' is one value too many, there are {} columns", columns.len());
        }
        Ok(r)
    }
    /// Meist dasselbe Modell wie in der Zeile davor, deshalb von hinten suchen
    fn number(&mut self, model: &str) -> Result<u16> {
        if let Some(i) = self.models.iter().rposition(|m| m == model) {
            return Ok(i as u16);
        }
        ensure!(self.models.len() < u16::MAX as usize, "too many different models in one [[place]]");
        self.models.push(model.into());
        Ok(self.models.len() as u16 - 1)
    }
    /// Diese Zeile als einzelnes Ding, so wie ein `[[entity]]` es beschriebe
    pub fn single(&self, r: &Row) -> EntityDesc {
        let (pos, rot, scale) = (r.pos, r.rot, Scale::Each(r.scale.to_array()));
        let model = self.models[r.model as usize].clone();
        EntityDesc { model, pos, rot, scale, snow: r.snow, glow: r.glow, ..self.base.clone() }
    }
    /// Zeile einer Datei zu einem Ding
    pub fn origin(&self) -> Option<&Arc<Origin>> {
        self.base.origin.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn place(columns: &str, rows: &str) -> Result<PlaceDesc> {
        let model = if columns.contains("model") { "" } else { "rock" };
        PlaceDesc::new(EntityDesc { model: model.into(), snow: 0.3, ..Default::default() }, Some(columns), rows, 10)
    }
    #[test]
    fn short_rows_keep_the_values_of_the_table() {
        let p = place(COLUMNS, "1 2 3\n\n# leer\n4 5 6 90 0 0 2 0.25 # groß\n").unwrap();
        assert_eq!(p.rows.len(), 2);
        assert_eq!((p.rows[0].pos, p.rows[0].scale, p.rows[0].snow), (Vec3::new(1.0, 2.0, 3.0), Vec3::ONE, 0.3));
        let r = p.rows[1];
        assert_eq!((r.rot, r.scale, r.variation, r.line), ([90.0, 0.0, 0.0], Vec3::splat(2.0), 0.25, 13));
        let one = p.single(&r);
        assert_eq!((&one.model[..], one.pos, one.scale.vec(), one.snow), ("rock", r.pos, r.scale, 0.3));
    }
    #[test]
    fn pictures_stand_in_a_plane() {
        let sprite = Some(skald_2d::SpriteDesc { image: "tuft".into(), ..Default::default() });
        let p = PlaceDesc::new(EntityDesc { sprite, ..Default::default() }, None, "1 2\n3 4 90 2", 1).unwrap();
        assert_eq!((p.rows[0].pos, p.rows[1].rot[2]), (Vec3::new(1.0, 2.0, 0.0), 90.0));
        let body = Some(skald_2d::BodyDesc::default());
        let p = PlaceDesc::new(EntityDesc { body, ..Default::default() }, Some("x y"), "-0.5 0", 1).unwrap();
        assert_eq!(p.rows[0].pos.x, -0.5);
    }
    #[test]
    fn a_column_can_name_the_model() {
        let p = place("model x y z", "a 0 0 0\nb 1 0 0\na 2 0 0").unwrap();
        assert_eq!(p.models, ["a", "b"]);
        assert_eq!(p.rows.iter().map(|r| r.model).collect::<Vec<_>>(), [0, 1, 0]);
    }
    #[test]
    fn mistakes_name_the_line() {
        let e = |c: &str, r: &str| place(c, r).unwrap_err().to_string();
        assert_eq!(e(COLUMNS, "1 2 3\n1 x 3"), "line 11: 'x' is not a number (column y)");
        assert_eq!(e(COLUMNS, "1 2"), "line 10: a row needs at least 3 values, this one has 2");
        assert_eq!(e("x y z", "1 2 3 4"), "line 10: '4' is one value too many, there are 3 columns");
        assert!(e("x y", "1 2").contains("x y z are required"));
    }
}
