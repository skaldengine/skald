use crate::{panel, shell::dock::Pane};
use Plan::{Column, Row, Tabs};
use egui_tiles::{Container, Linear, LinearDir, Tile, TileId, Tiles, Tree};

pub enum Plan {
    Tabs(&'static [&'static str]),
    Row(&'static [(f32, Plan)]),
    Column(&'static [(f32, Plan)]),
}
pub struct BuiltIn {
    pub id: &'static str,
    pub title: &'static str,
    pub plan: Plan,
}

const LEFT: Plan = Tabs(&["outline", "history"]);
const RIGHT: Plan = Tabs(&["inspector", "environment", "review"]);
const DOWN: Plan = Tabs(&["library", "console", "changes", "clips"]);

const LEAST: [(&str, f32); 2] = [("outline", 230.0), ("inspector", 330.0)];
const MIDDLE: f32 = 0.4;

pub const DEFAULT: &str = "default";
pub const SMALL: &str = "small";
pub const ALL: &[BuiltIn] = &[
    BuiltIn {
        id: DEFAULT,
        title: "Default",
        plan: Row(&[(0.17, LEFT), (0.62, Column(&[(0.72, Tabs(&["viewport", "game"])), (0.28, DOWN)])), (0.21, RIGHT)]),
    },
    BuiltIn {
        id: "side_by_side",
        title: "Scene and Game side by side",
        plan: Row(&[
            (0.15, LEFT),
            (0.66, Column(&[(0.68, Row(&[(0.5, Tabs(&["viewport"])), (0.5, Tabs(&["game"]))])), (0.32, DOWN)])),
            (0.19, RIGHT),
        ]),
    },
    BuiltIn {
        id: SMALL,
        title: "Small screen",
        plan: Row(&[
            (0.19, LEFT),
            (0.53, Tabs(&["viewport", "game", "clips"])),
            (0.28, Tabs(&["inspector", "library", "console", "changes", "environment", "review"])),
        ]),
    },
];

pub fn find(id: &str) -> Option<&'static BuiltIn> {
    ALL.iter().find(|b| b.id == id)
}
pub fn tree(plan: &Plan, name: &str) -> Tree<Pane> {
    let mut tiles = Tiles::default();
    let id = egui::Id::unique(name);
    match tile(plan, &mut tiles) {
        Some(root) => Tree::new(id, root, tiles),
        None => Tree::empty(id),
    }
}
pub fn widen(tree: &mut Tree<Pane>, wide: f32) {
    let Some(Tile::Container(Container::Linear(line))) = tree.root().and_then(|r| tree.tiles.get(r)) else { return };
    let all: f32 = line.children.iter().map(|c| line.shares[*c]).sum();
    let least = |id: TileId| LEAST.iter().filter(|l| holds(&tree.tiles, id, l.0)).map(|l| l.1).fold(0.0, f32::max);
    let new: Vec<(TileId, f32)> = line.children.iter().map(|c| (*c, least(*c) / wide * all)).collect();
    let short: Vec<(TileId, f32)> = new.into_iter().filter(|(c, w)| line.shares[*c] < *w).collect();
    let taken: f32 = short.iter().map(|(c, w)| w - line.shares[*c]).sum();
    let middle = line.children.iter().copied().max_by(|a, b| line.shares[*a].total_cmp(&line.shares[*b]));
    let Some((middle, rest)) = middle.map(|m| (m, line.shares[m] - taken)) else { return };
    if line.dir != LinearDir::Horizontal || rest < all * MIDDLE {
        return;
    }
    let root = tree.root().and_then(|r| tree.tiles.get_mut(r));
    if let Some(Tile::Container(Container::Linear(line))) = root {
        short.into_iter().chain([(middle, rest)]).for_each(|(id, share)| line.shares.set_share(id, share));
    }
}
fn holds(tiles: &Tiles<Pane>, id: TileId, name: &str) -> bool {
    match tiles.get(id) {
        Some(Tile::Pane(p)) => p.id == name,
        Some(Tile::Container(c)) => c.children().any(|c| holds(tiles, *c, name)),
        None => false,
    }
}
fn tile(plan: &Plan, tiles: &mut Tiles<Pane>) -> Option<TileId> {
    match plan {
        Tabs(ids) => {
            let known = ids.iter().filter(|id| panel::find(id).is_some());
            let all: Vec<TileId> = known.map(|id| tiles.insert_pane(Pane::new(id))).collect();
            (!all.is_empty()).then(|| tiles.insert_tab_tile(all))
        }
        Row(parts) => line(LinearDir::Horizontal, parts, tiles),
        Column(parts) => line(LinearDir::Vertical, parts, tiles),
    }
}
fn line(dir: LinearDir, parts: &[(f32, Plan)], tiles: &mut Tiles<Pane>) -> Option<TileId> {
    let all: Vec<(f32, TileId)> = parts.iter().filter_map(|(share, p)| Some((*share, tile(p, tiles)?))).collect();
    let mut line = Linear::new(dir, all.iter().map(|a| a.1).collect());
    all.iter().for_each(|(share, id)| line.shares.set_share(*id, *share));
    (!all.is_empty()).then(|| tiles.insert_container(Container::Linear(line)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::layout::ids;
    fn widths(id: &str, wide: f32) -> Vec<f32> {
        let mut t = tree(&find(id).unwrap().plan, "test");
        widen(&mut t, wide);
        let Some(Tile::Container(Container::Linear(line))) = t.tiles.get(t.root().unwrap()) else { panic!("no row") };
        line.shares.split(&line.children, wide)
    }
    #[test]
    fn the_inspector_never_begins_too_narrow_to_read_its_values() {
        for wide in [1280.0, 1366.0, 1500.0, 1920.0, 2560.0] {
            for b in ALL {
                let w = widths(b.id, wide);
                assert!(w[0] > 229.0 && w[2] > 329.0 && w[1] >= wide * MIDDLE, "{} at {wide}: {w:?}", b.title);
                assert!((w.iter().sum::<f32>() - wide).abs() < 1.0);
            }
        }
        assert!((widths(DEFAULT, 1920.0)[2] - 1920.0 * 0.21).abs() < 0.1);
        assert!((widths(DEFAULT, 600.0)[2] - 600.0 * 0.21).abs() < 0.1);
    }
    #[test]
    fn every_layout_has_what_one_always_needs() {
        for b in ALL {
            let have = ids(&tree(&b.plan, "test"));
            for id in ["outline", "viewport", "inspector", "library", "console", "review", "history"] {
                assert_eq!(have.iter().filter(|h| *h == id).count(), 1, "{id} in {}", b.title);
            }
        }
    }
}
