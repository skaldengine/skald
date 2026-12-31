#include "math.slang"
#include "mist_shape.slang"

static const uint SHAPES = 4, PARTS = 2000;
static const float SOFT[3] = { .15, .35, .65 };
struct On {
    Frame* f;
    float* unused;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    uint s = seed_of(id.xy, 3, 1);
    Mist m = {};
    m.x = float3(1. / 44, 0, 0);
    m.y = float3(0, 1. / 11, 0);
    m.z = float3(0, 0, 1. / 84);
    m.kind = id.x % SHAPES;
    m.soft = SOFT[id.x / SHAPES];
    m.density = 1;
    float quick = 0, slow = 0;
    for (uint k = 0; k < 40; k++) {
        float3 o = (float3(rnd(s), rnd(s), rnd(s)) * 2 - 1) * float3(60, 14, 110);
        float3 to = (float3(rnd(s), rnd(s), rnd(s)) * 2 - 1) * float3(30, 8, 60);
        MistWay w;
        if (!mist_way(m, o, normalize(to - o), 70, w)) continue;
        float sum = 0;
        for (uint n = 0; n < PARTS; n++) sum += mist_body(m, w.q + w.v * ((n + .5) / PARTS)) / PARTS;
        quick += abs(mist_along(m, w) - sum * w.way);
        slow += sum * w.way;
    }
    on.o[(id.x * 101 + id.y) * 2] = quick;
    on.o[(id.x * 101 + id.y) * 2 + 1] = slow;
}
