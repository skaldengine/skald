//! Drei Gewehre und die zwei Hände dazu. Der Lauf zeigt nach −z, oben ist y. Griff und Vorderschaft liegen bei allen
//! an derselben Stelle, deshalb passen dieselben Hände an jedes.
use super::parts::{ring, slab, tube, turned};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
/// Was alle haben: Griff, Abzug, Schaft
fn body(m: &mut RawMesh, stock: &str) {
    turned(m, "grip", V(0.0, -0.045, 0.050), V(0.015, 0.056, 0.021), 0.009, Mat3::from_rotation_x(-0.28));
    ring(m, "iron", V(0.0, -0.022, -0.010), Vec3::X, 0.024, 0.0032, 24);
    tube(m, "steel", V(0.0, -0.006, -0.006), V(0.0, -0.030, -0.012), 0.004, 0.003, 10);
    turned(m, stock, V(0.0, 0.012, 0.215), V(0.0145, 0.032, 0.110), 0.010, Mat3::from_rotation_x(0.10));
    slab(m, "grip", V(0.0, -0.004, 0.328), V(0.0165, 0.056, 0.011), 0.008);
}
/// Kimme und Korn, die Linie liegt bei `y`. Vorn ein leuchtender Punkt
fn sights(m: &mut RawMesh, y: f32, front: f32) {
    for x in [-0.0085, 0.0085] {
        slab(m, "iron", V(x, y - 0.006, 0.045), V(0.0028, 0.010, 0.006), 0.0015);
    }
    slab(m, "iron", V(0.0, y - 0.017, 0.045), V(0.012, 0.006, 0.010), 0.002);
    slab(m, "iron", V(0.0, y - 0.014, front), V(0.0028, 0.013, 0.005), 0.0015);
    tube(m, "lit", V(0.0, y, front + 0.003), V(0.0, y, front - 0.004), 0.0030, 0.0030, 10);
}
/// Schnell: kurzer Lauf, langes Magazin, 0,95 m
pub fn repeater() -> RawMesh {
    mesh(|m| {
        body(m, "grip");
        slab(m, "iron", V(0.0, 0.034, -0.060), V(0.021, 0.035, 0.170), 0.007);
        slab(m, "steel", V(0.0, 0.073, -0.090), V(0.010, 0.006, 0.140), 0.002);
        for s in [-1.0, 1.0] {
            slab(m, "paint", V(0.0208 * s, 0.040, -0.120), V(0.0022, 0.010, 0.070), 0.0015);
        }
        turned(m, "iron", V(0.0, -0.062, -0.135), V(0.0120, 0.080, 0.026), 0.006, Mat3::from_rotation_x(0.16));
        slab(m, "grip", V(0.0, 0.022, -0.315), V(0.0200, 0.034, 0.090), 0.009);
        for k in 0..4 {
            slab(m, "iron", V(0.0, 0.026, -0.255 - k as f32 * 0.040), V(0.0215, 0.012, 0.008), 0.003);
        }
        tube(m, "iron", V(0.0, 0.040, -0.390), V(0.0, 0.040, -0.560), 0.0110, 0.0105, 16);
        tube(m, "iron", V(0.0, 0.040, -0.545), V(0.0, 0.040, -0.605), 0.0170, 0.0160, 16);
        sights(m, 0.095, -0.385);
    })
}
/// Schrot: dicker Lauf, darunter das Röhrenmagazin mit dem Vorderschaft, 1,0 m
pub fn scatter() -> RawMesh {
    mesh(|m| {
        body(m, "wood");
        slab(m, "iron", V(0.0, 0.028, -0.045), V(0.0210, 0.038, 0.135), 0.008);
        slab(m, "steel", V(0.0218, 0.036, -0.040), V(0.0015, 0.014, 0.045), 0.001);
        tube(m, "iron", V(0.0, 0.046, -0.170), V(0.0, 0.046, -0.660), 0.0145, 0.0140, 20);
        tube(m, "steel", V(0.0, 0.012, -0.170), V(0.0, 0.012, -0.560), 0.0125, 0.0125, 16);
        slab(m, "wood", V(0.0, 0.011, -0.310), V(0.0215, 0.023, 0.085), 0.012);
        for k in 0..5 {
            slab(m, "grip", V(0.0, 0.009, -0.250 - k as f32 * 0.030), V(0.0225, 0.014, 0.004), 0.002);
        }
        slab(m, "iron", V(0.0, 0.029, -0.545), V(0.0100, 0.026, 0.012), 0.004);
        // Vier rote Patronen an der Seite
        for k in 0..4 {
            let z = -0.105 + k as f32 * 0.026;
            tube(m, "paint", V(-0.030, 0.012, z), V(-0.030, 0.052, z), 0.0095, 0.0095, 12);
            tube(m, "yellow", V(-0.030, 0.002, z), V(-0.030, 0.013, z), 0.0098, 0.0098, 12);
        }
        sights(m, 0.078, -0.648);
    })
}
/// Genau: langer Lauf, Zielfernrohr, 1,3 m
pub fn longshot() -> RawMesh {
    mesh(|m| {
        body(m, "wood");
        slab(m, "iron", V(0.0, 0.032, -0.060), V(0.0195, 0.032, 0.165), 0.008);
        slab(m, "wood", V(0.0, 0.014, -0.330), V(0.0195, 0.026, 0.130), 0.012);
        tube(m, "iron", V(0.0, 0.042, -0.220), V(0.0, 0.042, -0.930), 0.0130, 0.0100, 18);
        tube(m, "iron", V(0.0, 0.042, -0.900), V(0.0, 0.042, -0.970), 0.0165, 0.0155, 16);
        slab(m, "iron", V(0.0, -0.022, -0.120), V(0.0120, 0.030, 0.034), 0.006);
        // Kammerstängel
        tube(m, "steel", V(0.018, 0.040, 0.035), V(0.056, 0.022, 0.046), 0.0045, 0.0045, 10);
        tube(m, "steel", V(0.054, 0.023, 0.046), V(0.068, 0.016, 0.050), 0.0090, 0.0080, 14);
        // Fernrohr auf zwei Ringen
        tube(m, "iron", V(0.0, 0.105, 0.060), V(0.0, 0.105, -0.200), 0.0140, 0.0140, 24);
        tube(m, "iron", V(0.0, 0.105, 0.105), V(0.0, 0.105, 0.045), 0.0190, 0.0170, 24);
        tube(m, "iron", V(0.0, 0.105, -0.180), V(0.0, 0.105, -0.270), 0.0170, 0.0250, 24);
        tube(m, "lit", V(0.0, 0.105, -0.2695), V(0.0, 0.105, -0.2715), 0.0200, 0.0200, 24);
        for z in [0.010, -0.130] {
            slab(m, "steel", V(0.0, 0.078, z), V(0.0110, 0.020, 0.010), 0.003);
            ring(m, "steel", V(0.0, 0.105, z), Vec3::Z, 0.0155, 0.0040, 28);
        }
    })
}
/// Unterarm von der Hand zum Bildrand, am Ende ein Ärmel
fn sleeve(m: &mut RawMesh, from: Vec3, to: Vec3) {
    let along = (to - from).normalize();
    tube(m, "joint", from - along * 0.020, from + along * 0.022, 0.0230, 0.0250, 20);
    tube(m, "wood", from + along * 0.016, to, 0.0270, 0.0400, 24);
    let cuff = from.lerp(to, 0.45);
    ring(m, "cloak", cuff, along, 0.0420, 0.0080, 32);
    tube(m, "cloak", cuff, to + along * 0.060, 0.0440, 0.0600, 28);
}
/// Rechte Hand am Griff, der Zeigefinger liegt am Abzug
pub fn hand_right() -> RawMesh {
    mesh(|m| {
        turned(m, "wood", V(0.012, -0.048, 0.082), V(0.0260, 0.0400, 0.0150), 0.012, Mat3::from_rotation_x(-0.28));
        for k in 0..3 {
            let (y, z) = (-0.040 - k as f32 * 0.0215, 0.022 + k as f32 * 0.0065);
            tube(m, "wood", V(0.029, y, z + 0.044), V(0.027, y - 0.002, z + 0.002), 0.0105, 0.0100, 14);
            tube(m, "joint", V(0.027, y - 0.002, z + 0.006), V(0.022, y - 0.002, z - 0.004), 0.0095, 0.0095, 12);
            tube(m, "wood", V(0.024, y - 0.002, z), V(-0.020, y - 0.003, z + 0.002), 0.0098, 0.0085, 14);
        }
        tube(m, "wood", V(0.029, -0.014, 0.060), V(0.024, -0.012, 0.012), 0.0100, 0.0092, 14);
        tube(m, "wood", V(0.024, -0.012, 0.014), V(0.004, -0.020, -0.012), 0.0088, 0.0078, 14);
        tube(m, "wood", V(-0.010, -0.018, 0.088), V(-0.026, -0.006, 0.058), 0.0120, 0.0105, 14);
        tube(m, "wood", V(-0.026, -0.006, 0.060), V(-0.025, 0.000, 0.018), 0.0102, 0.0088, 14);
        sleeve(m, V(0.018, -0.082, 0.106), V(0.105, -0.250, 0.430));
    })
}
/// Linke Hand unter dem Vorderschaft
pub fn hand_left() -> RawMesh {
    mesh(|m| {
        slab(m, "wood", V(-0.004, -0.024, -0.300), V(0.0270, 0.0110, 0.0420), 0.010);
        for k in 0..4 {
            let z = -0.335 + k as f32 * 0.0220;
            tube(m, "wood", V(0.020, -0.024, z), V(0.031, -0.006, z), 0.0098, 0.0094, 14);
            tube(m, "joint", V(0.031, -0.010, z), V(0.031, -0.001, z), 0.0092, 0.0092, 12);
            tube(m, "wood", V(0.031, -0.004, z), V(0.028, 0.026, z + 0.002), 0.0092, 0.0078, 14);
        }
        tube(m, "wood", V(-0.026, -0.022, -0.280), V(-0.032, 0.002, -0.302), 0.0110, 0.0098, 14);
        tube(m, "wood", V(-0.032, 0.000, -0.300), V(-0.029, 0.026, -0.316), 0.0096, 0.0080, 14);
        sleeve(m, V(-0.014, -0.036, -0.246), V(-0.190, -0.225, 0.050));
    })
}
