#include "composite_types.slang"
#include "lamp_surface.slang"
#include "surface_light.slang"

struct On {
    Frame* f;
    Instance* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const float3 COLOURS[3] = { float3(.06, .10, .03), float3(.30, .14, .03), float3(.03, .045, .02) };

float3 once(float3 c, float behind) { return (c * float3(1.55, 1.30, .42) + c.g * float3(.03, .03, 0)) * behind; }
float3 by_sun(Scene f, float3 c, float sss, float3 n) {
    Pixel s = { 0, n, float3(1, 0, 0), c, 1, .8, 0, sss, LEAF, 0, 0, 1, n };
    return surface(f, s) * PI;
}
float3 by_lamp(float3 c, float sss, float3 n) {
    LampSurf s = face_of(0, n, float3(1, 0, 0), c, float4(.8, 0, sss, LEAF));
    Light l = {};
    l.kind = L_POINT;
    Ray2Lamp r = { float3(0, 1, 0), 1, 1, 1 };
    float3 diff, spec;
    lamp_on(s, l, r, diff, spec);
    return c * diff * PI;
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    on.f->sun_dir = float3(0, 1, 0);
    on.f->sun_color = 1;
    float sss = id.y * .01;
    bool lamp = id.x == 3, front = id.x == 4;
    float3 c = COLOURS[id.x % 3], n = float3(0, front ? 1 : -1, 0);
    float3 now = lamp ? by_lamp(c, sss, n) : by_sun(view(on.f), c, sss, n);
    float3 was = lamp ? c * .49 : front ? c * .8 + once(c, .08) : once(c, .70);
    on.o[(id.x * 101 + id.y) * 2] = lum(now) / lum(was);
    on.o[(id.x * 101 + id.y) * 2 + 1] = now.g > 0 ? now.r / now.g / (c.r / c.g) : 1;
}
