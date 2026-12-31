#include "glass_trail.slang"

struct On {
    float *frame, *thing, *o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const float3 RED = float3(.61, .09, .09), CLEAR = float3(.89, .89, .89);

float chance(inout uint s) {
    s = s * 747796405u + 2891336453u;
    uint w = ((s >> ((s >> 28) + 4)) ^ s) * 277803737u;
    return float((w >> 22) ^ w) / 4294967296.0;
}
float2 passed(float3 glass, uint frames, float before) {
    float3 now = 1, then = 1;
    float n = before, m = before;
    now = sunlit(glass, now, n, glass, 0, 25);
    then = lerp(then, glass, 1 / (m + 1));
    for (uint k = 0; k < frames; k++) {
        n = min(n + 1, 20);
        m = min(m + 1, 20);
        now = sunlit(1, now, n, 1, 0, 25);
        then = lerp(then, 1, 1 / (m + 1));
    }
    float whole = 1 - glass.g * glass.g;
    return float2(1 - now.g * now.g, 1 - then.g * then.g) / whole;
}
float2 still(float share, uint seed) {
    float3 now = 1, then = 1;
    float n = 0;
    float2 sum = 0, squares = 0;
    for (uint t = 0; t < 420; t++) {
        float3 all = 0, sq2 = 0, c = 1;
        for (uint k = 0; k < 25; k++) {
            c = chance(seed) < share ? RED : float3(1);
            all += c;
            sq2 += c * c;
        }
        all /= 25;
        float plain = min(float(t), 20), len = min(n, 20);
        then = lerp(then, c, 1 / (plain + 1));
        now = sunlit(c, now, len, all, largest(max(sq2 / 25 - all * all, 0)), 25);
        n = len + 1;
        if (t < 20) continue;
        float2 g = float2(now.g * now.g, then.g * then.g);
        sum += g;
        squares += g * g;
    }
    return sqrt(max(squares / 400 - sum * sum / 160000, 0));
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    float2 r;
    if (id.x == 3) r = still(id.y * .01, id.y * 7919 + 1);
    else r = passed(id.x == 1 ? CLEAR : RED, id.y, id.x == 2 ? 20 : 0);
    on.o[(id.x * 101 + id.y) * 2] = r.x;
    on.o[(id.x * 101 + id.y) * 2 + 1] = r.y;
}
