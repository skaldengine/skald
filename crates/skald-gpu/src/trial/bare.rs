use crate::vk::ShaderStageFlags as S;

const MAIN: [u32; 2] = [0x6e69_616d, 0];

pub fn shader(stage: S) -> Vec<u32> {
    let (kind, place) = match stage {
        S::VERTEX => (0, [71, 7, 11, 0]),
        S::FRAGMENT => (4, [71, 7, 30, 0]),
        _ => return compute(),
    };
    let mut all: Vec<Vec<u32>> = vec![vec![17, 1], vec![14, 0, 1], vec![15, kind, 1, MAIN[0], MAIN[1], 7]];
    if stage == S::FRAGMENT {
        all.push(vec![16, 1, 7]);
    }
    all.push(place.to_vec());
    let rest: [&[u32]; 13] = [
        &[19, 2],
        &[33, 3, 2],
        &[22, 4, 32],
        &[23, 5, 4, 4],
        &[32, 6, 3, 5],
        &[43, 4, 8, 0],
        &[44, 5, 9, 8, 8, 8, 8],
        &[59, 6, 7, 3],
        &[54, 2, 1, 0, 3],
        &[248, 10],
        &[62, 7, 9],
        &[253],
        &[56],
    ];
    all.extend(rest.iter().map(|w| w.to_vec()));
    module(&all)
}
fn compute() -> Vec<u32> {
    module(
        &[
            &[17, 1][..],
            &[14, 0, 1],
            &[15, 5, 1, MAIN[0], MAIN[1]],
            &[16, 1, 17, 1, 1, 1],
            &[19, 2],
            &[33, 3, 2],
            &[54, 2, 1, 0, 3],
            &[248, 10],
            &[253],
            &[56],
        ]
        .map(<[u32]>::to_vec),
    )
}
fn module(all: &[Vec<u32>]) -> Vec<u32> {
    let mut code = vec![0x0723_0203, 0x0001_0000, 0, 11, 0];
    for one in all {
        code.push((one.len() as u32) << 16 | one[0]);
        code.extend(&one[1..]);
    }
    code
}
