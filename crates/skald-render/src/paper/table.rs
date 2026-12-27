use super::{card, cmd, make, memory, rays, submit};
use skald_gpu::vk;
use std::ffi::{CStr, c_char};

macro_rules! table {
    ($name:expr; $($pfn:ident = $mine:expr),* $(,)?) => {
        $(if $name == &stringify!($pfn)[4..] {
            let mine = $mine as vk::$pfn;
            return Some(unsafe { std::mem::transmute::<vk::$pfn, unsafe extern "system" fn()>(mine) });
        })*
    };
}

pub(super) unsafe extern "system" fn of_instance(_: vk::Instance, name: *const c_char) -> vk::PFN_vkVoidFunction {
    find(unsafe { CStr::from_ptr(name) }.to_str().ok()?)
}
unsafe extern "system" fn of_device(_: vk::Device, name: *const c_char) -> vk::PFN_vkVoidFunction {
    find(unsafe { CStr::from_ptr(name) }.to_str().ok()?)
}

fn find(name: &str) -> vk::PFN_vkVoidFunction {
    table!(name;
        PFN_vkGetInstanceProcAddr = of_instance,
        PFN_vkGetDeviceProcAddr = of_device,
        PFN_vkEnumerateInstanceExtensionProperties = card::instance_extensions,
        PFN_vkEnumerateInstanceLayerProperties = card::layers,
        PFN_vkCreateInstance = card::instance,
        PFN_vkEnumeratePhysicalDevices = card::cards,
        PFN_vkGetPhysicalDeviceProperties = card::properties,
        PFN_vkGetPhysicalDeviceProperties2 = card::properties2,
        PFN_vkGetPhysicalDeviceFeatures2 = card::features2,
        PFN_vkGetPhysicalDeviceMemoryProperties = card::memory,
        PFN_vkGetPhysicalDeviceQueueFamilyProperties = card::families,
        PFN_vkGetPhysicalDeviceFormatProperties = card::format,
        PFN_vkGetPhysicalDeviceImageFormatProperties = card::image_format,
        PFN_vkEnumerateDeviceExtensionProperties = card::extensions,
        PFN_vkCreateDevice = card::device,
        PFN_vkGetDeviceQueue = card::queue,
    );
    table!(name;
        PFN_vkAllocateMemory = memory::allocate,
        PFN_vkFreeMemory = memory::free,
        PFN_vkMapMemory = memory::map,
        PFN_vkUnmapMemory = memory::unmap,
        PFN_vkCreateBuffer = memory::buffer,
        PFN_vkGetBufferMemoryRequirements = memory::buffer_needs,
        PFN_vkBindBufferMemory = memory::bind_buffer,
        PFN_vkGetBufferDeviceAddress = memory::address,
        PFN_vkCreateImage = memory::image,
        PFN_vkGetImageMemoryRequirements = memory::image_needs,
        PFN_vkBindImageMemory = memory::bind_image,
        PFN_vkCreateImageView = memory::view,
    );
    table!(name;
        PFN_vkCreateSemaphore = make::semaphore,
        PFN_vkCreateFence = make::fence,
        PFN_vkCreateCommandPool = make::command_pool,
        PFN_vkCreateDescriptorPool = make::descriptor_pool,
        PFN_vkCreateDescriptorSetLayout = make::set_layout,
        PFN_vkCreatePipelineLayout = make::pipeline_layout,
        PFN_vkCreatePipelineCache = make::pipeline_cache,
        PFN_vkCreateSampler = make::sampler,
        PFN_vkCreateShaderModule = make::module,
        PFN_vkCreateComputePipelines = make::compute,
        PFN_vkCreateGraphicsPipelines = make::graphics,
        PFN_vkCreateQueryPool = make::queries,
        PFN_vkAllocateDescriptorSets = make::sets,
        PFN_vkUpdateDescriptorSets = make::update_sets,
        PFN_vkAllocateCommandBuffers = make::commands,
        PFN_vkFreeCommandBuffers = make::free_commands,
        PFN_vkGetPipelineCacheData = make::cache_data,
        PFN_vkMergePipelineCaches = make::merge,
        PFN_vkDestroyBuffer = make::gone::<vk::Buffer>,
        PFN_vkDestroyImage = make::gone::<vk::Image>,
        PFN_vkDestroyImageView = make::gone::<vk::ImageView>,
        PFN_vkDestroyPipeline = make::gone::<vk::Pipeline>,
        PFN_vkDestroyPipelineCache = make::gone::<vk::PipelineCache>,
        PFN_vkDestroyShaderModule = make::gone::<vk::ShaderModule>,
        PFN_vkDestroyQueryPool = make::gone::<vk::QueryPool>,
        PFN_vkDestroySemaphore = make::gone::<vk::Semaphore>,
        PFN_vkDestroyFence = make::gone::<vk::Fence>,
        PFN_vkDestroyCommandPool = make::gone::<vk::CommandPool>,
        PFN_vkDestroyAccelerationStructureKHR = make::gone::<vk::AccelerationStructureKHR>,
    );
    table!(name;
        PFN_vkBeginCommandBuffer = submit::begin,
        PFN_vkEndCommandBuffer = submit::end,
        PFN_vkQueueSubmit2 = submit::submit,
        PFN_vkResetCommandPool = submit::reset_commands,
        PFN_vkResetQueryPool = submit::reset_queries,
        PFN_vkGetQueryPoolResults = submit::query_results,
        PFN_vkResetFences = submit::reset_fences,
        PFN_vkWaitForFences = submit::wait_for_fences,
        PFN_vkWaitSemaphores = submit::wait_for_semaphores,
        PFN_vkGetSemaphoreCounterValue = submit::counter,
        PFN_vkDeviceWaitIdle = submit::idle,
    );
    table!(name;
        PFN_vkCmdPipelineBarrier2 = cmd::barrier,
        PFN_vkCmdBindPipeline = cmd::pipeline,
        PFN_vkCmdBindDescriptorSets = cmd::sets,
        PFN_vkCmdPushConstants = cmd::push,
        PFN_vkCmdDispatch = cmd::dispatch,
        PFN_vkCmdDispatchIndirect = cmd::dispatch_indirect,
        PFN_vkCmdBeginRendering = cmd::begin_rendering,
        PFN_vkCmdEndRendering = cmd::end_rendering,
        PFN_vkCmdSetViewport = cmd::viewport,
        PFN_vkCmdSetScissor = cmd::scissor,
        PFN_vkCmdDraw = cmd::draw,
        PFN_vkCmdDrawIndirect = cmd::draw_indirect,
        PFN_vkCmdDrawMeshTasksIndirectEXT = cmd::mesh_indirect,
        PFN_vkCmdCopyBuffer = cmd::copy_buffer,
        PFN_vkCmdCopyBufferToImage = cmd::copy_to_image,
        PFN_vkCmdCopyImageToBuffer = cmd::copy_from_image,
        PFN_vkCmdBlitImage = cmd::blit,
        PFN_vkCmdClearColorImage = cmd::clear,
        PFN_vkCmdFillBuffer = cmd::fill,
        PFN_vkCmdUpdateBuffer = cmd::update,
        PFN_vkCmdWriteTimestamp2 = cmd::timestamp,
        PFN_vkCreateAccelerationStructureKHR = rays::create,
        PFN_vkGetAccelerationStructureDeviceAddressKHR = rays::address,
        PFN_vkGetAccelerationStructureBuildSizesKHR = rays::sizes,
        PFN_vkCmdBuildAccelerationStructuresKHR = rays::build,
        PFN_vkCmdCopyAccelerationStructureKHR = rays::copy,
        PFN_vkCmdWriteAccelerationStructuresPropertiesKHR = rays::measure,
    );
    None
}
