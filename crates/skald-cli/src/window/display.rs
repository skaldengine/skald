//! Fenster nach den Einstellungen: Modus, Bildschirm, Auflösung, Bildschirmtakt, HDR.
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use skald_core::settings::{Desk, Machine, Pick, Settings};
use skald_gpu::{Swapchain, Sync};
use skald_render::Renderer;
use std::{collections::BTreeSet, sync::Arc};
use winit::{
    dpi::PhysicalSize,
    monitor::MonitorHandle,
    window::{Fullscreen, Window},
};

/// Was davon zuletzt galt
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Display {
    mode: String,
    monitor: String,
    size: Option<[u32; 2]>,
}
impl Display {
    pub fn of(s: &Settings) -> Self {
        let t = |k: &str| s.get(k).text().to_string();
        Self { mode: t("display.mode"), monitor: t("display.monitor"), size: parse(&t("display.resolution")) }
    }
    /// Fenster umstellen, wenn sich etwas geändert hat
    pub fn show(&mut self, want: Self, w: &Window) {
        if *self == want {
            return;
        }
        let m = find(w, &want.monitor);
        match (&want.mode[..], m) {
            ("exclusive", Some(m)) if can_switch(w) => {
                let size = want.size.unwrap_or_else(|| m.size().into());
                // Die schnellste Betriebsart in dieser Größe
                let all = m.video_modes().filter(|v| <[u32; 2]>::from(v.size()) == size);
                match all.max_by_key(|v| (v.bit_depth(), v.refresh_rate_millihertz())) {
                    Some(v) => w.set_fullscreen(Some(Fullscreen::Exclusive(v))),
                    None => w.set_fullscreen(Some(Fullscreen::Borderless(Some(m)))),
                }
            }
            ("borderless" | "exclusive", m) => w.set_fullscreen(Some(Fullscreen::Borderless(m))),
            (_, m) => {
                w.set_fullscreen(None);
                if want.monitor != self.monitor
                    && let Some(m) = m
                {
                    let p = m.position();
                    w.set_outer_position(winit::dpi::PhysicalPosition::new(p.x + 60, p.y + 60));
                }
                if let Some([x, y]) = want.size.filter(|s| Some(*s) != self.size || self.mode != "window") {
                    let _ = w.request_inner_size(PhysicalSize::new(x, y));
                }
            }
        }
        *self = want;
    }
    /// Größe des fertigen Bildes: im Vollbild darf es kleiner sein als der Bildschirm
    pub fn output(&self, window: [u32; 2]) -> [u32; 2] {
        match self.size {
            Some([w, h]) if self.mode != "window" && window[1] > 0 && h < window[1] => {
                // Seitenverhältnis des Bildschirms behalten, sonst wäre alles verzerrt
                [((h as f32 * window[0] as f32 / window[1] as f32) as u32).max(w.min(16)), h]
            }
            _ => window,
        }
    }
}
/// Unter Wayland stellt kein Programm den Bildschirm um, dort bleibt nur randlos
fn can_switch(w: &Window) -> bool {
    !matches!(w.window_handle().map(|h| h.as_raw()), Ok(RawWindowHandle::Wayland(_)))
}
/// Name eines Bildschirms in den Einstellungen
fn name(m: &MonitorHandle) -> String {
    m.name().unwrap_or_else(|| format!("{};{}", m.position().x, m.position().y))
}
fn find(w: &Window, want: &str) -> Option<MonitorHandle> {
    w.available_monitors().find(|m| name(m) == want).or_else(|| w.current_monitor()).or_else(|| w.primary_monitor())
}
fn parse(t: &str) -> Option<[u32; 2]> {
    let (w, h) = t.split_once('x')?;
    Some([w.parse().ok()?, h.parse().ok()?]).filter(|s| s[0] >= 320 && s[1] >= 200)
}
/// Takt und Farbraum. Rückgabe: Die Bilder des Fensters müssen neu angelegt werden
pub fn tune(swap: &mut Swapchain, s: &Settings, vsync: bool) -> bool {
    let sync = match s.get("display.vsync").text() {
        _ if !vsync => Sync::Fast,
        "off" => Sync::Off,
        "adaptive" => Sync::Adaptive,
        "fast" => Sync::Fast,
        _ => Sync::On,
    };
    let hdr = s.get("picture.hdr").on();
    let new = (sync, hdr) != (swap.sync, swap.want_hdr);
    (swap.sync, swap.want_hdr) = (sync, hdr);
    new
}

