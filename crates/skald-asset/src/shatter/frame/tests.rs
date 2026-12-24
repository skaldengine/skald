use super::*;

const HEAVY: Vec3 = Vec3::new(0.0, -100.0, 0.0);

fn cube(x: f32, y: f32, held: bool) -> Node {
    Node { at: Vec3::new(x, y, 0.0), force: HEAVY, held }
}
/// Würfel von 1 m, die sich an ganzen Seiten berühren
fn links(n: &[Node]) -> Vec<Link> {
    let pairs = (0..n.len()).flat_map(|a| (a + 1..n.len()).map(move |b| (a, b)));
    let near = pairs.filter(|(a, b)| (n[*a].at.distance(n[*b].at) - 1.0).abs() < 1e-3);
    let one = |(a, b): (usize, usize)| {
        let (p, q) = (n[a].at, n[b].at);
        Link { a: a as u32, b: b as u32, at: (p + q) * 0.5, dir: q - p, area: 1.0 }
    };
    near.map(one).collect()
}
fn solved(n: &[Node]) -> (Frame, Vec<Link>) {
    let l = links(n);
    let mut f = Frame::new(n, &l, None);
    assert!(f.work(MOST) && f.rounds() < MOST, "not solved after {} rounds", f.rounds());
    (f, l)
}
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= b.abs() * 0.01 + 0.5
}
#[test]
fn a_column_carries_what_stands_on_it() {
    let n: Vec<Node> = (0..8).map(|y| cube(0.0, y as f32, y == 0)).collect();
    let (f, l) = solved(&n);
    for (k, link) in l.iter().enumerate() {
        let (s, above) = (f.stress(k), 7 - link.a);
        assert!(close(s.press, 100.0 * above as f32) && s.pull < 1.0 && s.shear < 1.0, "{k}: {s:?}");
        assert!(close(s.squeeze, s.press));
    }
}
#[test]
fn a_beam_that_sticks_out_pulls_hardest_at_its_root() {
    let n: Vec<Node> = (0..6).map(|x| cube(x as f32, 0.0, x == 0)).collect();
    let (f, _) = solved(&n);
    // Moment an der Wurzel: 100 N mal 0,5 + 1,5 + … + 4,5 m. Geteilt durch das Widerstandsmoment, 1/6 m³
    let root = f.stress(0);
    assert!(close(root.pull, 100.0 * 12.5 * 6.0) && close(root.shear, 500.0), "{root:?}");
    assert!(close(root.press, root.pull));
    assert!(f.stress(4).pull < root.pull * 0.05);
}
#[test]
fn a_slab_with_one_leg_left_pulls_at_that_leg() {
    let slab = |legs: &[f32]| {
        let mut n: Vec<Node> = (0..7).map(|x| cube(x as f32, 2.0, false)).collect();
        for x in legs {
            n.extend([cube(*x, 0.0, true), cube(*x, 1.0, false)]);
        }
        let (f, l) = solved(&n);
        let worst = (0..l.len()).map(|k| f.stress(k).pull).fold(0.0, f32::max);
        let feet: f32 = (l.iter().enumerate()).filter(|(_, l)| l.at.y < 1.0).map(|(k, _)| f.stress(k).squeeze).sum();
        // Alles, was nicht selbst am Boden steht, kommt unten an
        assert!(close(feet, 100.0 * (7 + legs.len()) as f32), "{feet} N reach the ground");
        worst
    };
    let (both, one) = (slab(&[0.0, 6.0]), slab(&[0.0]));
    assert!(one > both * 3.0, "{one} Pa on one leg, {both} on two");
}
#[test]
fn it_goes_on_from_the_last_answer_and_in_small_bites() {
    let n: Vec<Node> = (0..60).map(|k| cube((k % 6) as f32, (k / 6) as f32, k < 6)).collect();
    let (whole, l) = solved(&n);
    let mut bites = Frame::new(&n, &l, None);
    while !bites.work(3) {}
    assert_eq!(whole.stress(17), bites.stress(17));
    let again = Frame::new(&n, &l, Some(&whole.moves()));
    assert!(again.done(), "the same question needs no work");
    // Ein Stück fehlt: Von der alten Antwort aus ist es nicht weiter als von vorn
    let less: Vec<Link> = l.iter().filter(|l| l.a != 2 && l.b != 2).copied().collect();
    let (mut near, mut fresh) = (Frame::new(&n, &less, Some(&again.moves())), Frame::new(&n, &less, None));
    assert!(near.work(MOST) && fresh.work(MOST));
    assert!(near.rounds() <= fresh.rounds() + 5, "{} rounds, {} from the start", near.rounds(), fresh.rounds());
}
#[test]
fn what_hangs_on_nothing_is_left_alone() {
    let n = [cube(0.0, 0.0, true), cube(0.0, 1.0, false), cube(9.0, 5.0, false), cube(9.0, 6.0, false)];
    let (f, _) = solved(&n);
    assert!(close(f.stress(0).press, 100.0));
    assert_eq!(f.moves()[2], REST);
    let mut none = Frame::new(&[], &[], None);
    assert!(none.work(5));
}
