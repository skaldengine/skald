use super::*;
use crate::{
    clip::Pcm,
    mixer::msg::{LayerDesc, PartDesc},
};
use std::sync::Arc;
/// Ein Teil von einem Schlag, der einen anderen oder sich selbst nach sich zieht
fn piece(bpm: f64, parts: usize) -> Score {
    let layers = vec![LayerDesc { gain: 1.0, fade: [0.0, 0.0, 2.0, 2.0] }];
    let parts = (0..parts).map(|next| PartDesc { bars: 1, next, layers: layers.clone() }).collect();
    let (mut back, mut s) = (rtrb::RingBuffer::new(8).0, Score::new());
    s.tell(Tune::Load(Box::new(ScoreDesc { bpm, beats: 1, gain: 1.0, parts }), 0.0), &mut back);
    s.tell(Tune::Go(0, Grid::Now, 0.0), &mut back);
    s
}
/// So viele Blöcke weiter. Der erste Teil liegt immer bereit
fn go(s: &mut Score, blocks: usize, feed: impl Fn() -> Feed) -> f32 {
    let (mut back, mut missed, mut loud) = (rtrb::RingBuffer::new(8).0, 0, 0.0);
    for _ in 0..blocks {
        if s.armed[0].is_none() {
            s.tell(Tune::Arm(0, vec![feed()]), &mut back);
        }
        let mut out = [[0.0; BLOCK]; 2];
        s.run(BLOCK, &mut out, &mut back, &mut missed);
        loud = out[0][BLOCK - 1];
    }
    loud
}
#[test]
fn the_music_goes_on_until_the_wanted_part_is_loaded() {
    let clip = Arc::new(Pcm { channels: 1, data: vec![8000; 480] });
    let feed = || Feed::Pcm { clip: clip.clone(), at: 0, looped: false };
    // Ein Takt sind 480 Abtastungen
    let mut s = piece(6000.0, 2);
    go(&mut s, 2, feed);
    s.tell(Tune::Go(1, Grid::Bar, 0.0), &mut rtrb::RingBuffer::new(8).0);
    assert!(go(&mut s, 20, feed) > 0.2 && s.place().is_some_and(|p| p.0 == 0));
    s.tell(Tune::Arm(1, vec![feed()]), &mut rtrb::RingBuffer::new(8).0);
    go(&mut s, 2, feed);
    assert!(s.place().is_some_and(|p| p.0 == 1));
}
#[test]
fn computed_tracks_do_not_pile_up() {
    // Ein Takt ist eine Sekunde
    let mut s = piece(60.0, 1);
    go(&mut s, 1500, || Feed::Synth(crate::synth::make("wind", 1, crate::synth::START).unwrap()));
    assert!(s.place().is_some() && s.run.len() <= 2, "{}", s.run.len());
}
#[test]
fn a_track_added_while_the_music_plays_stays_silent() {
    let layers = vec![LayerDesc { gain: 1.0, fade: [0.0, 0.0, 2.0, 2.0] }];
    let d = ScoreDesc { bpm: 120.0, beats: 4, gain: 1.0, parts: vec![PartDesc { bars: 1, next: 0, layers }] };
    let feed = |v: i16| {
        let clip = Arc::new(Pcm { channels: 1, data: vec![v; RATE as usize] });
        Feed::Pcm { clip, at: 0, looped: true }
    };
    let (mut back, _rx) = rtrb::RingBuffer::new(8);
    let mut s = Score::new();
    s.tell(Tune::Load(Box::new(d), 0.0), &mut back);
    s.tell(Tune::Arm(0, vec![feed(8000), feed(20000)]), &mut back);
    s.tell(Tune::Go(0, Grid::Now, 0.0), &mut back);
    let (mut out, mut missed) = ([[0.0; BLOCK]; 2], 0);
    s.run(BLOCK, &mut out, &mut back, &mut missed);
    assert!(out[0].iter().all(|x| (x - 8000.0 / 32767.0).abs() < 1e-3), "{:?}", out[0]);
}
