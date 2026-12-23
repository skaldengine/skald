// Rauschwürfel und Lageplan der Wolken, einmal beim ersten Gebrauch gerechnet. Alles wiederholt sich nahtlos.
#include "common.slang"
#include "math.slang"
#include "noise.slang"

struct Push {
    Frame* f;
    uint dst;
    uint3 size;
};
[[vk::push_constant]] Push pc;

float3 cell(int3 p, int n, uint k) {
    uint3 q = uint3(((p % n) + n) % n);
    uint s = pcg(q.x + pcg(q.y + pcg(q.z + pcg(k))));
    return float3(rnd(s), rnd(s), rnd(s));
}
/// Zellen: 1 in der Mitte eines Knäuels, 0 am Rand. n: Zellen je Kante
float knots(float3 u, int n, uint k) {
    float3 p = u * n, i = floor(p), f = p - i;
    float d = 9;
    for (int z = -1; z <= 1; z++)
        for (int y = -1; y <= 1; y++)
            for (int x = -1; x <= 1; x++) {
                float3 o = float3(x, y, z), r = o + cell(int3(i + o), n, k) - f;
                d = min(d, dot(r, r));
            }
    return saturate(1 - sqrt(d));
}
/// Gradientenrauschen, etwa -1 bis 1
float slopes(float3 u, int n, uint k) {
    float3 p = u * n, i = floor(p), f = p - i, w = f * f * f * (f * (f * 6 - 15) + 10);
    float r = 0;
    for (int c = 0; c < 8; c++) {
        float3 o = float3(c & 1, c >> 1 & 1, c >> 2);
        float3 g = normalize(cell(int3(i + o), n, k) * 2 - 1 + 1e-4), q = lerp(1 - w, w, o);
        r += dot(g, f - o) * q.x * q.y * q.z;
    }
    return r * 1.5;
}
float slopes_sum(float3 u, int n, int o, uint k) {
    float s = 0, a = .5, m = 0;
    for (int i = 0; i < o; i++) {
        s += a * slopes(u, n, k + i);
        m += a;
        a *= .55;
        n *= 2;
    }
    return s / m;
}
float knots_sum(float3 u, int n, uint k) {
    return knots(u, n, k) * .625 + knots(u, n * 2, k + 1) * .25 + knots(u, n * 4, k + 2) * .125;
}
float stretch(float x, float a, float b, float c, float d) { return c + (x - a) / (b - a) * (d - c); }

/// Grob: r Form der Wolken, g b a Knäuel in drei Größen
[shader("compute")] [numthreads(4, 4, 4)]
void cloud_big(uint3 id: SV_DispatchThreadID) {
    float3 u = (float3(id) + .5) / float3(pc.size);
    float w0 = knots_sum(u, 5, 40), p = saturate(slopes_sum(u, 5, 4, 7) * .5 + .5);
    float form = saturate(stretch(p, 0, 1, w0, 1));
    RW3[pc.dst][id] = float4(form, knots_sum(u, 6, 50), knots_sum(u, 12, 60), knots_sum(u, 20, 70));
}
/// Fein: r g b Knäuel, a Fasern
[shader("compute")] [numthreads(4, 4, 4)]
void cloud_fine(uint3 id: SV_DispatchThreadID) {
    float3 u = (float3(id) + .5) / float3(pc.size);
    float faser = pow(1 - abs(slopes_sum(u, 3, 3, 90)), 2);
    RW3[pc.dst][id] = float4(knots_sum(u, 3, 80), knots_sum(u, 6, 83), knots_sum(u, 9, 86), faser);
}
/// Lageplan von oben: r wo Wolken stehen, g wie hoch sie wachsen, b Schleierwolken, a Nebelbänke
[shader("compute")] [numthreads(8, 8, 1)]
void cloud_plan(uint3 id: SV_DispatchThreadID) {
    float2 u = (float2(id.xy) + .5) / float2(pc.size.xy);
    float form = saturate(slopes_sum(float3(u, .37), 6, 5, 11) * .75 + .5);
    float knoll = knots_sum(float3(u, .61), 9, 21);
    float ort = saturate(form * .62 + knoll * .5);
    float hoch = saturate(slopes_sum(float3(u, .13), 8, 3, 31) * .9 + .5);
    // Schleier: gezogene Fasern, von großen Feldern an- und ausgeschaltet
    float2 q = u + .035 * float2(slopes_sum(float3(u, .7), 5, 4, 33), slopes_sum(float3(u, .9), 5, 4, 38));
    float zug = saturate(slopes_sum(float3(q.x * 1, q.y, .2), 4, 2, 43) * 1.2 + .45);
    float fein = 0, a = .5;
    for (int i = 0; i < 5; i++) {
        float2 g = float2(q.x + q.y, (q.y - q.x) * 1) * (1 << i);
        fein += a * (1 - abs(slopes(float3(frac(float2(g.x, g.y * 5)), .3), 6, 47 + i)));
        a *= .55;
    }
    float bank = saturate(slopes_sum(float3(u, .45), 10, 5, 71) * .9 + .5);
    RW[pc.dst][id.xy] = float4(ort, hoch, saturate(zug * pow(fein * .95, 3) * 1.6), bank);
}
