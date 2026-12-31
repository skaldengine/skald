#include "cloud_cells.slang"
#include "math.slang"

struct Push {
    Frame* f;
    uint dst;
    uint3 size;
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(4, 4, 4)]
void cloud_big(uint3 id: SV_DispatchThreadID) {
    float3 u = (float3(id) + .5) / float3(pc.size);
    float w0 = knots_sum(u, 5, 40), p = saturate(slopes_sum(u, 5, 4, 7) * .5 + .5);
    float form = saturate(stretch(p, 0, 1, w0, 1));
    RW3[pc.dst][id] = float4(form, knots_sum(u, 6, 50), knots_sum(u, 12, 60), knots_sum(u, 20, 70));
}
[shader("compute")] [numthreads(4, 4, 4)]
void cloud_fine(uint3 id: SV_DispatchThreadID) {
    float3 u = (float3(id) + .5) / float3(pc.size);
    float fibre = pow(1 - abs(slopes_sum(u, 3, 3, 90)), 2);
    RW3[pc.dst][id] = float4(knots_sum(u, 3, 80), knots_sum(u, 6, 83), knots_sum(u, 9, 86), fibre);
}
[shader("compute")] [numthreads(8, 8, 1)]
void cloud_plan(uint3 id: SV_DispatchThreadID) {
    float2 u = (float2(id.xy) + .5) / float2(pc.size.xy);
    float form = saturate(slopes_sum(float3(u, .37), 6, 5, 11) * .75 + .5);
    float knoll = knots_sum(float3(u, .61), 9, 21);
    float place = saturate(form * .62 + knoll * .5);
    float high = saturate(slopes_sum(float3(u, .13), 8, 3, 31) * .9 + .5);
    float bank = saturate(slopes_sum(float3(u, .45), 10, 5, 71) * .9 + .5);
    RW[pc.dst][id.xy] = float4(place, high, veil_plan(u), bank);
}
