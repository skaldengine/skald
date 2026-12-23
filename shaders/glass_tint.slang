// Farbe des Sonnenlichts hinter Glas: Kirchenfenster malen auf den Boden. Über die Zeit gesammelt.
#pragma once
#include "glass_light.slang"
#include "glass_types.slang"
#include "rays.slang"
#include "view.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void tint(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    int2 px = int2(id.xy);
    if (any(float2(px) >= f->res)) return;
    float z = T2[pc.s->depth].Load(int3(px, 0)).x;
    if (z <= 0 || T2[pc.s->sun].Load(int3(px, 0)).x < .004) {
        RW[pc.s->tint_out][px] = float4(1, 1, 1, 0);
        return;
    }
    float2 uv = (float2(px) + .5) * f->res_inv;
    float3 p = world_of(f, uv, z), t, b;
    float dist = length(p - f->cam);
    float3 n = oct_dec(T2[pc.s->normal].Load(int3(px, 0)).zw * 2 - 1);
    basis(f->sun_dir, t, b);
    float2 u = blue2(f, id.xy, 0);
    float r = sqrt(u.x) * f->sun_radius, a = 2 * PI * u.y;
    float3 d = normalize(f->sun_dir + t * r * cos(a) + b * r * sin(a));
    float3 c = sqrt(saturate(through(f, p + n * lift_at(f, dist), d, 300)));
    float2 q = uv + T2[pc.s->motion].Load(int3(px, 0)).xy;
    float len = 0;
    if (f->reset == 0 && all(q > 0) && all(q < 1)) {
        float4 h = T2[pc.s->tint_old].SampleLevel(S_LINEAR, q, 0);
        float4 w = mul(f->vp_prev, float4(p, 1));
        float old = f->near / max(T2[pc.s->prev_depth].SampleLevel(S_POINT, q, 0).x, 1e-7);
        if (h.a > 0 && abs(old - w.w) < w.w * .03 + .02) {
            len = min(h.a * 255, 20);
            c = lerp(h.rgb, c, 1 / (len + 1));
        }
    }
    RW[pc.s->tint_out][px] = float4(c, (len + 1) / 255);
}
