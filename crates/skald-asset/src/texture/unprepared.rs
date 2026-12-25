use super::{Format, Plane, Texture};
use anyhow::{Result, bail};

const UNPREPARED: &str = "This picture is not prepared. Build the game again with `skald build --web`.";

pub(super) fn pack(_: Vec<Plane>, _: Format, _: [f32; 4]) -> Result<Texture> {
    bail!(UNPREPARED)
}
pub fn thin_volume(_: [u32; 3]) -> Result<fn(&[u8]) -> Texture> {
    bail!(UNPREPARED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cook_single;

    #[test]
    fn a_picture_that_is_not_prepared_says_what_to_do() {
        let folder = std::env::temp_dir().join(format!("skald_unprepared_{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("dot.png");
        std::fs::write(&file, crate::png([4, 4], &[128; 64]).unwrap()).unwrap();
        let said = cook_single(&file, Format::Bc7Srgb).unwrap_err().to_string();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(said, "This picture is not prepared. Build the game again with `skald build --web`.");
        assert_eq!(thin_volume([4; 3]).unwrap_err().to_string(), said);
    }
}
