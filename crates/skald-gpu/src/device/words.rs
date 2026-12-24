//! Was einer Karte fehlt, in Worten, die auch versteht, wer Vulkan nicht kennt.

/// Fähigkeiten und Erweiterungen, die Leute unter einem Namen kennen
const WORDS: [(&str, &str); 14] = [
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

#[cfg(test)]
mod tests {
    use super::missing_words;
    #[test]
    fn says_it_once_and_in_words() {
        let old = ["VK_EXT_mesh_shader", "VK_KHR_ray_query", "VK_KHR_acceleration_structure"];
        assert_eq!(missing_words(&old), "mesh shaders, ray queries and ray tracing");
        assert_eq!(missing_words(&["mesh_shader", "task_shader"]), "mesh shaders");
        assert_eq!(missing_words(&["shader_int64"]), "the Vulkan feature shader_int64");
        assert_eq!(missing_words::<&str>(&[]), "");
    }
}
