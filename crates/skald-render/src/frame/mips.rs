//! Mip-Ketten für Bilder, die sich jedes Mal ändern.
use skald_gpu::{Cmd, Image, Use, vk};

/// Mip-Kette durch wiederholtes Verkleinern.
pub fn mips(cmd: &Cmd, img: &Image) {
    use vk::{AccessFlags2 as A, ImageLayout as L, PipelineStageFlags2 as S};
    cmd.using(img, Use::CopyDst);
    let d = &cmd.gpu.dev;
    let bar = |m: u32, from: L, to: L, sa: A, da: A| {
        vk::ImageMemoryBarrier2::default()
            .src_stage_mask(S::ALL_TRANSFER)
            .dst_stage_mask(S::ALL_TRANSFER)
            .src_access_mask(sa)
            .dst_access_mask(da)
            .old_layout(from)
            .new_layout(to)
            .image(img.raw)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: m,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
    };
    let put = |b: &[vk::ImageMemoryBarrier2]| unsafe {
        d.cmd_pipeline_barrier2(cmd.raw(), &vk::DependencyInfo::default().image_memory_barriers(b))
    };
    // Die gelesene Stufe geht mit der nächsten zusammen zurück: ein Befehl je Stufe statt zwei
    let mut back = None;
    for m in 1..img.mips {
        let read = bar(m - 1, L::TRANSFER_DST_OPTIMAL, L::TRANSFER_SRC_OPTIMAL, A::TRANSFER_WRITE, A::TRANSFER_READ);
        match back {
            Some(b) => put(&[b, read]),
            None => put(&[read]),
        }
        let sub = |mip| vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: mip,
            base_array_layer: 0,
            layer_count: 1,
        };
        let ext = |m: u32| {
            [
                vk::Offset3D::default(),
                vk::Offset3D { x: (img.w() >> m).max(1) as i32, y: (img.h() >> m).max(1) as i32, z: 1 },
            ]
        };
        let r = [vk::ImageBlit {
            src_subresource: sub(m - 1),
            src_offsets: ext(m - 1),
            dst_subresource: sub(m),
            dst_offsets: ext(m),
        }];
        unsafe {
            d.cmd_blit_image(
                cmd.raw(),
                img.raw,
                L::TRANSFER_SRC_OPTIMAL,
                img.raw,
                L::TRANSFER_DST_OPTIMAL,
                &r,
                vk::Filter::LINEAR,
            )
        }
        back = Some(bar(m - 1, L::TRANSFER_SRC_OPTIMAL, L::TRANSFER_DST_OPTIMAL, A::NONE, A::TRANSFER_WRITE));
    }
    if let Some(b) = back {
        put(&[b]);
    }
}
