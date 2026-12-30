use super::{super::ShaderPaths, *};
use ash::vk;
use skald_files::Workspace;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const COUNT: u32 = 256;
const SMALL: [[i32; 2]; 4] = [[3, -1], [-7, 2], [5, 5], [0, -9]];
const READ: &str = "
RWStructuredBuffer<uint> found;
uint large(uint i) { return LARGE[i & 255]; }
uint small(uint i) { int2 s = SMALL[i & 3]; return uint(s.x * 16 + s.y); }
[shader(\"compute\")] [numthreads(64, 1, 1)]
void read(uint3 id: SV_DispatchThreadID) {
    uint sum = large(id.x);
    for (uint n = 0; n < (id.x & 7); n++) sum += large(sum + n) ^ small(n);
    if ((id.x & 1) == 1) sum += large(id.x * 3);
    found[id.x] = sum;
}
";

fn large(i: u32) -> u32 {
    (i & 255).wrapping_mul(2_654_435_761) >> 7
}
fn small(i: u32) -> u32 {
    let [x, y] = SMALL[i as usize & 3];
    (x * 16 + y) as u32
}
fn wanted(id: u32) -> u32 {
    let turns = (0..id & 7).fold(large(id), |sum, n| sum.wrapping_add(large(sum.wrapping_add(n)) ^ small(n)));
    if id & 1 == 1 { turns.wrapping_add(large(id * 3)) } else { turns }
}
fn text() -> String {
    let all: Vec<String> = (0..256).map(|i| format!("{}u", large(i))).collect();
    let few: Vec<String> = SMALL.iter().map(|[x, y]| format!("int2({x}, {y})")).collect();
    let (all, few) = (all.join(", "), few.join(", "));
    format!("static const uint LARGE[256] = {{ {all} }};\nstatic const int2 SMALL[4] = {{ {few} }};\n{READ}")
}
fn fills(code: &[u32]) -> usize {
    let all = lines(code).unwrap();
    let whole: HashSet<u32> = all.iter().filter(|w| FIXED.contains(&op(w))).map(|w| w[2]).collect();
    all.iter().filter(|w| op(w) == STORE && whole.contains(&w[2])).count()
}

#[test]
fn a_table_of_a_shader_is_read_without_being_filled() {
    let engine = Workspace::flat(Workspace::above(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap());
    let own = env::var_os("SKALD_SLANGC").map(PathBuf::from);
    let slangc =
        own.unwrap_or_else(|| engine.engine("tools/slang/bin/slangc").with_extension(env::consts::EXE_EXTENSION));
    if !slangc.is_file() {
        assert!(env::var_os("CI").is_none(), "{} is missing", slangc.display());
        println!("skipped: the shader compiler is missing, scripts/setup brings it");
        return;
    }
    let dir = env::temp_dir().join(format!("skald_tables_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("tables.slang"), text()).unwrap();
    let paths = ShaderPaths {
        own: Default::default(),
        src: dir.clone(),
        ready: dir.join("ready"),
        spirv: dir.join("made"),
        driver: dir.join("driver"),
        slangc,
        blank: false,
    };
    let new = paths.code("tables.slang", "read", vk::ShaderStageFlags::COMPUTE, 1).unwrap();
    let file = fs::read(paths.spv("tables.slang", "read", 1)).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let old = ash::util::read_spv(&mut std::io::Cursor::new(file)).unwrap();
    assert!(fills(&old) >= 2, "slangc fills {} tables itself, is this step still needed?", fills(&old));
    assert_eq!(fills(&new), 0);
    if !env::var("VK_DRIVER_FILES").is_ok_and(|f| f.contains("lvp")) {
        println!("not run: Vulkan in the processor is missing");
        return;
    }
    let want: Vec<u32> = (0..COUNT).map(wanted).collect();
    assert_eq!(unsafe { ran(&old) }, want, "before");
    assert_eq!(unsafe { ran(&new) }, want, "after");
}

unsafe fn ran(code: &[u32]) -> Vec<u32> {
    let size = COUNT as u64 * 4;
    let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_3);
    let queues = [vk::DeviceQueueCreateInfo::default().queue_priorities(&[1.0])];
    let bindings = [vk::DescriptorSetLayoutBinding::default()
        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::COMPUTE)];
    let sizes = [vk::DescriptorPoolSize::default().ty(vk::DescriptorType::STORAGE_BUFFER).descriptor_count(1)];
    let near = vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
    unsafe {
        let entry = ash::Entry::load().unwrap();
        let all = entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app), None).unwrap();
        let card = all.enumerate_physical_devices().unwrap()[0];
        let dev = all.create_device(card, &vk::DeviceCreateInfo::default().queue_create_infos(&queues), None).unwrap();

        let ci = vk::BufferCreateInfo::default().size(size).usage(vk::BufferUsageFlags::STORAGE_BUFFER);
        let buffer = dev.create_buffer(&ci, None).unwrap();
        let needs = dev.get_buffer_memory_requirements(buffer);
        let kinds = all.get_physical_device_memory_properties(card);
        let fits = |i: &u32| needs.memory_type_bits >> i & 1 == 1;
        let seen = |i: &u32| kinds.memory_types[*i as usize].property_flags.contains(near);
        let kind = (0..kinds.memory_type_count).filter(fits).find(seen).unwrap();
        let ci = vk::MemoryAllocateInfo::default().allocation_size(needs.size).memory_type_index(kind);
        let memory = dev.allocate_memory(&ci, None).unwrap();
        dev.bind_buffer_memory(buffer, memory, 0).unwrap();

        let ci = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
        let sets = [dev.create_descriptor_set_layout(&ci, None).unwrap()];
        let ci = vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&sizes);
        let pool = dev.create_descriptor_pool(&ci, None).unwrap();
        let ci = vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&sets);
        let set = dev.allocate_descriptor_sets(&ci).unwrap()[0];
        let whole = [vk::DescriptorBufferInfo::default().buffer(buffer).range(size)];
        let write = vk::WriteDescriptorSet::default().dst_set(set).buffer_info(&whole);
        dev.update_descriptor_sets(&[write.descriptor_type(vk::DescriptorType::STORAGE_BUFFER)], &[]);

        let layout = vk::PipelineLayoutCreateInfo::default().set_layouts(&sets);
        let layout = dev.create_pipeline_layout(&layout, None).unwrap();
        let module = dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(code), None).unwrap();
        let stage = vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::COMPUTE);
        let ci = vk::ComputePipelineCreateInfo::default().layout(layout).stage(stage.module(module).name(c"read"));
        let pipe = dev.create_compute_pipelines(vk::PipelineCache::null(), &[ci], None).unwrap()[0];

        let pool = dev.create_command_pool(&vk::CommandPoolCreateInfo::default(), None).unwrap();
        let ci = vk::CommandBufferAllocateInfo::default().command_pool(pool).command_buffer_count(1);
        let cmd = dev.allocate_command_buffers(&ci).unwrap();
        dev.begin_command_buffer(cmd[0], &vk::CommandBufferBeginInfo::default()).unwrap();
        dev.cmd_bind_pipeline(cmd[0], vk::PipelineBindPoint::COMPUTE, pipe);
        dev.cmd_bind_descriptor_sets(cmd[0], vk::PipelineBindPoint::COMPUTE, layout, 0, &[set], &[]);
        dev.cmd_dispatch(cmd[0], COUNT / 64, 1, 1);
        dev.end_command_buffer(cmd[0]).unwrap();
        let work = vk::SubmitInfo::default().command_buffers(&cmd);
        dev.queue_submit(dev.get_device_queue(0, 0), &[work], vk::Fence::null()).unwrap();
        dev.device_wait_idle().unwrap();
        let at = dev.map_memory(memory, 0, size, vk::MemoryMapFlags::empty()).unwrap().cast::<u32>();
        std::slice::from_raw_parts(at, COUNT as usize).to_vec()
    }
}
