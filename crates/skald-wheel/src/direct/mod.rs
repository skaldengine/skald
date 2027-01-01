mod engine;
mod layout;
mod list;
mod load;

use crate::{AXES, Bus, Force, Found, Raw};
use engine::Engine;
use layout::State;
use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Devices::HumanInterfaceDevice as hid;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::{GUID, Interface};

pub struct Direct {
    input: hid::IDirectInput8W,
    open: Vec<Open>,
}
struct Open {
    found: Found,
    guid: GUID,
    device: hid::IDirectInputDevice8W,
    window: Option<isize>,
    alone: bool,
    engine: Option<Engine>,
    raw: Option<Raw>,
}

fn window() -> Option<HWND> {
    let (w, mut owner) = (unsafe { GetForegroundWindow() }, 0);
    unsafe { GetWindowThreadProcessId(w, Some(&mut owner)) };
    (!w.is_invalid() && owner == std::process::id()).then_some(w)
}

impl Direct {
    pub fn open() -> Option<Self> {
        let mut at: *mut c_void = std::ptr::null_mut();
        let create = load::create()?;
        let made = unsafe {
            let program = GetModuleHandleW(None).ok()?;
            let version = hid::DIRECTINPUT_VERSION;
            create(program.into(), version, &hid::IDirectInput8W::IID, &mut at, std::ptr::null_mut()).ok()
        };
        if let Err(e) = made {
            log::warn!("Steering wheels are not read, because DirectInput does not start: {e}");
            return None;
        }
        let input = (!at.is_null()).then(|| unsafe { hid::IDirectInput8W::from_raw(at) })?;
        Some(Self { input, open: vec![] })
    }
    fn add(&mut self, one: list::One) -> windows::core::Result<()> {
        let mut device = None;
        unsafe { self.input.CreateDevice(&one.guid, &mut device, None)? };
        let Some(device) = device else { return Ok(()) };
        let mut found = Found::new(one.vendor, one.product, &one.name, one.kind);
        let same = self.open.iter().filter(|o| (o.found.vendor, o.found.product) == (one.vendor, one.product));
        let taken: Vec<&str> = same.map(|o| o.found.id.as_str()).collect();
        let plain = found.id.clone();
        found.id = std::iter::once(plain.clone())
            .chain((2..).map(|n| format!("{plain}_{n}")))
            .find(|id| !taken.contains(&id.as_str()))
            .unwrap_or(plain);
        found.combined = one.combined;
        layout::prepare(&device, &mut found)?;
        log::info!("{} '{}' ({}) is connected", found.kind.name(), found.name, found.id);
        let (window, engine, raw) = Default::default();
        self.open.push(Open { found, guid: one.guid, device, window, alone: false, engine, raw });
        Ok(())
    }
}

impl Open {
    fn join(&mut self, w: HWND) -> bool {
        let at = w.0 as isize;
        if self.window == Some(at) {
            return true;
        }
        self.leave();
        let here = hid::DISCL_FOREGROUND;
        let level = |how: u32| unsafe { self.device.SetCooperativeLevel(w, here | how).is_ok() };
        let take = || unsafe { self.device.Acquire().is_ok() };
        self.alone = self.found.force && level(hid::DISCL_EXCLUSIVE) && take();
        let joined = self.alone || level(hid::DISCL_NONEXCLUSIVE) && take();
        self.window = joined.then_some(at);
        joined
    }
    fn leave(&mut self) {
        self.still();
        self.engine = None;
        self.window = None;
        let _ = unsafe { self.device.Unacquire() };
    }
    fn still(&mut self) {
        if let Some(e) = &mut self.engine {
            e.still();
            let _ = unsafe { self.device.SendForceFeedbackCommand(hid::DISFFC_STOPALL) };
        }
    }
    fn state(&self) -> Option<Raw> {
        let mut s = State::default();
        let _ = unsafe { self.device.Poll() };
        let size = size_of::<State>() as u32;
        unsafe { self.device.GetDeviceState(size, (&raw mut s).cast()).ok()? };
        Some(s.raw(&self.found))
    }
    fn read(&mut self) -> Option<Raw> {
        let Some(w) = window() else {
            self.still();
            return self.raw.clone();
        };
        if !self.join(w) {
            return None;
        }
        let mut now = self.state();
        if now.is_none() {
            self.engine = None;
            now = unsafe { self.device.Acquire().is_ok() }.then(|| self.state()).flatten();
        }
        if now.is_none() {
            self.leave();
        }
        self.raw = now;
        self.raw.clone()
    }
    fn push(&mut self, force: Force, now: f64) {
        if !self.alone || self.window.is_none() || window().is_none() {
            return;
        }
        if self.engine.is_none() {
            self.engine = Some(Engine::start(&self.device));
        }
        if let Some(e) = &mut self.engine {
            e.push(force, now);
        }
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        self.leave();
    }
}

impl Bus for Direct {
    fn look(&mut self) -> Vec<Found> {
        let all = list::attached(&self.input);
        self.open.retain(|o| all.iter().any(|a| a.guid == o.guid));
        for one in all {
            if self.open.iter().any(|o| o.guid == one.guid) {
                continue;
            }
            let name = one.name.clone();
            if let Err(e) = self.add(one) {
                log::warn!("'{name}' is connected but cannot be read: {e}");
            }
        }
        self.open.iter().map(|o| o.found.clone()).collect()
    }
    fn read(&mut self, id: &str) -> Option<Raw> {
        self.open.iter_mut().find(|o| o.found.id == id)?.read()
    }
    fn push(&mut self, id: &str, force: Force, now: f64) {
        if let Some(o) = self.open.iter_mut().find(|o| o.found.id == id) {
            o.push(force, now);
        }
    }
    fn rest(&mut self) {
        self.open.iter_mut().for_each(Open::still);
    }
}

const _: () = assert!(size_of::<State>() == AXES * 4 + 4 + 128);
