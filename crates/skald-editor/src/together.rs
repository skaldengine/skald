//! Zusammen spielen im Editor: Server und Mitspieler rechnen alle hier, verbunden über eine gerechnete Leitung. Man
//! sitzt bei einem von ihnen und wechselt, wann man will.
use crate::{
    action::Action,
    bots::list,
    editor::Cx,
    theme::{self, icons},
};
use egui::{
    Align, Color32, Layout, PopupCloseBehavior, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    containers::menu::{MenuButton, MenuConfig},
    pos2, vec2,
};
use skald_core::net::Rules;

/// Leitungen zur Auswahl. Der Text ist derselbe wie hinter `-- net:` in einem Testspieler
pub const LINES: [(&str, &str, &str); 4] = [
    ("Same house", "delay=4 jitter=1", "4 ms there and back, nothing gets lost"),
    ("Same country", "delay=50 jitter=8 loss=0.5", "50 ms, one packet in 200 is lost"),
    ("Across the ocean", "delay=160 jitter=20 loss=1.5", "160 ms, uneven"),
    ("Bad mobile line", "delay=220 jitter=70 loss=8 reorder=3", "220 ms, very uneven, one packet in 12 is lost"),
];
/// Was die anderen tun, sonst steht hier der Name eines Testspielers
pub const STILL: &str = "stand";
pub const SAME: &str = "same";

/// Zahlen eines Platzes. Der erste ist der Server
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Seat {
    pub ping: f32,
    /// Verlorene Pakete, Anteil
    pub loss: f32,
    /// kB je Sekunde herein und hinaus
    pub kb: [f32; 2],
    /// So weit in der Vergangenheit sieht er die anderen, Millisekunden
    pub delay: f32,
    /// Berichtigungen seit dem Anfang
    pub fixes: u32,
}
pub struct Round {
    pub seats: Vec<Seat>,
    /// Wer zu sehen ist und die Tasten bekommt
    pub shown: usize,
    /// So viele sollen es werden, der Server zählt nicht
    pub want: usize,
}
/// Wie gespielt werden soll
#[derive(Clone, Debug, PartialEq)]
pub struct Wish {
    pub players: usize,
    pub line: String,
    pub others: String,
}
#[derive(Default)]
pub struct Together {
    /// Es läuft eine Runde
    pub round: Option<Round>,
    /// Diesen Platz zeigen
    pub look: Option<usize>,
    /// Stand des Textes, für den die Zahl gilt: Mitspieler laut net.toml, 0 ohne die Datei
    most: Option<((u64, u64), usize)>,
}

/// Höchstens so viele spielen im Editor mit: Jeder rechnet ein ganzes Spiel
const MOST: usize = 8;

/// Mitspieler, die dieses Spiel erlaubt
fn most(cx: &mut Cx) -> usize {
    let r = cx.ed.stand();
    if let Some((_, n)) = cx.ed.together.most.filter(|m| m.0 == r) {
        return n;
    }
    let Some(l) = &cx.live else { return 0 };
    let rules = l.a.text("net.toml").and_then(|t| Rules::with_packages(&t, &l.a.packs));
    let n = rules.map_or(0, |r| r.desc.players.min(MOST));
    cx.ed.together.most = Some((r, n));
    n
}
/// Vor dem Start: Spielen mehrere, und wie?
pub fn wish(cx: &mut Cx) -> Option<Wish> {
    if let Some(name) = cx.ed.bots.watch.clone() {
        // Ein Testspieler sagt selbst, wie viele er braucht
        let net = list::all(cx).into_iter().find(|b| b.name == name)?.net?;
        return Some(Wish { players: 0, line: net, others: name });
    }
    let p = &cx.ed.prefs;
    let w = Wish { players: p.players, line: p.line.clone(), others: p.others.clone() };
    let n = w.players.min(most(cx));
    (n > 1).then_some(Wish { players: n, ..w })
}

pub const ACTIONS: &[Action] = &[Action::new("play.next_player", "Look at the next player", "F9", |cx| {
    if let Some(r) = &cx.ed.together.round {
        cx.ed.together.look = Some((r.shown + 1) % r.seats.len().max(1));
    }
})
.icon(icons::USER_SWITCH)
.menu("Play")
.when(|cx| cx.ed.together.round.is_some())];

