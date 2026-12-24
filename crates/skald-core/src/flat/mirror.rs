//! Ebenen, die eine andere spiegeln: im Teich, auf nassem Boden, auf Eis. Das Spiegelbild ist dasselbe Bild noch einmal,
//! auf den Kopf gestellt. Was davon zu sehen ist, entscheidet, was darüber liegt, etwa das Ufer mit einem Loch.
use glam::Vec2;
use skald_render::{S_MIRROR, SpriteGpu};
use skald_scene::flat2d::LayerDesc;

#[derive(Clone, Copy, Debug)]
pub(super) struct Mirror {
    pub from: usize,
    pub to: usize,
    /// Höhe des Spiegels, ohne: der Fußpunkt jedes Dings
    pub at: Option<f32>,
}
pub(super) fn mirrors(all: &[LayerDesc]) -> Vec<Mirror> {
    let one = |(to, l): (usize, &LayerDesc)| {
        // Beim Lesen der Szene geprüft, ein Skript kann seither Unsinn hineingeschrieben haben
        let from = all.iter().position(|o| o.name == l.mirror && o.mirror.is_empty())?;
        Some(Mirror { from, to, at: l.mirror_at })
    };
    all.iter().enumerate().filter(|(_, l)| l.visible && !l.mirror.is_empty()).filter_map(one).collect()
}
impl Mirror {
    /// `foot`: Fußpunkt in der Welt, `eyes`: Mitte beider Ebenen, `grid`: Punkte je Meter im Pixelstil
    pub fn turned(&self, s: SpriteGpu, foot: f32, eyes: [Vec2; 2], grid: Option<f32>) -> SpriteGpu {
        let twice = self.at.unwrap_or(foot) * 2.0;
        let twice = grid.map_or(twice, |k| (twice * k).round() / k);
        let mid = Vec2::from(s.pos) + eyes[0];
        let pos = Vec2::new(mid.x, twice - mid.y) - eyes[1];
        let (ax, ay) = ([s.ax[0], -s.ax[1]], [s.ay[0], -s.ay[1]]);
        SpriteGpu { pos: pos.into(), ax, ay, flags: s.flags | S_MIRROR, ..s }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::view::BLANK, *};
    #[test]
    fn a_picture_stands_on_its_head_below_its_foot() {
        let m = Mirror { from: 1, to: 0, at: None };
        let s = SpriteGpu { pos: [2.0, 1.0], ax: [0.5, 0.0], ay: [0.0, 1.0], ..BLANK };
        // Die Kamera steht bei 10, 5. Der Fuß liegt bei 5, die Mitte einen Meter darüber
        let eye = Vec2::new(10.0, 5.0);
        let t = m.turned(s, 5.0, [eye; 2], Some(16.0));
        assert_eq!((t.pos, t.ay, t.flags & S_MIRROR), ([2.0, -1.0], [0.0, -1.0], S_MIRROR));
        let t = Mirror { at: Some(4.0), ..m }.turned(s, 5.0, [eye; 2], None);
        assert_eq!(t.pos, [2.0, -3.0]);
    }
    #[test]
    fn only_layers_that_name_one_are_mirrors() {
        let l = |n: &str, of: &str| LayerDesc { name: n.into(), mirror: of.into(), ..Default::default() };
        let all = mirrors(&[l("lake", "main"), l("floor", ""), l("main", "")]);
        assert_eq!(all.iter().map(|m| (m.from, m.to)).collect::<Vec<_>>(), [(2, 0)]);
    }
}
