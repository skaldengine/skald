use super::{Pane, focus};
use egui_tiles::{Container, Linear, LinearDir, Tile, TileId, Tiles, Tree};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Middle,
    Bottom,
    Right,
}
impl Side {
    pub const ALL: [Self; 4] = [Self::Left, Self::Middle, Self::Bottom, Self::Right];

    pub fn title(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Middle => "Middle",
            Self::Bottom => "Bottom",
            Self::Right => "Right",
        }
    }
    fn share(self) -> f32 {
        if self == Self::Bottom { 0.28 } else { 0.18 }
    }
}

pub fn find(t: &Tree<Pane>, id: &str) -> Option<TileId> {
    t.tiles.iter().find_map(|(i, x)| matches!(x, Tile::Pane(p) if p.id == id).then_some(*i))
}
fn children(tiles: &Tiles<Pane>, tile: TileId) -> Vec<TileId> {
    tiles.get_container(tile).map(Container::children_vec).unwrap_or_default()
}
fn holds(tiles: &Tiles<Pane>, tile: TileId, inner: TileId) -> bool {
    tile == inner || children(tiles, tile).into_iter().any(|c| holds(tiles, c, inner))
}
fn is_tabs(tiles: &Tiles<Pane>, tile: TileId) -> bool {
    matches!(tiles.get_container(tile), Some(Container::Tabs(_)))
}
fn groups(tiles: &Tiles<Pane>, tile: TileId) -> Vec<TileId> {
    if is_tabs(tiles, tile) {
        return vec![tile];
    }
    children(tiles, tile).into_iter().flat_map(|c| groups(tiles, c)).collect()
}
fn middle(t: &Tree<Pane>, moved: TileId) -> Option<TileId> {
    let group = |id: &str| find(t, id).filter(|p| *p != moved).and_then(|p| t.tiles.parent_of(p));
    let other = || {
        let all = groups(&t.tiles, t.root()?);
        let keeps = |g: &TileId| children(&t.tiles, *g).iter().any(|c| *c != moved);
        all.into_iter().filter(keeps).max_by_key(|g| children(&t.tiles, *g).len())
    };
    group("viewport").or_else(|| group("game")).filter(|g| is_tabs(&t.tiles, *g)).or_else(other)
}
fn beside(t: &Tree<Pane>, middle: TileId, side: Side) -> Option<TileId> {
    let mut at = t.root()?;
    while at != middle {
        let all = children(&t.tiles, at);
        let own = all.iter().position(|c| holds(&t.tiles, *c, middle))?;
        if let Some(Container::Linear(line)) = t.tiles.get_container(at) {
            let hit = match (side, line.dir) {
                (Side::Left, LinearDir::Horizontal) if own > 0 => all.first(),
                (Side::Right, LinearDir::Horizontal) if own + 1 < all.len() => all.last(),
                (Side::Bottom, LinearDir::Vertical) if own + 1 < all.len() => all.last(),
                _ => None,
            };
            if let Some(group) = hit.and_then(|hit| groups(&t.tiles, *hit).into_iter().next()) {
                return Some(group);
            }
        }
        at = all[own];
    }
    None
}
fn swap(t: &mut Tree<Pane>, old: TileId, new: TileId, up: Option<TileId>) {
    match up.and_then(|up| t.tiles.get_mut(up)) {
        Some(Tile::Container(c)) => {
            let _ = c.replace_child(old, new);
        }
        _ => t.root = Some(new),
    }
}
fn add(t: &mut Tree<Pane>, pane: TileId, middle: TileId, side: Side) {
    let Some(root) = t.root() else { return };
    take_out(t, pane);
    let group = t.tiles.insert_tab_tile(vec![pane]);
    let down = side == Side::Bottom;
    let dir = if down { LinearDir::Vertical } else { LinearDir::Horizontal };
    let old = if down { middle } else { root };
    let up = t.tiles.parent_of(old);
    let line = if down { up } else { Some(root) };
    if let Some(Tile::Container(Container::Linear(line))) = line.and_then(|l| t.tiles.get_mut(l))
        && line.dir == dir
    {
        let all: f32 = line.children.iter().map(|c| line.shares[*c]).sum();
        line.children.insert(if side == Side::Left { 0 } else { line.children.len() }, group);
        line.shares.set_share(group, all * side.share());
        return;
    }
    let both = if side == Side::Left { vec![group, old] } else { vec![old, group] };
    let mut line = Linear::new(dir, both);
    line.shares.set_share(group, side.share());
    line.shares.set_share(old, 1.0 - side.share());
    let line = t.tiles.insert_container(line);
    swap(t, old, line, up);
}
fn take_out(t: &mut Tree<Pane>, tile: TileId) {
    for x in t.tiles.tiles_mut() {
        if let Tile::Container(c) = x
            && c.remove_child(tile).is_some()
            && let Container::Tabs(tabs) = c
            && tabs.active == Some(tile)
        {
            tabs.active = None;
        }
    }
}
pub fn to_side(t: &mut Tree<Pane>, id: &str, side: Side) {
    let Some(pane) = find(t, id) else { return };
    let Some(middle) = middle(t, pane) else { return };
    let to = if side == Side::Middle { Some(middle) } else { beside(t, middle, side) };
    match to {
        Some(to) if t.tiles.parent_of(pane) == Some(to) => {}
        Some(to) => t.move_tile_to_container(pane, to, usize::MAX, false),
        None => add(t, pane, middle, side),
    }
    focus(t, id);
}
pub fn together(t: &Tree<Pane>, one: &str, other: &str) -> bool {
    let up = |id: &str| find(t, id).and_then(|p| t.tiles.parent_of(p));
    one == other || up(one).is_some() && up(one) == up(other)
}
pub fn in_front(t: &Tree<Pane>, id: &str) -> Option<String> {
    let Container::Tabs(tabs) = t.tiles.get_container(t.tiles.parent_of(find(t, id)?)?)? else { return None };
    tabs.active.and_then(|a| t.tiles.get_pane(&a)).map(|p| p.id.clone())
}
pub fn next_to(t: &mut Tree<Pane>, pane: Pane, other: &str) {
    let id = pane.id.clone();
    let Some(to) = find(t, other).and_then(|o| t.tiles.parent_of(o)) else { return super::open(t, pane) };
    let pane = t.tiles.insert_pane(pane);
    t.move_tile_to_container(pane, to, usize::MAX, false);
    focus(t, &id);
}

