use std::ffi::c_void;
use std::mem::transmute;
use std::sync::OnceLock;
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{Error, GUID, HRESULT, Result, s, w};

pub type Create = unsafe extern "system" fn(HINSTANCE, u32, *const GUID, *mut *mut c_void, *mut c_void) -> HRESULT;

fn load() -> Result<Create> {
    unsafe {
        let library = LoadLibraryExW(w!("dinput8.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let found = GetProcAddress(library, s!("DirectInput8Create")).ok_or_else(Error::from_thread)?;
        Ok(transmute::<unsafe extern "system" fn() -> isize, Create>(found))
    }
}
pub fn create() -> Option<Create> {
    static ONCE: OnceLock<Option<Create>> = OnceLock::new();
    *ONCE.get_or_init(|| {
        load().inspect_err(|e| log::warn!("Steering wheels are not read, because dinput8.dll cannot be used: {e}")).ok()
    })
}
