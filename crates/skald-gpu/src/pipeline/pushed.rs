use super::order::lines;
use crate::{Buffer, Gpu};
use anyhow::Result;
use ash::vk;
use gpu_allocator::MemoryLocation;
use parking_lot::RwLock;
use std::{borrow::Cow, collections::HashMap};

pub(crate) const MOST: usize = 128;
const ROOM: u64 = 64 << 10;
const PUSHED: u32 = 9;
const MEMORY: u32 = 5349;
const OFFSET: u32 = 35;

pub(crate) struct Nothing {
    room: Buffer,
    places: RwLock<HashMap<vk::Pipeline, u32>>,
}

impl Gpu {
    pub(crate) fn lay_nothing(&mut self) -> Result<()> {
        let mut room = self.buffer("nothing", ROOM, MemoryLocation::CpuToGpu)?;
        room.mapped().fill(0);
        self.nothing = Some(Nothing { room, places: Default::default() });
        Ok(())
    }
    pub(super) fn know_places(&self, p: vk::Pipeline, places: u32) {
        if let Some(n) = &self.nothing {
            n.places.write().insert(p, places);
        }
    }
    pub(crate) fn never_null<'a>(&self, p: vk::Pipeline, bytes: &'a [u8]) -> Cow<'a, [u8]> {
        let Some(n) = &self.nothing else { return bytes.into() };
        match n.places.read().get(&p) {
            Some(places) => filled(bytes, *places, n.room.addr),
            None => bytes.into(),
        }
    }
}

fn filled(bytes: &[u8], places: u32, addr: u64) -> Cow<'_, [u8]> {
    let mut out = Cow::Borrowed(bytes);
    for i in (0..bytes.len() / 8).filter(|i| places >> i & 1 == 1) {
        let at = i * 8..i * 8 + 8;
        if bytes[at.clone()] == [0; 8] {
            out.to_mut()[at].copy_from_slice(&addr.to_ne_bytes());
        }
    }
    out
}

pub(super) fn places(code: &[u32]) -> u32 {
    let all = lines(code).unwrap_or_default();
    let mut kinds = HashMap::new();
    let mut offsets = HashMap::new();
    let mut found = 0;
    for w in &all {
        match (w[0] & 0xffff, &w[1..]) {
            (72, [kind, part, OFFSET, at]) => offsets.extend([((*kind, *part), *at)]),
            (30 | 32, [id, ..]) => kinds.extend([(*id, *w)]),
            (59, [kind, _, PUSHED, ..]) => {
                let block = kinds.get(kind).and_then(|p| p.get(3)).copied().unwrap_or(0);
                inside(block, 0, &kinds, &offsets, &mut found);
            }
            _ => {}
        }
    }
    found
}
fn inside(id: u32, from: u32, kinds: &HashMap<u32, &[u32]>, offsets: &HashMap<(u32, u32), u32>, found: &mut u32) {
    let Some(w) = kinds.get(&id) else { return };
    if w[0] & 0xffff == 32 {
        if w[2] == MEMORY && from.is_multiple_of(8) && (from as usize) < MOST {
            *found |= 1 << (from / 8);
        }
        return;
    }
    for (i, part) in w[2..].iter().enumerate() {
        inside(*part, from + offsets.get(&(id, i as u32)).copied().unwrap_or(0), kinds, offsets, found);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_found_also_in_a_block_inside_the_block() {
        let all: [&[u32]; 10] = [
            &[72, 5, 0, OFFSET, 0],
            &[72, 5, 1, OFFSET, 8],
            &[72, 5, 2, OFFSET, 16],
            &[72, 4, 0, OFFSET, 0],
            &[72, 4, 1, OFFSET, 8],
            &[22, 1, 32],
            &[32, 2, MEMORY, 1],
            &[30, 4, 1, 2],
            &[30, 5, 2, 1, 4],
            &[32, 6, PUSHED, 5],
        ];
        let mut code = vec![0x0723_0203, 0x0001_0600, 0, 40, 0];
        for w in all.iter().copied().chain([&[59, 6, 7, PUSHED][..]]) {
            code.push((w.len() as u32) << 16 | w[0]);
            code.extend(&w[1..]);
        }
        assert_eq!(places(&code), 0b1001);
    }
    #[test]
    fn only_an_empty_address_gets_the_room_of_zeros() {
        let bytes: Vec<u8> = [0u64, 7, 0].iter().flat_map(|v| v.to_ne_bytes()).collect();
        let read = |b: &[u8]| b.chunks(8).map(|c| u64::from_ne_bytes(c.try_into().unwrap())).collect::<Vec<_>>();
        assert_eq!(read(&filled(&bytes, 0b11, 99)), [99, 7, 0]);
        assert!(matches!(filled(&bytes, 0b10, 99), Cow::Borrowed(_)));
        assert_eq!(read(&filled(&bytes[..12], 0b11, 99)[..8]), [99]);
    }
}
