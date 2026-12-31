#include "composite_types.slang"
#include "lamp_surface.slang"
#include "surface_light.slang"

struct On {
    Frame* f;
    Instance* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const float3 GRASS = float3(.06, .10, .03), EYE = float3(0, .29, .957);

float by_sun(Scene f, float sss, float3 n, float3 seen, float kind) {
    Pixel s = { 0, n, EYE, GRASS, 1, .8, 0, sss, kind, 0, 0, 1, far_side_of(kind, n, seen) };
    return lum(surface(f, s) * PI);
}
float by_lamp(float sss, float3 n, float3 seen, float kind, float3 dir) {
    LampSurf s = face_of(0, n, EYE, GRASS, float4(.8, 0, sss, kind));
    s.seen = far_side_of(kind, n, seen);
    Light l = {};
    l.kind = L_POINT;
    l.pos = dir;
    Ray2Lamp r = { dir, 1, 1, 1 };
    float3 diff, spec;
    lamp_on(s, l, r, diff, spec);
    return lum(GRASS * diff * PI);
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    bool low = id.x == 2 || id.x == 3, lamp = id.x > 3;
    float up = low ? .17 : .866, away = sqrt(1 - up * up) * (id.x == 3 ? 1 : -1), sss = id.x == 0 ? 0 : .6;
    float3 light = float3(0, up, away);
    on.f->sun_dir = light;
    on.f->sun_color = 1;
    float turn = (float(id.y) / 100 - .5) * PI * .98, lean = (id.y & 1) != 0 ? .15 : -.15;
    float3 seen = normalize(float3(sin(turn), lean, cos(turn))), n = float3(0, 1, 0);
    for (int k = 0; k < 2; k++) {
        float3 m = to_seen_side(n, seen, k == 0);
        float kind = k == 0 ? LEAF_KEPT : LEAF;
        float c = lamp ? by_lamp(sss, m, seen, kind, light) : by_sun(view(on.f), sss, m, seen, kind);
        on.o[(id.x * 101 + id.y) * 2 + k] = c / lum(GRASS);
    }
}
