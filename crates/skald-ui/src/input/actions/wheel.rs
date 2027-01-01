const PEDALS: [(&str, &str); 6] = [
    ("throttle", "Throttle"),
    ("accelerate", "Throttle"),
    ("gas", "Throttle"),
    ("brake", "Brake"),
    ("clutch", "Clutch"),
    ("handbrake", "Handbrake"),
];
const PAD: [(&str, &str); 14] = [
    ("RightTrigger2", "Throttle"),
    ("LeftTrigger2", "Brake"),
    ("South", "Button1"),
    ("East", "Button2"),
    ("West", "Button3"),
    ("North", "Button4"),
    ("RightTrigger", "Button5"),
    ("LeftTrigger", "Button6"),
    ("Select", "Button9"),
    ("Start", "Button10"),
    ("DPadUp", "HatUp"),
    ("DPadDown", "HatDown"),
    ("DPadLeft", "HatLeft"),
    ("DPadRight", "HatRight"),
];

pub(super) fn usual(name: &str, pad: &[String]) -> Vec<String> {
    let of = |table: &[(&str, &'static str)], n: &str| table.iter().find(|t| t.0 == n).map(|t| t.1);
    let pedal = of(&PEDALS, name);
    let mut out: Vec<&str> = pedal.into_iter().collect();
    for n in pad.iter().filter_map(|p| of(&PAD, p)) {
        let free = pedal.is_none() || !["Throttle", "Brake"].contains(&n);
        if free && !out.contains(&n) {
            out.push(n);
        }
    }
    out.into_iter().map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use crate::input::{Actions, Device};
    #[test]
    fn a_game_for_a_gamepad_drives_with_a_wheel() {
        let text = "[[action]]\nname = 'throttle'\nanalog = true\ngroup = 'move'\npad = ['RightTrigger2']\n\
             [[action]]\nname = 'handbrake'\ngroup = 'move'\npad = ['South']\n\
             [[action]]\nname = 'horn'\ngroup = 'move'\npad = ['South']\nwheel = ['Button7', '044f_b66e:Button2']";
        let a = Actions::with(text).unwrap();
        let on = |n: &str| a.get(n).unwrap().on(Device::Wheel).join(" ");
        assert_eq!([on("throttle"), on("handbrake")], ["Throttle", "Handbrake Button1"]);
        assert_eq!([on("horn"), on("menu_ok")], ["Button7 044f_b66e:Button2", "Button1"]);
        assert!(Actions::with("[[action]]\nname = 'horn'\ngroup = 'move'\nwheel = ['South']").is_err());
    }
}
