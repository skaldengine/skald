pub const STEP: i64 = 1_000;
const SCREEN: i64 = 500;

#[derive(Clone, Copy)]
pub struct Plan {
    pub margin: i64,
    pub free: i64,
    pub card: i64,
}
#[derive(Clone, Copy, Default)]
pub struct Seen {
    pub now: i64,
    pub sent: i64,
    pub dry: bool,
    pub free: Option<i64>,
    pub fetch: i64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    OnTime(i64),
    Late(i64),
    Screen,
    Unknown,
}

pub fn judge(p: Plan, s: Seen) -> Verdict {
    let held = if s.fetch > SCREEN { s.fetch } else { 0 };
    let over = s.sent - (p.free + p.card);
    match (s.dry, s.free) {
        (true, _) if over > p.card => Verdict::Unknown,
        (true, _) if held > 0 && held >= over => Verdict::Screen,
        (true, _) => Verdict::Late((p.margin + over - held).max(p.margin + STEP)),
        (false, Some(free)) => Verdict::OnTime((p.margin - (free - s.sent) - held).max(0)),
        (false, None) if s.now - s.sent < STEP => Verdict::OnTime((p.margin - held).max(0)),
        (false, None) => Verdict::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PLAN: Plan = Plan { margin: 2_000, free: 0, card: 12_000 };
    fn seen(sent: i64, dry: bool, free: Option<i64>, fetch: i64) -> Seen {
        Seen { now: sent, sent, dry, free, fetch }
    }
    #[test]
    fn a_picture_on_time_tells_how_much_it_needed() {
        assert_eq!(judge(PLAN, seen(10_700, false, Some(12_000), 0)), Verdict::OnTime(700));
        assert_eq!(judge(PLAN, seen(9_000, false, Some(12_000), 0)), Verdict::OnTime(0));
    }
    #[test]
    fn a_card_that_is_done_right_after_the_picture_came_needed_the_whole_margin() {
        let s = seen(11_000, false, None, 0);
        assert_eq!(judge(PLAN, s), Verdict::OnTime(2_000));
        assert_eq!(judge(PLAN, Seen { now: 15_000, ..s }), Verdict::Unknown);
    }
    #[test]
    fn a_late_one_asks_for_what_was_missing_and_at_least_a_step() {
        assert_eq!(judge(PLAN, seen(15_000, true, None, 0)), Verdict::Late(5_000));
        assert_eq!(judge(PLAN, seen(11_500, true, None, 0)), Verdict::Late(3_000));
    }
    #[test]
    fn the_screen_and_long_pauses_are_not_the_fault_of_the_nap() {
        assert_eq!(judge(PLAN, seen(15_000, true, None, 4_000)), Verdict::Screen);
        assert_eq!(judge(PLAN, seen(17_000, true, None, 1_000)), Verdict::Late(6_000));
        assert_eq!(judge(PLAN, seen(90_000, true, None, 0)), Verdict::Unknown);
    }
}
