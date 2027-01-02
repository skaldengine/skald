use super::{
    calls::*,
    part::{Part, Shape},
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use skald_editor::{shell::bar::Bar, wake};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use winit::window::Window;

thread_local! {
    static ALL: RefCell<HashMap<isize, Rc<Held>>> = RefCell::default();
}

struct Held {
    old: isize,
    shape: RefCell<Shape>,
    large: Cell<Large>,
    stirred: Cell<bool>,
}
#[derive(Clone, Copy, PartialEq)]
enum Large {
    Away,
    Over,
    Down,
}
impl Held {
    fn show(&self, large: Large) {
        if self.large.replace(large) != large {
            self.stirred.set(true);
            wake::now();
        }
    }
}

pub struct Frame(Rc<Held>);

impl Frame {
    pub fn over(win: &Window) -> Option<Self> {
        let Ok(RawWindowHandle::Win32(h)) = win.window_handle().map(|h| h.as_raw()) else { return None };
        let (window, shape) = (h.hwnd.get(), RefCell::new(Shape::first(win.scale_factor() as f32)));
        let old = unsafe { GetWindowLongPtrW(window, WNDPROC) };
        if old == 0 {
            return None;
        }
        let held = Rc::new(Held { old, shape, large: Cell::new(Large::Away), stirred: Cell::new(false) });
        ALL.with_borrow_mut(|a| a.insert(window, held.clone()));
        unsafe { SetWindowLongPtrW(window, WNDPROC, heard as Proc as usize as isize) };
        without_bar(window);
        Some(Self(held))
    }
    pub fn tell(&self, bar: &Bar, k: f32, still: bool) {
        self.0.shape.replace(Shape::of(bar, k, still));
    }
    pub fn hot(&self) -> Option<bool> {
        let large = self.0.large.get();
        (large != Large::Away).then_some(large == Large::Down)
    }
    pub fn stirred(&self) -> bool {
        self.0.stirred.take()
    }
}

fn without_bar(window: isize) {
    let how = NO_MOVE | NO_ORDER | NO_ACTIVATE | FRAME_CHANGED;
    unsafe {
        if IsZoomed(window) != 0 {
            SetWindowPos(window, 0, 0, 0, 0, 0, how | NO_SIZE);
        } else {
            let [wide, high] = outside(window);
            SetWindowPos(window, 0, 0, 0, wide, high - old_bar(window), how);
        }
    }
}
fn old_bar(window: isize) -> i32 {
    unsafe { GetSystemMetricsForDpi(CAPTION_HIGH, GetDpiForWindow(window)) + edge(window) }
}
fn edge(window: isize) -> i32 {
    unsafe {
        let dpi = GetDpiForWindow(window);
        GetSystemMetricsForDpi(EDGE_HIGH, dpi) + GetSystemMetricsForDpi(EDGE_PADDING, dpi)
    }
}
fn outside(window: isize) -> [i32; 2] {
    let mut r = Rect::default();
    unsafe { GetWindowRect(window, &mut r) };
    [r.right - r.left, r.bottom - r.top]
}

unsafe extern "system" fn heard(window: isize, message: u32, w: usize, l: isize) -> isize {
    let held = ALL.try_with(|a| a.try_borrow().ok().and_then(|a| a.get(&window).cloned())).ok().flatten();
    let Some(held) = held else { return unsafe { DefWindowProcW(window, message, w, l) } };
    let usual = || unsafe { CallWindowProcW(std::mem::transmute::<isize, Proc>(held.old), window, message, w, l) };
    let on_large = w == HTMAXBUTTON as usize;
    match message {
        NCCALCSIZE if w != 0 => unsafe {
            let rect = l as *mut Rect;
            let top = (*rect).top;
            let said = usual();
            (*rect).top = top;
            if IsZoomed(window) != 0 {
                (*rect).top += edge(window);
                leave_room(window, &mut *rect);
            }
            said
        },
        GETMINMAXINFO => {
            let said = usual();
            unsafe { (*(l as *mut Limits)).min_track.y -= old_bar(window) };
            said
        }
        DPICHANGED => {
            let before = outside(window);
            let said = usual();
            if outside(window) != before && unsafe { IsZoomed(window) } == 0 {
                without_bar(window);
            }
            said
        }
        NCHITTEST => match usual() {
            HTCLIENT => part(window, l, &held.shape.borrow()),
            said => said,
        },
        NCMOUSEMOVE => {
            if on_large {
                watch(window);
            }
            held.show(match held.large.get() {
                _ if !on_large => Large::Away,
                Large::Down => Large::Down,
                _ => Large::Over,
            });
            usual()
        }
        NCMOUSELEAVE => {
            held.show(Large::Away);
            usual()
        }
        NCLBUTTONDOWN | NCLBUTTONDBLCLK if on_large => {
            held.show(Large::Down);
            0
        }
        NCLBUTTONUP if on_large => {
            if held.large.get() == Large::Down {
                held.show(Large::Away);
                unsafe {
                    let order = if IsZoomed(window) != 0 { RESTORE } else { MAXIMIZE };
                    PostMessageW(window, SYSCOMMAND, order, 0);
                }
            }
            0
        }
        NCDESTROY => {
            let said = usual();
            ALL.try_with(|a| a.try_borrow_mut().map(|mut a| a.remove(&window))).ok();
            said
        }
        _ => usual(),
    }
}

fn watch(window: isize) {
    let size = size_of::<Watch>() as u32;
    let mut wish = Watch { size, flags: LEAVE | NONCLIENT, window, hover: 0 };
    unsafe { TrackMouseEvent(&mut wish) };
}
unsafe fn leave_room(window: isize, rect: &mut Rect) {
    let mut bar = Taskbar { size: size_of::<Taskbar>() as u32, ..Default::default() };
    let mut screen = Screen { size: size_of::<Screen>() as u32, ..Default::default() };
    unsafe {
        if SHAppBarMessage(BAR_STATE, &mut bar) & HIDES == 0
            || GetMonitorInfoW(MonitorFromWindow(window, NEAREST), &mut screen) == 0
        {
            return;
        }
        for side in 0..4 {
            (bar.edge, bar.rect) = (side, screen.all);
            if SHAppBarMessage(HIDING_BAR, &mut bar) == 0 {
                continue;
            }
            match side {
                0 => rect.left += 2,
                1 => rect.top += 2,
                2 => rect.right -= 2,
                _ => rect.bottom -= 2,
            }
        }
    }
}
fn part(window: isize, l: isize, shape: &Shape) -> isize {
    let mut at = Point { x: i32::from(l as i16), y: i32::from((l >> 16) as i16) };
    let mut inside = Rect::default();
    let is_large = unsafe {
        ScreenToClient(window, &mut at);
        GetClientRect(window, &mut inside);
        IsZoomed(window) != 0
    };
    match shape.part([at.x, at.y], inside.right, if is_large { 0 } else { edge(window) }) {
        Part::Inside => HTCLIENT,
        Part::Bar => HTCAPTION,
        Part::Large => HTMAXBUTTON,
        Part::Top => HTTOP,
        Part::TopLeft => HTTOPLEFT,
        Part::TopRight => HTTOPRIGHT,
    }
}
