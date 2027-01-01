use crate::{Kind, claim};
use std::ffi::c_void;
use windows::Win32::Devices::HumanInterfaceDevice as hid;
use windows::core::{BOOL, GUID};

pub struct One {
    pub guid: GUID,
    pub vendor: u16,
    pub product: u16,
    pub name: String,
    pub kind: Kind,
    pub combined: bool,
}

unsafe extern "system" fn note(one: *mut hid::DIDEVICEINSTANCEW, all: *mut c_void) -> BOOL {
    if let (Some(one), Some(all)) = unsafe { (one.as_ref(), all.cast::<Vec<hid::DIDEVICEINSTANCEW>>().as_mut()) } {
        all.push(*one);
    }
    true.into()
}
fn text(wide: &[u16]) -> String {
    let end = wide.iter().position(|c| *c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..end]).trim().to_string()
}
fn one(d: &hid::DIDEVICEINSTANCEW) -> Option<One> {
    let (vendor, product) = (d.guidProduct.data1 as u16, (d.guidProduct.data1 >> 16) as u16);
    let name = text(&d.tszProductName);
    let kind = claim(d.dwDevType, (d.wUsagePage, d.wUsage), vendor, product, &name)?;
    let combined = d.dwDevType & 0xffff == 22 | 2 << 8;
    Some(One { guid: d.guidInstance, vendor, product, name, kind, combined })
}
pub fn attached(input: &hid::IDirectInput8W) -> Vec<One> {
    let mut all: Vec<hid::DIDEVICEINSTANCEW> = vec![];
    let to = (&raw mut all).cast();
    let (games, here) = (hid::DI8DEVCLASS_GAMECTRL, hid::DIEDFL_ATTACHEDONLY);
    if let Err(e) = unsafe { input.EnumDevices(games, Some(note), to, here) } {
        log::debug!("DirectInput does not list its devices: {e}");
    }
    all.iter().filter_map(one).collect()
}
