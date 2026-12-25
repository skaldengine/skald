use mlua::{Error, Lua, Result, VmState};
use rapier3d::prelude::*;
use serde_json::{Value, json};
use std::cell::Cell;
use web_time::Instant;

const COLOURS: [[f64; 3]; 4] = [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1.0, 0.0, 0.0], [0.2, 0.6, 1.0]];
const TIMES: usize = 15;
const BOXES: usize = 400;
const STEPS: usize = 60;

pub fn lua(jit: bool) -> Result<Lua> {
    let lua = Lua::new();
    #[cfg(feature = "jit")]
    lua.enable_jit(jit);
    #[cfg(not(feature = "jit"))]
    assert!(!jit, "build with --features jit");
    let paint = lua.create_function(|_, k: i64| {
        let found = usize::try_from(k).ok().and_then(|k| COLOURS.get(k));
        found.map(|c| c.to_vec()).ok_or_else(|| Error::runtime(format!("no such colour: {k}")))
    })?;
    lua.globals().set("paint", paint)?;
    Ok(lua)
}

pub fn colour(lua: &Lua) -> Result<[f64; 3]> {
    let c: Vec<f64> = lua.load(include_str!("spike.luau")).set_name("spike").eval()?;
    c.try_into().map_err(|c| Error::runtime(format!("three numbers expected, not {c:?}")))
}

pub fn refusals(lua: &Lua) -> Result<Value> {
    let grammar = lua.load("local = 3").exec().err().map(|e| e.to_string());
    let thrown = lua.load("error('nobody catches this')").exec().err().map(|e| e.to_string());
    let left = Cell::new(10_000);
    lua.set_interrupt(move |_| {
        left.set(left.get() - 1);
        if left.get() == 0 { Err(Error::runtime("too long")) } else { Ok(VmState::Continue) }
    });
    let endless = lua.load("while true do end").exec().err().map(|e| e.to_string());
    lua.remove_interrupt();
    Ok(json!({ "grammar": grammar, "thrown": thrown, "endless": endless }))
}

pub fn threads() -> Value {
    let spawned = std::thread::Builder::new().spawn(|| ()).err().map(|e| e.to_string());
    let (told, ear) = std::sync::mpsc::channel();
    rayon::spawn(move || told.send(()).unwrap_or(()));
    let at_once = ear.try_recv().is_ok();
    rayon::join(|| (), || ());
    json!({ "spawn_error": spawned, "rayon_spawn_ran_at_once": at_once,
        "rayon_spawn_ran_after_join": at_once || ear.try_recv().is_ok(), "rayon_threads": rayon::current_num_threads() })
}

pub fn unpacking() -> bool {
    let corners: Vec<[f32; 4]> = (0..5000).map(|k| [k as f32, (k % 7) as f32, 0.5, 1.0]).collect();
    let packed = meshopt::encode_vertex_buffer(&corners).expect("a buffer to pack");
    let small = zstd::encode_all(&packed[..], 3).expect("zstd packs");
    let back = zstd::decode_all(&small[..]).expect("zstd unpacks");
    let again: Vec<[f32; 4]> = meshopt::decode_vertex_buffer(&back, corners.len()).expect("a buffer to unpack");
    again == corners && small.len() < corners.len() * 16
}

fn boxes() -> PhysicsWorld {
    let mut w = PhysicsWorld::default();
    w.colliders.insert(ColliderBuilder::cuboid(50.0, 0.5, 50.0).build());
    for k in 0..BOXES {
        let (x, y, z) = (k % 10, k / 100, k / 10 % 10);
        let at = Vector::new(x as f32 * 1.3, 1.5 + y as f32 * 1.2, z as f32 * 1.3 + y as f32 * 0.2);
        let body = w.bodies.insert(RigidBodyBuilder::dynamic().translation(at).build());
        w.colliders.insert_with_parent(ColliderBuilder::cuboid(0.5, 0.5, 0.5).build(), body, &mut w.bodies);
    }
    w
}

fn timed(mut f: impl FnMut() -> f64) -> Value {
    let mut all = vec![];
    let mut result = 0.0;
    for _ in 0..TIMES {
        let t = Instant::now();
        result = f();
        all.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    all.sort_by(f64::total_cmp);
    json!({ "best_ms": all[0], "middle_ms": all[TIMES / 2], "worst_ms": all[TIMES - 1], "result": result })
}

pub fn speed(lua: &Lua) -> Result<Value> {
    let load = lua.load(include_str!("load.luau")).set_name("load").into_function()?;
    load.call::<f64>(())?;
    let script = timed(|| load.call(()).unwrap_or(f64::NAN));
    let physics = timed(|| {
        let mut w = boxes();
        (0..STEPS).for_each(|_| w.step());
        w.bodies.iter().map(|b| f64::from(b.1.translation().y)).sum()
    });
    Ok(json!({ "script": script, "physics": physics }))
}

pub fn everything(jit: bool) -> Result<([f64; 3], Value)> {
    let lua = lua(jit)?;
    let c = colour(&lua)?;
    let said = json!({ "colour": c, "refusals": refusals(&lua)?, "threads": threads(), "unpacking": unpacking(),
        "speed": speed(&lua)? });
    Ok((c, said))
}
