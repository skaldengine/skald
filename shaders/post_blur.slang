#pragma once
#include "blur_mix.slang"
#include "math.slang"
#include "noise.slang"
#include "post_types.slang"
#include "view.slang"

float2 inner(Frame* f, float2 uv) { return uv + f->jitter * f->res_inv; }
float deep(Frame* f, float2 uv) { return T2[pc.depth].SampleLevel(S_POINT, inner(f, uv), 0).x; }
float3 deepest(Frame* f, float2 uv) {
    float2 at = floor(inner(f, uv) * f->res - .5) + 1;
    float4 z = T2[pc.depth].GatherRed(S_POINT, at * f->res_inv);
    float2 a = z.x > z.y ? float2(-.5, z.x) : float2(.5, z.y), b = z.w > z.z ? float2(-.5, z.w) : float2(.5, z.z);
    float3 best = a.y > b.y ? float3(a.x, .5, a.y) : float3(b.x, -.5, b.y);
    return float3((at + best.xy) * f->res_inv - f->jitter * f->res_inv, best.z);
}
float2 streak(Frame* f, float2 uv, float z, float most) {
    float2 mv;
    if (z > 0)
        mv = T2[pc.aux].SampleLevel(S_POINT, inner(f, uv), 0).xy;
    else {
        float4 q = mul(f->vp_prev, float4(ray_dir(f, uv) * 1000 + f->cam, 1));
        mv = q.xy / q.w * .5 + .5 - uv;
    }
    if (f->reset == 1) return 0;
    float2 v = -mv * f->out_res * pc.amount * .5;
    return v * min(1, most / max(length(v), 1e-4));
}

[shader("compute")] [numthreads(8, 8, 1)]
void tiles(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Frame* f = pc.f;
    float2 most = 0;
    float best = 0;
    float2 a = float2(id.xy) * pc.mode, step = 2 * f->out_res / f->res;
    float2 at = a + step * (.25 + .5 * float2(f->number & 1, f->number >> 1 & 1));
    for (float y = at.y; y < a.y + pc.mode; y += step.y)
        for (float x = at.x; x < a.x + pc.mode; x += step.x) {
            float2 uv = min(float2(x, y), f->out_res - .5) / f->out_res;
            float2 v = streak(f, uv, deep(f, uv), pc.mode);
            float l = dot(v, v);
            if (l > best) {
                best = l;
                most = v;
            }
        }
    RW[pc.dst][id.xy] = float4(most, 0, 0);
}
[shader("compute")] [numthreads(8, 8, 1)]
void spread(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 most = 0;
    float best = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            int2 q = int2(id.xy) + int2(x, y);
            if (any(q < 0) || any(float2(q) >= pc.size)) continue;
            float2 v = T2[pc.src].Load(int3(q, 0)).xy;
            float l = dot(v, v);
            if (l <= best || x * y != 0 && abs(dot(normalize(v), normalize(float2(x, y)))) < .5) continue;
            best = l;
            most = v;
        }
    RW[pc.dst][id.xy] = float4(most, 0, 0);
}

struct Picture : IMoving {
    Frame* f;
    Seen look(float2 at) {
        float2 uv = clamp(at, .5, pc.size - .5) / pc.size;
        float z = deep(f, uv);
        return { T2[pc.src].SampleLevel(S_LINEAR, uv, 0).rgb, f->near / max(z, 1e-6), streak(f, uv, z, pc.tile) };
    }
}
[shader("compute")] [numthreads(8, 8, 1)]
void blur(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Frame* f = pc.f;
    float2 px = float2(id.xy) + .5, uv = px / pc.size;
    float3 c = T2[pc.src].Load(int3(id.xy, 0)).rgb;
    float2 j = blue2(f, id.xy, 9);
    float2 vn = T2[pc.near_].SampleLevel(S_POINT, (px / pc.tile + (j - .5) * .5) / pc.tiles, 0).xy;
    if (length(vn) < .5) {
        RW[pc.dst][id.xy] = float4(c, 1);
        return;
    }
    float3 z = deepest(f, uv);
    Seen me = { c, f->near / max(z.z, 1e-6), streak(f, z.xy, z.z, pc.tile) };
    Picture all = { f };
    RW[pc.dst][id.xy] = float4(blurred(all, px, me, vn, pc.mode, j.x), 1);
}
