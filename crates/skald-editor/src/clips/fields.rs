//! Felder für eine Haltung, einen Marker und die Animation selbst.
use super::read::Clip;
use crate::inspector::{
    hints::Hint::*,
    schema::{Field, Row, rows},
};
use serde_json::json;

const EASE: &[&str] = &["weich", "rein", "raus", "linear", "halt"];

/// Haltung Nummer `nr`. Was sie nicht nennt, zeigt der Wert davor
pub fn pose(c: &Clip, nr: usize) -> Vec<Field> {
    let (m, deg, u) = (Step(0.005, " m"), Step(0.5, "°"), Range(0.0, 1.0, ""));
    let up = Range(-90.0, 120.0, "°");
    let turn = "Turn, bend, tilt";
    let hand = "Measured from the point between the shoulders: right, up, and forward is negative";
    let points = "Where the thing in this hand points: right, up, and forward is negative";
    let foot = "Right, up, back, and how far it is turned";
    let mut v: Vec<Row> = vec![
        ("t", "At", "Moment", Step(0.005, " s"), json!(0), "Seconds from the start"),
        (
            "ease",
            "Way to get here",
            "Moment",
            Choice(EASE),
            json!("weich"),
            "weich: smooth. rein: speeds up. raus: slows down. linear: constant. halt: stays, then jumps",
        ),
    ];
    let human: Vec<Row> = vec![
        ("hips", "Hips: shift", "Body", m, json!(0), "Right, up, and forward is negative. For a person 1.80 m tall"),
        ("hips_rot", "Hips", "Body", deg, json!(0), turn),
        ("spine", "Belly", "Body", deg, json!(0), turn),
        ("chest", "Chest", "Body", deg, json!(0), turn),
        ("head", "Head", "Body", deg, json!(0), turn),
        ("hand_r", "Position", "Right hand", m, json!(0), hand),
        ("blade", "Points towards", "Right hand", Step(0.01, ""), json!(0), points),
        (
            "roll",
            "Turns around itself",
            "Right hand",
            Range(-180.0, 180.0, "°"),
            json!(0),
            "The weapon around its own axis",
        ),
        ("elbow_r", "Elbow up", "Right hand", up, json!(0), ""),
        ("hand_l", "Position", "Left hand", m, json!(0), hand),
        ("blade_l", "Points towards", "Left hand", Step(0.01, ""), json!(0), points),
        ("elbow_l", "Elbow up", "Left hand", up, json!(0), ""),
        ("two", "Left hand on the weapon", "Fists", u, json!(0), "1 = both hands hold it"),
        ("grip", "Closed, left and right", "Fists", Step(0.01, ""), json!(0), "0 = open, 1 = a fist"),
        ("foot_l", "Left foot", "Legs", Step(0.005, ""), json!(0), foot),
        ("foot_r", "Right foot", "Legs", Step(0.005, ""), json!(0), foot),
        ("knees", "Knees outwards", "Legs", deg, json!(0), "Left and right"),
        (
            "exact",
            "Feet follow exactly",
            "Legs",
            u,
            json!(0),
            "1 for rolls, kicks and falls. Otherwise they stand until a step is due",
        ),
        ("move", "Way since the start", "Way", m, json!(0), "Right, forward. Carries the character through the world"),
    ];
    v.extend(if c.beast { super::beast::rows() } else { human });
    let mut v = rows(&format!("key.{nr}"), v);
    for f in &mut v {
        let k = f.path.rsplit('.').next().unwrap_or_default().to_string();
        if k != "t" && k != "ease" {
            f.shown = c.before(nr, &k);
        }
    }
    v
}
pub fn event(nr: usize) -> Vec<Field> {
    let names = "The script gets it as an anim event. an: the blade does damage from here. aus: and stops here. \
                 frei: the next action may begin. drehen_aus: stops turning towards the target. step and sound: \
                 usual names for a foot that comes down and for a noise, the script plays them";
    let v: Vec<Row> = vec![
        ("t", "At", "", Step(0.005, " s"), json!(0), "Seconds from the start"),
        ("name", "Name", "", Auto, json!(""), names),
        ("value", "Number", "", Step(0.01, ""), json!(0), "For the script"),
    ];
    rows(&format!("event.{nr}"), v)
}
pub fn clip(c: &Clip) -> Vec<Field> {
    const MASKS: &[&str] = &["full", "upper", "lower", "arms", "arm_l", "arm_r", "head"];
    let mut v: Vec<Row> = vec![
        ("loop", "Repeats", "", Auto, json!(false), ""),
        ("mask", "Part of the body", "", Choice(MASKS), json!("full"), "Everything else keeps moving as before"),
    ];
    if c.motion().is_some() {
        v.extend::<Vec<Row>>(vec![
            ("from", "Begins at", "", Step(0.01, " s"), json!(0), "Second of the recording"),
            (
                "to",
                "Ends at",
                "",
                Step(0.01, " s"),
                json!(0),
                "Second of the recording. 0 is only shown: until its end",
            ),
            ("mirror", "Left and right swapped", "", Auto, json!(false), ""),
            ("add", "Put on top of the pose below", "", Auto, json!(false), "Only the difference to its first frame"),
            ("plant", "Feet hold on to the ground", "", Auto, json!(true), ""),
            ("turn", "Turns the character along", "", Auto, json!(true), ""),
            ("two", "Left hand on the weapon", "", Range(0.0, 1.0, ""), json!(0), ""),
        ]);
    } else {
        v.push(("upper", "Upper body only", "", Auto, json!(false), "The legs keep walking"));
        v.push((
            "base",
            "Begins like",
            "",
            Auto,
            json!(""),
            "Name of another clip of this file, its first pose counts",
        ));
    }
    rows("", v)
}
