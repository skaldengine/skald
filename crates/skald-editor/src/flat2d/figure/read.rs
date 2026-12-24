//! Ein Bogen oder eine Figur, wie sie im Text steht: welche Tabellen es gibt und wo sie sind.
use crate::{data::quoted, theme::icons};
use anyhow::{Context, Result};
use skald_core::scene::flat2d::SheetDesc;
use skald_edit::{Project, ThingId};

/// Was in der Datei einen Namen hat
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sort {
    #[default]
    Clip,
    Motion,
    Bone,
    Part,
    Reach,
}
impl Sort {
    pub const ALL: [Self; 5] = [Self::Clip, Self::Motion, Self::Bone, Self::Part, Self::Reach];
    /// `clip` in `[clip.run]`
    pub fn key(self) -> &'static str {
        match self {
            Self::Clip => "clip",
            Self::Motion => "motion",
            Self::Bone => "bone",
            Self::Part => "part",
            Self::Reach => "reach",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Clip => icons::FILM_STRIP,
            Self::Motion => icons::PERSON_SIMPLE_RUN,
            Self::Bone => icons::BONE,
            Self::Part => icons::IMAGE,
            Self::Reach => icons::CROSSHAIR,
        }
    }
    /// Läuft in der Zeit, statt nur da zu sein
    pub fn moves(self) -> bool {
        matches!(self, Self::Clip | Self::Motion)
    }
}
pub struct Piece {
    pub sort: Sort,
    pub name: String,
    /// Stück im Text und der Weg darin: `run` in `[clip.run]`
    pub id: ThingId,
    pub at: String,
}
impl Piece {
    pub fn path(&self, key: &str) -> String {
        format!("{}.{key}", self.at)
    }
}
pub struct Doc {
    /// Schlüssel über den Tabellen
    pub root: ThingId,
    pub desc: SheetDesc,
    pub pieces: Vec<Piece>,
}
impl Doc {
    pub fn find(&self, sort: Sort, name: &str) -> Option<&Piece> {
        self.pieces.iter().find(|p| p.sort == sort && p.name == name)
    }
    /// Was die Bewegung mit diesem Namen beschreibt, gemalt oder aus Knochen
    pub fn moving(&self, name: &str) -> Option<&Piece> {
        self.pieces.iter().find(|p| p.sort.moves() && p.name == name)
    }
}

/// `name`: `cave/hero` für `sprites/cave/hero.toml`
pub fn read(p: &Project, name: &str) -> Result<Doc> {
    let file = format!("sprites/{name}.toml");
    let desc: SheetDesc = toml::from_str(&p.text(&file).context("the file is gone")?)?;
    let all = p.list(&file);
    let mut pieces = vec![];
    for sort in Sort::ALL {
        let names: Vec<&String> = match sort {
            Sort::Clip => desc.clip.keys().collect(),
            Sort::Motion => desc.motion.keys().collect(),
            Sort::Bone => desc.bone.keys().collect(),
            Sort::Part => desc.part.keys().collect(),
            Sort::Reach => desc.reach.keys().collect(),
        };
        for name in names {
            let at = quoted(name);
            let of = all.iter().find(|i| i.key == sort.key() && p.get(i.id, &at).is_some());
            pieces.extend(of.map(|i| Piece { sort, name: name.clone(), id: i.id, at }));
        }
    }
    Ok(Doc { root: p.root(&file).context("the file is gone")?, desc, pieces })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    pub fn open(name: &str) -> (Project, Doc) {
        let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/labor");
        let mut p = Project::new(game);
        p.open(&format!("sprites/{name}.toml")).unwrap();
        let d = read(&p, name).unwrap();
        (p, d)
    }
    #[test]
    fn every_table_has_its_place_in_the_text() {
        let (p, hero) = open("cave/hero");
        let run = hero.find(Sort::Clip, "run").unwrap();
        assert_eq!(p.get(run.id, &run.path("speed")).and_then(|v| v.as_f64()), Some(17.0));
        assert_eq!(hero.pieces.len(), hero.desc.clip.len());
        let (_, knight) = open("knochen/knight");
        assert!(knight.moving("walk").is_some_and(|m| m.sort == Sort::Motion));
        assert!(knight.find(Sort::Part, "shield").is_some() && knight.moving("shield").is_none());
    }
}
