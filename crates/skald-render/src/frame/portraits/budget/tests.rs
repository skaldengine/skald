use super::*;

const SCENE: [u32; 2] = [1288 * 724, 16];
const HIGH: f32 = 8.0;

struct Wood {
    ms: f32,
    saves: [f32; 3],
    clock: f32,
    shake: f32,
    drift: f32,
}
const WOOD: Wood = Wood { ms: 17.0, saves: [0.0; 3], clock: 1.0, shake: 0.01, drift: 0.0 };

impl Wood {
    fn at(&self, b: &Budget, frame: usize) -> Vec<(String, f32)> {
        let left: f32 = b.levers.iter().zip(self.saves).map(|(l, s)| (1.0 - s).powf(l.now)).product();
        let luck = ((frame * 7919 % 101) as f32 / 50.0 - 1.0) * self.shake;
        let slow = 1.0 / self.clock;
        let ms = self.ms * left * slow * (1.0 + luck) * (1.0 + self.drift * (frame as f32 / 97.0).sin());
        let all = [("select", 0.1 * ms), ("geometry", 0.8 * ms), ("recheck", 0.1 * ms), ("denoise", 2.2 * slow)];
        all.into_iter().chain([("materials", 7.0 * slow)]).map(|(n, t)| (n.to_string(), t)).collect()
    }
    fn run(&self, b: &mut Budget, seconds: f32) -> f32 {
        let n = (seconds * 60.0) as usize;
        (0..n).for_each(|i| b.step(&self.at(b, i), HIGH, 1.0 / 60.0, SCENE));
        self.at(b, 0).iter().filter(|t| PASSES.contains(&t.0.as_str())).map(|t| t.1).sum()
    }
}
fn goals(b: &Budget) -> [f32; 3] {
    b.levers.map(|l| l.goal)
}

#[test]
fn what_lowers_the_time_stays() {
    for k in 0..3 {
        let (mut b, mut saves) = (Budget::default(), [0.0; 3]);
        saves[k] = 0.35;
        Wood { ms: 11.0, saves, ..WOOD }.run(&mut b, 25.0);
        let g = goals(&b);
        assert!(g[k] >= 0.75, "{k} would help: {g:?}");
        assert!((0..3).all(|i| i == k || g[i] == 0.0), "only {k} helps: {g:?}");
    }
}
#[test]
fn plants_come_back_when_thinning_brought_nothing() {
    let (mut b, wood, mut least) = (Budget::default(), Wood { saves: [-0.15, 0.2, 0.0], ..WOOD }, 1.0f32);
    for i in 0..60 * 30 {
        b.step(&wood.at(&b, i), HIGH, 1.0 / 60.0, SCENE);
        least = least.min(b.plants());
    }
    assert!(least < 0.75, "it was never tried");
    assert_eq!((goals(&b), b.px(), b.plants()), ([0.0, 1.0, 0.0], PX[0], 1.0));
    assert!((b.detail() - COARSEST).abs() < 1e-4);
    assert!((b.state()[1][1] - 0.2).abs() < 0.04, "{:?}", b.state());
}
#[test]
fn where_nothing_helps_nothing_is_taken_away() {
    let (mut b, mut whole) = (Budget::default(), 0);
    WOOD.run(&mut b, 15.0);
    for i in 0..60 * 60 {
        b.step(&WOOD.at(&b, i), HIGH, 1.0 / 60.0, SCENE);
        whole += (goals(&b) == [0.0; 3]) as usize;
    }
    assert!(whole > 60 * 52, "{whole} of 3600 frames are whole");
}
#[test]
fn it_takes_no_more_than_needed_and_then_keeps_still() {
    let (mut b, wood) = (Budget::default(), Wood { saves: [0.4, 0.3, 0.2], ..WOOD });
    let ms = wood.run(&mut b, 30.0);
    assert!((HIGH * 0.7..=HIGH * 1.02).contains(&ms), "{ms} ms with {:?}", goals(&b));
    let old = goals(&b);
    wood.run(&mut b, 60.0);
    assert_eq!(goals(&b), old);
    Wood { ms: 4.0, ..wood }.run(&mut b, 60.0);
    assert_eq!(goals(&b), [0.0; 3]);
}
#[test]
fn a_card_that_gets_slower_blames_no_lever() {
    let (mut b, wood) = (Budget::default(), Wood { saves: [0.3, 0.0, 0.0], ..WOOD });
    for i in 0..60 * 20 {
        let slower = Wood { clock: 1.0 - 0.3 * i as f32 / 1200.0, ..wood };
        b.step(&slower.at(&b, i), HIGH, 1.0 / 60.0, SCENE);
    }
    assert_eq!(goals(&b), [1.0, 0.0, 0.0]);
}
#[test]
fn a_moving_view_needs_more_than_one_look() {
    let (mut b, wood) = (Budget::default(), Wood { ms: 12.0, saves: [0.45, 0.3, 0.0], drift: 0.15, ..WOOD });
    let mut under = 0;
    wood.run(&mut b, 30.0);
    for i in 0..60 * 60 {
        b.step(&wood.at(&b, i), HIGH, 1.0 / 60.0, SCENE);
        under += (b.levers[0].now + b.levers[1].now > 0.7) as usize;
    }
    assert!(under > 60 * 45, "what helps is there in {under} of 3600 frames");
}
#[test]
fn another_picture_size_says_nothing_about_a_lever() {
    let (mut b, mut i) = (Budget::default(), 0);
    while b.trial.is_none() {
        b.step(&WOOD.at(&b, i), HIGH, 1.0 / 60.0, SCENE);
        i += 1;
    }
    let (k, old) = (b.trial.unwrap().lever, b.levers);
    while b.trial.is_some_and(|t| t.scene == SCENE) {
        b.step(&WOOD.at(&b, i), HIGH, 1.0 / 60.0, [SCENE[0] / 2, 16]);
        i += 1;
    }
    assert_eq!(b.levers[k].gain, old[k].gain);
}
#[test]
fn without_a_limit_or_a_measurement_nothing_changes() {
    let mut b = Budget::default();
    Wood { saves: [0.4; 3], ..WOOD }.run(&mut b, 5.0);
    let old = b;
    b.step(&[], HIGH, 0.016, SCENE);
    assert_eq!(b, old);
    b.rest();
    assert_eq!((b.px(), b.detail(), b.plants(), b.levers[0].gain), (PX[0], 1.0, 1.0, old.levers[0].gain));
    b.step(&WOOD.at(&b, 0), 0.0, 0.016, SCENE);
    assert_eq!(b, Budget::default());
}
