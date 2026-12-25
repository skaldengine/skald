//! [`Things`] lesen wie eine Liste. Wer eines zum Ändern nimmt, setzt dabei seine Marke.
use super::{Entity, NOW, ROUND, Things, ties};
use std::{
    ops::{Deref, Index, IndexMut},
    slice::SliceIndex,
};

impl Deref for Things {
    type Target = [Entity];
    #[inline]
    fn deref(&self) -> &[Entity] {
        &self.all
    }
}
impl<I: SliceIndex<[Entity]>> Index<I> for Things {
    type Output = I::Output;
    #[inline]
    fn index(&self, i: I) -> &I::Output {
        &self.all[i]
    }
}
impl IndexMut<usize> for Things {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut Entity {
        self.mark[i] |= NOW | ROUND;
        ties::spoil(&mut self.ties[i]);
        &mut self.all[i]
    }
}
impl<'a> IntoIterator for &'a Things {
    type Item = &'a Entity;
    type IntoIter = std::slice::Iter<'a, Entity>;
    fn into_iter(self) -> Self::IntoIter {
        self.all.iter()
    }
}
impl<'a> IntoIterator for &'a mut Things {
    type Item = &'a mut Entity;
    type IntoIter = std::slice::IterMut<'a, Entity>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
