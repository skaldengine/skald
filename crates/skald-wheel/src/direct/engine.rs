use super::layout::free_wheel;
use crate::{Force, RUNS};
use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Devices::HumanInterfaceDevice as hid;
use windows::core::GUID;

const FULL: f32 = 10_000.0;
const NO_BUTTON: u32 = u32::MAX;
const QUICK: f64 = 0.008;
const AGAIN: f64 = 0.05;

struct One<T> {
    effect: hid::IDirectInputEffect,
    sent: Option<(T, f64)>,
    begun: f64,
}
impl<T: Copy + PartialEq> One<T> {
    fn new(device: &hid::IDirectInputDevice8W, guid: &GUID, mut what: T) -> Option<Self> {
        let mut out = None;
        let made = told(&mut what, |e| unsafe { device.CreateEffect(guid, e, &mut out, None) });
        if let Err(e) = made {
            log::info!("The steering wheel has no effect of the kind {guid:?}: {e}");
        }
        Some(Self { effect: out?, sent: None, begun: 0.0 })
    }
    fn send(&mut self, mut what: T, now: f64) {
        let again = self.sent.is_none() || now - self.begun >= AGAIN;
        let same = self.sent.is_some_and(|(old, at)| old == what || now - at < QUICK);
        if same && !again {
            return;
        }
        let start = if again { hid::DIEP_START } else { 0 };
        let parts = hid::DIEP_TYPESPECIFICPARAMS | hid::DIEP_DURATION | start;
        let went = told(&mut what, |e| unsafe { self.effect.SetParameters(e, parts) });
        self.sent = went.is_ok().then_some((what, now));
        if again {
            self.begun = now;
        }
    }
    fn stop(&mut self) {
        if self.sent.take().is_some() {
            let _ = unsafe { self.effect.Stop() };
        }
    }
}
fn told<T, R>(what: &mut T, then: impl FnOnce(*mut hid::DIEFFECT) -> R) -> R {
    let (mut axes, mut way) = ([0u32], [1i32]);
    let mut e = hid::DIEFFECT {
        dwSize: size_of::<hid::DIEFFECT>() as u32,
        dwFlags: hid::DIEFF_CARTESIAN | hid::DIEFF_OBJECTOFFSETS,
        dwDuration: (RUNS * 1e6) as u32,
        dwGain: FULL as u32,
        dwTriggerButton: NO_BUTTON,
        cAxes: 1,
        rgdwAxes: axes.as_mut_ptr(),
        rglDirection: way.as_mut_ptr(),
        cbTypeSpecificParams: size_of::<T>() as u32,
        lpvTypeSpecificParams: std::ptr::from_mut(what).cast::<c_void>(),
        ..Default::default()
    };
    then(&mut e)
}

fn push(torque: f32) -> hid::DICONSTANTFORCE {
    hid::DICONSTANTFORCE { lMagnitude: -(torque * FULL) as i32 }
}
fn shake(part: f32, hz: f32) -> hid::DIPERIODIC {
    let dwPeriod = (1e6 / hz.clamp(1.0, 200.0)) as u32;
    hid::DIPERIODIC { dwMagnitude: (part * FULL) as u32, lOffset: 0, dwPhase: 0, dwPeriod }
}
fn damp(part: f32) -> hid::DICONDITION {
    let (k, most) = ((part * FULL) as i32, FULL as u32);
    hid::DICONDITION {
        lOffset: 0,
        lPositiveCoefficient: k,
        lNegativeCoefficient: k,
        dwPositiveSaturation: most,
        dwNegativeSaturation: most,
        lDeadBand: 0,
    }
}

pub struct Engine {
    push: Option<One<hid::DICONSTANTFORCE>>,
    shake: Option<One<hid::DIPERIODIC>>,
    damp: Option<One<hid::DICONDITION>>,
}
impl Engine {
    pub fn start(device: &hid::IDirectInputDevice8W) -> Self {
        unsafe {
            let _ = device.Unacquire();
            free_wheel(device);
            let _ = device.Acquire();
            let _ = device.SendForceFeedbackCommand(hid::DISFFC_RESET);
            let _ = device.SendForceFeedbackCommand(hid::DISFFC_SETACTUATORSON);
        }
        Self {
            push: One::new(device, &hid::GUID_ConstantForce, push(0.0)),
            shake: One::new(device, &hid::GUID_Sine, shake(0.0, 30.0)),
            damp: One::new(device, &hid::GUID_Damper, damp(0.0)),
        }
    }
    pub fn push(&mut self, f: Force, now: f64) {
        if let Some(e) = &mut self.push {
            e.send(push(f.torque), now);
        }
        match &mut self.shake {
            Some(e) if f.shake > 0.0 => e.send(shake(f.shake, f.shake_hz), now),
            Some(e) => e.stop(),
            None => {}
        }
        match &mut self.damp {
            Some(e) if f.damper > 0.0 => e.send(damp(f.damper), now),
            Some(e) => e.stop(),
            None => {}
        }
    }
    pub fn still(&mut self) {
        self.push.iter_mut().for_each(One::stop);
        self.shake.iter_mut().for_each(One::stop);
        self.damp.iter_mut().for_each(One::stop);
    }
}
