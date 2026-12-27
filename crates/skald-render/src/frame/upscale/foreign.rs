pub use super::dll::Libraries;
use super::{Method, Upscaler, dll, dlss::Dlss, xess::Xess};
use skald_gpu::{Gpu, slow};
use std::sync::Arc;

pub struct Foreign {
    xess: Option<Xess>,
    dlss: Option<Dlss>,
}
impl Foreign {
    pub fn new(gpu: &Arc<Gpu>) -> Self {
        slow("XeSS and DLSS", || Self { xess: Xess::new(gpu), dlss: Dlss::new(gpu) })
    }
    pub fn status(&self, m: Method) -> (bool, String) {
        let lib = |l: Result<(&str, &Option<String>), &String>, on: bool| match l {
            Err(why) | Ok((_, Some(why))) => (false, why.clone()),
            Ok((v, None)) if on => (true, v.into()),
            Ok(_) => (false, "It could not be started, see the log.".into()),
        };
        let Some(k) = dll::kept() else { return (false, "It was not looked for.".into()) };
        match m {
            Method::Xess => lib(k.xess.as_ref().map(|l| (&l.version[..], &l.refused)), self.xess.is_some()),
            _ => lib(k.dlss.as_ref().map(|l| (&l.version[..], &l.refused)), self.dlss.is_some()),
        }
    }
    pub fn get(&mut self, m: Method) -> Option<&mut dyn Upscaler> {
        match m {
            Method::Xess => self.xess.as_mut().map(|x| x as &mut dyn Upscaler),
            Method::Dlss => self.dlss.as_mut().map(|x| x as &mut dyn Upscaler),
            _ => None,
        }
    }
}
