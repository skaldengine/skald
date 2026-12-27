use super::{
    judge::{STEP, Seen},
    margin::Margin,
    old::OldMargin,
    planner::Planner,
};

const FRAME: i64 = 16_667;
const FRAMES: usize = 60 * 600;
const EXPECTED: [[usize; 2]; 6] = [[531, 1], [887, 2], [618, 2], [1258, 82], [325, 36], [79, 47]];

struct Dice(u32);
impl Dice {
    fn roll(&mut self) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i64
    }
}
fn random(d: &mut Dice) -> i64 {
    d.roll() % 3_000
}
fn long_tail(d: &mut Dice) -> i64 {
    let r = d.roll();
    r.trailing_zeros() as i64 * 1_000 + (r >> 16) % 1_000
}
fn rare(d: &mut Dice, one_in: i64) -> i64 {
    let r = d.roll();
    if r % one_in == 0 { 2_000 + d.roll() % 4_000 } else { 500 }
}

fn late_frames(delay: impl Fn(&mut Dice) -> i64) -> [usize; 2] {
    let (mut old, mut new, mut dice, mut late) = (OldMargin::default(), Margin::default(), Dice(1), [0; 2]);
    for _ in 0..FRAMES {
        let needed = delay(&mut dice);
        if needed > old.now() {
            late[0] += 1;
            old.late();
        } else {
            old.fine();
        }
        new.pass(FRAME);
        let margin = new.now();
        late[1] += (needed > margin) as usize;
        new.learn(if needed > margin { margin + STEP } else { needed });
    }
    late
}

#[test]
fn the_new_rule_is_late_less_often_whatever_the_delays_look_like() {
    let all = [
        late_frames(|_| 2_500),
        late_frames(|_| 3_500),
        late_frames(random),
        late_frames(long_tail),
        late_frames(|d| rare(d, 100)),
        late_frames(|d| rare(d, 500)),
    ];
    assert_eq!(all, EXPECTED);
}

fn play(planner: &mut Planner, seconds: i64, from: i64, delay: impl Fn(i64) -> i64) -> (usize, usize) {
    const CARD: i64 = 15_000;
    const WORK: i64 = 4_000;
    let (mut free, mut late, mut pauses) = (from, 0, 0);
    let mut seen = Seen::default();
    for k in 0..seconds * 60 {
        let nap = if planner.is_paused(free) {
            planner.forget();
            0
        } else {
            let now = Seen { now: free, free: (!seen.dry).then_some(free), ..seen };
            let (nap, pause) = planner.rest(now, CARD, WORK);
            pauses += pause.is_some() as usize;
            nap
        };
        let sent = free + nap + WORK + if nap > 0 { delay(k) } else { 0 };
        let done = free + CARD;
        seen = Seen { sent, dry: sent > done, ..Seen::default() };
        late += seen.dry as usize;
        free = done.max(sent);
    }
    (late, pauses)
}

fn gaps(card: impl Fn(i64) -> i64, delay: impl Fn(i64) -> i64) -> (usize, Vec<i64>) {
    const WORK: i64 = 2_600;
    let mut planner = Planner::new(false);
    let (mut free, mut late, mut seen, mut begun) = (0, 0, Seen::default(), vec![]);
    for k in 0..80 {
        let now = Seen { now: free, free: (!seen.dry).then_some(free), ..seen };
        let (nap, _) = planner.rest(now, card(k - 2), WORK);
        let begin = free + nap + delay(k);
        begun.push(begin);
        let (sent, done) = (begin + WORK, free + card(k));
        seen = Seen { sent, dry: sent > done, ..Seen::default() };
        late += seen.dry as usize;
        free = done.max(sent);
    }
    (late, begun[20..].windows(2).map(|w| w[1] - w[0]).collect())
}

#[test]
fn after_a_late_frame_the_next_one_neither_hurries_nor_waits_for_two() {
    const CARD: i64 = 47_500;
    let short = gaps(|k| if k == 40 { 44_900 } else { CARD }, |_| 0);
    let overslept = gaps(|_| CARD, |k| if k == 40 { 8_450 } else { 0 });
    for (late, gaps) in [short, overslept] {
        assert_eq!(late, 1);
        assert!(gaps.iter().all(|g| (CARD * 3 / 4..CARD * 5 / 4).contains(g)), "{gaps:?}");
    }
}

#[test]
fn a_worse_situation_is_learned_in_one_late_frame() {
    let mut p = Planner::new(false);
    assert_eq!(play(&mut p, 20, 0, |_| 1_000), (0, 0));
    assert_eq!(p.margin(), 1_500);
    assert_eq!(play(&mut p, 5, 20_000_000, |_| 5_000), (1, 0));
    assert_eq!(p.margin(), 5_300);
}

#[test]
fn what_no_margin_can_cure_makes_low_latency_step_aside() {
    let mut p = Planner::new(false);
    let (late, pauses) = play(&mut p, 600, 0, |k| if k % 60 == 59 { 14_000 } else { 200 });
    assert!((1..=4).contains(&pauses), "{pauses}");
    assert!(late <= 40, "{late}");
}

#[test]
fn the_shortest_of_the_last_frames_counts() {
    let mut p = Planner::new(false);
    assert_eq!([12_000, 9_000, 14_000].map(|c| p.card(c)), [12_000, 9_000, 9_000]);
    assert_eq!((0..16).map(|_| p.card(14_000)).last(), Some(14_000));
    let mut p = Planner::new(true);
    assert_eq!([12_000, 9_000, 14_000].map(|c| p.card(c)), [12_000, 9_000, 14_000]);
}
