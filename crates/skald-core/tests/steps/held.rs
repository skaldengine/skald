use super::support::{Run, block};

const HANDS: [(&str, &str); 3] = [("hand", "hand_r"), ("hand_left", "hand_l"), ("bone:head", "head")];

#[test]
fn what_hangs_on_a_figure_is_with_it_from_the_first_moment_on() {
    for (k, (word, bone)) in HANDS.into_iter().enumerate() {
        let floor = block([20.0, -0.25, 5.0], [4.0, 0.25, 4.0]);
        let mut r = Run::new(&format!("held_{k}"), [20.0, 0.0, 5.0], &[floor]);
        r.eval(&format!("lamp = world:spawn({{ pos = v3(1, 0, 1) }}) lamp:attach(held, '{word}', v3(0, 0, 0.1))"));
        let far = |r: &mut Run| {
            let far = r.eval("return dist(lamp.pos, held.pos + v3(0, 1, 0))").parse::<f32>().unwrap();
            let w = r.g.world.borrow();
            let who = w.get(w.find("held").unwrap()).unwrap().char.as_ref().unwrap();
            (far, who.anim.is_posed(), who.anim.bone_pos(bone).unwrap())
        };
        let (at, posed, _) = far(&mut r);
        assert!(!posed && at < 1.0, "{word}: before the first step it is {at} m away");
        r.g.world.borrow_mut().settle();
        let (at, ..) = far(&mut r);
        assert!(at < 1.0, "{word}: once the tree has settled it is {at} m away");
        r.tick();
        let (at, posed, hand) = far(&mut r);
        assert!(posed && at < 1.2, "{word}: after the first step it is {at} m away");
        let off = r.eval(&format!("return dist(lamp.pos, v3({}, {}, {}))", hand.x, hand.y, hand.z));
        assert!(off.parse::<f32>().unwrap() < 0.3, "{word}: it is {off} m away from the bone");
    }
}
