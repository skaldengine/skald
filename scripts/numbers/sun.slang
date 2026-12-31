#include "night.slang"
#include "sky.slang"
#include "sun_glow.slang"
#include "sun_veil.slang"

struct On {
    Frame* f;
    Air* a;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

float disc(bool computed, float share) {
    on.f->sun_disc = share;
    Scene f = view(on.f);
    return computed ? lum(sun_disc(f, 1, .3)) : lum(painted_disc(f, f.sun_dir));
}
float2 painted(float cloud, float n) {
    on.f->sun_disc = 1;
    on.f->cloud = cloud;
    Scene f = view(on.f);
    float3 bright = painted_bright(f);
    float t = painted_through(f, n, .4), all = lum(bright);
    return float2(lum(sun_spread(bright, bright, 0, t)), lum(sun_spread(0, bright, 1.1, t))) / all;
}
float2 fogged(float density) {
    on.f->sun_disc = 1;
    on.f->cam = float3(0, 10, 0);
    on.f->fog_density = density;
    on.f->fog_height = 40;
    on.f->fog_far = 400;
    on.f->fog_sky = 1;
    Scene f = view(on.f);
    float t = fog_before_sun(f, float3(0, .3, .954));
    float3 bright = sun_bright(f, 1);
    float mid = lum(sun_spread(sun_disc(f, 1, .3), bright, .3, t)), clear = lum(sun_disc(f, 1, .3));
    float inner = lum(sun_spread(sun_disc(f, 1, .9), bright, .9, t));
    return float2(mid / clear, lum(sun_spread(0, bright, 1.1, t)) / max(inner, 1e-9));
}
float2 hazy(float haze, float high, float degrees) {
    on.f->sun_disc = 1;
    on.f->cam = float3(0, 10, 0);
    on.a->haze = haze;
    float up = high + degrees * PI / 180;
    on.a->sun_dir = float3(0, sin(high), cos(high));
    Scene f = view(on.f);
    float3 d = float3(0, sin(up), cos(up)), bright = sun_bright(f, 1);
    float far = sun_far(f, d);
    return float2(lum(sun_aureole(f, d, 1)), lum(sun_spread(sun_disc(f, 1, far), bright, far, haze_veil(f))));
}
float2 edge(float haze) {
    float radius = on.f->sun_radius * 180 / PI, all = hazy(0, .31, radius * .3).y;
    float inner = hazy(haze, .31, radius * .9).y;
    return float2(hazy(haze, .31, radius * .3).y / all, hazy(haze, .31, radius * 1.1).y / inner);
}
float through(float far, float share) {
    on.f->sun_disc = 1;
    return lum(sun_spread(sun_disc(view(on.f), 1, far), sun_bright(view(on.f), 1), far, share));
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    on.f->air = on.a;
    on.f->sun_dir = float3(0, 1, 0);
    on.f->sun_color = 1;
    on.f->sun_radius = .005;
    float share = id.y * .01, now, then;
    if (id.x < 2) {
        now = disc(id.x == 0, share) / disc(id.x == 0, 1);
        then = share;
    } else if (id.x == 5) {
        float2 p = fogged(share * .003);
        now = p.x;
        then = p.y;
    } else if (id.x > 5) {
        float haze = id.x == 8 ? 1 : 1.8, high = id.x == 6 ? .052 : .31;
        float2 p = id.x == 9 ? edge(.5 + share * 2.5) : hazy(haze, high, share * 10 - 5);
        now = p.x;
        then = p.y;
    } else if (id.x > 2) {
        float2 p = painted(id.x == 3 ? .2 : .8, share);
        now = p.x;
        then = p.y;
    } else {
        now = through(.3, share) / disc(true, 1);
        then = through(1.1, share) / max(through(.9, share), 1e-9);
    }
    on.o[(id.x * 101 + id.y) * 2] = now;
    on.o[(id.x * 101 + id.y) * 2 + 1] = then;
}
