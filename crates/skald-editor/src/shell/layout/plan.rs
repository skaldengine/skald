use crate::{panel, shell::dock::Pane};
use Plan::{Column, Row, Tabs};
use egui_tiles::{Container, Linear, LinearDir, TileId, Tiles, Tree};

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
const DOWN: Plan = Tabs(&["library", "data", "console", "changes", "clips"]);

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
            (0.53, Tabs(&["viewport", "game"])),
            (0.28, Tabs(&["inspector", "library", "data", "console", "changes", "clips", "environment", "review"])),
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
    #[test]
    fn every_layout_has_what_one_always_needs() {
        for b in ALL {
            let have = ids(&tree(&b.plan, "test"));
            for id in ["outline", "viewport", "inspector", "library", "data", "console", "review", "history"] {
                assert_eq!(have.iter().filter(|h| *h == id).count(), 1, "{id} in {}", b.title);
            }
        }
    }
}
