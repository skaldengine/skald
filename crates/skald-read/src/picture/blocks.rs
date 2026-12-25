use anyhow::{Context, Result, ensure};
use image::RgbaImage;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Code {
    Bc1,
    Bc2,
    Bc3,
    Bc4(bool),
    Bc5(bool),
    Bc7,
    Plain(usize, [Option<usize>; 4]),
}
pub const RGBA: Code = Code::Plain(4, [Some(0), Some(1), Some(2), Some(3)]);
pub const BGRA: Code = Code::Plain(4, [Some(2), Some(1), Some(0), Some(3)]);
pub const BGRX: Code = Code::Plain(4, [Some(2), Some(1), Some(0), None]);
pub const GREY: Code = Code::Plain(1, [Some(0); 4]);
pub const TWO: Code = Code::Plain(2, [Some(0), Some(1), None, None]);

impl Code {
    pub fn bytes(self, w: usize, h: usize) -> usize {
        let blocks = w.div_ceil(4) * h.div_ceil(4);
        match self {
            Self::Bc1 | Self::Bc4(_) => blocks * 8,
            Self::Bc2 | Self::Bc3 | Self::Bc5(_) | Self::Bc7 => blocks * 16,
            Self::Plain(step, _) => w * h * step,
        }
    }
    pub fn unpack(self, w: usize, h: usize, data: &[u8]) -> Result<RgbaImage> {
        let need = self.bytes(w, h);
        ensure!(data.len() >= need, "it is cut off: {} of {need} bytes are there", data.len());
        let mut out = vec![0; w * h * 4];
        if let Self::Plain(step, from) = self {
            let grey = step == 1;
            for (o, p) in out.chunks_exact_mut(4).zip(data.chunks_exact(step)) {
                let at = |k: usize, or: u8| from[k].map_or(or, |i| p[i]);
                let (r, g) = (at(0, 0), at(1, 0));
                let blue = if from[2].is_none() { third(r, g) } else { at(2, 0) };
                o.copy_from_slice(&[r, g, blue, if grey { 255 } else { at(3, 255) }]);
            }
        } else {
            let step = need / (w.div_ceil(4) * h.div_ceil(4));
            for (i, b) in data[..need].chunks_exact(step).enumerate() {
                let (x, y) = (i % w.div_ceil(4) * 4, i / w.div_ceil(4) * 4);
                let p = self.block(b);
                for (row, line) in p.chunks_exact(16).enumerate().take(h - y) {
                    let (at, n) = (((y + row) * w + x) * 4, (w - x).min(4) * 4);
                    out[at..at + n].copy_from_slice(&line[..n]);
                }
            }
        }
        RgbaImage::from_raw(w as u32, h as u32, out).context("the size of the picture does not fit its data")
    }
    fn block(self, b: &[u8]) -> [u8; 64] {
        let mut o = [0; 64];
        match self {
            Self::Bc1 => bcdec_rs::bc1(b, &mut o, 16),
            Self::Bc2 => bcdec_rs::bc2(b, &mut o, 16),
            Self::Bc3 => bcdec_rs::bc3(b, &mut o, 16),
            Self::Bc7 => bcdec_rs::bc7(b, &mut o, 16),
            Self::Bc4(sign) => {
                let mut one = [0; 16];
                bcdec_rs::bc4(b, &mut one, 4, sign);
                for (o, x) in o.chunks_exact_mut(4).zip(one) {
                    let x = level(x, sign);
                    o.copy_from_slice(&[x, x, x, 255]);
                }
            }
            Self::Bc5(sign) => {
                let mut two = [0; 32];
                bcdec_rs::bc5(b, &mut two, 8, sign);
                for (o, p) in o.chunks_exact_mut(4).zip(two.chunks_exact(2)) {
                    let (x, y) = (level(p[0], sign), level(p[1], sign));
                    o.copy_from_slice(&[x, y, third(x, y), 255]);
                }
            }
            Self::Plain(..) => {}
        }
        o
    }
}
fn level(x: u8, sign: bool) -> u8 {
    if sign { (x as i8 as i32 + 128) as u8 } else { x }
}
fn third(x: u8, y: u8) -> u8 {
    let [x, y] = [x, y].map(|v| v as f32 / 127.5 - 1.0);
    ((1.0 - x * x - y * y).max(0.0).sqrt() * 127.5 + 127.5).round() as u8
}
