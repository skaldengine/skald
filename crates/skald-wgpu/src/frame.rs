use crate::{Card, Image, image::extent, store::STEP};
use bytemuck::NoUninit;
use skald_draw::BLOCK;
use wgpu::*;

const ALIGN: usize = 16;

#[derive(Clone)]
pub(crate) enum Count {
    Groups([u32; 3]),
    Corners(u32, u32),
    From(Buffer, u64),
}
pub(crate) struct Line {
    pub pipe: RenderPipeline,
    pub own: BindGroup,
    pub sheets: Option<BindGroup>,
    pub block: u32,
    pub count: Count,
}
pub(crate) enum Order {
    Compute { pipe: ComputePipeline, own: BindGroup, block: u32, count: Count },
    Draw { colors: Vec<(TextureView, Option<[f32; 4]>)>, depth: Option<(TextureView, Option<f32>)>, lines: Vec<Line> },
    Copy { from: Image, to: Image, at: [u32; 2] },
}

pub struct Frame<'a> {
    pub card: &'a Card,
    table: Vec<u8>,
    blocks: Vec<u8>,
    orders: Vec<Order>,
}
impl<'a> Frame<'a> {
    pub fn new(card: &'a Card) -> Self {
        Self { card, table: vec![0; ALIGN], blocks: vec![], orders: vec![] }
    }
    pub fn data<T: NoUninit>(&mut self, all: &[T]) -> u64 {
        let at = self.table.len();
        self.table.extend_from_slice(bytemuck::cast_slice(all));
        self.table.resize(self.table.len().next_multiple_of(ALIGN), 0);
        at as u64
    }
    pub fn copy(&mut self, from: &Image, to: &Image, at: [u32; 2]) {
        self.orders.push(Order::Copy { from: from.clone(), to: to.clone(), at });
    }
    pub(crate) fn block(&mut self, bytes: &[u8; BLOCK]) -> u32 {
        let at = self.blocks.len();
        self.blocks.extend_from_slice(bytes);
        self.blocks.resize(at + STEP, 0);
        at as u32
    }
    pub(crate) fn order(&mut self, order: Order) {
        self.orders.push(order);
    }
    pub fn submit(self) {
        self.submit_and(|_| {});
    }
    pub fn submit_and(self, more: impl FnOnce(&mut CommandEncoder)) {
        let Card { device, queue, tables, store, .. } = self.card;
        let mut store = store.borrow_mut();
        store.take((device, queue), tables, &self.table, &self.blocks);
        let common = (&store.group, &self.card.shared.1);
        let mut orders = device.create_command_encoder(&CommandEncoderDescriptor { label: Some("frame") });
        let is_compute = |o: &Order| matches!(o, Order::Compute { .. });
        for part in self.orders.chunk_by(|a, b| is_compute(a) && is_compute(b)) {
            match &part[0] {
                Order::Compute { .. } => compute(&mut orders, common, part),
                Order::Draw { colors, depth, lines } => draw(&mut orders, common, (&colors[..], depth), lines),
                Order::Copy { from, to, at } => {
                    orders.copy_texture_to_texture(from.place(0, [0; 2]), to.place(0, *at), extent(from.size));
                }
            }
        }
        more(&mut orders);
        queue.submit([orders.finish()]);
    }
}

fn compute(orders: &mut CommandEncoder, (tables, shared): (&BindGroup, &BindGroup), part: &[Order]) {
    let mut pass = orders.begin_compute_pass(&Default::default());
    pass.set_bind_group(1, shared, &[]);
    for order in part {
        let Order::Compute { pipe, own, block, count } = order else { continue };
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, tables, &[*block]);
        pass.set_bind_group(2, own, &[]);
        match count {
            Count::Groups([x, y, z]) => pass.dispatch_workgroups(*x, *y, *z),
            Count::From(buffer, at) => pass.dispatch_workgroups_indirect(buffer, *at),
            Count::Corners(..) => {}
        }
    }
}

type On<'a> = (&'a [(TextureView, Option<[f32; 4]>)], &'a Option<(TextureView, Option<f32>)>);

fn draw(orders: &mut CommandEncoder, (tables, shared): (&BindGroup, &BindGroup), (colors, depth): On, lines: &[Line]) {
    let mut attached = vec![];
    for (view, clear) in colors {
        let clear = clear.map(|[r, g, b, a]| Color { r: r.into(), g: g.into(), b: b.into(), a: a.into() });
        let ops = Operations { load: clear.map_or(LoadOp::Load, LoadOp::Clear), store: StoreOp::Store };
        attached.push(Some(RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops }));
    }
    let depth = depth.as_ref().map(|(view, clear)| RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(Operations { load: clear.map_or(LoadOp::Load, LoadOp::Clear), store: StoreOp::Store }),
        stencil_ops: None,
    });
    let mut pass = orders.begin_render_pass(&RenderPassDescriptor {
        color_attachments: &attached,
        depth_stencil_attachment: depth,
        ..Default::default()
    });
    pass.set_bind_group(1, shared, &[]);
    for line in lines {
        pass.set_pipeline(&line.pipe);
        pass.set_bind_group(0, tables, &[line.block]);
        pass.set_bind_group(2, &line.own, &[]);
        if let Some(sheets) = &line.sheets {
            pass.set_bind_group(3, sheets, &[]);
        }
        match &line.count {
            Count::Corners(corners, copies) => pass.draw(0..*corners, 0..*copies),
            Count::From(buffer, at) => pass.draw_indirect(buffer, *at),
            Count::Groups(_) => {}
        }
    }
}
