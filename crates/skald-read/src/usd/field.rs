use super::Prop;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum By {
    All,
    Face,
    Point,
    Corner,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Spot {
    pub face: u32,
    pub point: u32,
    pub corner: u32,
}
pub struct Field<const N: usize> {
    values: Vec<[f32; N]>,
    ids: Vec<usize>,
    pub by: By,
}
impl<const N: usize> Field<N> {
    pub fn new(p: &Prop, ids: Option<&Prop>, size: [usize; 3]) -> Option<Self> {
        let values = p.now()?.rows::<N>();
        let ids = ids.and_then(|i| i.now()).map(|i| i.ids()).unwrap_or_default();
        let n = if ids.is_empty() { values.len() } else { ids.len() };
        let fits = [(By::Corner, size[2]), (By::Point, size[1]), (By::Face, size[0]), (By::All, 1)];
        let said = match p.spread.as_str() {
            "faceVarying" => Some(By::Corner),
            "vertex" | "varying" => Some(By::Point),
            "uniform" => Some(By::Face),
            "constant" => Some(By::All),
            _ => None,
        };
        let by = said.filter(|s| fits.iter().any(|f| f.0 == *s && f.1 <= n));
        let by = by.or_else(|| fits.iter().find(|f| f.1 == n).map(|f| f.0))?;
        (n > 0).then_some(Self { values, ids, by })
    }
    pub fn at(&self, s: Spot) -> [f32; N] {
        let k = match self.by {
            By::All => 0,
            By::Face => s.face,
            By::Point => s.point,
            By::Corner => s.corner,
        } as usize;
        let k = if self.ids.is_empty() { k } else { self.ids.get(k).copied().unwrap_or(usize::MAX) };
        self.values.get(k).copied().unwrap_or([0.0; N])
    }
}
