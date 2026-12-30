#pragma once
static const uint STEPS = 32;

interface IDepths {
    float farthest(float2 uv, float mip);
}
struct Lens {
    float4x4 vp;
    float near;
    float2 pixel;
    uint2 size;
    uint mips;
};

bool is_hidden<D: IDepths>(D depths, Lens l, float3 mid, float3 half) {
    float2 lo = 1e9, hi = -1e9;
    float near = 1e9;
    for (uint k = 0; k < 8; k++) {
        float3 side = float3(k & 1, k >> 1 & 1, k >> 2 & 1) * 2 - 1;
        float4 q = mul(l.vp, float4(mid + half * side, 1));
        if (q.w <= l.near) return false;
        float2 uv = q.xy / q.w * .5 + .5;
        lo = min(lo, uv);
        hi = max(hi, uv);
        near = min(near, q.w);
    }
    lo = saturate(lo - l.pixel);
    hi = saturate(hi + l.pixel);
    float2 px = (hi - lo) * float2(l.size);
    float mip = ceil(log2(max(max(px.x, px.y) / STEPS, 1)));
    if (any(hi <= lo) || mip >= l.mips) return false;
    float2 dots = float2(max(l.size >> uint(mip), 1));
    uint2 first = uint2(lo * dots), last = uint2(min(hi * dots, dots - 1));
    float depth = l.near / near;
    for (uint y = first.y; y <= last.y; y += 2)
        for (uint x = first.x; x <= last.x; x += 2)
            if (depths.farthest(float2(x + 1, y + 1) / dots, mip) <= depth) return false;
    return true;
}
