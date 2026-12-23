// Unschärfe vorbereiten: halbe Auflösung mit Unschärfekreis, grobe Stufen, Kacheln mit den größten Kreisen.
#pragma once
#include "dof_types.slang"

/// Bild halbieren. Farbe und Kreis gehören zusammen: Nur was ähnlich unscharf ist wie das Schärfste, wird gemittelt
[shader("compute")] [numthreads(8, 8, 1)]
void dof_half(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float4 s[4];
    float c = 1e9;
    for (int i = 0; i < 4; i++) {
        float2 uv = (float2(id.xy) * 2 + float2(i & 1, i >> 1) + .5) / pc.src_size;
        s[i].rgb = T2[pc.src].SampleLevel(S_POINT, uv, 0).rgb;
        s[i].a = circle(T2[pc.depth].SampleLevel(S_POINT, uv, 0).x, pc.size.y);
        if (abs(s[i].a) < abs(c)) c = s[i].a;
    }
    float3 r = 0;
    float w = 0;
    for (int i = 0; i < 4; i++) {
        float k = saturate(1.5 - abs(s[i].a - c)) + 1e-3;
        r += s[i].rgb * k;
        w += k;
    }
    RW[pc.dst][id.xy] = float4(r / w, c);
}
/// Gröbere Stufe für große Kreise, wieder ohne Scharfes und Unscharfes zu mischen
[shader("compute")] [numthreads(8, 8, 1)]
void dof_coarse(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    uint2 last = uint2(pc.src_size) - 1;
    float4 s[4];
    float c = 1e9;
    for (uint i = 0; i < 4; i++) {
        s[i] = RW[pc.src][min(id.xy * 2 + uint2(i & 1, i >> 1), last)];
        if (abs(s[i].a) < abs(c)) c = s[i].a;
    }
    float4 r = 0;
    float w = 0;
    for (uint i = 0; i < 4; i++) {
        float k = saturate(2 - abs(s[i].a - c)) + 1e-3;
        r += s[i] * k;
        w += k;
    }
    RW[pc.dst][id.xy] = r / w;
}
/// Je Kachel: größter Kreis vorn und hinten, kleinster überhaupt
[shader("compute")] [numthreads(8, 8, 1)]
void dof_tiles(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    uint2 last = uint2(pc.src_size) - 1;
    float2 m = 0;
    for (uint y = 0; y < uint(TILE); y++)
        for (uint x = 0; x < uint(TILE); x++) {
            float c = RW[pc.src][min(id.xy * uint(TILE) + uint2(x, y), last)].a;
            m = max(m, float2(-c, c));
        }
    RW[pc.dst][id.xy] = float4(m, 0, 0);
}
/// Vorn Unscharfes reicht über seinen Rand hinaus: Kachel weiß von allen, deren Kreis sie erreicht
[shader("compute")] [numthreads(8, 8, 1)]
void dof_spread(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    int n = int(pc.mode);
    float2 m = 0;
    for (int y = -n; y <= n; y++)
        for (int x = -n; x <= n; x++) {
            int2 q = int2(id.xy) + int2(x, y);
            if (any(q < 0) || any(float2(q) >= pc.size)) continue;
            float2 c = RW[pc.src][q].xy;
            float away = (max(abs(x), abs(y)) - 1) * TILE;
            m = max(m, select(c > away, c, float2(0)));
        }
    RW[pc.dst][id.xy] = float4(m, 0, 0);
}
