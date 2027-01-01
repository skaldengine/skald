#include "sun_memory.slang"

struct On {
    float *frame, *thing, *o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

float kept(float was, float n, float now) { return sun_kept(was, now, now, 0, n); }
float2 chequered(float was, float n, float now) {
    if (min(abs(was), abs(was - 1)) >= .01) return kept(was, n, now);
    float old = was < .5 ? 0 : 1, mine = 9 / 13.0;
    float2 mean = float2(lerp(now, old, mine), lerp(old, now, mine));
    float2 wide = sqrt(mean * (1 - mean));
    return float2(sun_kept(was, old, mean.x, wide.x, n), sun_kept(was, now, mean.y, wide.y, n));
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    bool leaves = id.x < 2;
    float sun = leaves ? 0 : 1, next = 1 - sun, n = id.x == 0 ? 0 : 20;
    if (id.x == 1) sun = 1;
    for (uint k = 0; k < id.y; k++) {
        n = min(n + 1, 40);
        sun = kept(sun, n, 1 - next);
    }
    n = min(n + 1, 40);
    float2 then = chequered(sun, n, next);
    on.o[(id.x * 101 + id.y) * 2] = abs(next - kept(sun, n, next));
    on.o[(id.x * 101 + id.y) * 2 + 1] = abs(next - (then.x + then.y) / 2);
}
