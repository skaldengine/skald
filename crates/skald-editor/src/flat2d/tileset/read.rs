//! Ein Satz Kacheln, wie er im Text steht: seine Kacheln, sein Bild und welche Stelle darin wozu gehört.
use crate::data::quoted;
use anyhow::{Context, Result, ensure};
use egui::{Pos2, Rect, Vec2, pos2, vec2};
use skald_core::{
    files,
    scene::flat2d::{
        ENDINGS,
        tiles::{Auto, Grid, SetDesc, TileDesc},
    },
};
use skald_edit::{Project, ThingId};
use std::path::PathBuf;

pub struct One {
    pub name: String,
    /// Stück im Text und der Weg darin: `rock` in `[tile.rock]`
    pub id: ThingId,
    pub at: String,
    pub d: TileDesc,
}
impl One {
    pub fn path(&self, key: &str) -> String {
        format!("{}.{key}", self.at)
    }
}
pub struct Set {
    /// Schlüssel über den Kacheln
    pub root: ThingId,
    pub desc: SetDesc,
    /// In Punkten
    pub grid: Grid,
    pub tiles: Vec<One>,
    pub picture: Option<PathBuf>,
}
/// Wozu ein Stück des Bildes gehört
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    /// Bei `auto` der ganze Block
    Own,
    Other,
    Moving,
    Fill,
    Rule,
    Deco,
}
impl Role {
    pub fn title(self) -> &'static str {
        match self {
            Role::Own => "",
            Role::Other => "or",
            Role::Moving => "moves",
            Role::Fill => "fill",
            Role::Rule => "rule",
            Role::Deco => "deco",
        }
    }
}
/// Spalte, Reihe, Breite, Höhe in Kacheln
pub type Block = [u32; 4];

