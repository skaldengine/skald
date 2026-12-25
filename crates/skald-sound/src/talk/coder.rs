//! Sprache packen und entpacken, mit Opus.
use super::{FRAME, LARGEST};
use crate::RATE;
use anyhow::{Result, ensure};
use unsafe_libopus as lib;

const VOIP: i32 = 2048;
const SET_BITRATE: i32 = 4002;
const SET_COMPLEXITY: i32 = 4010;

pub struct Packer(*mut lib::OpusEncoder);
#[allow(unsafe_code, reason = "nobody else has this pointer")]
unsafe impl Send for Packer {}
impl Drop for Packer {
    fn drop(&mut self) {
        unsafe { lib::opus_encoder_destroy(self.0) }
    }
}
impl Packer {
    /// `rate`: Bits je Sekunde
    pub fn new(rate: i32) -> Result<Self> {
        let mut err = 0;
        #[allow(unsafe_code, reason = "called as the manual of libopus says")]
        let e = unsafe { lib::opus_encoder_create(RATE as i32, 1, VOIP, &mut err) };
        ensure!(err == 0 && !e.is_null(), "the Opus encoder did not start ({err})");
        unsafe {
            lib::opus_encoder_ctl!(e, SET_BITRATE, rate);
            lib::opus_encoder_ctl!(e, SET_COMPLEXITY, 5i32);
        }
        Ok(Self(e))
    }
    pub fn pack(&mut self, x: &[f32; FRAME]) -> Option<Vec<u8>> {
        let mut out = vec![0u8; LARGEST];
        #[allow(unsafe_code, reason = "both buffers are as long as the numbers say")]
        let n = unsafe { lib::opus_encode_float(self.0, x.as_ptr(), FRAME as i32, out.as_mut_ptr(), LARGEST as i32) };
        out.truncate(n.max(0) as usize);
        (!out.is_empty()).then_some(out)
    }
}
pub struct Unpacker(*mut lib::OpusDecoder);
#[allow(unsafe_code, reason = "nobody else has this pointer")]
unsafe impl Send for Unpacker {}
impl Drop for Unpacker {
    fn drop(&mut self) {
        unsafe { lib::opus_decoder_destroy(self.0) }
    }
}
impl Unpacker {
    pub fn new() -> Result<Self> {
        let mut err = 0;
        let d = unsafe { lib::opus_decoder_create(RATE as i32, 1, &mut err) };
        ensure!(err == 0 && !d.is_null(), "the Opus decoder did not start ({err})");
        Ok(Self(d))
    }
    /// `None`: Dieses Stück ging verloren, dann rät er aus den vorigen. Unsinn gibt nichts
    pub fn unpack(&mut self, b: Option<&[u8]>) -> Option<[f32; FRAME]> {
        let mut x = [0f32; FRAME];
        let (p, n) = b.map_or((std::ptr::null(), 0), |b| (b.as_ptr(), b.len() as i32));
        #[allow(unsafe_code, reason = "it writes at most FRAME values and refuses longer packets")]
        let n = unsafe { lib::opus_decode_float(self.0, p, n, x.as_mut_ptr(), FRAME as i32, 0) };
        // Von einem Fremden kann alles kommen
        x.iter_mut().for_each(|x| *x = if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 });
        (n == FRAME as i32).then_some(x)
    }
}
