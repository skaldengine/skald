// Dissolve: burns away in patches with a glowing edge. When something dies, or the other way round when it appears.
//
// materials.toml, the layers of the thing stay as they are:
//     [robot]
//     a = { set = "steel" }
//     shader = "dissolve"
// In a script:
//     go(function()
//         tween(1.5, function(k) robot:shade{ gone = k } end)
//         robot:remove()
//     end)
// Skin and hair of a character take no shader. `e.dissolve = 0.5` works on everything, without the glow.
struct Values {
    float gone = 0; // 0 is whole, 1 is nothing
    float patches = 4; // per metre
    float width = .08; // of the glowing edge
    float3 fire = float3(12, 4, .7);
}

// Below 0 it is gone
float left(Point p, Values v) {
    float n = smoothstep(.12, .75, fbm(p.local * v.patches + p.seed * 50, 3));
    return n - lerp(-v.width, 1.01, saturate(v.gone));
}

bool hole(Point p, Values v) { return v.gone > 0 && left(p, v) < 0; }

void surface(inout Surface s, Point p, Values v) {
    if (v.gone <= 0) return;
    float hot = smoothstep(v.width, 0, left(p, v));
    s.color *= 1 - hot * .9;
    s.glow = v.fire * hot * hot;
}