/// `name`: `cave` für `tiles/cave.toml`
pub fn read(p: &Project, name: &str) -> Result<Set> {
    let file = format!("tiles/{name}.toml");
    let desc: SetDesc = toml::from_str(&p.text(&file).context("the file is gone")?)?;
    ensure!(desc.size[0] >= 2 && desc.size[1] >= 2, "size is missing, the edge of a tile in points");
    let grid = desc.grid()?;
    let all = p.list(&file);
    let tile = |(name, d): (&String, &TileDesc)| {
        let at = quoted(name);
        let i = all.iter().find(|i| i.key == "tile" && p.get(i.id, &at).is_some())?;
        Some(One { name: name.clone(), id: i.id, at, d: d.clone() })
    };
    let tiles = desc.tile.iter().filter_map(tile).collect();
    let (dir, own) = name.rsplit_once('/').map_or((String::new(), name), |(d, n)| (format!("{d}/"), n));
    let image = if desc.image.is_empty() { own } else { &desc.image };
    let mut names = ENDINGS.iter().filter_map(|e| files::within(p.game(), &format!("tiles/{dir}{image}.{e}")).ok());
    let picture = names.find(|f| files::exists(f));
    Ok(Set { root: p.root(&file).context("the file is gone")?, desc, grid, tiles, picture })
}
/// Alles, was eine Kachel vom Bild benutzt, zuletzt das Wichtigste
pub fn blocks(d: &TileDesc, hex: bool) -> Vec<(Role, Block)> {
    let one = |[x, y]: [u32; 2]| [x, y, 1, 1];
    let mut out: Vec<(Role, Block)> = vec![];
    out.extend(d.deco.iter().flat_map(|o| &o.at).map(|a| (Role::Deco, one(*a))));
    out.extend(d.rule.iter().flat_map(|r| &r.at).map(|a| (Role::Rule, one(*a))));
    out.extend(d.or.iter().map(|a| (Role::Other, one(*a))));
    out.extend(d.fill.map(|f| (Role::Fill, [f.at[0], f.at[1], f.size[0], f.size[1]])));
    let [w, h] = match d.auto {
        Auto::None => [1, 1],
        Auto::Edges if hex => [8, 8],
        Auto::Edges => [4, 4],
        Auto::Blob => [2, 3],
    };
    // Ein Schreibfehler bei `frames` soll hier nicht Tausende Rahmen zeichnen
    let film = (1..d.frames.min(64)).map(|f| [0, 1].map(|i| d.at[i].saturating_add(d.step[i].saturating_mul(f))));
    out.extend(film.map(|[x, y]| (Role::Moving, [x, y, w, h])));
    out.push((Role::Own, [d.at[0], d.at[1], w, h]));
    out
}
pub fn has([x, y, w, h]: Block, at: [u32; 2]) -> bool {
    at[0] >= x && at[1] >= y && at[0] - x < w && at[1] - y < h
}
impl Set {
    pub fn find(&self, name: &str) -> Option<&One> {
        self.tiles.iter().find(|t| t.name == name)
    }
    pub fn hex(&self) -> bool {
        self.grid.kind.is_hex()
    }
    /// Größe eines Bildes und Abstand zum nächsten, in Punkten
    fn net(&self) -> (Vec2, Vec2, f32) {
        let ([w, h], gap) = (self.desc.size.map(|s| s as f32), self.desc.spacing as f32);
        (vec2(w, h), vec2(w + gap, h + gap), self.desc.margin as f32)
    }
    /// Ein Stück in Punkten des Bildes
    pub fn rect(&self, [x, y, w, h]: Block) -> Rect {
        let (size, step, margin) = self.net();
        let min = pos2(margin + x as f32 * step.x, margin + y as f32 * step.y);
        let more = vec2(w.saturating_sub(1) as f32 * step.x, h.saturating_sub(1) as f32 * step.y);
        Rect::from_min_size(min, size + more)
    }
    /// Spalten und Reihen in einem Bild dieser Größe
    pub fn count(&self, picture: Vec2) -> [u32; 2] {
        let (_, step, margin) = self.net();
        let gap = self.desc.spacing as f32;
        let n = |all: f32, s: f32| ((all + gap - margin) / s).floor().max(0.0) as u32;
        [n(picture.x, step.x), n(picture.y, step.y)]
    }
    /// Spalte und Reihe an dieser Stelle des Bildes
    pub fn place(&self, p: Pos2, picture: Vec2) -> Option<[u32; 2]> {
        let (size, step, margin) = self.net();
        let q = p.to_vec2() - Vec2::splat(margin);
        if q.x < 0.0 || q.y < 0.0 {
            return None;
        }
        let at = [(q.x / step.x) as u32, (q.y / step.y) as u32];
        let inside = q.x - at[0] as f32 * step.x < size.x && q.y - at[1] as f32 * step.y < size.y;
        let [columns, rows] = self.count(picture);
        (inside && at[0] < columns && at[1] < rows).then_some(at)
    }
    /// Kacheln an dieser Stelle, was sie selbst zeigen vor dem, was sie nur nebenbei benutzen
    pub fn users(&self, at: [u32; 2]) -> Vec<(&One, Role)> {
        let role = |t: &One| blocks(&t.d, self.hex()).into_iter().rev().find(|b| has(b.1, at)).map(|b| b.0);
        let mut v: Vec<_> = self.tiles.iter().filter_map(|t| Some((t, role(t)?))).collect();
        v.sort_by_key(|u| u.1 != Role::Own);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cave() -> Set {
        let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/lab");
        let mut p = Project::new(game);
        p.open("tiles/cave.toml").unwrap();
        read(&p, "cave").unwrap()
    }
    #[test]
    fn a_place_in_the_picture_knows_its_tiles() {
        let s = cave();
        assert!(s.picture.as_ref().is_some_and(|p| p.ends_with("tiles/cave.png")));
        let at = |x, y| s.users([x, y]).first().map(|u| (u.0.name.as_str(), u.1));
        assert_eq!(at(1, 2), Some(("rock", Role::Own)));
        assert_eq!(at(5, 3), Some(("rock", Role::Fill)));
        assert_eq!(at(2, 4), Some(("plank", Role::Rule)));
        assert_eq!(at(1, 3), Some(("down", Role::Own)));
    }
    #[test]
    fn margins_belong_to_no_tile() {
        let mut s = cave();
        (s.desc.margin, s.desc.spacing) = (2, 1);
        // 2 + 3 × 16 + 2 × 1
        let size = vec2(52.0, 36.0);
        assert_eq!(s.count(size), [3, 2]);
        assert_eq!(s.place(pos2(1.0, 5.0), size), None);
        assert_eq!(s.place(pos2(18.5, 5.0), size), None);
        assert_eq!(s.place(pos2(19.5, 19.5), size), Some([1, 1]));
        assert_eq!(s.rect([1, 0, 2, 1]), Rect::from_min_size(pos2(19.0, 2.0), vec2(33.0, 16.0)));
    }
}
