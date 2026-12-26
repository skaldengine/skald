#include "common.slang"

struct Push {
    uint menu;
    uint below;
    uint dst;
    uint pad;
    uint2 at;
    uint2 size;
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void lay_over(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    float4 c = T2[pc.menu].Load(int3(id.xy + pc.at, 0));
    float3 below = T2[pc.below].Load(int3(id.xy, 0)).rgb;
    RW[pc.dst].Store(id.xy, float4(c.rgb + below * (1 - c.a), 1));
}
