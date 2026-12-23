//! Eine Liste, die oft viele Bilder lang dieselbe bleibt, etwa die Zellen eines ruhigen Sees. Kommt sie zum ersten Mal,
//! liest die Karte sie aus dem Speicher des Bildes. Beim zweiten Mal zieht sie in einen eigenen um, danach reist sie
//! nicht mehr. Was sich in jedem Bild ändert, kostet so nichts zusätzlich.
use anyhow::Result;
use bytemuck::Pod;
use skald_gpu::{Buffer, Cmd};
use std::{mem::replace, sync::Arc};

#[derive(Default)]
pub struct Kept<T> {
    list: Option<Arc<Vec<T>>>,
    buf: Option<Buffer>,
    there: bool,
}
#[derive(PartialEq, Debug)]
enum Way {
    /// Nur für dieses Bild
    Once,
    /// In den eigenen Speicher
    Move,
    Stay,
}
impl<T> Kept<T> {
    fn way(&mut self, list: &Arc<Vec<T>>) -> Way {
        if self.list.as_ref().is_none_or(|l| !Arc::ptr_eq(l, list)) {
            (self.list, self.there) = (Some(list.clone()), false);
            return Way::Once;
        }
        if replace(&mut self.there, true) { Way::Stay } else { Way::Move }
    }
}
impl<T: Pod> Kept<T> {
    /// Ihre Adresse in diesem Bild
    pub fn at(&mut self, cmd: &Cmd, list: &Arc<Vec<T>>) -> Result<u64> {
        let way = self.way(list);
        if way == Way::Once || list.is_empty() {
            return Ok(cmd.data(list));
        }
        let size = size_of_val(&list[..]) as u64;
        let (b, new) = match self.buf.take().filter(|b| b.size >= size) {
            Some(b) => (b, way == Way::Move),
            None => (cmd.gpu.gpu_buffer("kept list", size)?, true),
        };
        let b = self.buf.insert(b);
        if new {
            cmd.barrier();
            cmd.upload(b, 0, list);
            cmd.barrier();
        }
        Ok(b.addr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_list_moves_only_when_it_stays_the_same() {
        let mut k = Kept::default();
        let (a, b) = (Arc::new(vec![1u32]), Arc::new(vec![1u32]));
        assert_eq!([k.way(&a), k.way(&a), k.way(&a)], [Way::Once, Way::Move, Way::Stay]);
        assert_eq!([k.way(&b), k.way(&a), k.way(&a)], [Way::Once, Way::Once, Way::Move]);
    }
}
