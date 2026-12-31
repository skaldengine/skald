use super::{
    Host, gpu, list, shaders,
    shapes::{ball, round},
    state::{Line, state},
};
use crate::{
    Field, GlassDesc, GroomDesc, Instance, LayerDesc, Looks, MaterialDesc, Renderer, Seed, SkinDesc, View, view::Camera,
};
use anyhow::{Result, ensure};
use glam::{Mat4, Quat, Vec3};
use skald_asset::{Format, Model, volume};
use skald_gpu::{Menus, ShaderPaths};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const SIZE: [u32; 2] = [640, 360];
const STEP: f32 = 1.0 / 60.0;

pub(super) struct Stage {
    pub r: Renderer,
    pub views: Vec<View>,
    pub parts: Vec<[f32; 4]>,
    pub out: [u32; 2],
    pub wrong: Option<Vec<String>>,
    _turn: MutexGuard<'static, ()>,
}

pub(super) fn paint(tint: [f32; 3], rough: f32) -> MaterialDesc {
    MaterialDesc {
        a: LayerDesc { set: String::new(), tint, rough, metal: 0.0, ..Default::default() },
        ..Default::default()
    }
}
pub(super) fn materials() -> Vec<(String, MaterialDesc)> {
    let stone = paint([0.5, 0.5, 0.45], 0.8);
    let all = [
        ("ground", paint([0.3, 0.4, 0.2], 1.0)),
        ("ember", MaterialDesc { emissive: [4.0, 1.0, 0.2], ..stone.clone() }),
        ("glass", MaterialDesc { glass: Some(GlassDesc::default()), ..Default::default() }),
        ("stain", MaterialDesc { decal: Some(Default::default()), ..stone.clone() }),
        ("skin", MaterialDesc { special: "skin".into(), skin: Some(SkinDesc::default()), sss: 0.5, ..stone.clone() }),
        ("fur", MaterialDesc { groom: Some(GroomDesc::default()), ..stone.clone() }),
        ("stone", stone),
    ];
    all.map(|(n, d)| (n.to_string(), d)).into()
}

