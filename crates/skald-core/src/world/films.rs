use skald_packages::Packages;
use skald_render::Sheet;
use skald_sound::{RATE, clip::KINDS};
use skald_video::{Film as File, KIND, Player};
use std::{
    collections::BTreeMap,
    mem::take,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
};

const CALM: f64 = 0.2;
const JUMP: f64 = 0.15;
const LONGEST: f32 = 5.0;

pub struct How {
    pub paused: bool,
    pub vol: f32,
    pub bus: String,
}
pub struct Sound {
    pub file: PathBuf,
    pub vol: f32,
    pub bus: String,
    pub begun: bool,
    pub heard: Arc<AtomicU64>,
    last: u64,
}
#[derive(Default)]
pub struct Film {
    pub sheet: Option<Arc<Sheet>>,
    pub sound: Option<Sound>,
    pub at: f64,
    pub secs: f64,
    pub paused: bool,
    pub ended: bool,
    pub failed: Option<String>,
    player: Option<Player>,
    drift: f64,
    drawn: bool,
    faulty: bool,
}
#[derive(Default)]
pub struct Films {
    packs: Packages,
    all: BTreeMap<String, Film>,
}

impl Film {
    fn open(packs: &Packages, name: &str) -> Self {
        let file = |kind: &str| packs.path(&format!("videos/{name}.{kind}"));
        let film = match file(KIND).map_err(Into::into).and_then(|p| File::open(&p)) {
            Ok(f) => f,
            Err(e) => {
                let why = format!("{e:#}");
                log::warn!("ui:video: {why}");
                return Self { failed: Some(why), ended: true, ..Default::default() };
            }
        };
        let sound = KINDS.iter().filter_map(|k| file(k).ok()).find(|p| skald_files::exists(p)).map(|file| Sound {
            file,
            vol: 1.0,
            bus: String::new(),
            begun: false,
            heard: Arc::default(),
            last: 0,
        });
        let (sheet, secs) = (Some(Arc::new(Sheet::empty(film.size, 4))), film.secs());
        Self { sheet, sound, secs, player: Some(Player::new(film)), ..Default::default() }
    }
    pub fn is_playing(&self) -> bool {
        !self.paused && !self.ended
    }
    fn step(&mut self, dt: f64) {
        if self.at >= self.secs {
            self.ended = true;
        } else if !self.paused {
            self.at = (self.at + dt).min(self.secs);
        }
        let Some(s) = self.sound.as_mut().filter(|_| !self.paused) else { return };
        let heard = s.heard.load(Relaxed);
        if heard != s.last {
            s.last = heard;
            let off = heard as f64 / f64::from(RATE) - self.at;
            let far = (off - self.drift).abs() > JUMP;
            self.drift = if far { off } else { self.drift + (off - self.drift) * CALM };
        }
    }
    fn show(&mut self, name: &str, exact: bool) {
        let (Some(p), Some(s)) = (&mut self.player, &self.sheet) else { return };
        let over = self.at >= self.secs;
        let n = match exact {
            _ if over => p.film().count() - 1,
            true => p.film().number(self.at),
            false => p.film().number(self.at + self.drift),
        };
        if let Some(px) = p.show(n, exact || over) {
            p.give_back(s.swap(px));
        }
        if let Some(why) = p.fault().filter(|_| !std::mem::replace(&mut self.faulty, true)) {
            log::warn!("videos/{name}.{KIND}: {why}");
        }
    }
}
impl Films {
    pub fn new(packs: Packages) -> Self {
        Self { packs, all: BTreeMap::new() }
    }
    pub fn begin(&mut self) {
        self.all.retain(|_, f| take(&mut f.drawn));
    }
    pub fn step(&mut self, dt: f32) {
        self.all.values_mut().for_each(|f| f.step(dt.clamp(0.0, LONGEST).into()));
    }
    pub fn draw(&mut self, name: &str, how: How) -> &Film {
        if !self.all.contains_key(name) {
            self.all.insert(name.into(), Film::open(&self.packs, name));
        }
        let f = self.all.entry(name.into()).or_default();
        (f.drawn, f.paused) = (true, how.paused);
        if let Some(s) = &mut f.sound {
            (s.vol, s.bus) = (how.vol.max(0.0), how.bus);
        }
        f
    }
    pub fn get(&self, name: &str) -> Option<&Film> {
        self.all.get(name)
    }
    pub fn stop(&mut self, name: &str) {
        if let Some(f) = self.all.get_mut(name) {
            (f.player, f.sheet, f.sound, f.ended) = (None, None, None, true);
        }
    }
    pub fn show(&mut self, exact: bool) {
        self.all.iter_mut().for_each(|(name, f)| f.show(name, exact));
    }
    pub fn sounds(&mut self) -> impl Iterator<Item = (&String, &mut Sound, f64, bool)> {
        self.all.iter_mut().filter_map(|(n, f)| Some((n, f.sound.as_mut()?, f.at, f.paused)))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::{fs, path::Path};

    pub fn game(name: &str, sound: bool) -> Packages {
        let game = std::env::temp_dir().join(format!("skald-film-{name}-{}", std::process::id()));
        let videos = game.join("videos");
        fs::create_dir_all(&videos).unwrap();
        let three = Path::new(env!("CARGO_MANIFEST_DIR")).join("../skald-video/tests/files/three.avi");
        fs::copy(three, videos.join("three.avi")).unwrap();
        fs::write(videos.join("coded.avi"), b"\0\0\0\x20ftypisom").unwrap();
        fs::write(videos.join("raw.mp4"), b"").unwrap();
        if sound {
            let tone: Vec<f32> = (0..24000).map(|i| 0.3 * (i as f32 * 0.06).sin()).collect();
            skald_sound::clip::save(&videos.join("three.wav"), &tone, 1).unwrap();
        }
        Packages { game, ..Default::default() }
    }
    pub fn plain() -> How {
        How { paused: false, vol: 1.0, bus: "master".into() }
    }
    fn grey(f: &Films) -> i32 {
        let s = f.get("three").unwrap().sheet.clone().unwrap();
        let i = s.lock();
        i32::from(i.px[(28 * 64 + 50) * 4])
    }

    #[test]
    fn a_film_shows_the_picture_of_its_time_and_ends_after_the_last_one() {
        let packs = game("time", false);
        let mut f = Films::new(packs.clone());
        let mut ticks = 0;
        while !f.draw("three", plain()).ended {
            f.show(true);
            let wanted = (ticks / 2).min(11) * 20;
            assert!((grey(&f) - wanted).abs() <= 4, "{ticks}: {} instead of {wanted}", grey(&f));
            f.begin();
            f.step(1.0 / 60.0);
            ticks += 1;
        }
        assert_eq!(ticks, 25, "24 ticks of film and one in which the last picture was on the screen");
        assert_eq!(f.get("three").unwrap().at, 0.4);
        fs::remove_dir_all(packs.game).unwrap();
    }
    #[test]
    fn a_long_hitch_does_not_swallow_the_last_picture() {
        let packs = game("hitch", false);
        let mut f = Films::new(packs.clone());
        f.draw("three", plain());
        f.step(3.0);
        assert!(!f.draw("three", plain()).ended);
        f.show(false);
        assert!((grey(&f) - 220).abs() <= 4);
        f.step(0.01);
        assert!(f.draw("three", plain()).ended);
        fs::remove_dir_all(packs.game).unwrap();
    }
    #[test]
    fn what_rests_stays_and_what_is_not_drawn_or_stopped_gives_its_memory_back() {
        let packs = game("rest", false);
        let mut f = Films::new(packs.clone());
        f.draw("three", plain());
        f.step(0.1);
        f.draw("three", How { paused: true, ..plain() });
        f.step(0.1);
        let film = f.get("three").unwrap();
        assert!((film.at - 0.1).abs() < 1e-6 && !film.is_playing() && !film.ended);
        f.stop("three");
        let film = f.draw("three", plain());
        assert!(film.ended && film.sheet.is_none() && film.failed.is_none());
        f.begin();
        assert!(f.get("three").is_some());
        f.begin();
        assert!(f.get("three").is_none());
        assert!(!f.draw("three", plain()).ended, "then it starts from the beginning");
        fs::remove_dir_all(packs.game).unwrap();
    }
    #[test]
    fn a_film_that_cannot_be_played_says_why_and_is_over_at_once() {
        let packs = game("wrong", false);
        let mut f = Films::new(packs.clone());
        for (name, word) in [("none", "has no film 'none'"), ("raw", "skald video videos/raw.mp4"), ("coded", "no AVI")]
        {
            let film = f.draw(name, plain());
            assert!(film.ended && film.failed.as_ref().is_some_and(|m| m.contains(word)), "{:?}", film.failed);
        }
        f.step(0.1);
        f.show(true);
        fs::remove_dir_all(packs.game).unwrap();
    }
    #[test]
    fn the_picture_follows_the_sound() {
        let packs = game("sound", true);
        let mut f = Films::new(packs.clone());
        f.draw("three", plain());
        f.step(0.05);
        let s = f.sounds().next().unwrap().1;
        s.heard.store(u64::from(RATE) / 4, Relaxed);
        f.step(0.0);
        f.show(false);
        assert!((grey(&f) - 140).abs() <= 4, "the sound is at 0.25 s, so picture 7 of 12 is right: {}", grey(&f));
        f.show(true);
        assert!((grey(&f) - 20).abs() <= 4, "a recording follows the time of the game: {}", grey(&f));
        fs::remove_dir_all(packs.game).unwrap();
    }
}
