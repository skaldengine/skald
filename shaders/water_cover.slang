#include "common.slang"

struct Stretch {
    float3 mid;
    uint piece;
    float3 half;
    uint pad;
};
struct CoverPush {
    Frame* f;
    Stretch* all;
    uint* args;
    uint count;
    uint hzb;
    uint2 hzb_size;
    uint hzb_mips;
    uint pad;
};
[[vk::push_constant]] CoverPush cv;
static const uint WHOLE = 3;
static const uint STEPS = 8;

float farthest(float2 lo, float2 hi, float mip) {
    Texture2D<float4> z = T2[cv.hzb];
    float far = 1;
    for (uint y = 0; y <= STEPS; y++)
        for (uint x = 0; x <= STEPS; x++)
            far = min(far, z.SampleLevel(S_MIN, lerp(lo, hi, float2(x, y) / STEPS), mip).x);
    return far;
}

bool is_covered(Stretch s) {
    Frame* f = cv.f;
    float2 lo = 1e9, hi = -1e9;
    float near = 1e9;
    for (uint k = 0; k < 8; k++) {
        float3 side = float3(k & 1, k >> 1 & 1, k >> 2 & 1) * 2 - 1;
        float4 q = mul(f->vp, float4(s.mid + s.half * side, 1));
        if (q.w <= f->near) return false;
        float2 uv = q.xy / q.w * .5 + .5;
        lo = min(lo, uv);
        hi = max(hi, uv);
        near = min(near, q.w);
    }
    lo = saturate(lo - f->res_inv);
    hi = saturate(hi + f->res_inv);
    float2 px = (hi - lo) * float2(cv.hzb_size);
    float mip = ceil(log2(max(max(px.x, px.y) / STEPS, 1)));
    if (any(hi <= lo) || mip >= cv.hzb_mips) return false;
    return f->near / near < farthest(lo, hi, mip);
}

[shader("compute")] [numthreads(64, 1, 1)]
void water_cover(uint3 id: SV_DispatchThreadID) {
    if (id.x >= cv.count) return;
    Stretch s = cv.all[id.x];
    if (is_covered(s)) return;
    for (uint k = 0; k < WHOLE; k++) InterlockedMax(cv.args[k * 4], cv.args[k * 4 + 3]);
    InterlockedMax(cv.args[(WHOLE + s.piece) * 4 + 1], 1);
}
