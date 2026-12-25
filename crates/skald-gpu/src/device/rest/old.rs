use crate::SPARE;

const STEP: i64 = 1_000;
const MOST: i64 = 8_000;

#[derive(Default)]
pub struct OldMargin(i64);
impl OldMargin {
    pub fn now(&self) -> i64 {
        SPARE.as_micros() as i64 + self.0
    }
    pub fn late(&mut self) {
        self.0 = (self.0 + STEP).min(MOST);
    }
    pub fn fine(&mut self) {
        self.0 = self.0 * 99 / 100;
    }
}
