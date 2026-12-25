// Örtliche Belichtung nach dem Verfahren der Belichtungsreihe (Mertens 2007, für Spiele Wronski 2022): dreimal
// belichten, je Gegend die am besten lesbare Fassung nehmen und die drei über eine Laplace-Pyramide ohne Säume mischen.
// Gerechnet wird in einem Viertel der Auflösung. Heraus kommt je Punkt eine Gerade, mit der das volle Bild scharf
// bleibt.
#pragma once
#include "develop_types.slang"
#include "expose_apply.slang"
#include "math.slang"

/// Drei Belichtungen (dst) und wie lesbar jede ist (dst2)
[shader("compute")] [numthreads(8, 8, 1)]
void local_start(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Develop* d = pc.d;
    float2 uv = (float2(id.xy) + .5) / pc.size;
    float l = min(lum(T2[pc.src].SampleLevel(S_LINEAR, uv, 0).rgb) * pc.f->exposure * pc.expo[0], 24);
    float3 x = float3(squeeze(l * exp2(-d->highlights)), squeeze(l), squeeze(l * exp2(d->shadows)));
    float3 w = exp(-(x - .5) * (x - .5) * 12.5) + 1e-3;
    RW[pc.dst][id.xy] = float4(x, 0);
    RW[pc.dst2][id.xy] = float4(w / (w.x + w.y + w.z), 0);
}
float3 half_of(uint img, uint2 p, uint2 last) {
    uint2 a = min(p * 2, last), b = min(p * 2 + 1, last);
    float4 s = rw_load(img, a) + rw_load(img, b) + rw_load(img, uint2(a.x, b.y)) + rw_load(img, uint2(b.x, a.y));
    return s.rgb * .25;
}
/// Beide Pyramiden eine Stufe gröber. src → dst, aux → dst2
[shader("compute")] [numthreads(8, 8, 1)]
void local_down(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    uint2 last = uint2(pc.src_size) - 1;
    RW[pc.dst][id.xy] = float4(half_of(pc.src, id.xy, last), 0);
    RW[pc.dst2][id.xy] = float4(half_of(pc.aux, id.xy, last), 0);
}
/// Weich vergrößert aus der gröberen Stufe
float3 coarse(uint img, float2 uv, float2 size) {
    float2 p = clamp(uv * size - .5, 0, size - 1), f = frac(p);
    uint2 a = uint2(p), b = min(a + 1, uint2(size) - 1);
    return lerp(lerp(rw_load(img, a).rgb, rw_load(img, uint2(b.x, a.y)).rgb, f.x),
        lerp(rw_load(img, uint2(a.x, b.y)).rgb, rw_load(img, b).rgb, f.x), f.y);
}
/// Eine Stufe mischen: Einzelheiten dieser Stufe (src, Gewichte in aux) auf das Gemischte der gröberen (extra).
/// dst2: gröbere Stufe der Belichtungen. mode 0: gröbste Stufe, 1: dazwischen. amount: Stärke der Einzelheiten
[shader("compute")] [numthreads(8, 8, 1)]
void local_blend(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (float2(id.xy) + .5) / pc.size;
    float3 l = rw_load(pc.src, id.xy).rgb, w = rw_load(pc.aux, id.xy).rgb;
    float r;
    if (pc.mode == 0)
        r = dot(l, w);
    else {
        l -= coarse(pc.dst2, uv, pc.src_size);
        r = dot(l, w) * pc.amount + coarse(pc.extra, uv, pc.src_size).x;
    }
    RW[pc.dst][id.xy] = r;
}
/// Gerade von der Helligkeit vorher zur Helligkeit nachher, aus den Nachbarn (Guided Filter, He 2010)
[shader("compute")] [numthreads(8, 8, 1)]
void local_line(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float4 s = 0; // Mittel von x, y, x·x, x·y
    float w = 0;
    int2 last = int2(pc.size) - 1;
    for (int y = -2; y <= 2; y++)
        for (int x = -2; x <= 2; x++) {
            int2 q = clamp(int2(id.xy) + int2(x, y), int2(0), last);
            float a = rw_load(pc.src, q).y, b = rw_load(pc.extra, q).x, k = exp(-(x * x + y * y) * .35);
            s += float4(a, b, a * a, a * b) * k;
            w += k;
        }
    s /= w;
    float a = max((s.w - s.x * s.y + 4e-4) / (s.z - s.x * s.x + 4e-4), 0);
    RW[pc.dst][id.xy] = float4(a, s.y - a * s.x, 0, 0);
}
