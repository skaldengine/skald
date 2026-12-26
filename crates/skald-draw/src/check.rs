use crate::{Blend, Does, Format, Pass, Slot, Step};
use anyhow::{Result, ensure};

pub const BLOCK: usize = 128;
pub const TARGETS: usize = 8;
const BUFFERS: usize = 8;
const READ_IMAGES: usize = 16;
const WRITTEN_IMAGES: usize = 4;
const BYTES_PER_PIXEL: u32 = 32;
const GROUP: [u32; 3] = [256, 256, 64];
const GROUP_POINTS: u32 = 256;

pub(crate) fn pass(p: &Pass) -> Result<()> {
    let (name, block) = (p.name, p.block());
    ensure!(!p.steps.is_empty(), "The pass '{name}' has no steps.");
    ensure!(
        p.values % 4 == 0,
        "The values of the pass '{name}' have {} bytes, that has to be a multiple of 4.",
        p.values
    );
    ensure!(
        block <= BLOCK,
        "The pass '{name}' hands {block} bytes to its shaders: 8 for each buffer, 4 for each image and {} of values. \
         Every graphics card takes {BLOCK}, so put some of the values into a buffer.",
        p.values
    );
    p.steps.iter().try_for_each(|s| step(p, s))
}

fn step(p: &Pass, s: &Step) -> Result<()> {
    let at = format!("The step '{}' of the pass '{}'", s.name(), p.name);
    slots(p, s, &at)?;
    let buffers = s.reads.iter().chain(&s.writes).filter(|s| matches!(s, Slot::Buffer(_))).count();
    ensure!(
        buffers <= BUFFERS,
        "{at} uses {buffers} buffers, a browser allows {BUFFERS}. Put some of them into one buffer or split the step."
    );
    let sheets = match &s.does {
        Does::Raster { draws, .. } => draws.iter().map(|d| d.sheets as usize).max().unwrap_or(0),
        Does::Compute { .. } => 0,
    };
    let read = s.reads.len() + s.writes.len() - buffers - written(s).count() + sheets;
    ensure!(
        read <= READ_IMAGES,
        "{at} reads {read} images, a browser allows {READ_IMAGES}. Put some of them side by side or split the step."
    );
    let count = written(s).count();
    ensure!(
        count <= WRITTEN_IMAGES,
        "{at} writes {count} images, a browser allows {WRITTEN_IMAGES}. Pack them more tightly or split the step."
    );
    for i in written(s) {
        let (image, format) = p.images[i];
        ensure!(
            format.can_be_written(),
            "{at} writes the image '{image}' as {format:?}, a browser cannot. Use Rgba8, Rgba16F, R32F, R32U or Rg32U, \
             or draw on it."
        );
    }
    match &s.does {
        Does::Compute { group, .. } => compute(*group, &at),
        Does::Raster { .. } => raster(p, s, &at),
    }
}

fn written(s: &Step) -> impl Iterator<Item = usize> {
    s.writes.iter().filter_map(|s| if let Slot::Image(i) = s { Some(*i) } else { None })
}

fn slots(p: &Pass, s: &Step, at: &str) -> Result<()> {
    let title = |slot: Slot| match slot {
        Slot::Buffer(i) => p.buffers.get(i).map(|n| format!("buffer '{n}'")),
        Slot::Image(i) => p.images.get(i).map(|n| format!("image '{}'", n.0)),
    };
    let mut seen = vec![];
    for slot in s.reads.iter().chain(&s.writes).copied().chain(s.drawn_on()) {
        let Some(title) = title(slot) else { anyhow::bail!("{at} uses {slot:?}, which belongs to another pass.") };
        ensure!(
            !seen.contains(&slot),
            "{at} names the {title} twice. A buffer that it reads and writes belongs into 'writes' alone, and an image \
             cannot be read by the step that changes it: neither a browser nor an Intel HD 620 can do that."
        );
        seen.push(slot);
    }
    for c in s.counted() {
        let fits = matches!(c.buffer, Slot::Buffer(i) if i < p.buffers.len()) && !s.writes.contains(&c.buffer);
        ensure!(fits, "{at} takes its count from {:?}. That has to be a buffer which it does not write.", c.buffer);
        ensure!(c.offset % 4 == 0, "{at} takes its count from byte {}, that has to be a multiple of 4.", c.offset);
    }
    Ok(())
}

fn compute(group: [u32; 3], at: &str) -> Result<()> {
    let sides = group.iter().zip(GROUP).all(|(g, most)| (1..=most).contains(g));
    let fits = sides && group.iter().product::<u32>() <= GROUP_POINTS;
    ensure!(
        fits,
        "{at} computes {group:?} points in one group. A browser allows {GROUP_POINTS} together and {GROUP:?} per side."
    );
    Ok(())
}

fn raster(p: &Pass, s: &Step, at: &str) -> Result<()> {
    let Does::Raster { targets, depth, draws } = &s.does else { return Ok(()) };
    ensure!(!draws.is_empty(), "{at} draws nothing. Name at least one draw.");
    ensure!(!targets.is_empty() || depth.is_some(), "{at} has no image to draw on.");
    ensure!(
        s.writes.is_empty(),
        "{at} draws and also writes. Drawing changes only its targets, write in a compute step."
    );
    ensure!(
        targets.len() <= TARGETS,
        "{at} draws on {} images at once, a browser allows {TARGETS}. Split the step.",
        targets.len()
    );
    let format = |slot: Slot| if let Slot::Image(i) = slot { Some(p.images[i]) } else { None };
    let mut bytes: u32 = 0;
    for t in targets {
        let Some((image, format)) = format(t.image) else { anyhow::bail!("{at} draws on a buffer.") };
        ensure!(
            format.can_be_drawn() || p.also.contains(&format),
            "{at} draws on the image '{image}' as {format:?}, not every browser can. Use another format, such as Rgba16F."
        );
        let blends = draws.iter().any(|d| d.blend != Blend::Off);
        ensure!(
            format.can_be_blended() || p.also.contains(&format) || !blends,
            "{at} blends into the image '{image}', a browser cannot do that with {format:?}. Turn blending off or use \
             Rgba16F."
        );
        let (cost, align) = format.cost();
        bytes = bytes.next_multiple_of(align) + cost;
    }
    ensure!(
        bytes <= BYTES_PER_PIXEL,
        "{at} draws {bytes} bytes per pixel, a browser allows {BYTES_PER_PIXEL}. Use smaller formats or split the step."
    );
    if let Some(d) = depth {
        let fits = format(d.image).is_some_and(|f| f.1 == Format::Depth32F);
        ensure!(fits, "{at} has a depth image that is not Depth32F.");
    }
    Ok(())
}
