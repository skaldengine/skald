use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const KEPT: usize = 2;

pub struct Spare<T>(Arc<Mutex<Vec<Vec<T>>>>);

impl<T> Default for Spare<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}
impl<T> Clone for Spare<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Spare<T> {
    fn all(&self) -> MutexGuard<'_, Vec<Vec<T>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    pub fn take(&self) -> Vec<T> {
        self.all().pop().unwrap_or_default()
    }
    pub fn give(&self, v: Vec<T>) {
        let mut all = self.all();
        if all.len() < KEPT && v.capacity() > 0 {
            all.push(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_list_comes_back() {
        let s = Spare::default();
        assert!(s.take().is_empty());
        let v = vec![1; 100];
        let at = v.as_ptr() as usize;
        let other = s.clone();
        std::thread::spawn(move || other.give(v)).join().unwrap();
        let v: Vec<i32> = s.take();
        assert_eq!((v.as_ptr() as usize, v.len()), (at, 100));
        (0..5).for_each(|_| s.give(vec![1]));
        s.give(vec![]);
        assert_eq!(s.all().len(), KEPT);
    }
}
