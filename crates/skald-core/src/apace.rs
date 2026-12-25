//! Nebeneinander kopieren und später aufräumen: Mit Tausenden Körpern dauert ein festgehaltener Stand sonst so lange
//! wie ein ganzes Bild. Hat kein Helfer Zeit, rechnet der Thread beides selbst, ein beschäftigter Rechner bremst also
//! nichts aus.
use std::ops::{Deref, DerefMut};

/// Ab so vielen Dingen lohnt es sich
pub const CROWD: usize = 400;

/// Zwei Arbeiten, bei `many` nebeneinander
pub fn both<A: Send, B: Send>(many: bool, a: impl FnOnce() -> A + Send, b: impl FnOnce() -> B + Send) -> (A, B) {
    if many { skald_work::join(a, b) } else { (a(), b()) }
}

/// Etwas Großes, das niemand aufräumen will: Bei `many` tut es irgendwann ein anderer Kern
#[derive(Clone)]
pub struct Later<T: Send + 'static> {
    it: Option<T>,
    many: bool,
}
impl<T: Send> Later<T> {
    pub fn new(many: bool, it: T) -> Self {
        Self { it: Some(it), many }
    }
}
impl<T: Send> Deref for Later<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.it.as_ref().unwrap()
    }
}
impl<T: Send> DerefMut for Later<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.it.as_mut().unwrap()
    }
}
impl<T: Send> Drop for Later<T> {
    fn drop(&mut self) {
        if let (true, false, Some(x)) = (self.many, skald_work::alone(), self.it.take()) {
            later("tidy", move || drop(x));
        }
    }
}
pub fn later(name: &str, work: impl FnOnce() + Send + 'static) {
    if skald_work::alone() {
        skald_work::aside(name, work);
    } else {
        rayon::spawn(work);
    }
}
