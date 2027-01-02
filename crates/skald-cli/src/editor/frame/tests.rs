use super::{calls::*, system::Frame};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use skald_editor::{egui::Rangef, shell::bar::Bar};
use std::time::{Duration, Instant};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    platform::windows::EventLoopBuilderExtWindows,
    window::{Window, WindowId},
};

#[link(name = "user32")]
unsafe extern "system" {
    fn SendMessageW(window: isize, message: u32, w: usize, l: isize) -> isize;
}

const ASKED: PhysicalSize<u32> = PhysicalSize::new(800, 500);

struct Try {
    win: Option<(Window, Frame)>,
    step: usize,
    before: [i32; 4],
    since: Instant,
    closed: u32,
}
fn hwnd(win: &Window) -> isize {
    let Ok(RawWindowHandle::Win32(h)) = win.window_handle().map(|h| h.as_raw()) else { panic!("no window") };
    h.hwnd.get()
}
fn outer(win: &Window) -> [i32; 4] {
    let mut r = Rect::default();
    unsafe { GetWindowRect(hwnd(win), &mut r) };
    [r.left, r.top, r.right, r.bottom]
}
fn inner(win: &Window) -> [i32; 4] {
    let (p, s) = (win.inner_position().unwrap(), win.inner_size());
    [p.x, p.y, p.x + s.width as i32, p.y + s.height as i32]
}
fn hit(win: &Window, x: i32, y: i32) -> isize {
    unsafe { SendMessageW(hwnd(win), NCHITTEST, 0, ((x & 0xffff) | (y << 16)) as isize) }
}
fn open(el: &ActiveEventLoop, size: PhysicalSize<u32>, at: [i32; 2]) -> (Window, Frame) {
    let w = Window::default_attributes().with_inner_size(size).with_position(PhysicalPosition::new(at[0], at[1]));
    let win = el.create_window(w.with_min_inner_size(PhysicalSize::new(480, 320)).with_visible(false)).unwrap();
    let frame = Frame::over(&win).expect("a window of Windows has a frame");
    (win, frame)
}
fn work(win: &Window) -> [i32; 4] {
    let mut s = Screen { size: size_of::<Screen>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromWindow(hwnd(win), NEAREST), &mut s) };
    [s.work.left, s.work.top, s.work.right, s.work.bottom]
}
fn press_large(win: &Window) {
    unsafe {
        SendMessageW(hwnd(win), NCLBUTTONDOWN, HTMAXBUTTON as usize, 0);
        SendMessageW(hwnd(win), NCLBUTTONUP, HTMAXBUTTON as usize, 0);
    }
}

impl Try {
    fn begin(&mut self, el: &ActiveEventLoop) {
        let (win, frame) = open(el, ASKED, [60, 50]);
        assert_eq!(win.inner_size(), ASKED, "the picture has the size that was asked for");
        win.set_visible(true);
        assert_eq!(win.inner_size(), ASKED);
        let k = win.scale_factor() as f32;
        let px = |v: f32| (v * k).round() as i32;
        let [left, top, right, _] = inner(&win);
        let [out_left, out_top, out_right, out_bottom] = outer(&win);
        assert_eq!(top, out_top, "nothing of the bar of Windows is left");
        assert!(left > out_left && right < out_right, "the edges for resizing stay");
        assert_eq!(hit(&win, left + 20, top + px(20.0)), HTCAPTION, "before the first picture the bar already moves");
        let free = vec![Rangef::new(200.0, 300.0)];
        frame.tell(&Bar { own: true, high: 38.0, free, ..Default::default() }, k, false);
        let low = top + px(20.0);
        for (x, y, wanted) in [
            (left + px(250.0), low, HTCAPTION),
            (left + px(100.0), low, HTCLIENT),
            (left + px(250.0), top + px(60.0), HTCLIENT),
            (right - px(20.0), low, HTCLIENT),
            (right - px(70.0), low, HTMAXBUTTON),
            (right - px(110.0), low, HTCLIENT),
            (left + px(250.0), top + 1, HTTOP),
            (left + 1, top + 1, HTTOPLEFT),
            (right - 2, top + 1, HTTOPRIGHT),
            (out_left + 1, top + 200, 10),
            (out_right - 2, top + 200, 11),
            (left + 200, out_bottom - 2, 15),
        ] {
            assert_eq!(hit(&win, x, y), wanted, "{} {}", x - left, y - top);
        }
        frame.tell(&Bar { own: true, high: 38.0, ..Default::default() }, k, true);
        assert_eq!(hit(&win, right - px(70.0), low), HTCLIENT, "a caught mouse belongs to the game");
        frame.tell(&Bar { own: true, high: 38.0, ..Default::default() }, k, false);
        unsafe { SendMessageW(hwnd(&win), NCMOUSEMOVE, HTMAXBUTTON as usize, 0) };
        assert_eq!((frame.hot(), frame.stirred(), frame.stirred()), (Some(false), true, false));
        unsafe { SendMessageW(hwnd(&win), NCMOUSELEAVE, 0, 0) };
        assert_eq!(frame.hot(), None);
        self.before = outer(&win);
        press_large(&win);
        self.win = Some((win, frame));
    }
    fn next(&mut self, el: &ActiveEventLoop) {
        let Some((win, _)) = &self.win else { return };
        let is_large = win.is_maximized();
        match self.step {
            0 if is_large => {
                let (now, free) = (inner(win), work(win));
                let fits = now.iter().zip(free).all(|(a, b)| (a - b).abs() <= 2);
                assert!(fits, "large it fills {now:?}, free are {free:?}");
                assert_eq!(hit(win, now[0] + 2, now[1]), HTCLIENT);
                assert_eq!(hit(win, now[2] - (70.0 * win.scale_factor()) as i32, now[1]), HTMAXBUTTON);
                press_large(win);
            }
            1 if !is_large => {
                assert_eq!(outer(win), self.before, "the same button brings the old size back");
                let wide = unsafe { SendMessageW(hwnd(win), SYSCOMMAND, 0xf060, 0) };
                assert_eq!(wide, 0);
            }
            2 if self.closed == 1 => {
                let (size, at) = (win.inner_size(), win.outer_position().unwrap());
                let (again, _frame) = open(el, size, [at.x, at.y]);
                assert_eq!(outer(&again), self.before, "a window comes back where it was");
                again.set_maximized(true);
                again.set_visible(true);
                let (now, free) = (inner(&again), work(&again));
                assert!(now.iter().zip(free).all(|(a, b)| (a - b).abs() <= 2), "opened large: {now:?} {free:?}");
                again.set_maximized(false);
                assert_eq!(outer(&again), self.before, "a window opened large knows its small size");
                return el.exit();
            }
            _ => return assert!(self.since.elapsed() < Duration::from_secs(20), "step {} hangs", self.step),
        }
        self.step += 1;
    }
}
impl ApplicationHandler for Try {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        self.begin(el);
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        self.closed += matches!(e, WindowEvent::CloseRequested) as u32;
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(20)));
        self.next(el);
    }
}

#[test]
fn a_window_with_our_bar_behaves_like_every_other() {
    let ev = EventLoop::builder().with_any_thread(true).build().unwrap();
    let mut t = Try { win: None, step: 0, before: [0; 4], since: Instant::now(), closed: 0 };
    ev.run_app(&mut t).unwrap();
    assert_eq!(t.step, 2);
}
