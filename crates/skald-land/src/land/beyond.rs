//! Das Land jenseits seines Rands: dieselben Schichten auf einem groben Raster, mit demselben Regen. Ohne ihn stünden
//! am Horizont Nadeln statt Berge.
use crate::{
    desc::{LandDesc, LayerDesc, LayerKind},
    field::Field,
    mask::Setting,
    shape::{Form, GULLY, Streams, slump},
};
use glam::Vec2;

/// So viele Punkte je Seite. Bei 28 km sind das 30 m, näher als ein paar Hundert Meter kommt man ihnen nicht
const POINTS: f32 = 1024.0;

/// `None`: Es regnet nicht, dann genügen die Schichten selbst
pub(super) fn beyond(d: &LandDesc, on: &[(usize, &LayerDesc)], early: &[Form], set: &Setting) -> Option<Field> {
    let rains = |l: &(usize, &LayerDesc)| matches!(l.1.kind, LayerKind::Erosion | LayerKind::Slump);
    if d.horizon < 100.0 || !on.iter().any(rains) {
        return None;
    }
    // Etwas mehr, als man sieht: Am Rand eines Rasters fließt alles hinaus
    let size = d.size + d.horizon * 2.2;
    let mut f = Field::around(size, (size / POINTS).max(d.grid()));
    f.v.fill(d.base);
    let s = Setting { field: None, far: None, maps: None, ..*set };
    let mut forms = early.iter();
    for (_, l) in on {
        match l.kind {
            LayerKind::Erosion => {
                let (amount, rock) = (l.amount.unwrap_or(1.0), l.rock.unwrap_or(0.4));
                let (size, sea) = (l.size.unwrap_or(GULLY), d.sea.unwrap_or(f32::MIN));
                f = Streams { amount, rock, size, sea, mask: None }.run(&f);
            }
            LayerKind::Slump => {
                slump(&mut f, l.angle.unwrap_or(38.0), l.amount.unwrap_or(1.0), 20, None);
            }
            k if k.whole() => {}
            _ => {
                let form = forms.next()?;
                if form.shapes() {
                    let step = f.step;
                    f.fill(|p, h| form.apply(p, h, step, &s));
                }
            }
        }
    }
    Some(f)
}
/// Kleine Unebenheiten hören am Ufer auf, sonst stünde neben dem See Boden tiefer als sein Wasser
pub(super) fn banks(shore: Option<&Field>, p: Vec2) -> f32 {
    let Some(s) = shore.filter(|s| s.covers(p)) else { return 1.0 };
    crate::noise::smooth(1.0, 26.0, s.linear(p).abs()).max(0.06)
}
