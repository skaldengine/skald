//! Dünne, bindless Vulkan-1.3-Schicht: ein Descriptor-Set für alles, Buffer nur über Adressen,
//! automatische Bild-Übergänge, Shader-Hot-Reload und GPU-Zeitmessung.
mod cmd;
mod device;
mod laps;
mod load;
mod marks;
mod pipeline;
mod rt;
mod swapchain;

pub use ash::vk;
pub use cmd::*;
pub use device::*;
pub use laps::{lap, laps, start_laps};
pub use load::{LOAD, Load};
pub use marks::{Mark, mark, marks_since};
pub use pipeline::*;
pub use rt::*;
pub use swapchain::*;
