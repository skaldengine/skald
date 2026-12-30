#include "night.slang"
#include "sky.slang"
#include "sun_glow.slang"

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
    } else {
        now = through(.3, share) / disc(true, 1);
        then = through(1.1, share) / max(through(.9, share), 1e-9);
    }
    on.o[(id.x * 101 + id.y) * 2] = now;
    on.o[(id.x * 101 + id.y) * 2 + 1] = then;
}
