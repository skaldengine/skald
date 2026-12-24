//! Ein Netz, das mitwandert (`[nav] around`): Kacheln gibt es nur um Kameras, Mitspieler und Figuren. Neue entstehen
//! nebenher, die nächsten zuerst, und was alle hinter sich lassen, geht wieder. Alles hängt nur davon ab, wer in
//! welcher Kachel ist, nie von der Uhr.
use super::{Nav, far::Trek, tend::CALM};
use crate::world::{CHAR, World};
use glam::Vec3;
use skald_nav::{DEEP, Filter, Raster, Spot};

type Place = (i32, i32);

/// So weit reicht es um Figuren, denen niemand zusieht
const OWN: f32 = 40.0;
/// So viele Kacheln weiter weg darf eine bleiben, die es schon gibt: Wer am Rand hin und her geht, baut nichts doppelt
const SLACK: f32 = 2.0;
/// Mehr Kacheln gibt es nie. Wer weit weg von allen Zuschauern ist, geht dann leer aus
const MOST: usize = 2048;
/// Alle so vielen Bilder wird nachgesehen
const EACH: u32 = 8;
/// So weit um jeden Zuschauer muss nach einem Sprung der Kamera gleich alles da sein
const SOON: f32 = 48.0;
/// Das letzte Stück vor dem Rand gehört noch keinem Weg, dahinter geht es ja weiter
pub(super) const STEP: f32 = 6.0;
/// So viel näher muss ein Zwischenziel am Ziel liegen
pub(super) const GAIN: f32 = 4.0;