impl Stage {
    pub fn new() -> Result<Self> {
        Self::on(Host::Strong, None)
    }
    pub fn with(way: Menus) -> Result<Self> {
        Self::on(Host::Intel, Some(way))
    }
    pub fn on(host: Host, way: Option<Menus>) -> Result<Self> {
        Self::drawn_by(host, way, shaders()?)
    }
    pub fn drawn_by(host: Host, way: Option<Menus>, shaders: ShaderPaths) -> Result<Self> {
        static TURN: Mutex<()> = Mutex::new(());
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let gpu = gpu(host)?;
        way.into_iter().for_each(|w| gpu.draw_menus(w));
        let mut r = Renderer::new(&gpu, shaders)?;
        r.res.set_materials(&materials())?;
        let mut s = Self { r, views: vec![View::default()], parts: vec![], out: SIZE, wrong: None, _turn: turn };
        s.look(0, Vec3::new(0.0, 2.0, 7.0));
        Ok(s)
    }
    pub fn real(host: Host, shaders: ShaderPaths) -> Result<Self> {
        let mut s = Self::drawn_by(host, None, shaders)?;
        s.r.blue_noise = s.r.res.texture("blue", &volume([128, 128, 1], Format::Rg8, vec![128; 128 * 128 * 2]))?;
        s.r.set_font(&volume([4, 4, 1], Format::R8, vec![255; 16]))?;
        for name in ["snow_fresh", "snow_packed", "moss"] {
            s.set(name)?;
        }
        s.wrong = Some(vec![]);
        Ok(s)
    }
    pub fn set(&mut self, name: &str) -> Result<()> {
        let white = |format, bytes: usize| volume([4, 4, 1], format, vec![255; bytes]);
        self.r.res.set(name, &[white(Format::Rgba16f, 128), white(Format::Rg8, 32), white(Format::R8, 16)])
    }
    pub fn right(&mut self) -> Result<()> {
        let all: std::collections::BTreeSet<_> = self.wrong.take().unwrap_or_default().into_iter().collect();
        ensure!(all.is_empty(), "a real card would not take this:\n{}", all.into_iter().collect::<Vec<_>>().join("\n"));
        Ok(())
    }
    pub fn look(&mut self, view: usize, pos: Vec3) {
        self.views[view].cam = Camera { pos, target: Vec3::Y, ..Default::default() };
        self.views[view].fade = 1.0;
    }
    pub fn view(&mut self) -> &mut View {
        &mut self.views[0]
    }
    pub fn put(&mut self, material: &str, at: Vec3, size: Vec3) -> Result<()> {
        let mesh = match self.r.res.mesh_ids.get(material) {
            Some(m) => *m,
            None => self.r.res.mesh(material, ball(material, false)?)?,
        };
        let new = Instance::new(mesh, Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, at));
        self.add(new);
        Ok(())
    }
    pub fn meadow(&mut self, material: &str, height: f32) {
        let looks = Looks { models: vec![material.into()], far: 30.0, wind: true, ..Default::default() };
        let at = |i: usize| Vec3::new((i % 10) as f32 * 0.4 - 2.0, 0.0, (i / 10) as f32 * -0.4);
        let seeds = (0..100).map(|i| Seed::new(at(i), Quat::IDENTITY, height * 0.5, 0, 0.5)).collect();
        self.view().fields.push(Arc::new(Field::new(looks, seeds, &[1.0])));
    }
    pub fn wood(&mut self) -> Result<()> {
        self.r.res.mesh("tree", round("tree", ("stone", false), 2.0)?)?;
        let looks = Looks { models: vec!["tree".into()], wind: true, rt: true, ..Default::default() };
        let at = |i: usize| Vec3::new((i % 10) as f32 * 5.0 - 22.0, 0.0, (i / 10) as f32 * -8.0);
        let seeds = (0..100).map(|i| Seed::new(at(i), Quat::IDENTITY, 1.0, 0, 0.5)).collect();
        self.view().fields.push(Arc::new(Field::new(looks, seeds, &[2.0])));
        Ok(())
    }
    pub fn does(&self, what: &str) -> usize {
        let s = state();
        let lines = s.frames.last().into_iter().flat_map(|f| &f.lines);
        lines.filter(|l| matches!(l, Line::Work { text, .. } if text.contains(what))).count()
    }
    pub fn figure(&mut self, material: &str, at: Vec3) -> Result<()> {
        self.person(material, ball(material, true)?, at).map(drop)
    }
    pub fn person(&mut self, name: &str, model: Model, at: Vec3) -> Result<u32> {
        let mesh = self.r.res.mesh(name, model)?;
        let who = self.r.res.add_skinned(mesh, 1)?;
        let place = Instance::new(mesh, Mat4::from_translation(at));
        self.add(Instance { skinned: Some(who), origin: Some((at, 2.0)), ..place });
        Ok(who)
    }
    fn add(&mut self, mut new: Instance) {
        for v in &mut self.views {
            new.id = v.instances.len() as u32 + 1;
            v.instances.push(new.clone());
        }
    }
    pub fn plain() -> Result<Self> {
        let mut s = Self::new()?;
        s.scenery()?;
        Ok(s)
    }
    pub fn weak() -> Result<Self> {
        let mut s = Self::on(Host::Weak, None)?;
        s.scenery()?;
        Ok(s)
    }
    pub fn intel() -> Result<Self> {
        let mut s = Self::on(Host::Intel, None)?;
        s.scenery()?;
        Ok(s)
    }
    pub fn scenery(&mut self) -> Result<()> {
        self.put("ground", Vec3::NEG_Y * 0.1, Vec3::new(30.0, 0.1, 30.0))?;
        self.put("stone", Vec3::new(-2.0, 1.0, 0.0), Vec3::ONE)?;
        self.put("ember", Vec3::new(2.0, 0.5, -1.0), Vec3::splat(0.5))
    }
    pub fn frames(&mut self, count: usize) -> Result<()> {
        for _ in 0..count {
            for v in &mut self.views {
                (v.time, v.dt) = (v.time + STEP, STEP);
            }
            if self.parts.is_empty() {
                self.r.render(&self.views[0], self.out, None)?;
            } else {
                self.r.render_split(&mut self.views, &self.parts, self.out, None, None)?;
            }
        }
        let faults = std::mem::take(&mut state().faults);
        if let Some(all) = &mut self.wrong {
            all.extend(faults);
            return Ok(());
        }
        ensure!(faults.is_empty(), "a real card would not take this:\n{}", faults.join("\n"));
        Ok(())
    }
    pub fn check(mut self, name: &str, show: &[usize]) -> Result<()> {
        let count = state().frames.len();
        self.frames(2)?;
        let mut all = std::mem::take(&mut state().frames);
        all.truncate(count);
        drop(self);
        list::check(name, &all, show)
    }
}
