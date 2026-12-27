use super::*;
use crate::{net::stage::Name, world::Broken};
use glam::{Vec2, Vec3};
use skald_land::Dig;
#[test]
fn letters_arrive_and_nonsense_does_not_hurt() {
    let r = Rules::parse("[message.a]\nargs = [\"text 9\", \"0..9\", \"vector\", \"entity\", \"player\"]").unwrap();
    let say = |args: Vec<Value>| Letter::Say { message: 0, at: 77, args };
    let all = [
        Letter::Begin { session: 5, epoch: 2, scene: "a".into(), preload: vec![] },
        Letter::Begin { session: 5, epoch: 2, scene: "a".into(), preload: vec!["red_car".into(), "x".into()] },
        Letter::Roster(vec![(3, "Ada".into(), false, true, 80, Rank::Helper)]),
        Letter::Pings(vec![(0, 0), (63, 9999)]),
        Letter::Kind(3, "{}".into()),
        Letter::Gone(vec![1, 70_000]),
        Letter::Ready { epoch: 9 },
        Letter::Round {
            session: 1 << 40,
            epoch: 3,
            scene: "b".into(),
            seed: 7,
            store: "{}".into(),
            to: 90,
            data: vec![1, 2, 3],
        },
        Letter::Hurt(Hurt {
            name: Name::Net(7),
            how: Broken {
                torn: vec![255, 3],
                open: vec![(0, 15), (1, 1), (900, 7)],
                bare: vec![2, 3, 70_000],
                fallen: false,
                lies: vec![],
            },
            hit: Some((Vec3::X, Vec3::Y)),
            late: true,
        }),
        Letter::Felled(vec![1, u64::MAX]),
        Letter::Soil(Soil::Part(vec![9; 300])),
        Letter::Soil(Soil::Dig(Dig { rim: 0.3, ..Dig::new(Vec2::new(-3.1, 700.2), 4.0, 1.3) })),
        Letter::Soil(Soil::Dig(Dig { level: Some(-2.7), ..Dig::new(Vec2::ZERO, 0.4, 0.2) })),
        Letter::Sim(vec![0, 255, 7]),
        Letter::Able([3; 32]),
        Letter::Heir(None),
        Letter::With([7; 16]),
        Letter::Order("kick Bo".into()),
        Letter::Answer("Bo was removed\nand more".into()),
        Letter::Heir(Some(Heir { seat: 5, at: ([10, 0, 0, 7], 99).into(), key: [9; 32] })),
        Letter::Will(vec![Peer { seat: 63, secret: [1; 16], at: ([127, 0, 0, 1], 5).into() }]),
        Letter::Facts { step: 60, all: vec![Fact { ent: 900, what: 3, bits: u32::MAX }] },
        say(vec![Value::Text("hi".into()), Value::Number(4.0), Value::Vector(Vec3::X), Value::Thing(4), Value::None]),
    ];
    for l in &all {
        assert_eq!(Letter::read(&l.write(&r), &r).unwrap(), *l);
    }
    let mut d = skald_net::line::Dice(1);
    for _ in 0..30_000 {
        let b: Vec<u8> = (0..d.below(40)).map(|_| d.next() as u8).collect();
        let _ = Letter::read(&b, &r);
    }
}