/// Knopf neben den Spielknöpfen: wie viele, an welcher Leitung, und wer die anderen spielt
pub fn button(ui: &mut Ui, cx: &mut Cx) {
    let n = cx.ed.prefs.players.clamp(1, most(cx).max(1));
    let ink = if n > 1 { theme::ACCENT } else { theme::TEXT };
    let text = RichText::new(format!("{} {n}", icons::USERS)).size(13.0).color(ink);
    ui.add_enabled_ui(!cx.ed.play.on() && cx.live.is_some(), |ui| {
        // Hier stellt man mehreres auf einmal ein
        let stay = MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        let r = MenuButton::new(text).config(stay).ui(ui, |ui| choose(ui, cx)).0;
        crate::named::Named::named(&r, egui::Role::Button, &format!("Players: {n}"));
        r.on_hover_text(if n > 1 { format!("{n} players") } else { "Players".into() });
    });
}
fn choose(ui: &mut Ui, cx: &mut Cx) {
    ui.set_width(290.0);
    let most = most(cx);
    if most < 2 {
        ui.label("This game is for one player.");
        ui.label(RichText::new("With a file net.toml, several play together, also here in the editor.").weak());
        ui.add_space(4.0);
        if ui.button(format!("{}  How it works", icons::BOOK_OPEN)).clicked() {
            cx.ed.explain("networking");
            ui.close();
        }
        return;
    }
    head(ui, "Players");
    ui.horizontal(|ui| {
        for n in 1..=most {
            if ui.selectable_label(cx.ed.prefs.players.clamp(1, most) == n, format!(" {n} ")).clicked() {
                cx.ed.prefs.players = n;
            }
        }
    });
    ui.add_enabled_ui(cx.ed.prefs.players > 1, |ui| {
        head(ui, "Line between them");
        lines(ui, &mut cx.ed.prefs.line);
        head(ui, "The other players");
        let scene = cx.ed.docs.scene.clone();
        let bots = list::all(cx).into_iter().filter(|b| b.net.is_some() && b.scene.as_ref() == Some(&scene));
        let bots: Vec<_> = bots.map(|b| (b.name.clone(), format!("{}  Bot {}", icons::ROBOT, b.name))).collect();
        let own = [(STILL, format!("{}  stand still", icons::USER)), (SAME, format!("{}  do what I do", icons::USERS))];
        for (id, text) in own.map(|(i, t)| (i.to_string(), t)).into_iter().chain(bots) {
            if ui.selectable_label(cx.ed.prefs.others == id, text).clicked() {
                cx.ed.prefs.others = id;
            }
        }
    });
}
fn head(ui: &mut Ui, t: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
}
/// Rückgabe: eine andere gewählt
fn lines(ui: &mut Ui, now: &mut String) -> bool {
    let mut new = false;
    for (name, line, about) in LINES {
        if ui.selectable_label(now == line, format!("{}  {name}", icons::WIFI_HIGH)).on_hover_text(about).clicked() {
            (*now, new) = (line.into(), true);
        }
    }
    new
}

/// Über dem laufenden Spiel: wer mitspielt und wessen Bild man sieht
pub fn seats(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let Some(round) = cx.ed.together.round.take() else { return };
    let (n, shown) = (round.seats.len(), round.shown);
    // Wer spielt, soll nur das Spiel sehen
    if !cx.ed.play.captured {
        let size = vec2((58.0 + n as f32 * 82.0 + 40.0).min(r.width() - 24.0), 34.0);
        let at = Rect::from_min_size(pos2(r.center().x - size.x / 2.0, r.top() + 10.0), size);
        let line = Stroke::new(1.0, theme::LINE);
        ui.painter().rect(at, 8.0, theme::POPUP.gamma_multiply(0.96), line, StrokeKind::Inside);
        // Klicks zwischen die Knöpfe gehören nicht dem Spiel
        ui.interact(at, ui.scope_id().with("seats"), Sense::click_and_drag());
        let row = UiBuilder::new().max_rect(at.shrink2(vec2(6.0, 4.0))).layout(Layout::left_to_right(Align::Center));
        let mut ui = ui.new_child(row);
        ScrollArea::horizontal().show(&mut ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for (k, s) in round.seats.iter().enumerate() {
                    if seat(ui, k, s, k == shown) {
                        cx.ed.together.look = Some(k);
                    }
                }
                if n <= round.want {
                    ui.spinner();
                    ui.ctx().request_repaint();
                }
                let w = &mut ui.visuals_mut().widgets.inactive;
                (w.weak_bg_fill, w.bg_stroke) = (Color32::TRANSPARENT, Stroke::NONE);
                let more = ui.menu_button(icons::WIFI_HIGH, |ui| {
                    ui.set_width(200.0);
                    if lines(ui, &mut cx.ed.prefs.line) {
                        ui.close();
                    }
                });
                crate::named::Named::named(&more.response, egui::Role::Button, "The line of all players");
                more.response.on_hover_text("The line of all players");
            });
        });
    }
    cx.ed.together.round = Some(round);
}
fn seat(ui: &mut Ui, k: usize, s: &Seat, on: bool) -> bool {
    let (icon, name) = if k == 0 { (icons::HARD_DRIVES, "Server".into()) } else { (icons::USER, k.to_string()) };
    let slow = if k > 0 { format!("  {:.0} ms", s.ping) } else { String::new() };
    let ink = match s.ping {
        _ if on => theme::BRIGHT,
        p if p > 180.0 => theme::BAD,
        p if p > 90.0 => theme::WARN,
        _ => theme::TEXT,
    };
    let text = RichText::new(format!("{icon} {name}{slow}")).size(12.0).color(ink);
    let r = ui.add_sized(vec2(79.0, 24.0), egui::Button::selectable(on, text));
    let tip =
        if k == 0 { "What the server knows. It decides, all others are sent what they may see".into() } else { tip(s) };
    r.on_hover_text(tip).clicked()
}
fn tip(s: &Seat) -> String {
    let lost = format!("Lost packets: {:.1} %", s.loss * 100.0);
    let rate = format!("Receives {:.1} kB/s, sends {:.1} kB/s", s.kb[0], s.kb[1]);
    format!(
        "Ping {:.0} ms\nSees others {:.0} ms in the past\nCorrected by the server: {} times\n{lost}\n{rate}",
        s.ping, s.delay, s.fixes
    )
}
/// Damit der Knopf in die obere Leiste passt
pub const WIDTH: f32 = 54.0;
/// Trennstrich davor
pub fn rule(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(9.0, 16.0), Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), Stroke::new(1.0, theme::LINE));
}
