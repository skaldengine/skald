mod coder;
mod far;
#[cfg(feature = "device")]
mod mic;
#[cfg(not(feature = "device"))]
#[path = "no_mic.rs"]
mod mic;

pub use coder::{Packer, Unpacker};
pub use far::{Caller, Live};
pub use mic::{Mic, names};

pub const FRAME: usize = 960;
pub const LARGEST: usize = 400;
pub const PAUSE: u16 = 100;

pub fn level(x: &[f32]) -> f32 {
    (x.iter().map(|x| x * x).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tone(k: usize) -> [f32; FRAME] {
        std::array::from_fn(|i| 0.3 * ((k * FRAME + i) as f32 * 300.0 * std::f32::consts::TAU / 48000.0).sin())
    }
    fn hear(order: &[usize]) -> Vec<f32> {
        let mut p = Packer::new(24_000).unwrap();
        let most = order.iter().max().unwrap() + 1;
        let all: Vec<_> = (0..most).map(|k| p.pack(&tone(k)).unwrap()).collect();
        assert!(all.iter().all(|b| b.len() <= LARGEST));
        let mut c = Caller::new().unwrap();
        let mut l = c.line();
        let play = |k: &usize| {
            c.hear(65530u16.wrapping_add(*k as u16), &all[*k]);
            let mut out = [[0.0; 2]; FRAME];
            assert!(l.pull(&mut out));
            level(&out.map(|o| o[0]))
        };
        order.iter().map(play).collect()
    }
    #[test]
    fn a_voice_arrives_and_survives_what_a_line_does_to_it() {
        let all: Vec<usize> = (0..60).collect();
        let v = hear(&all);
        assert!(v[0] == 0.0 && v[8..].iter().all(|v| (0.1..0.35).contains(v)), "{v:?}");
        let v = hear(&[&all[..20], &[21, 22, 24, 23], &all[25..]].concat());
        assert!(v[8..].iter().all(|v| *v > 0.05), "{v:?}");
    }
    #[test]
    fn nonsense_does_no_harm() {
        let mut c = Caller::new().unwrap();
        let mut l = c.line();
        for k in 0..2000u32 {
            let b: Vec<u8> = (0..k % 90).map(|i| (k * 7919 + i * i * 31) as u8).collect();
            c.hear((k * 37) as u16, &b);
            let mut out = [[0.0; 2]; 256];
            l.pull(&mut out);
            assert!(out.iter().all(|o| o[0].abs() <= 1.0));
        }
    }
}
