//! Rückspiegel: eine Kamera mehr, deren Bild seitenverkehrt über den anderen liegt. Ohne ihn kostet das hier nichts, mit
//! ihm so viel wie ein weiterer kleiner Teil eines geteilten Bildschirms.
use super::{MOST, Panes, World};

impl Panes {
    /// Bilder ohne den Spiegel
    pub fn shown(&self) -> usize {
        self.count() - usize::from(self.mirror.is_some())
    }
    pub fn is_mirror(&self, k: usize) -> bool {
        self.mirror.is_some() && k + 1 == self.count()
    }
    /// Lage aller Bilder, wie `render_split` sie will: Der Spiegel hat eine negative Breite
    pub fn rects(&self) -> Vec<[f32; 4]> {
        let mut all = self.layout.rects(self.shown());
        all.extend(self.mirror.map(|[x, y, w, h]| [x, y, -w, h]));
        all
    }
}
impl World {
    /// Spiegel aufhängen, verschieben oder abnehmen. Zurück kommt die Nummer seines Bildes, None: kein Platz mehr
    pub fn hang_mirror(&mut self, at: Option<[f32; 4]>) -> Option<usize> {
        match (at, self.panes.mirror) {
            (None, Some(_)) => {
                self.panes.more.pop();
                self.match_eyes();
            }
            (Some(_), None) => {
                if self.panes.count() >= MOST {
                    return None;
                }
                self.panes.more.push((self.cam, true));
                self.match_eyes();
            }
            _ => {}
        }
        self.panes.mirror = at;
        at.map(|_| self.panes.count() - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc, world::Layout};

    fn world() -> World {
        World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap()
    }
    #[test]
    fn a_mirror_leaves_the_other_pictures_alone() {
        let mut w = world();
        let at = [0.3, 0.02, 0.4, 0.13];
        assert_eq!(w.hang_mirror(Some(at)), Some(1));
        assert_eq!((w.panes.shown(), w.panes.count(), w.pane(0)[2]), (1, 2, w.ui.width));
        assert_eq!(w.panes.rects(), [[0.0, 0.0, 1.0, 1.0], [0.3, 0.02, -0.4, 0.13]]);
        assert_eq!((w.pane_fov(0, 50.0), w.pane_fov(1, 14.0)), (50.0, 14.0));
        assert_eq!(w.other_ears().count(), 0);
        w.cam_of(1).unwrap().fov = 14.0;
        w.split(2, Layout::Auto, 0.0);
        assert_eq!((w.panes.shown(), w.panes.count(), w.cam_of(2).unwrap().fov), (2, 3, 14.0));
        assert_eq!(w.other_ears().count(), 1);
        w.split(1, Layout::Auto, 0.0);
        assert_eq!(w.hang_mirror(None), None);
        assert_eq!((w.panes.shown(), w.panes.count()), (1, 1));
    }
    #[test]
    fn four_pictures_leave_no_room() {
        let mut w = world();
        w.split(4, Layout::Auto, 0.0);
        assert_eq!(w.hang_mirror(Some([0.3, 0.0, 0.4, 0.1])), None);
        assert!(w.panes.mirror.is_none() && w.panes.count() == 4);
        w.split(3, Layout::Auto, 0.0);
        assert_eq!(w.hang_mirror(Some([0.3, 0.0, 0.4, 0.1])), Some(3));
        w.split(4, Layout::Auto, 0.0);
        assert!(w.panes.mirror.is_none() && w.panes.count() == 4);
    }
}
