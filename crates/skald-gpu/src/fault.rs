use std::{ffi::c_void, ptr::null_mut};

#[repr(C)]
struct Record {
    code: u32,
    flags: u32,
    next: *const Record,
    address: *const c_void,
    count: u32,
    facts: [usize; 15],
}
#[repr(C)]
pub struct Pointers {
    record: *const Record,
    context: *const c_void,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleExW(how: u32, address: *const c_void, out: *mut *mut c_void) -> i32;
    fn GetModuleFileNameW(module: *mut c_void, text: *mut u16, room: u32) -> u32;
    fn SetErrorMode(mode: u32) -> u32;
}
const ADDRESS_WITHOUT_HOLDING: u32 = 4 | 2;
const NO_WINDOWS: u32 = 1 | 2;
const HEADER: usize = 0x3c;
const SIZE: usize = 0x50;

pub fn quiet() {
    unsafe { SetErrorMode(NO_WINDOWS) };
}

pub fn place(address: *const c_void) -> String {
    let mut module = null_mut();
    let mut path = [0u16; 1024];
    let n = unsafe {
        if GetModuleHandleExW(ADDRESS_WITHOUT_HOLDING, address, &mut module) == 0 {
            return format!("{address:p}, in no module");
        }
        GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) as usize
    };
    let path = String::from_utf16_lossy(&path[..n]);
    let name = path.rsplit(['\\', '/']).next().unwrap_or_default();
    format!("{name} + {:#x}", address as usize - module as usize)
}

pub fn is_ours(p: &Pointers) -> bool {
    unsafe extern "C" {
        static __ImageBase: u8;
    }
    let (at, base) = (unsafe { (*p.record).address } as usize, &raw const __ImageBase);
    let word = |at: usize| unsafe { base.add(at).cast::<u32>().read_unaligned() as usize };
    let size = word(word(HEADER) + SIZE);
    (base as usize..base as usize + size).contains(&at)
}
pub fn describe(p: &Pointers) -> String {
    let (record, context) = (unsafe { &*p.record }, p.context);
    let how = match (record.count, record.facts[0]) {
        (2.., 0) => format!(", reading {:#x}", record.facts[1]),
        (2.., 1) => format!(", writing {:#x}", record.facts[1]),
        (2.., 8) => format!(", running {:#x}", record.facts[1]),
        _ => String::new(),
    };
    let at = record.address;
    let mut text = format!("code {:#010x} at {at:p}{how}\nIn {}", record.code, place(at));
    for from in unsafe { calls::above(context) } {
        text += &format!("\nCalled from {}", place(from as *const c_void));
    }
    text
}

#[cfg(target_arch = "x86_64")]
mod calls {
    use super::*;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadStackLimits(low: *mut u64, high: *mut u64);
        fn RtlLookupFunctionEntry(at: u64, base: *mut u64, history: *mut c_void) -> *mut c_void;
        fn RtlVirtualUnwind(
            kind: u32,
            base: u64,
            at: u64,
            function: *mut c_void,
            context: *mut Context,
            data: *mut *mut c_void,
            frame: *mut u64,
            more: *mut c_void,
        ) -> *mut c_void;
    }
    #[repr(C, align(16))]
    #[derive(Clone, Copy)]
    struct Context([u64; 154]);
    const STACK: usize = 0x98 / 8;
    const NEXT: usize = 0xf8 / 8;
    const MOST: usize = 24;

    pub unsafe fn above(context: *const c_void) -> Vec<u64> {
        let mut out = vec![];
        let (mut low, mut high) = (0, 0);
        if context.is_null() {
            return out;
        }
        unsafe {
            GetCurrentThreadStackLimits(&mut low, &mut high);
            let mut c = *context.cast::<Context>();
            while out.len() < MOST {
                let (at, stack) = (c.0[NEXT], c.0[STACK]);
                if !(low..high - 8).contains(&stack) || stack % 8 != 0 {
                    break;
                }
                let mut base = 0;
                let function = RtlLookupFunctionEntry(at, &mut base, null_mut());
                if function.is_null() {
                    c.0[NEXT] = *(stack as *const u64);
                    c.0[STACK] = stack + 8;
                } else {
                    let (mut data, mut frame) = (null_mut(), 0);
                    RtlVirtualUnwind(0, base, at, function, &mut c, &mut data, &mut frame, null_mut());
                }
                if c.0[NEXT] == 0 {
                    break;
                }
                out.push(c.0[NEXT]);
            }
        }
        out
    }
}
#[cfg(not(target_arch = "x86_64"))]
mod calls {
    pub unsafe fn above(_: *const std::ffi::c_void) -> Vec<u64> {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_named_without_folders() {
        let own = place(quiet as *const c_void);
        assert!(own.contains(".exe + 0x") && !own.contains('\\'), "{own}");
        assert_eq!(place(std::ptr::without_provenance(8)), "0x8, in no module");
    }
    #[test]
    fn the_engine_knows_its_own_code() {
        let ours = |address| {
            let record = Record { code: 0, flags: 0, next: null_mut(), address, count: 0, facts: [0; 15] };
            is_ours(&Pointers { record: &record, context: null_mut() })
        };
        assert!(ours(quiet as *const c_void));
        assert!(!ours(std::ptr::without_provenance(8)));
    }
}
