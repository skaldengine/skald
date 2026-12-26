use super::super::{
    character::grounded,
    entity::{set_yaw, yaw},
    object::name_of,
};
use crate::world::World;
use glam::Vec3;
use std::ffi::c_int;

pub const CLOCK: u32 = u32::MAX;
const LONGEST: usize = 48;

#[derive(Clone, Copy)]
pub enum Small {
    Number(f64),
    Truth(bool),
    Vector(Vec3),
    Text([u8; LONGEST], usize),
}

const POS: c_int = 0;
const YAW: c_int = 1;
const VISIBLE: c_int = 2;
const GLOW: c_int = 3;
const SCALE: c_int = 4;
const VEL: c_int = 5;
const ID: c_int = 6;
const ALIVE: c_int = 7;
const FORWARD: c_int = 8;
const RIGHT: c_int = 9;
const UP: c_int = 10;
const GROUNDED: c_int = 11;
const NOW: c_int = 12;
const DT: c_int = 13;
const REAL_DT: c_int = 14;
const NAME: c_int = 15;

pub fn number_of(name: &[u8]) -> c_int {
    match name {
        b"pos" => POS,
        b"yaw" => YAW,
        b"visible" => VISIBLE,
        b"glow" => GLOW,
        b"scale" => SCALE,
        b"vel" => VEL,
        b"id" => ID,
        b"alive" => ALIVE,
        b"forward" => FORWARD,
        b"right" => RIGHT,
        b"up" => UP,
        b"grounded" => GROUNDED,
        b"now" => NOW,
        b"dt" => DT,
        b"real_dt" => REAL_DT,
        b"name" => NAME,
        _ => -1,
    }
}

pub fn read(w: &World, id: u32, field: c_int) -> Option<Small> {
    use Small::*;
    if id == CLOCK {
        return Some(Number(match field {
            NOW => w.time,
            DT => w.dt as f64,
            REAL_DT => w.input.dt.min(0.05) as f64,
            SCALE => w.time_scale as f64,
            _ => return None,
        }));
    }
    let e = w.get(id)?;
    Some(match field {
        POS => Vector(w.place_now(id).pos),
        YAW => Number(yaw(w, id) as f64),
        VISIBLE => Truth(e.visible),
        GLOW => Number(e.glow as f64),
        SCALE => Number(w.local_place(id).scale.x as f64),
        VEL => Vector(match w.vel2(id) {
            Some(v) => v.extend(0.0),
            None => e.char.as_deref()?.vel,
        }),
        ID => Number(id as f64),
        ALIVE => Truth(true),
        FORWARD => Vector(e.rot * Vec3::NEG_Z),
        RIGHT => Vector(e.rot * Vec3::X),
        UP => Vector(e.rot * Vec3::Y),
        GROUNDED => Truth(grounded(Some(e))),
        NAME => {
            let mut text = [0; LONGEST];
            let name = name_of(w, id)?;
            text.get_mut(..name.len())?.copy_from_slice(name.as_bytes());
            Text(text, name.len())
        }
        _ => return None,
    })
}

pub fn write(w: &mut World, id: u32, field: c_int, v: Small) -> Option<()> {
    use Small::*;
    if let (VEL, Vector(v), Some(_)) = (field, v, w.vel2(id)) {
        w.set_vel2(id, v.truncate());
        return Some(());
    }
    w.get(id)?;
    match (field, v) {
        (POS, Vector(v)) => w.change_place(id, |p| p.pos = v),
        (YAW, Number(v)) => set_yaw(w, id, v as f32),
        (VISIBLE, Truth(v)) => w.get_mut(id)?.visible = v,
        (GLOW, Number(v)) => w.get_mut(id)?.glow = v as f32,
        (SCALE, Number(v)) => w.change_local(id, |p| p.scale = Vec3::splat(v as f32)),
        (VEL, Vector(v)) => w.get_mut(id)?.char.as_deref_mut()?.want = v,
        _ => return None,
    }
    Some(())
}
