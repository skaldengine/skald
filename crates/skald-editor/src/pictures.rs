//! Bilder von der Platte für beliebige Bereiche: Szenen auf der Startseite, Prüfbilder, Schritte im Verlauf.
//! Gelesen wird auf einem Thread, im Speicher bleiben nur die zuletzt gezeigten.
use egui::{Color32, ColorImage, Context, CornerRadius, Id, Rect, TextureHandle, TextureOptions, Ui, Vec2, pos2};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{Receiver, Sender, channel},
    },
    time::SystemTime,
};

/// So viele Bilder bleiben liegen
const KEEP: usize = 96;

type Key = (PathBuf, u32);
type Answer = (Key, Option<Arc<ColorImage>>);
enum State {
    Asked,
    Ready(Arc<ColorImage>, u64),
    Failed,
}
#[derive(Default)]
pub struct Pictures {
    have: HashMap<Key, (State, u64)>,
    line: Option<(Sender<Key>, Receiver<Answer>)>,
    clock: u64,
}
impl Pictures {
    /// Bild, verkleinert auf höchstens `edge` Pixel. `None`: kommt noch, oder es gibt keines
    pub fn get(&mut self, ctx: &Context, p: &Path, edge: u32) -> Option<TextureHandle> {
        self.pump();
        self.clock += 1;
        let key = (p.to_path_buf(), edge);
        if let Some((s, used)) = self.have.get_mut(&key) {
            *used = self.clock;
            return match s {
                State::Ready(img, n) => {
                    let id = Id::unique(("picture", *n));
                    let old = ctx.data(|d| d.get_temp::<TextureHandle>(id));
                    Some(old.unwrap_or_else(|| {
                        let t = ctx.load_texture("picture", img.clone(), TextureOptions::LINEAR);
                        ctx.data_mut(|d| d.insert_temp(id, t.clone()));
                        t
                    }))
                }
                State::Asked => {
                    ctx.request_repaint();
                    None
                }
                State::Failed => None,
            };
        }
        self.trim(ctx);
        self.have.insert(key.clone(), (State::Asked, self.clock));
        self.send(key);
        ctx.request_repaint();
        None
    }
    /// Geändertes neu lesen
    pub fn forget(&mut self, p: &Path) {
        self.have.retain(|k, _| k.0 != p);
    }
    /// Wird noch etwas gelesen?
    pub fn busy(&self) -> bool {
        self.have.values().any(|s| matches!(s.0, State::Asked))
    }
    fn trim(&mut self, ctx: &Context) {
        while self.have.len() >= KEEP {
            let Some(old) = self.have.iter().min_by_key(|e| e.1.1).map(|e| e.0.clone()) else { return };
            if let Some((State::Ready(_, n), _)) = self.have.remove(&old) {
                ctx.data_mut(|d| d.remove::<TextureHandle>(Id::unique(("picture", n))));
            }
        }
    }
    fn send(&mut self, k: Key) {
        let (to, _) = self.line.get_or_insert_with(|| {
            let ((to, jobs), (out, from)) = (channel::<Key>(), channel());
            let work = move || jobs.iter().try_for_each(|k| out.send((k.clone(), read(&k))));
            if let Err(e) = std::thread::Builder::new().name("pictures".into()).spawn(work) {
                log::warn!("No pictures: {e}");
            }
            (to, from)
        });
        let _ = to.send(k);
    }
    fn pump(&mut self) {
        let news: Vec<Answer> = self.line.iter().flat_map(|l| l.1.try_iter()).collect();
        for (k, img) in news {
            self.clock += 1;
            let s = img.map_or(State::Failed, |i| State::Ready(i, self.clock));
            self.have.insert(k, (s, self.clock));
        }
    }
}
fn read((p, edge): &Key) -> Option<Arc<ColorImage>> {
    let i = image::open(p).ok()?;
    let i = if i.width().max(i.height()) > *edge { i.thumbnail(*edge, *edge) } else { i }.to_rgba8();
    Some(Arc::new(ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i)))
}
/// Das ganze Rechteck füllen, was übersteht wird abgeschnitten
pub fn cover_round(ui: &Ui, t: &TextureHandle, r: Rect, round: CornerRadius) {
    let s = t.resolution_vec2();
    let k = (r.width() / s.x).max(r.height() / s.y);
    let part = r.size() / (s * k);
    let from = (Vec2::splat(1.0) - part) * 0.5;
    let uv = Rect::from_min_size(pos2(from.x, from.y), part);
    ui.painter().add(egui::epaint::RectShape::filled(r, round, Color32::WHITE).with_texture(t.id(), uv));
}
/// Ganz zeigen, mittig
pub fn fit(ui: &Ui, t: &TextureHandle, r: Rect) -> Rect {
    let s = t.resolution_vec2();
    let k = (r.width() / s.x).min(r.height() / s.y);
    let r = Rect::from_center_size(r.center(), s * k);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter().image(t.id(), r, uv, Color32::WHITE);
    r
}
/// Wann eine Datei zuletzt geschrieben wurde
pub fn written(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}
