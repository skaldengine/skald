// Bewegungsunschärfe aus Kamera und Dingen (nach McGuire 2012 und Jimenez 2014): je Kachel die schnellste Bewegung,
// daraus die der Nachbarn, dann Proben entlang der Bewegung. Vorn Schnelles verwischt über Stehendes, nie umgekehrt.
#pragma once
#include "math.slang"
#include "noise.slang"
#include "post_types.slang"
#include "view.slang"

/// Weg während der offenen Blende, in Punkten des fertigen Bildes. amount: Blende, aux: Bild der Bewegung
float2 streak(Frame* f, float2 uv, float z, float most) {
    float2 mv;
    if (z > 0)
        mv = T2[pc.aux].SampleLevel(S_POINT, uv, 0).xy;
    else {
        float4 q = mul(f->vp_prev, float4(ray_dir(f, uv) * 1000 + f->cam, 1));
        mv = q.xy / q.w * .5 + .5 - uv;
    }
    if (f->reset == 1) return 0;
    float2 v = -mv * f->out_res * pc.amount * .5;
    return v * min(1, most / max(length(v), 1e-4));
}

/// mode: Kante einer Kachel in Punkten
[shader("compute")] [numthreads(8, 8, 1)]
void tiles(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Frame* f = pc.f;
    float2 most = 0;
    float best = 0;
    // Jeder zweite Punkt der Renderauflösung genügt, das Muster springt von Bild zu Bild
    float2 a = float2(id.xy) * pc.mode, step = 2 * f->out_res / f->res;
    float2 at = a + step * (.25 + .5 * float2(f->number & 1, f->number >> 1 & 1));
    for (float y = at.y; y < a.y + pc.mode; y += step.y)
        for (float x = at.x; x < a.x + pc.mode; x += step.x) {
            float2 uv = min(float2(x, y), f->out_res - .5) / f->out_res;
            float2 v = streak(f, uv, T2[pc.depth].SampleLevel(S_POINT, uv, 0).x, pc.mode);
            float l = dot(v, v);
            if (l > best) {
                best = l;
                most = v;
            }
        }
    RW[pc.dst][id.xy] = float4(most, 0, 0);
}
/// Schnellste Bewegung der neun Kacheln. Schräge Nachbarn zählen nur, wenn sie hierher zeigen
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

float cone(float d, float v) { return saturate(1 - d / max(v, .5)); }
float disc(float d, float v) { return 1 - smoothstep(.95 * v, 1.05 * v + .5, d); }
/// Liegt a vor b? 0 = klar dahinter
float before(float a, float b) { return saturate(1 - (a - b) / (.02 * min(a, b) + .05)); }

/// src: Bild, look: Zahl der Proben steht in mode, near_: Kacheln nach spread()
[shader("compute")] [numthreads(8, 8, 1)]
void blur(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Frame* f = pc.f;
    float2 px = float2(id.xy) + .5, uv = px / pc.size;
    float3 c = T2[pc.src].Load(int3(id.xy, 0)).rgb;
    float2 j = blue2(f, id.xy, 9);
    // Kachelgrenzen verwischen
    float2 vn = T2[pc.near_].SampleLevel(S_POINT, (px / pc.tile + (j - .5) * .5) / pc.tiles, 0).xy;
    float ln = length(vn);
    if (ln < .5) {
        RW[pc.dst][id.xy] = float4(c, 1);
        return;
    }
    float zc = f->near / max(T2[pc.depth].SampleLevel(S_POINT, uv, 0).x, 1e-6);
    float2 vc = streak(f, uv, T2[pc.depth].SampleLevel(S_POINT, uv, 0).x, pc.tile);
    float lc = length(vc);
    float2 own = lc > .5 ? vc : vn;
    float w = pc.mode / (40 * max(lc, .5)) * 2;
    float3 sum = c * w;
    for (uint i = 0; i < pc.mode; i++) {
        float t = lerp(-1, 1, (i + .5 + (j.x - .5) * .95) / pc.mode);
        float2 way = ((i & 1) != 0 ? own : vn) * t;
        float2 q = clamp(px + way, .5, pc.size - .5) / pc.size;
        float z = T2[pc.depth].SampleLevel(S_POINT, q, 0).x;
        float zs = f->near / max(z, 1e-6), ls = length(streak(f, q, z, pc.tile)), d = length(way);
        float k = before(zs, zc) * cone(d, ls) + before(zc, zs) * cone(d, lc) + disc(d, ls) * disc(d, lc) * 2;
        sum += T2[pc.src].SampleLevel(S_LINEAR, q, 0).rgb * k;
        w += k;
    }
    RW[pc.dst][id.xy] = float4(sum / max(w, 1e-4), 1);
}
