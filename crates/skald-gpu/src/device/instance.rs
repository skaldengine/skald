//! Vulkan starten und die Meldungen seiner Prüfschicht einsammeln.
use anyhow::{Context, Result};
use ash::{ext, khr, vk};
use parking_lot::Mutex;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    sync::Arc,
};

/// Aufrufbar aus dem Dev-Modus: gesammelte Meldungen der Vulkan-Prüfschicht.
#[derive(Default)]
pub struct Messages(pub Mutex<Vec<String>>);

unsafe extern "system" fn debug_cb(
    sev: vk::DebugUtilsMessageSeverityFlagsEXT,
    _: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    user: *mut c_void,
) -> vk::Bool32 {
    unsafe {
        let msg = CStr::from_ptr((*data).p_message).to_string_lossy().to_string();
        let out = &*(user as *const Messages);
        let mut v = out.0.lock();
        if v.len() < 200 && !v.contains(&msg) {
            eprintln!("[vulkan {sev:?}] {msg}");
            v.push(msg);
        }
    }
    vk::FALSE
}

/// Ist die Prüfschicht installiert? `more`: Ordner, in dem außerdem gesucht wird
pub fn has_validation(more: &std::path::Path) -> bool {
    let known = |e: ash::Entry| unsafe { e.enumerate_instance_layer_properties() };
    more.join("VkLayer_khronos_validation.json").exists()
        || load()
            .ok()
            .and_then(|e| known(e).ok())
            .is_some_and(|v| v.iter().any(|l| l.layer_name_as_c_str() == Ok(LAYER)))
}
const LAYER: &CStr = c"VK_LAYER_KHRONOS_validation";

/// `validation`: mit Prüfschicht, falls sie installiert ist.
pub(super) fn open(
    display: Option<raw_window_handle::RawDisplayHandle>,
    validation: bool,
    guests: &[CString],
) -> Result<(ash::Entry, ash::Instance, Arc<Messages>)> {
    unsafe {
        let entry = load().context(match std::env::consts::OS {
            "linux" => {
                "Vulkan is not installed. It needs a graphics driver and libvulkan.so.1, often a package libvulkan1"
            }
            _ => "Vulkan is not installed. Update the graphics driver",
        })?;
        let app = vk::ApplicationInfo::default()
            .api_version(vk::API_VERSION_1_3)
            .engine_name(c"Skald")
            .application_name(c"Skald");
        let mut exts: Vec<*const c_char> = match display {
            Some(d) => ash_window::enumerate_required_extensions(d)?.to_vec(),
            None => vec![],
        };
        let known = entry.enumerate_instance_extension_properties(None)?;
        let has = |n: &CStr| known.iter().any(|k| k.extension_name_as_c_str() == Ok(n));
        // Farbräume für HDR, falls der Treiber sie kennt
        let space = ext::swapchain_colorspace::NAME;
        if display.is_some() && has(space) {
            exts.push(space.as_ptr());
        }
        // Auf einem Mac setzt MoltenVK auf Metal auf. Solche Treiber nennt Vulkan nur, wenn man danach fragt
        let mut flags = vk::InstanceCreateFlags::empty();
        if cfg!(target_os = "macos") && has(khr::portability_enumeration::NAME) {
            exts.push(khr::portability_enumeration::NAME.as_ptr());
            flags |= vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR;
        }
        for g in guests.iter().filter(|g| has(g.as_c_str())) {
            if !exts.iter().any(|e| CStr::from_ptr(*e) == g.as_c_str()) {
                exts.push(g.as_ptr());
            }
        }
        let layer = LAYER;
        let have_layer = validation
            && entry.enumerate_instance_layer_properties()?.iter().any(|l| l.layer_name_as_c_str() == Ok(layer));
        if validation && !have_layer {
            log::warn!(
                "Vulkan validation layer not found. Install the Vulkan SDK or put its Bin folder at tools/vksdk/Bin"
            );
        }
        let layers = if have_layer { vec![layer.as_ptr()] } else { vec![] };
        if have_layer {
            exts.push(ext::debug_utils::NAME.as_ptr());
        }
        let messages = Arc::new(Messages::default());
        let instance = entry.create_instance(
            &vk::InstanceCreateInfo::default()
                .flags(flags)
                .application_info(&app)
                .enabled_extension_names(&exts)
                .enabled_layer_names(&layers),
            None,
        );
        // So endet es auch, wenn gar kein Treiber da ist: auf einem frischen Rechner oder über eine Fernverbindung
        let instance = instance.context("Vulkan could not be started. Install or update the graphics driver")?;
        if have_layer {
            listen(&entry, &instance, &messages)?;
        }
        Ok((entry, instance, messages))
    }
}

#[cfg(not(target_family = "wasm"))]
fn load() -> Result<ash::Entry> {
    Ok(unsafe { ash::Entry::load() }?)
}
#[cfg(target_family = "wasm")]
fn load() -> Result<ash::Entry> {
    anyhow::bail!("There is no Vulkan here")
}

/// Warnungen und Fehler der Prüfschicht landen ab jetzt in `messages`.
unsafe fn listen(entry: &ash::Entry, instance: &ash::Instance, messages: &Arc<Messages>) -> Result<()> {
    let du = ext::debug_utils::Instance::new(entry, instance);
    unsafe {
        du.create_debug_utils_messenger(
            &vk::DebugUtilsMessengerCreateInfoEXT::default()
                .message_severity(
                    vk::DebugUtilsMessageSeverityFlagsEXT::WARNING | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
                )
                .message_type(vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION)
                .pfn_user_callback(Some(debug_cb))
                .user_data(Arc::as_ptr(messages) as *mut c_void),
            None,
        )?;
    }
    Ok(())
}
