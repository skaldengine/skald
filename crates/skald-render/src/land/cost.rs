use skald_gpu::Waits;
use skald_work::Clock;
use std::{
    fmt::{Display, Formatter, Result},
    time::Duration,
};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Took {
    pub time: Duration,
    pub work: Duration,
}
impl Took {
    fn add(&mut self, t: Took) {
        (self.time, self.work) = (self.time + t.time, self.work + t.work);
    }
    fn still(self) -> Duration {
        self.time.saturating_sub(self.work)
    }
}
pub struct Watch([u64; 2]);
impl Watch {
    pub fn new() -> Self {
        Self([Clock::Wall.now(), Clock::Cpu.now()])
    }
    pub fn took(&self) -> Took {
        let since = |c: Clock, t: u64| Duration::from_nanos(c.now().saturating_sub(t));
        Took { time: since(Clock::Wall, self.0[0]), work: since(Clock::Cpu, self.0[1]) }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Cost {
    pub threads: usize,
    pub tiles: usize,
    pub making: Took,
    pub uploads: usize,
    pub sending: Took,
    pub card: Waits,
}
impl Cost {
    pub fn made(&mut self, t: Took) {
        self.tiles += 1;
        self.making.add(t);
    }
    pub fn sent(&mut self, t: Took, card: Waits) {
        self.uploads += 1;
        self.sending.add(t);
        self.card.times += card.times;
        self.card.all += card.all;
        self.card.longest = self.card.longest.max(card.longest);
    }
}
impl Display for Cost {
    fn fmt(&self, f: &mut Formatter) -> Result {
        let s = |t: Duration| format!("{:.2} s", t.as_secs_f32());
        let (making, sending) = (self.making, self.sending);
        write!(
            f,
            "{} threads computed {} pieces in {} together and were held up by other work of the computer for {} of it. \
             {} uploads took {}: {} until the graphics card had answered {} times, at most {} at once, and {} for the \
             driver or other work of the computer",
            self.threads,
            self.tiles,
            s(making.time),
            s(making.still()),
            self.uploads,
            s(sending.time),
            s(self.card.all),
            self.card.times,
            s(self.card.longest),
            s(sending.still().saturating_sub(self.card.all)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_tells_the_processor_from_the_card() {
        let ms = Duration::from_millis;
        let took = |time, work| Took { time: ms(time), work: ms(work) };
        let mut c = Cost { threads: 5, ..Cost::default() };
        c.made(took(3000, 1000));
        c.made(took(1000, 500));
        c.sent(took(4000, 200), Waits { times: 3, all: ms(3000), longest: ms(1500) });
        c.sent(took(1000, 100), Waits { times: 2, all: ms(500), longest: ms(400) });
        let text = c.to_string();
        for part in [
            "5 threads computed 2 pieces in 4.00 s together",
            "for 2.50 s of it",
            "2 uploads took 5.00 s: 3.50 s until the graphics card had answered 5 times, at most 1.50 s at once",
            "and 1.20 s for the driver",
        ] {
            assert!(text.contains(part), "{text}");
        }
    }
    #[test]
    fn a_thread_that_stands_still_is_not_at_work() {
        let w = Watch::new();
        std::thread::sleep(Duration::from_millis(40));
        let t = w.took();
        assert!(t.time >= Duration::from_millis(38) && t.still() > Duration::from_millis(20), "{t:?}");
    }
}
