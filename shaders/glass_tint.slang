#pragma once
#include "glass_light.slang"
#include "glass_trail.slang"
#include "glass_types.slang"
#include "rays.slang"
#include "view.slang"

groupshared float4 SUNLIT[64];

float3 sun_through(Frame* f, uint2 px, float3 p) {
    float3 t, b, n = oct_dec(T2[pc.s->normal].Load(int3(px, 0)).zw * 2 - 1);
    basis(f->sun_dir, t, b);
    float2 u = blue2(f, px, 0);
    float r = sqrt(u.x) * f->sun_radius, a = 2 * PI * u.y;
    float3 d = normalize(f->sun_dir + t * r * cos(a) + b * r * sin(a));
    return sqrt(saturate(through(f, p + n * lift_at(f, length(p - f->cam)), d, 300)));
}
float3 beside_in_tile(uint k, out float wide, out float n) {
    int2 at = int2(k & 7, k >> 3), lo = max(at - 2, 0), hi = min(at + 2, 7);
    float4 all = 0;
    float3 squares = 0;
    for (int y = lo.y; y <= hi.y; y++)
        for (int x = lo.x; x <= hi.x; x++) {
            float4 c = SUNLIT[y * 8 + x];
            all += c;
            squares += c.rgb * c.rgb;
        }
    n = max(all.w, 1);
    float3 mean = all.rgb / n;
    wide = largest(max(squares / n - mean * mean, 0));
    return mean;
}

[shader("compute")] [numthreads(8, 8, 1)]
void tint(uint3 id: SV_DispatchThreadID, uint k: SV_GroupIndex) {
    Frame* f = pc.f;
    int2 px = int2(id.xy);
    bool here = all(float2(px) < f->res);
    float z = here ? T2[pc.s->depth].Load(int3(px, 0)).x : 0;
    bool lit = z > 0 && T2[pc.s->sun].Load(int3(px, 0)).x >= .004;
    float2 uv = (float2(px) + .5) * f->res_inv;
    float3 p = 0, c = 1;
    if (lit) {
        p = world_of(f, uv, z);
        c = sun_through(f, id.xy, p);
    }
    SUNLIT[k] = lit ? float4(c, 1) : 0;
    GroupMemoryBarrierWithGroupSync();
    if (!here) return;
    float len = -1;
    float2 q = uv + T2[pc.s->motion].Load(int3(px, 0)).xy;
    if (lit) {
        len = 0;
        if (f->reset == 0 && all(q > 0) && all(q < 1)) {
            float4 h = T2[pc.s->tint_old].SampleLevel(S_LINEAR, q, 0);
            float w = was_deep(f, p, T2[pc.s->drift].Load(int3(px, 0)).x);
            float old = f->near / max(T2[pc.s->prev_depth].SampleLevel(S_POINT, q, 0).x, 1e-7);
            if (h.a > 0 && abs(old - w) < w * .03 + .02) {
                len = min(h.a * 255, 20);
                if (largest(abs(h.rgb - c)) > .03) {
                    float wide, n;
                    float3 mean = beside_in_tile(k, wide, n);
                    c = sunlit(c, h.rgb, len, mean, wide, n);
                } else
                    c = lerp(h.rgb, c, 1 / (len + 1));
            }
        }
    }
    RW[pc.s->tint_out][px] = float4(c, (len + 1) / 255);
}
