//! BVH lesen: das übliche Textformat für aufgenommene Bewegungen.
use super::source::{Place, Source};
use anyhow::{Context, Result, bail, ensure};
use glam::{Quat, Vec3};

#[derive(Default)]
struct Joint {
    offset: Vec3,
    /// 0–2 Verschiebung x, y, z, 3–5 Drehung um x, y, z
    channels: Vec<usize>,
}
const CHANNELS: [&str; 6] = ["xposition", "yposition", "zposition", "xrotation", "yrotation", "zrotation"];

pub fn parse(text: &str) -> Result<Source> {
    let split = text.find("MOTION").context("the section MOTION is missing, this is not a BVH file")?;
    let (mut s, joints) = hierarchy(&text[..split])?;
    let mut rest = text[split + 6..].split_whitespace();
    let mut word = |want: &str| {
        let w = rest.next().unwrap_or("");
        if w.eq_ignore_ascii_case(want) { Ok(()) } else { Err(anyhow::anyhow!("'{want}' expected, found '{w}'")) }
    };
    word("Frames:")?;
    let n: usize = rest.next().and_then(|x| x.parse().ok()).context("the number of frames is missing")?;
    for w in ["Frame", "Time:"] {
        ensure!(rest.next().is_some_and(|x| x.eq_ignore_ascii_case(w)), "'Frame Time:' is missing");
    }
    let dt: f32 = rest.next().and_then(|x| x.parse().ok()).context("the frame time is missing")?;
    ensure!(dt > 0.0, "the frame time has to be greater than 0");
    // 0.016667 meint 60 Bilder je Sekunde
    let rate = 1.0 / dt;
    s.rate = if (rate - rate.round()).abs() < 0.02 { rate.round() } else { rate };
    let width: usize = joints.iter().map(|j| j.channels.len()).sum();
    ensure!(width > 0 && n < 1 << 24, "the file has no channels");
    let v: Vec<f32> =
        rest.map(|x| x.parse().with_context(|| format!("'{x}' is not a number"))).collect::<Result<_>>()?;
    ensure!(v.len() >= width, "the file has no frames");
    ensure!(v.len() / width * joints.len() < 1 << 25, "it has too many joints for its length");
    s.rest = place(&s, &joints, &vec![0.0; width]);
    // Manche Dateien nennen mehr Bilder, als sie haben
    s.frames = v.chunks_exact(width).take(n).map(|v| place(&s, &joints, v)).collect();
    s.check()?;
    Ok(s)
}
fn hierarchy(text: &str) -> Result<(Source, Vec<Joint>)> {
    let (mut s, mut joints) = (Source::default(), Vec::<Joint>::new());
    let mut open: Vec<usize> = vec![];
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (first, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let mut add = |name: String| {
            s.parent.push(open.last().map_or(-1, |p| *p as i32));
            s.names.push(name);
            joints.push(Joint::default());
        };
        match first.to_ascii_uppercase().as_str() {
            "HIERARCHY" => {}
            "ROOT" | "JOINT" => add(rest.trim().into()),
            // Das Ende eines Glieds hat keinen Namen, zeigt aber, wohin es weist
            "END" => {
                let up = open.last().map_or("", |p| &s.names[*p]).to_string();
                s.parent.push(open.last().map_or(-1, |p| *p as i32));
                s.names.push(format!("{up}_end"));
                joints.push(Joint::default());
            }
            "{" => {
                ensure!(!joints.is_empty(), "unexpected '{{'");
                open.push(joints.len() - 1);
            }
            "}" => {
                open.pop().context("unexpected '}'")?;
            }
            "OFFSET" => {
                let v: Vec<f32> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                ensure!(v.len() == 3, "OFFSET needs three numbers");
                joints.last_mut().context("OFFSET without a joint")?.offset = Vec3::from_slice(&v);
            }
            "CHANNELS" => {
                let find = |c: &str| CHANNELS.iter().position(|k| k.eq_ignore_ascii_case(c));
                let v: Option<Vec<usize>> = rest.split_whitespace().skip(1).map(find).collect();
                joints.last_mut().context("CHANNELS without a joint")?.channels =
                    v.with_context(|| format!("unknown channel in '{rest}'"))?;
            }
            w => bail!("unknown word '{w}'"),
        }
    }
    ensure!(!joints.is_empty() && open.is_empty(), "the hierarchy is incomplete");
    Ok((s, joints))
}
fn place(s: &Source, joints: &[Joint], v: &[f32]) -> Vec<Place> {
    let mut v = v.iter();
    let mut out: Vec<Place> = Vec::with_capacity(joints.len());
    for (i, j) in joints.iter().enumerate() {
        let (mut q, mut at, mut own) = (Quat::IDENTITY, Vec3::ZERO, false);
        for (c, x) in j.channels.iter().zip(&mut v) {
            match c {
                0..3 => (at[*c], own) = (*x, true),
                _ => q *= Quat::from_axis_angle(Vec3::AXES[c - 3], x.to_radians()),
            }
        }
        // Kanäle für den Ort ersetzen den festen Abstand, bei der Wurzel wie bei jedem Gelenk
        let at = if own { at } else { j.offset };
        out.push(match s.parent[i] {
            p if p < 0 => (q, at),
            p => {
                let (r, t) = out[p as usize];
                ((r * q).normalize(), t + r * at)
            }
        });
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_places() {
        let s = parse(
            "HIERARCHY\nROOT Hips\n{\n OFFSET 0 0 0\n CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation \
             Yrotation\n JOINT Leg\n {\n  OFFSET 0 -1 0\n  CHANNELS 3 Zrotation Xrotation Yrotation\n  End Site\n  \
             {\n   OFFSET 0 -1 0\n  }\n }\n}\nMOTION\nFrames: 2\nFrame Time: 0.016667\n0 2 0 0 0 0 0 0 0\n\
             1 2 0 90 0 0 0 90 0\n",
        )
        .unwrap();
        assert_eq!((s.names.join(" ").as_str(), s.rate), ("Hips Leg Leg_end", 60.0));
        assert!(s.frames[0][2].1.distance(Vec3::ZERO) < 1e-5);
        // Hüfte um z gedreht: das Bein zeigt nach +x, um x gedreht zeigt sein Ende nach −z
        assert!(s.frames[1][1].1.distance(Vec3::new(2.0, 2.0, 0.0)) < 1e-5, "{:?}", s.frames[1]);
        assert!(s.frames[1][2].1.distance(Vec3::new(2.0, 2.0, -1.0)) < 1e-5, "{:?}", s.frames[1]);
        assert!(parse("HIERARCHY").is_err());
    }
}
