//! Zusammen spielen im Editor: Server und Mitspieler sind lauter ganze Spiele in diesem Programm, eines davon ist im
//! Bild. In dessen Platz liegt so lange die stille Szene des Editors.
use super::{desk::Desk, play::know};
use crate::{engine::Eye, net::Weather, session::Session};
use anyhow::{Context, Result};
use skald_core::{
    input::Input,
    net::{Party, PartyOpts, Turn},
};
use skald_editor::{
    Editor,
    play::Mode,
    together::{Round, SAME, STILL, Seat, Wish},
};
use skald_gpu::Swapchain;
use skald_render::Overlay;
use std::{mem::swap, sync::atomic::Ordering, time::Instant};

pub struct Together {
    party: Party,
    o: PartyOpts,
    wish: Wish,
    shown: usize,
    /// Leitung, die gerade gilt
    line: String,
    /// Letzte Messung: wann, und Kilobyte je Platz bis dahin
    kb: (f32, Vec<[f64; 2]>),
}

impl Together {
    /// Server und der erste Mitspieler, die anderen kommen Bild für Bild dazu
    pub fn begin(s: &mut Session, ed: &mut Editor, wish: Wish) -> Result<Self> {
        let w = Weather::parse(&wish.line)?;
        let players = if wish.players == 0 { w.players } else { wish.players };
        let bot = Some(wish.others.clone()).filter(|b| b != STILL && b != SAME);
        let mut o = PartyOpts {
            scene: ed.docs.scene.clone(),
            players: 1,
            watchers: 0,
            quality: w.quality(),
            seed: w.seed,
            bot,
            relay: false,
            world: None,
        };
        know(s, &o.scene)?;
        let mut party = Party::new(&s.e.a, &o)?;
        party.even();
        // Alle, die noch kommen, spielen mit. Wer über diese Zahl hinausgeht, sähe nur zu
        o.players = players;
        let line = wish.line.clone();
        let mut t = Self { party, o, wish: Wish { players, ..wish }, shown: 1, line, kb: Default::default() };
        // Wer zusieht, wie ein Testspieler spielt, will ihn überall sehen. Sonst sitzt am ersten Platz ein Mensch
        if ed.bots.watch.is_none() {
            t.party.guests[0].game.set_bot(&s.e.a, None)?;
        }
        s.e.swap(&mut t.party.guests[0].game)?;
        t.tell(s, ed);
        Ok(t)
    }
    /// Das Bild wieder der stillen Szene geben
    pub fn leave(mut self, s: &mut Session) -> Result<()> {
        s.e.swap(&mut self.party.member(self.shown).context("nobody is shown")?.game)
    }
    /// Einen anderen Platz zeigen
    fn show(&mut self, s: &mut Session, ed: &mut Editor, who: usize) -> Result<()> {
        if who == self.shown || self.party.member(who).is_none() {
            return Ok(());
        }
        let human = ed.bots.watch.is_none() && self.o.bot.is_some();
        self.home(s);
        for (k, bot) in [(self.shown, self.o.bot.as_deref()), (who, None)] {
            if human && k > 0 {
                self.party.guests[k - 1].game.set_bot(&s.e.a, bot)?;
            }
        }
        self.shown = who;
        s.e.swap(&mut self.party.member(who).unwrap().game)?;
        ed.enter_play(&s.e.game.world.borrow());
        s.e.game.world.borrow_mut().cut = true;
        Ok(())
    }
    /// Das gezeigte Spiel und die stille Szene tauschen die Plätze, ohne dass die Karte davon erfährt
    fn home(&mut self, s: &mut Session) {
        swap(&mut s.e.game, &mut self.party.member(self.shown).unwrap().game);
    }
    /// Ein Bild für alle
    fn step(&mut self, s: &mut Session, ed: &mut Editor, keys: Input) -> Result<()> {
        if self.line != ed.prefs.line && ed.bots.watch.is_none() {
            self.line.clone_from(&ed.prefs.line);
            self.o.quality = Weather::parse(&self.line)?.quality();
            self.party.weather(self.o.quality);
        }
        self.home(s);
        let r = if self.party.guests.len() < self.wish.players {
            let k = self.party.guests.len();
            self.party.enter(&s.e.a, &self.o, k).map(|_| self.party.even())
        } else {
            let turn = Turn { who: self.shown, keys, same: self.wish.others == SAME, out: s.e.size };
            self.party.turn(&s.e.a, &turn)
        };
        self.home(s);
        r?;
        s.e.ticked()
    }
    pub fn frame(
        &mut self,
        s: &mut Session,
        ed: &mut Editor,
        keys: Input,
        steps: &mut u32,
        swap: Option<&Swapchain>,
        top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        let step = *steps > 0;
        *steps = steps.saturating_sub(1);
        let t = Instant::now();
        let r = ed.together.look.take().map_or(Ok(()), |k| self.show(s, ed, k)).and_then(|_| {
            if s.error.is_some() || (ed.play.mode != Mode::Running && !step) {
                return Ok(());
            }
            self.step(s, ed, if step { Input { dt: 1.0 / 60.0, ..Default::default() } } else { keys })
        });
        if let Err(e) = r {
            log::error!("{e:#}");
            s.error = Some(format!("{e:#}"));
        }
        let cpu = t.elapsed().as_secs_f32() * 1000.0;
        let t = Instant::now();
        let stale = if top.is_some() { s.e.draw_with(swap, &Eye::default(), top)? } else { false };
        let waited = s.e.gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0;
        s.spent = [cpu, (t.elapsed().as_secs_f32() * 1000.0 - waited).max(0.0), waited];
        self.tell(s, ed);
        ed.play.time = self.party.seconds();
        ed.play.captured &= s.error.is_none();
        ed.play.error.clone_from(&s.error);
        Ok(stale)
    }
    /// Was die Oberfläche über die Runde zeigt
    fn tell(&mut self, s: &Session, ed: &mut Editor) {
        let now = self.party.seconds();
        let span = now - self.kb.0;
        let seats = &mut ed.together.round.get_or_insert(Round { seats: vec![], shown: 1, want: 0 });
        let n = self.party.guests.len() + 1;
        (seats.shown, seats.want) = (self.shown, self.wish.players);
        // Die Zahlen ändern sich so langsam, dass man sie lesen kann
        if seats.seats.len() == n && span < 0.5 {
            return;
        }
        seats.seats.resize(n, Seat::default());
        self.kb.1.resize(n, [0.0; 2]);
        for k in 0..n {
            let game = if k == self.shown { &s.e.game } else { &self.party.member(k).unwrap().game };
            let Some(all) = game.net.as_ref().map(|n| n.borrow_mut().stats()) else { continue };
            let get = |n: &str| all.iter().find(|s| s.0 == n).map_or(0.0, |s| s.1);
            let (kb, s) = ([get("got_kb"), get("sent_kb")], &mut seats.seats[k]);
            let old = std::mem::replace(&mut self.kb.1[k], kb);
            s.kb = [0, 1].map(|i| ((kb[i] - old[i]) as f32 / span.max(0.1)).max(0.0));
            (s.ping, s.loss, s.delay) = (get("ping") as f32, get("loss") as f32, get("delay") as f32);
            s.fixes = (get("corrections") + get("computed_again")) as u32;
        }
        self.kb.0 = now;
    }
}
impl Desk {
    pub(super) fn round(&mut self, w: Wish) -> Result<()> {
        let s = self.game.as_mut().context("the game is still loading")?;
        self.together = Some(Together::begin(s, &mut self.shell.ed, w)?);
        Ok(())
    }
    /// Skripte oder Figuren sind neu: dieselbe Runde von vorn
    pub(super) fn round_again(&mut self) {
        let (Some(t), Some(s)) = (self.together.take(), &mut self.game) else { return };
        let (wish, shown) = (t.wish.clone(), t.shown);
        s.error = None;
        let r = t.leave(s).and_then(|_| self.round(wish));
        if self.tell(r) {
            self.shell.ed.enter_play(&self.game.as_ref().unwrap().e.game.world.borrow());
            self.shell.ed.together.look = Some(shown);
        } else {
            self.stop();
        }
    }
}
