//! Was einer Karte fehlt, in Worten, die auch versteht, wer Vulkan nicht kennt.

/// Fähigkeiten und Erweiterungen, die Leute unter einem Namen kennen
const WORDS: [(&str, &str); 15] = [
    ("Vulkan 1.3", "Vulkan 1.3"),
    ("VK_EXT_mesh_shader", "mesh shaders"),
    ("mesh_shader", "mesh shaders"),
    ("task_shader", "mesh shaders"),
    ("VK_KHR_ray_query", "ray queries"),
    ("ray_query", "ray queries"),
    ("VK_KHR_acceleration_structure", "ray tracing"),
    ("VK_KHR_deferred_host_operations", "ray tracing"),
    ("acceleration_structure", "ray tracing"),
    ("descriptor_binding_acceleration_structure_update_after_bind", "ray tracing"),
    ("shader_float16", "16 bit numbers in shaders"),
    ("texture_compression_bc", "compressed textures (BC)"),
    ("sampler_anisotropy", "anisotropic filtering"),
    ("dynamic_rendering", "drawing without render passes"),
    ("sampler_filter_minmax", "sampling the smallest value of a texture"),
];

/// Was fehlt, als Aufzählung ohne Doppeltes: "mesh shaders, ray queries and ray tracing". Was niemand unter einem Namen
/// kennt, behält den aus Vulkan
pub fn missing_words<S: AsRef<str>>(lacks: &[S]) -> String {
    let mut out: Vec<String> = vec![];
    for l in lacks.iter().map(AsRef::as_ref) {
        let known = WORDS.iter().find(|w| w.0 == l);
        let word = known.map_or_else(|| format!("the Vulkan feature {l}"), |w| w.1.to_string());
        if !out.contains(&word) {
            out.push(word);
        }
    }
    let last = out.pop().unwrap_or_default();
    if out.is_empty() { last } else { format!("{} and {last}", out.join(", ")) }
}
pub(super) fn no_3d(card: &str, lacks: &[String], off: &[&str]) -> String {
    if lacks.is_empty() {
        let off = off.join(" and ");
        return format!("This scene is 3D, but SKALD_WITHOUT turns off {off}: change that variable and start again.");
    }
    format!(
        "This scene is 3D, and {card} cannot draw it because it lacks {}: update the graphics driver, and if that does \
         not help, use a computer with an RTX 20, RX 6000, Arc A or newer.",
        missing_words(lacks)
    )
}
pub(super) fn old_driver(card: &str, vendor: u32) -> String {
    let from = match vendor {
        0x8086 => "intel.com/support",
        0x10de => "nvidia.com/drivers",
        0x1002 => "amd.com/support",
        _ => "the maker of the card",
    };
    format!("{card} lacks Vulkan 1.3: install the newest driver from {from}, and if that does not help, it is too old.")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn says_it_once_and_in_words() {
        let old = ["VK_EXT_mesh_shader", "VK_KHR_ray_query", "VK_KHR_acceleration_structure"];
        assert_eq!(missing_words(&old), "mesh shaders, ray queries and ray tracing");
        assert_eq!(missing_words(&["mesh_shader", "task_shader"]), "mesh shaders");
        assert_eq!(missing_words(&["shader_int64"]), "the Vulkan feature shader_int64");
        assert_eq!(missing_words::<&str>(&[]), "");
    }
    #[test]
    fn a_player_reads_one_sentence_that_helps() {
        let lacks = ["VK_KHR_ray_query", "shader_float16"].map(String::from);
        let s = no_3d("GTX 1060", &lacks, &["mesh", "rays"]);
        assert!(
            s.contains("GTX 1060 cannot draw it because it lacks ray queries and 16 bit numbers in shaders:"),
            "{s}"
        );
        assert!(s.contains("update the graphics driver") && !s.contains("SKALD_WITHOUT"), "{s}");
        let s = no_3d("RTX 4060", &[], &["mesh", "rays"]);
        assert!(s.contains("SKALD_WITHOUT turns off mesh and rays: change"), "{s}");
        assert!(old_driver("HD 620", 0x8086).contains("intel.com"));
    }
}
