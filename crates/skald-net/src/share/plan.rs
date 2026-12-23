//! Was eine Sorte von Dingen teilt: ihre Felder, wie wichtig sie ist und wie weit man sie sieht.
use super::Kind;

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    /// Erste Zelle
    pub at: usize,
}
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub name: String,
    pub fields: Vec<Field>,
    pub cells: usize,
    pub priority: f32,
    /// Meter, 0 = überall
    pub range: f32,
    /// Felder mit Ort und Geschwindigkeit: Der Empfänger schätzt daraus, wo es inzwischen sein müsste
    pub drift: Option<(usize, usize)>,
    /// Kann es jemandem verborgen sein? Dann je Feld, ob er es trotzdem erfährt. Sonst leer
    pub open: Vec<bool>,
    /// Beim Empfänger: Diese Zelle ist nicht 0, solange es ihm verborgen ist
    pub veil: Option<usize>,
}
impl Plan {
    /// Feld 0 ist bei allen der Besitzer
    pub fn new(name: &str) -> Self {
        let mut p = Self { name: name.into(), priority: 1.0, ..Default::default() };
        p.add("owner", Kind::Player);
        p
    }
    pub fn add(&mut self, name: &str, kind: Kind) -> usize {
        let at = self.cells;
        self.cells += kind.cells();
        self.fields.push(Field { name: name.into(), kind, at });
        self.fields.len() - 1
    }
    /// Nach allen Feldern: Es kann verborgen sein. `open`: Felder, die auch dann jeder erfährt
    pub fn hide(&mut self, open: impl Fn(&Field) -> bool) {
        self.open = self.fields.iter().map(open).collect();
        self.veil = Some(self.cells);
        self.cells += 1;
    }
    /// Was jemand davon weiß, dem es verborgen ist
    pub(super) fn told(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().zip(&self.open).filter(|f| *f.1).map(|f| f.0)
    }
    /// Alles, was ihm verborgen ist, bleibt, wie er es zuletzt kannte
    pub(super) fn keep(&self, new: &mut [i32], old: &[i32]) {
        for (f, _) in self.fields.iter().zip(&self.open).filter(|f| !f.1) {
            new[f.span()].copy_from_slice(&old[f.span()]);
        }
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.name == name)
    }
    pub fn blank(&self) -> Box<[i32]> {
        let mut c = vec![0; self.cells];
        self.fields.iter().for_each(|f| f.kind.blank(&mut c[f.span()]));
        c.into()
    }
    /// Der Stand `old`, `secs` später, wenn es sich gleichmäßig weiterbewegt hätte. Auf beiden Seiten dieselbe Rechnung
    pub fn guess(&self, old: &[i32], secs: f64) -> Box<[i32]> {
        let mut c: Box<[i32]> = old.into();
        if let Some((p, v)) = self.drift
            && let (Kind::Grid(sp), Kind::Grid(sv)) = (&self.fields[p].kind, &self.fields[v].kind)
        {
            let k = secs.min(0.5) * *sv as f64 / *sp as f64;
            for i in 0..3 {
                let d = (old[self.fields[v].at + i] as f64 * k).round() as i32;
                let c = &mut c[self.fields[p].at + i];
                *c = c.wrapping_add(d);
            }
        }
        c
    }
}
impl Field {
    pub fn span(&self) -> std::ops::Range<usize> {
        self.at..self.at + self.kind.cells()
    }
}