/// Alles, was dieser Rechner zur Auswahl stellt
pub fn survey(w: &Window, swap: &Swapchain, r: &Renderer, old: &Machine) -> Machine {
    let mut m = Machine { card: r.gpu.limits.name.clone(), keys: crate::keys::keyboard_names(), ..old.clone() };
    m.lists.insert("monitors".into(), monitors(w));
    m.lists.insert("resolutions".into(), resolutions(w));
    m.can = BTreeSet::new();
    if swap.can_hdr {
        m.can.insert("hdr".into());
    }
    m
}
fn monitors(w: &Window) -> Vec<Pick> {
    let one = |(k, m): (usize, MonitorHandle)| {
        let (z, hz) = (m.size(), m.refresh_rate_millihertz().unwrap_or(0) as f32 / 1000.0);
        Pick::new(name(&m), format!("{}: {}×{}, {hz:.0} Hz", k + 1, z.width, z.height))
    };
    std::iter::once(Pick::auto()).chain(w.available_monitors().enumerate().map(one)).collect()
}
fn resolutions(w: &Window) -> Vec<Pick> {
    let mut all: Vec<[u32; 2]> =
        w.current_monitor().iter().flat_map(|m| m.video_modes()).map(|v| v.size().into()).collect();
    all.retain(|s| s[1] >= 720);
    all.sort_by(|a, b| b.cmp(a));
    all.dedup();
    let one = |[w, h]: [u32; 2]| Pick::new(format!("{w}x{h}"), format!("{w} × {h}"));
    let own = Pick::both("auto", "Same as the screen", "Wie der Bildschirm");
    std::iter::once(own).chain(all.into_iter().map(one)).collect()
}
/// Hochskalierer mit den Stufen des gewählten. Fehlt etwas auf dieser Karte, steht der Grund dabei
pub fn upscalers(m: &mut Machine, r: &Renderer, d: &Desk) {
    let picks = r.upscalers.iter().map(|u| Pick { missing: u.missing.clone(), ..Pick::new(&u.id[..], &u.label[..]) });
    m.lists.insert("upscalers".into(), picks.collect());
    let own = d.settings.get("graphics.upscaler");
    let Some(u) = r.upscalers.iter().find(|u| u.id == own.text()).or(r.upscalers.first()) else { return };
    let word = |n: &str, s: f32| {
        let (en, de) = match n {
            "native" => ("Native", "Nativ"),
            "quality" => ("Quality", "Qualität"),
            "balanced" => ("Balanced", "Ausgewogen"),
            "performance" => ("Performance", "Leistung"),
            "ultra" => ("Fastest", "Schnellste"),
            n => (n, n),
        };
        let p = (s * 100.0).round();
        Pick::both(n, &format!("{en}, {p} %"), &format!("{de}, {p} %"))
    };
    let mut modes = vec![Pick::auto()];
    modes.extend(u.modes.iter().map(|(n, s)| word(n, *s)));
    modes.push(Pick::both("custom", "Custom", "Eigene"));
    m.lists.insert("upscale_modes".into(), modes);
    let mut frames = vec![Pick::both("0", "Off", "Aus")];
    frames.extend(u.frames.iter().map(|n| Pick::new(n.to_string(), format!("{}×", n + 1))));
    m.lists.insert("frames".into(), frames);
}
/// Neue Listen dem Spiel zeigen
pub fn publish(m: Machine, a: &mut Desk, w: &mut Desk) {
    let m = Arc::new(m);
    (a.machine, w.machine) = (m.clone(), m);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_pictures_keep_the_shape_of_the_screen() {
        let mut s = Settings::builtin();
        s.set("display.resolution", "1280x720".into()).unwrap();
        let d = Display::of(&s);
        assert_eq!((d.output([2560, 1440]), d.output([3440, 1440])), ([1280, 720], [1720, 720]));
        assert_eq!(d.output([1280, 700]), [1280, 700]);
        s.set("display.mode", "window".into()).unwrap();
        assert_eq!(Display::of(&s).output([2560, 1440]), [2560, 1440]);
        assert_eq!((parse("auto"), parse("12x9"), parse("axb")), (None, None, None));
    }
}