pub fn flatten(t: &mut Tree<Pane>, moved: Option<TileId>) -> bool {
    let mut changed = false;
    for _ in 0..64 {
        let nested = |(i, x): (&TileId, &Tile<Pane>)| match x {
            Tile::Container(Container::Tabs(tabs)) => {
                let inner = tabs.children.iter().find(|c| t.tiles.get_container(**c).is_some());
                inner.map(|inner| (*i, *inner))
            }
            _ => None,
        };
        let Some((group, inner)) = t.tiles.iter().find_map(nested) else { break };
        if is_tabs(&t.tiles, inner) {
            splice(t, group, inner)
        } else {
            lift(t, group, inner, moved)
        }
        changed = true;
    }
    changed
}
fn splice(t: &mut Tree<Pane>, group: TileId, inner: TileId) {
    let Some(Tile::Container(Container::Tabs(old))) = t.tiles.remove(inner) else { return };
    let Some(Tile::Container(Container::Tabs(tabs))) = t.tiles.get_mut(group) else { return };
    let Some(at) = tabs.children.iter().position(|c| *c == inner) else { return };
    tabs.children.splice(at..=at, old.children);
    if tabs.active == Some(inner) {
        tabs.active = old.active;
    }
}
fn lift(t: &mut Tree<Pane>, group: TileId, inner: TileId, moved: Option<TileId>) {
    let up = t.tiles.parent_of(group);
    let host = host(t, inner, moved);
    let Some(Tile::Container(Container::Tabs(mut old))) = t.tiles.remove(group) else { return };
    swap(t, group, inner, up);
    let at = old.children.iter().position(|c| *c == inner).unwrap_or(0);
    let after = old.children.split_off(at + 1);
    old.children.pop();
    let Some(Tile::Container(Container::Tabs(tabs))) = host.and_then(|h| t.tiles.get_mut(h)) else {
        for lost in old.children.into_iter().chain(after) {
            if let Some(Tile::Container(c)) = t.tiles.get_mut(inner) {
                c.add_child(lost);
            }
        }
        return;
    };
    tabs.children.splice(0..0, old.children);
    tabs.children.extend(after);
    if let Some(front) = old.active.filter(|a| *a != inner) {
        tabs.active = Some(front);
    }
}
fn host(t: &mut Tree<Pane>, inner: TileId, moved: Option<TileId>) -> Option<TileId> {
    let is_scene =
        |tile: &TileId| ["viewport", "game"].iter().any(|id| find(t, id).is_some_and(|p| holds(&t.tiles, *tile, p)));
    let all = children(&t.tiles, inner);
    let old = |c: &&TileId| moved.is_none_or(|m| !holds(&t.tiles, **c, m));
    let stays = moved.and_then(|_| all.iter().find(old)).or_else(|| all.iter().find(|c| is_scene(c)));
    let mut at = stays.or(all.first()).copied()?;
    while !is_tabs(&t.tiles, at) {
        let Some(next) = children(&t.tiles, at).first().copied() else {
            let up = t.tiles.parent_of(at);
            let tabs = t.tiles.insert_tab_tile(vec![at]);
            swap(t, at, tabs, up);
            return Some(tabs);
        };
        at = next;
    }
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::layout::{ids, usual};

    fn group(t: &Tree<Pane>, id: &str) -> Vec<String> {
        let up = t.tiles.parent_of(find(t, id).unwrap()).unwrap();
        children(&t.tiles, up).iter().filter_map(|c| t.tiles.get_pane(c)).map(|p| p.id.clone()).collect()
    }
    fn sorted(t: &Tree<Pane>) -> Vec<String> {
        let mut all = ids(t);
        all.sort();
        all
    }
    #[test]
    fn a_panel_goes_to_every_side_and_nothing_is_lost() {
        for (side, other) in
            [(Side::Left, "outline"), (Side::Middle, "viewport"), (Side::Bottom, "library"), (Side::Right, "inspector")]
        {
            let mut t = usual();
            next_to(&mut t, Pane::new("bots"), "outline");
            let all = sorted(&t);
            to_side(&mut t, "bots", side);
            assert!(group(&t, other).contains(&"bots".to_string()), "{side:?}: {:?}", group(&t, other));
            to_side(&mut t, "bots", side);
            assert_eq!(sorted(&t), all);
            assert!(!flatten(&mut t, None));
        }
    }
    #[test]
    fn a_side_that_is_empty_is_made() {
        for side in [Side::Left, Side::Bottom, Side::Right] {
            let mut tiles = Tiles::default();
            let both = ["viewport", "console"].map(|id| tiles.insert_pane(Pane::new(id))).to_vec();
            let root = tiles.insert_tab_tile(both);
            let mut t = Tree::new(egui::Id::unique("bare"), root, tiles);
            to_side(&mut t, "console", side);
            assert_eq!((group(&t, "console").len(), group(&t, "viewport").len()), (1, 1), "{side:?}");
            let own = t.tiles.parent_of(find(&t, "console").unwrap());
            assert_eq!(beside(&t, t.tiles.parent_of(find(&t, "viewport").unwrap()).unwrap(), side), own);
            to_side(&mut t, "console", Side::Middle);
            assert_eq!(group(&t, "viewport"), ["viewport", "console"]);
        }
    }
    #[test]
    fn a_panel_dropped_beside_another_splits_the_whole_group() {
        for sides in [LinearDir::Horizontal, LinearDir::Vertical] {
            let mut tiles = Tiles::default();
            let [scene, game, console] = ["viewport", "game", "console"].map(|id| tiles.insert_pane(Pane::new(id)));
            let inner = tiles.insert_container(Linear::new(sides, vec![scene, console]));
            let root = tiles.insert_tab_tile(vec![inner, game]);
            let mut t = Tree::new(egui::Id::unique("nested"), root, tiles);
            assert!(flatten(&mut t, Some(console)) && !flatten(&mut t, None));
            assert_eq!(t.root(), Some(inner));
            assert_eq!(group(&t, "game"), ["viewport", "game"]);
            assert_eq!(sorted(&t), ["console", "game", "viewport"]);
        }
    }
    #[test]
    fn a_stored_layout_with_tabs_in_tabs_is_repaired() {
        let mut tiles = Tiles::default();
        let [scene, game, console, files] =
            ["viewport", "game", "console", "library"].map(|id| tiles.insert_pane(Pane::new(id)));
        let (left, right) = (tiles.insert_tab_tile(vec![console]), tiles.insert_tab_tile(vec![scene]));
        let inner = tiles.insert_horizontal_tile(vec![left, right]);
        let middle = tiles.insert_tab_tile(vec![inner, game]);
        let down = tiles.insert_tab_tile(vec![files]);
        let root = tiles.insert_vertical_tile(vec![middle, down]);
        let mut t = Tree::new(egui::Id::unique("old"), root, tiles);
        assert!(flatten(&mut t, None));
        assert_eq!(group(&t, "viewport"), ["viewport", "game"]);
        assert_eq!((group(&t, "console").len(), sorted(&t).len()), (1, 4));
        assert_eq!(children(&t.tiles, root), [inner, down]);
    }
}
