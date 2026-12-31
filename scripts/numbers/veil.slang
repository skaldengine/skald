#include "cloud_cells.slang"

struct On {
    float *frame, *thing, *o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

float2 both(float2 u) {
    float2 v = veil_parts(u);
    return float2(veil_plan(u), saturate(saturate(v.x) * v.y));
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    float2 r = 0;
    if (id.x == 0) r = both(float2(.28 + id.y * .002, .144));
    else
        for (uint k = 0; k < 101; k++) {
            float2 v = both((float2(k, id.y) + .5) / 101);
            r += (id.x == 1 ? select(v < 1. / 255, float2(1), float2(0)) : v) / 101;
        }
    on.o[(id.x * 101 + id.y) * 2] = r.x;
    on.o[(id.x * 101 + id.y) * 2 + 1] = r.y;
}
