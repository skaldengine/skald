use super::{BLOCK, Seed};
use anyhow::Result;
use skald_gpu::{Buffer, Cmd, Gpu};

pub(super) const NOTHING: [f32; 4] = [0.0, 0.0, 0.0, -1e9];

pub(super) struct Card {
    pub seeds: Buffer,
    pub balls: Buffer,
    pub marks: Buffer,
    pub room: u32,
}
impl Card {
    pub fn new(cmd: &Cmd, gpu: &Gpu, old: Option<Self>, least: u32) -> Result<Self> {
        let room = least.next_power_of_two().max(1024);
        let some = |name: &str, each: usize| gpu.gpu_buffer(name, room as u64 * each as u64);
        let new = Self {
            seeds: some("plants", BLOCK * size_of::<Seed>())?,
            balls: some("plant blocks", size_of::<[f32; 4]>())?,
            marks: some("plant marks", size_of::<[f32; 2]>())?,
            room,
        };
        let first = old.as_ref().map_or(0, |o| o.room);
        let empty = vec![NOTHING; (room - first) as usize];
        cmd.upload(&new.balls, first as u64 * size_of::<[f32; 4]>() as u64, &empty);
        if let Some(o) = old {
            cmd.barrier();
            for (a, b) in [(&o.seeds, &new.seeds), (&o.balls, &new.balls), (&o.marks, &new.marks)] {
                cmd.copy_buffer(a, 0, b, 0, a.size);
            }
        }
        Ok(new)
    }
}
#[derive(Default)]
pub(super) struct Run {
    first: u32,
    empty: bool,
    seeds: Vec<Seed>,
    balls: Vec<[f32; 4]>,
    marks: Vec<[f32; 2]>,
}
impl Run {
    pub fn push(&mut self, cmd: &Cmd, card: &Card, slot: u32, what: Option<(&[Seed], [f32; 4], [f32; 2])>) {
        if self.first + self.balls.len() as u32 != slot || self.empty != what.is_none() {
            self.write(cmd, card);
            (self.first, self.empty) = (slot, what.is_none());
        }
        let Some((seeds, ball, marks)) = what else { return self.balls.push(NOTHING) };
        self.seeds.extend_from_slice(seeds);
        self.balls.push(ball);
        self.marks.push(marks);
        self.seeds.resize(self.balls.len() * BLOCK, bytemuck::Zeroable::zeroed());
    }
    pub fn write(&mut self, cmd: &Cmd, card: &Card) {
        let at = |each: usize| self.first as u64 * each as u64;
        cmd.upload(&card.seeds, at(BLOCK * size_of::<Seed>()), &self.seeds);
        cmd.upload(&card.balls, at(size_of::<[f32; 4]>()), &self.balls);
        cmd.upload(&card.marks, at(size_of::<[f32; 2]>()), &self.marks);
        self.seeds.clear();
        self.balls.clear();
        self.marks.clear();
    }
}
