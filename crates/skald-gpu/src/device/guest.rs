use super::card::Card;
use anyhow::{Result, ensure};
use ash::vk;
use std::ffi::{CStr, CString, c_void};

pub trait Guest {
    fn name(&self) -> &str;
    fn instance(&mut self) -> Vec<CString>;
    fn device(&mut self, instance: vk::Instance, phys: vk::PhysicalDevice) -> Result<Vec<CString>>;
    fn features(&mut self, instance: vk::Instance, phys: vk::PhysicalDevice, chain: *mut c_void)
    -> Result<*mut c_void>;
    fn hook(&self) -> Option<vk::PFN_vkGetDeviceProcAddr> {
        None
    }
    fn refuse(&mut self, why: String);
}
pub type Guests<'a> = [&'a mut dyn Guest];

pub(super) fn admit(all: &mut Guests, instance: &ash::Instance, card: &Card) -> (Vec<bool>, Vec<CString>) {
    let have = unsafe { instance.enumerate_device_extension_properties(card.phys) }.unwrap_or_default();
    let known = |n: &CStr| have.iter().any(|h| h.extension_name_as_c_str() == Ok(n));
    let mut exts = vec![];
    let come = all.iter_mut().map(|g| {
        let r = g.device(instance.handle(), card.phys).and_then(|v| {
            let lacks: Vec<_> = v.iter().filter(|n| !known(n)).collect();
            ensure!(lacks.is_empty(), "The graphics driver lacks {lacks:?}.");
            exts.extend(v);
            Ok(())
        });
        r.map_err(|e| g.refuse(e.to_string())).is_ok()
    });
    (come.collect(), exts)
}
pub(super) fn wish(
    all: &mut Guests,
    come: &mut [bool],
    instance: &ash::Instance,
    card: &Card,
    mut chain: *mut c_void,
) -> *mut c_void {
    for (g, come) in all.iter_mut().zip(come).filter(|x| *x.1) {
        match g.features(instance.handle(), card.phys, chain) {
            Ok(c) => chain = c,
            Err(e) => {
                g.refuse(e.to_string());
                *come = false;
            }
        }
    }
    chain
}
pub(super) fn hooked(instance: &ash::Instance, hook: Option<vk::PFN_vkGetDeviceProcAddr>) -> ash::Instance {
    let Some(hook) = hook else { return instance.clone() };
    let real = instance.fp_v1_0().get_device_proc_addr;
    let load = |n: &CStr| if n == c"vkGetDeviceProcAddr" { hook as *const c_void } else { real as *const c_void };
    unsafe { ash::Instance::load_with(load, instance.handle()) }
}
