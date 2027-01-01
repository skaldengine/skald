use crate::{AXES, Found, Raw, Role};
use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use windows::Win32::Devices::HumanInterfaceDevice as hid;
use windows::core::{BOOL, GUID, Result};

const OPTIONAL: u32 = 0x8000_0000;
const ANY: u32 = 0x00ff_ff00;
const WIDE: i32 = 65535;
const RANGE: usize = 4;
const AUTOCENTER: usize = 9;

#[repr(C)]
pub struct State {
    axes: [i32; AXES],
    hat: u32,
    buttons: [u8; 128],
}
impl Default for State {
    fn default() -> Self {
        Self { axes: [WIDE / 2; AXES], hat: u32::MAX, buttons: [0; 128] }
    }
}
impl State {
    pub fn raw(&self, f: &Found) -> Raw {
        let part = |k: usize| if f.axes[k] { (self.axes[k] as f32 / WIDE as f32).clamp(0.0, 1.0) } else { 0.5 };
        let buttons = self.buttons.iter().enumerate().fold(0, |all, (k, b)| all | ((b >> 7) as u128) << k);
        let hat = (self.hat & 0xffff != 0xffff).then(|| self.hat as f32 / 100.0);
        Raw { axes: std::array::from_fn(part), buttons, hat }
    }
}

const PLACES: [&GUID; 7] = [
    &hid::GUID_XAxis,
    &hid::GUID_YAxis,
    &hid::GUID_ZAxis,
    &hid::GUID_RxAxis,
    &hid::GUID_RyAxis,
    &hid::GUID_RzAxis,
    &hid::GUID_Slider,
];

struct Notes<'a> {
    found: &'a mut Found,
    force: bool,
}
unsafe extern "system" fn note(o: *mut hid::DIDEVICEOBJECTINSTANCEW, to: *mut c_void) -> BOOL {
    let (Some(o), Some(n)) = (unsafe { o.as_ref() }, unsafe { to.cast::<Notes>().as_mut() }) else {
        return false.into();
    };
    if o.dwType & hid::DIDFT_BUTTON != 0 {
        n.found.buttons = (n.found.buttons + 1).min(128);
    }
    if o.dwType & hid::DIDFT_AXIS != 0 {
        let at = PLACES.iter().position(|g| **g == o.guidType);
        let at = at.map(|k| if k == 6 && n.found.axes[6] { 7 } else { k });
        if let Some(k) = at {
            n.found.axes[k] = true;
            n.found.says[k] = match (o.wUsagePage, o.wUsage) {
                (2, 0xc4) => Some(Role::Throttle),
                (2, 0xc5) => Some(Role::Brake),
                (2, 0xc6) => Some(Role::Clutch),
                (2, 0xc8) => Some(Role::Steer),
                _ => None,
            };
            n.force |= k == 0 && o.dwFlags & hid::DIDOI_FFACTUATOR != 0;
        }
    }
    true.into()
}

pub fn head<T>(how: u32, obj: u32) -> hid::DIPROPHEADER {
    let dw = size_of::<hid::DIPROPHEADER>() as u32;
    hid::DIPROPHEADER { dwSize: size_of::<T>() as u32, dwHeaderSize: dw, dwObj: obj, dwHow: how }
}
pub fn free_wheel(device: &hid::IDirectInputDevice8W) {
    let mut off = hid::DIPROPDWORD { diph: head::<hid::DIPROPDWORD>(hid::DIPH_DEVICE, 0), dwData: 0 };
    let _ = unsafe { device.SetProperty(AUTOCENTER as *const GUID, &mut off.diph) };
}

pub fn prepare(device: &hid::IDirectInputDevice8W, found: &mut Found) -> Result<()> {
    format(device)?;
    let mut notes = Notes { found, force: false };
    unsafe { device.EnumObjects(Some(note), (&raw mut notes).cast(), hid::DIDFT_ALL)? };
    let acts = notes.force;
    let mut caps = hid::DIDEVCAPS { dwSize: size_of::<hid::DIDEVCAPS>() as u32, ..Default::default() };
    unsafe { device.GetCapabilities(&mut caps)? };
    found.force = acts && caps.dwFlags & hid::DIDC_FORCEFEEDBACK != 0;
    let diph = head::<hid::DIPROPRANGE>(hid::DIPH_DEVICE, 0);
    let mut range = hid::DIPROPRANGE { diph, lMin: 0, lMax: WIDE };
    unsafe { device.SetProperty(RANGE as *const GUID, &mut range.diph) }
}

fn format(device: &hid::IDirectInputDevice8W) -> Result<()> {
    let slot = |pguid: *const GUID, at: usize, kind: u32| hid::DIOBJECTDATAFORMAT {
        pguid,
        dwOfs: at as u32,
        dwType: kind | ANY | OPTIONAL,
        dwFlags: 0,
    };
    let axis = |k: usize| slot(PLACES[k.min(6)], offset_of!(State, axes) + k * 4, hid::DIDFT_AXIS);
    let mut all: Vec<_> = (0..AXES).map(axis).collect();
    all.push(slot(&hid::GUID_POV, offset_of!(State, hat), hid::DIDFT_POV));
    let button = |k: usize| slot(std::ptr::null(), offset_of!(State, buttons) + k, hid::DIDFT_BUTTON);
    all.extend((0..128).map(button));
    let mut f = hid::DIDATAFORMAT {
        dwSize: size_of::<hid::DIDATAFORMAT>() as u32,
        dwObjSize: size_of::<hid::DIOBJECTDATAFORMAT>() as u32,
        dwFlags: hid::DIDF_ABSAXIS,
        dwDataSize: size_of::<State>() as u32,
        dwNumObjs: all.len() as u32,
        rgodf: all.as_mut_ptr(),
    };
    unsafe { device.SetDataFormat(&mut f) }
}
