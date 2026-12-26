use super::state::{Line, State, raw, state};
use skald_gpu::vk;
use std::ffi::c_void;

pub(super) unsafe fn slice<'a, T>(at: *const T, count: u32) -> &'a [T] {
    if at.is_null() || count == 0 { &[] } else { unsafe { std::slice::from_raw_parts(at, count as usize) } }
}
pub(super) fn note(c: vk::CommandBuffer, f: impl FnOnce(&State) -> Line) {
    let mut s = state();
    if s.quiet {
        return;
    }
    let line = f(&s);
    s.commands.entry(raw(c)).or_default().lines.push(line);
}
fn work(c: vk::CommandBuffer, what: String, more: String) {
    note(c, |s| {
        let now = &s.commands[&raw(c)];
        Line::new(format!("{what} {}", now.pipe), format!("{more} with{}", now.push))
    });
}

fn layout(l: vk::ImageLayout) -> String {
    use vk::ImageLayout as L;
    match l {
        L::UNDEFINED => "empty".into(),
        L::GENERAL => "written".into(),
        L::SHADER_READ_ONLY_OPTIMAL | L::DEPTH_READ_ONLY_OPTIMAL => "read".into(),
        L::COLOR_ATTACHMENT_OPTIMAL | L::DEPTH_ATTACHMENT_OPTIMAL => "drawn".into(),
        L::TRANSFER_SRC_OPTIMAL => "copied from".into(),
        L::TRANSFER_DST_OPTIMAL => "copied to".into(),
        l => format!("{l:?}").to_lowercase(),
    }
}
pub(super) unsafe extern "system" fn barrier(c: vk::CommandBuffer, info: *const vk::DependencyInfo<'_>) {
    let d = unsafe { &*info };
    for b in unsafe { slice(d.p_memory_barriers, d.memory_barrier_count) } {
        let from = format!("{:?} {:?}", b.src_stage_mask, b.src_access_mask);
        let to = format!("{:?} {:?}", b.dst_stage_mask, b.dst_access_mask);
        note(c, |_| Line::new("wait for buffers", format!(": {from} -> {to}")));
    }
    for b in unsafe { slice(d.p_image_memory_barriers, d.image_memory_barrier_count) } {
        let from = format!("{:?} {:?}", b.src_stage_mask, b.src_access_mask);
        let to = format!("{:?} {:?}", b.dst_stage_mask, b.dst_access_mask);
        let r = b.subresource_range;
        let part = match (r.base_mip_level, r.level_count) {
            (0, vk::REMAINING_MIP_LEVELS) => String::new(),
            (at, 1) => format!(" mip {at}"),
            (at, n) => format!(" mips {at} and {n} more"),
        };
        let change = format!("{} -> {}", layout(b.old_layout), layout(b.new_layout));
        note(c, |s| Line::new(format!("{}{part}: {change}", s.image(b.image)), format!(", {from} -> {to}")));
    }
}
pub(super) unsafe extern "system" fn pipeline(c: vk::CommandBuffer, _: vk::PipelineBindPoint, p: vk::Pipeline) {
    let mut s = state();
    if s.quiet {
        return;
    }
    let name = s.pipes.get(&raw(p)).cloned().unwrap_or("nothing".into());
    s.commands.entry(raw(c)).or_default().pipe = name;
}
pub(super) unsafe extern "system" fn sets(
    _: vk::CommandBuffer,
    _: vk::PipelineBindPoint,
    _: vk::PipelineLayout,
    _: u32,
    _: u32,
    _: *const vk::DescriptorSet,
    _: u32,
    _: *const u32,
) {
}
pub(super) unsafe extern "system" fn push(
    c: vk::CommandBuffer,
    _: vk::PipelineLayout,
    _: vk::ShaderStageFlags,
    _: u32,
    size: u32,
    values: *const c_void,
) {
    if state().quiet {
        return;
    }
    let bytes = unsafe { slice(values.cast::<u8>(), size) };
    let words = bytes.chunks(4).map(|w| {
        let word = w.iter().rev().fold(0u32, |a, b| a << 8 | *b as u32);
        format!(" {word:x}")
    });
    state().commands.entry(raw(c)).or_default().push = words.collect();
}
pub(super) unsafe extern "system" fn dispatch(c: vk::CommandBuffer, x: u32, y: u32, z: u32) {
    work(c, format!("run {x}x{y}x{z}"), String::new());
}
pub(super) unsafe extern "system" fn dispatch_indirect(c: vk::CommandBuffer, b: vk::Buffer, at: u64) {
    let from = state().place(b, at);
    work(c, "run counted".into(), format!(" by {from}"));
}
pub(super) unsafe extern "system" fn begin_rendering(c: vk::CommandBuffer, info: *const vk::RenderingInfo<'_>) {
    let i = unsafe { &*info };
    let colors = unsafe { slice(i.p_color_attachments, i.color_attachment_count) };
    let depth = unsafe { slice(i.p_depth_attachment, 1) };
    let clears: Vec<_> = colors.iter().map(|a| unsafe { a.clear_value.color.uint32 }).collect();
    let far = depth.first().map(|a| unsafe { a.clear_value.depth_stencil.depth });
    note(c, |s| {
        let one = |a: &vk::RenderingAttachmentInfo<'_>| {
            let clear = if a.load_op == vk::AttachmentLoadOp::CLEAR { " cleared" } else { "" };
            format!("{}{clear}", s.view(a.image_view))
        };
        let all: Vec<_> = colors.iter().chain(depth).map(one).collect();
        Line::new(format!("draw into {}", all.join(", ")), format!(" with {clears:x?} {far:?}"))
    });
}
pub(super) unsafe extern "system" fn end_rendering(c: vk::CommandBuffer) {
    note(c, |_| Line::new("drawn", ""));
}
pub(super) unsafe extern "system" fn viewport(c: vk::CommandBuffer, _: u32, count: u32, all: *const vk::Viewport) {
    for v in unsafe { slice(all, count) } {
        note(c, |_| Line::Fine(format!("part {} {} {} {}", v.x, v.y, v.width, v.height)));
    }
}
pub(super) unsafe extern "system" fn scissor(c: vk::CommandBuffer, _: u32, count: u32, all: *const vk::Rect2D) {
    for r in unsafe { slice(all, count) } {
        let (o, e) = (r.offset, r.extent);
        note(c, |_| Line::Fine(format!("only {} {} {} {}", o.x, o.y, e.width, e.height)));
    }
}
pub(super) unsafe extern "system" fn draw(c: vk::CommandBuffer, corners: u32, count: u32, _: u32, _: u32) {
    work(c, format!("draw {corners}x{count}"), String::new());
}
pub(super) unsafe extern "system" fn draw_indirect(c: vk::CommandBuffer, b: vk::Buffer, at: u64, _: u32, _: u32) {
    let from = state().place(b, at);
    work(c, "draw counted".into(), format!(" by {from}"));
}
pub(super) unsafe extern "system" fn mesh_indirect(c: vk::CommandBuffer, b: vk::Buffer, at: u64, _: u32, _: u32) {
    let from = state().place(b, at);
    work(c, "draw meshes counted".into(), format!(" by {from}"));
}
pub(super) unsafe extern "system" fn copy_buffer(
    c: vk::CommandBuffer,
    from: vk::Buffer,
    to: vk::Buffer,
    count: u32,
    all: *const vk::BufferCopy,
) {
    for r in unsafe { slice(all, count) } {
        note(c, |s| {
            let more = format!(" {} -> {}", s.place(from, r.src_offset), s.place(to, r.dst_offset));
            Line::new(format!("copy {} bytes", r.size), more)
        });
    }
}
pub(super) unsafe extern "system" fn copy_to_image(
    c: vk::CommandBuffer,
    from: vk::Buffer,
    to: vk::Image,
    _: vk::ImageLayout,
    count: u32,
    all: *const vk::BufferImageCopy,
) {
    for r in unsafe { slice(all, count) } {
        note(c, |s| Line::new(format!("fill {}", s.image(to)), format!(" from {}", s.place(from, r.buffer_offset))));
    }
}
pub(super) unsafe extern "system" fn copy_from_image(
    c: vk::CommandBuffer,
    from: vk::Image,
    _: vk::ImageLayout,
    to: vk::Buffer,
    count: u32,
    all: *const vk::BufferImageCopy,
) {
    for r in unsafe { slice(all, count) } {
        note(c, |s| Line::new(format!("read out {}", s.image(from)), format!(" to {}", s.place(to, r.buffer_offset))));
    }
}
pub(super) unsafe extern "system" fn blit(
    c: vk::CommandBuffer,
    from: vk::Image,
    _: vk::ImageLayout,
    to: vk::Image,
    _: vk::ImageLayout,
    count: u32,
    all: *const vk::ImageBlit,
    _: vk::Filter,
) {
    for r in unsafe { slice(all, count) } {
        let at = |o: [vk::Offset3D; 2]| o.map(|o| [o.x, o.y]);
        let more = format!(" {:?} -> {:?}", at(r.src_offsets), at(r.dst_offsets));
        note(c, |s| Line::new(format!("scale {} into {}", s.image(from), s.image(to)), more));
    }
}
pub(super) unsafe extern "system" fn clear(
    c: vk::CommandBuffer,
    i: vk::Image,
    _: vk::ImageLayout,
    color: *const vk::ClearColorValue,
    _: u32,
    _: *const vk::ImageSubresourceRange,
) {
    let more = format!(" with {:x?}", unsafe { (*color).uint32 });
    note(c, |s| Line::new(format!("clear {}", s.image(i)), more));
}
pub(super) unsafe extern "system" fn fill(c: vk::CommandBuffer, b: vk::Buffer, at: u64, size: u64, value: u32) {
    note(c, |s| Line::new(format!("fill {size} bytes"), format!(" at {} with {value:x}", s.place(b, at))));
}
pub(super) unsafe extern "system" fn update(c: vk::CommandBuffer, b: vk::Buffer, at: u64, size: u64, _: *const c_void) {
    note(c, |s| Line::new(format!("update {size} bytes"), format!(" at {}", s.place(b, at))));
}
pub(super) unsafe extern "system" fn timestamp(
    c: vk::CommandBuffer,
    _: vk::PipelineStageFlags2,
    _: vk::QueryPool,
    query: u32,
) {
    note(c, |_| if query.is_multiple_of(2) { Line::Begin(query) } else { Line::End });
}
