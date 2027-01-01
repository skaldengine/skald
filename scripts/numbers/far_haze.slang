#include "air_compose.slang"
#include "fog_beyond.slang"

struct On {
    Frame* f;
    Air* a;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const float3 AHEAD = float3(0, .05, -.99875);

float seen(float t) {
    float3 c = 1;
    through_air(on.f, .5, AHEAD, t, false, c);
    return c.x;
}
float fogged(float t) {
    on.f->fog_density = .0002;
    on.f->fog_height = 40;
    on.f->fog_far = 400;
    on.f->fog_own = 1;
    on.f->cam = float3(0, 10, 0);
    float3 c = 1;
    fog_beyond(on.f, AHEAD, on.f->fog_far, t, c);
    return c.x;
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    on.f->air = on.a;
    on.f->indirect = (Indirect*)(on.a + 8);
    on.a->on = id.x == 1 ? AIR_SKY | AIR_CLOUDS : AIR_SKY;
    on.a->cloud_a.x = .5;
    on.a->cloud_info = 1;
    on.a->cloud_low = 1000;
    on.f->sun_dir = float3(0, 1, 0);
    float t = 1000 * pow(1000., id.y * .01);
    float2 r = float2(seen(t), seen(t * 1.0001));
    if (id.x == 2) r = float2(fogged(t), fogged(t * 1.0001));
    on.o[(id.x * 101 + id.y) * 2] = r.x;
    on.o[(id.x * 101 + id.y) * 2 + 1] = r.y;
}
