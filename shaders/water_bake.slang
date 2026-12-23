// Einmal beim ersten bewegten Wasser: das Muster des Schaums. x: wie früh eine Stelle zuwächst, y: Bläschen
#pragma once
#include "math.slang"
#include "noise.slang"
struct Push {
    Frame* f;
    uint dst;
    uint n;
};
[[vk::push_constant]] Push pc;

/// Zufall je Feld, wiederholt sich nach m Feldern
float2 seed2(int2 c, int m) {
    c = ((c % m) + m) % m;
    uint a = pcg(uint(c.x) + pcg(uint(c.y) * 577 + uint(m) * 91));
    return float2(a & 0xffff, a >> 16) / 65535.0;
}
float soft(float2 p, int m) {
    int2 i = int2(floor(p));
    float2 f = p - float2(i);
    f = f * f * (3 - 2 * f);
    return lerp(lerp(seed2(i, m).x, seed2(i + int2(1, 0), m).x, f.x),
        lerp(seed2(i + int2(0, 1), m).x, seed2(i + int2(1, 1), m).x, f.x), f.y);
}
/// Abstand zur Grenze zwischen zwei Blasen und zur Mitte der nächsten
float2 cells(float2 p, int m) {
    int2 i = int2(floor(p));
    float a = 9, b = 9;
    for (int k = 0; k < 9; k++) {
        int2 c = i + int2(k % 3, k / 3) - 1;
        float d = length(float2(c) + .15 + .7 * seed2(c, m) - p);
        if (d < a) {
            b = a;
            a = d;
        } else {
            b = min(b, d);
        }
    }
    return float2(b - a, a);
}
[shader("compute")] [numthreads(8, 8, 1)]
void bake_lace(uint3 id: SV_DispatchThreadID) {
    float2 u = (float2(id.xy) + .5) / float(pc.n);
    float2 w = float2(soft(u * 6, 6), soft(u * 6 + 31, 6)) + float2(soft(u * 17, 17), soft(u * 17 + 7, 17)) * .45
        + float2(soft(u * 47, 47), soft(u * 47 + 7, 47)) * .16 - .8;
    float2 q = u + w * .055;
    float2 a = cells(q * 7, 7), b = cells(q * 17 + 3.3, 17), c = cells(q * 43 + 1.7, 43), d = cells(u * 121, 121);
    // Große Maschen bleiben am längsten, die kleinen darin gehen zuerst auf
    float large = exp(-a.x * 7), mid = exp(-b.x * 5) * .80, small = exp(-c.x * 3.5) * .62;
    float patchy = soft(u * 4 + 9, 4) * .6 + soft(u * 11, 11) * .4;
    float h = max(max(large, mid), small) * .82 + patchy * .22;
    float beads = saturate(1 - d.y * 1.5) * .5 + small * .4 + mid * .3;
    RW[pc.dst][id.xy] = float4(saturate(h), saturate(beads), 0, 0);
}