pub(super) struct Roam {
    around: f32,
    /// Kacheln, um die das Netz liegt, und wie weit, in Kacheln
    hubs: Vec<(Place, f32)>,
    /// Was es gibt oder geben soll, geordnet
    pub list: Vec<Place>,
    /// Bilder seit dem Beginn
    age: u32,
}
fn place(r: &Raster, p: Vec3) -> Place {
    (r.tile(p.x), r.tile(p.z))
}
/// Kacheln, in denen Figuren sind, geordnet
fn figures(w: &World, r: &Raster) -> Vec<Place> {
    let mut all: Vec<Place> = w.entities.of(CHAR).filter(|e| e.visible).map(|e| place(r, e.pos)).collect();
    sort(&mut all);
    all
}
/// Kacheln zwischen zwei Mitten
fn apart(a: Place, b: Place) -> f32 {
    ((a.0 - b.0) as f32).hypot((a.1 - b.1) as f32)
}
/// Alle Kacheln um diese herum, geordnet. Gibt es zu viele, zählen die ersten
fn window(hubs: &[(Place, f32)], most: usize) -> Vec<Place> {
    let mut out: Vec<Place> = vec![];
    let mut full = 0;
    for (at, far) in hubs {
        let n = far.ceil() as i32;
        let all = (-n..=n).flat_map(|x| (-n..=n).map(move |z| (at.0 + x, at.1 + z)));
        out.extend(all.filter(|t| apart(*t, *at) <= *far));
        if out.len() >= full + most {
            sort(&mut out);
            full = out.len();
            if full >= most {
                break;
            }
        }
    }
    sort(&mut out);
    out
}
fn sort(v: &mut Vec<Place>) {
    v.sort_unstable();
    v.dedup();
}
impl Roam {
    pub fn new(around: f32) -> Option<Self> {
        (around > 0.0).then(|| Self { around, hubs: vec![], list: vec![], age: 0 })
    }
    pub fn has(&self, t: &Place) -> bool {
        self.list.binary_search(t).is_ok()
    }
    /// Nach einem Sprung der Kamera: Wie weit um sie muss alles gleich da sein? Zu Beginn überall
    pub fn soon(&self) -> f32 {
        if self.age == 0 { f32::MAX } else { SOON }
    }
    /// Wer jetzt wo ist. Figuren im Umkreis eines Zuschauers bringen nichts Neues und fehlen
    fn hubs(&self, w: &World, r: &Raster) -> Vec<(Place, f32)> {
        let (wide, own) = (self.around / r.size() + 0.5, self.around.min(OWN) / r.size() + 0.5);
        let mut more = figures(w, r);
        // Rechnen alle alles, darf nichts davon abhängen, wohin einer schaut
        if w.others.everywhere {
            return more.into_iter().map(|t| (t, wide)).collect();
        }
        let mut eyes: Vec<Place> = w.onlookers().map(|p| place(r, p)).collect();
        sort(&mut eyes);
        more.retain(|t| eyes.iter().all(|e| apart(*t, *e) > wide - own));
        let far = |t: &Place| eyes.iter().map(|e| apart(*t, *e)).fold(f32::MAX, f32::min);
        more.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b)));
        eyes.into_iter().map(|t| (t, wide)).chain(more.into_iter().map(|t| (t, own))).collect()
    }
    /// Nachsehen, wo alle sind. Rückgabe: was dazukommt und was geht
    fn look(&mut self, w: &World, r: &Raster) -> Option<(Vec<Place>, Vec<Place>)> {
        let hubs = self.hubs(w, r);
        if hubs == self.hubs {
            return None;
        }
        self.hubs = hubs;
        let mut new = window(&self.hubs, MOST);
        if new.len() < MOST {
            let near = |t: &Place| self.hubs.iter().any(|(h, far)| apart(*t, *h) <= far + SLACK);
            let stay: Vec<Place> =
                self.list.iter().filter(|t| new.binary_search(t).is_err() && near(t)).copied().collect();
            new.extend(stay);
            new.sort_unstable();
        }
        let old = std::mem::replace(&mut self.list, new);
        let less = |a: &[Place], b: &[Place]| a.iter().filter(|t| b.binary_search(t).is_err()).copied().collect();
        Some((less(&self.list, &old), less(&old, &self.list)))
    }
}
impl Nav {
    /// Wandert das Netz mit, statt auf einer festen Fläche zu liegen?
    pub fn travels(&self) -> bool {
        self.roam.is_some()
    }
    /// Einmal je Bild: Kacheln bestellen und wegräumen
    pub(super) fn travel(&mut self, w: &World, now: bool) {
        let Some(r) = &mut self.roam else { return };
        // Eine Runde, die zurückspult, behält ihr Netz, sonst hätte jeder ein anderes
        if w.base.is_some() {
            return;
        }
        r.age += u32::from(!now);
        if !now && !r.age.is_multiple_of(EACH) {
            return;
        }
        let Some((come, go)) = r.look(w, &self.nets[0].mesh.raster) else { return };
        // Für sie muss sich nichts beruhigen
        self.dirty.extend(come.into_iter().map(|t| (t, CALM)));
        if go.is_empty() {
            return;
        }
        self.shelf.take();
        for t in &go {
            self.dirty.remove(t);
            (0..self.nets.len()).for_each(|n| _ = self.keys.remove(&(n, *t)));
        }
        self.nets.iter_mut().for_each(|n| n.mesh.lose(&go));
        self.covers.forget(&go);
    }
    /// Gibt es an dieser Stelle nur deshalb kein Netz, weil gerade niemand in der Nähe ist?
    pub fn unknown(&self, p: Vec3) -> bool {
        let m = &self.nets[0].mesh;
        self.travels() && m.slot(place(&m.raster, p)).is_none()
    }
    /// Fehlen noch Kacheln, die schon bestellt sind?
    pub(super) fn grows(&self) -> bool {
        self.roam.as_ref().is_some_and(|r| self.nets[0].mesh.count() < r.list.len())
    }
    /// Das Ziel liegt, wo noch kein Netz ist: die fernste Stelle auf dem Weg dorthin, zu der man schon kommt. Von dort
    /// geht es weiter, denn das Netz wandert mit. In einer Landschaft kennt `trek` den Weg, sonst zählt die Richtung.
    /// `half`: So oft halb so weit, weil es zu einer ferneren nicht ging
    pub(super) fn toward(
        &self,
        w: &World,
        net: usize,
        (from, goal): (Spot, Vec3),
        f: &Filter,
        (trek, half): (&mut Option<Trek>, u32),
    ) -> Option<Spot> {
        let r = self.roam.as_ref()?;
        let m = &self.nets[net].mesh;
        let good = |p: Vec3| {
            m.slot(place(&m.raster, p))?;
            [w.ground(p.x, p.z), p.y].into_iter().find_map(|y| {
                let s = m.nearest(p.with_y(y), 2.0, 4.0)?;
                (f.per_metre(m.area(s.poly)).is_some() && m.joined(from, s)).then_some(s)
            })
        };
        if !trek.as_ref().is_some_and(|t| t.fits(from.at, goal)) {
            let (n, land) = (&self.nets[net], self.grove.as_ref().map(|g| &*g.country.land));
            let far = n.far.as_ref().zip(land);
            let deep = f.per_metre(DEEP).unwrap_or(0.0);
            *trek = far.map(|(far, land)| Trek::new(far, land, &n.desc, (from.at, goal), deep));
        }
        let share = 0.5f32.powi(half as i32);
        if let Some(t) = trek.as_mut().filter(|t| t.leads()) {
            return t.next(from.at, r.around * 2.0 * share, good);
        }
        let way = (goal - from.at).with_y(0.0);
        let far = way.length();
        let dir = way.try_normalize()?;
        let steps = (far.min(r.around + (SLACK + 1.0) * m.raster.size()) * share / STEP) as i32;
        let nearer = |k: i32, turn: f32| {
            let s = good(from.at + glam::Quat::from_rotation_y(turn.to_radians()) * dir * (k as f32 * STEP))?;
            ((goal - s.at).with_y(0.0).length() < far - GAIN).then_some(s)
        };
        // Geradeaus am weitesten, sonst schräg daran vorbei
        (1..=steps).rev().find_map(|k| [0.0, 25.0, -25.0, 50.0, -50.0].into_iter().find_map(|t| nearer(k, t)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_nearest_come_first_when_there_are_too_many() {
        let hubs = [((0, 0), 2.5), ((40, 0), 2.5), ((80, 0), 2.5)];
        let one = window(&hubs[..1], 1000);
        assert_eq!(one.len(), 21);
        assert!(one.is_sorted() && one.contains(&(2, 1)) && !one.contains(&(2, 2)));
        assert_eq!(window(&hubs, 1000).len(), 63);
        let few = window(&hubs, 30);
        assert!(few.contains(&(40, 0)) && !few.contains(&(80, 0)));
    }
    #[test]
    fn whoever_shares_a_place_costs_nothing() {
        let hubs = [((0, 0), 3.0), ((0, 0), 3.0), ((1, 0), 1.0)];
        assert_eq!(window(&hubs, 1000), window(&hubs[..1], 1000));
    }
}
