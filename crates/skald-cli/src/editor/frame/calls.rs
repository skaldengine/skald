#![allow(dead_code)]

pub type Proc = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
pub struct Limits {
    pub reserved: Point,
    pub max_size: Point,
    pub max_position: Point,
    pub min_track: Point,
    pub max_track: Point,
}
#[repr(C)]
pub struct Watch {
    pub size: u32,
    pub flags: u32,
    pub window: isize,
    pub hover: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct Screen {
    pub size: u32,
    pub all: Rect,
    pub work: Rect,
    pub flags: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct Taskbar {
    pub size: u32,
    pub window: isize,
    pub message: u32,
    pub edge: u32,
    pub rect: Rect,
    pub param: isize,
}

pub const WNDPROC: i32 = -4;

pub const GETMINMAXINFO: u32 = 0x24;
pub const NCDESTROY: u32 = 0x82;
pub const NCCALCSIZE: u32 = 0x83;
pub const NCHITTEST: u32 = 0x84;
pub const NCMOUSEMOVE: u32 = 0xa0;
pub const NCLBUTTONDOWN: u32 = 0xa1;
pub const NCLBUTTONUP: u32 = 0xa2;
pub const NCLBUTTONDBLCLK: u32 = 0xa3;
pub const SYSCOMMAND: u32 = 0x112;
pub const NCMOUSELEAVE: u32 = 0x2a2;
pub const DPICHANGED: u32 = 0x2e0;

pub const HTCLIENT: isize = 1;
pub const HTCAPTION: isize = 2;
pub const HTMAXBUTTON: isize = 9;
pub const HTTOP: isize = 12;
pub const HTTOPLEFT: isize = 13;
pub const HTTOPRIGHT: isize = 14;

pub const MAXIMIZE: usize = 0xf030;
pub const RESTORE: usize = 0xf120;

pub const NO_SIZE: u32 = 0x1;
pub const NO_MOVE: u32 = 0x2;
pub const NO_ORDER: u32 = 0x4;
pub const NO_ACTIVATE: u32 = 0x10;
pub const FRAME_CHANGED: u32 = 0x20;

pub const CAPTION_HIGH: i32 = 4;
pub const EDGE_HIGH: i32 = 33;
pub const EDGE_PADDING: i32 = 92;

pub const LEAVE: u32 = 0x2;
pub const NONCLIENT: u32 = 0x10;
pub const NEAREST: u32 = 2;
pub const BAR_STATE: u32 = 4;
pub const HIDING_BAR: u32 = 11;
pub const HIDES: usize = 1;

#[link(name = "user32")]
unsafe extern "system" {
    pub fn GetWindowLongPtrW(window: isize, what: i32) -> isize;
    pub fn SetWindowLongPtrW(window: isize, what: i32, to: isize) -> isize;
    pub fn CallWindowProcW(old: Proc, window: isize, message: u32, w: usize, l: isize) -> isize;
    pub fn DefWindowProcW(window: isize, message: u32, w: usize, l: isize) -> isize;
    pub fn SetWindowPos(window: isize, after: isize, x: i32, y: i32, wide: i32, high: i32, how: u32) -> i32;
    pub fn GetWindowRect(window: isize, to: *mut Rect) -> i32;
    pub fn GetClientRect(window: isize, to: *mut Rect) -> i32;
    pub fn ScreenToClient(window: isize, at: *mut Point) -> i32;
    pub fn IsZoomed(window: isize) -> i32;
    pub fn PostMessageW(window: isize, message: u32, w: usize, l: isize) -> i32;
    pub fn GetDpiForWindow(window: isize) -> u32;
    pub fn GetSystemMetricsForDpi(what: i32, dpi: u32) -> i32;
    pub fn TrackMouseEvent(watch: *mut Watch) -> i32;
    pub fn MonitorFromWindow(window: isize, otherwise: u32) -> isize;
    pub fn GetMonitorInfoW(monitor: isize, to: *mut Screen) -> i32;
}
#[link(name = "shell32")]
unsafe extern "system" {
    pub fn SHAppBarMessage(message: u32, data: *mut Taskbar) -> usize;
}
