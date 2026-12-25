// Wellenfelder: Spektrum in der Zeit weiterdrehen, dann mit einer FFT in Auslenkung und Steigung umrechnen.
#pragma once
#include "math.slang"
#include "water_types.slang"

float2 cmul(float2 a, float2 b) { return float2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x); }
[shader("compute")] [numthreads(8, 8, 1)]
void spectrum(uint3 id: SV_DispatchThreadID) {
    int2 n = int2(id.xy);
    int2 m = select(n < int(N / 2), n, n - int(N));
    float2 k = 2 * PI * float2(m) / pc.patch_size;
    float l = length(k);
    float2 a = pc.h0[id.y * N + id.x];
    uint2 q = (N - id.xy) & (N - 1);
    float2 b = pc.h0[q.y * N + q.x];
    b.y = -b.y;
    // Tiefes Wasser, kleine Wellen von der Oberflächenspannung getrieben
    float w = sqrt(9.81 * l + 7.4e-5 * l * l * l) * pc.f->time;
    float2 e = float2(cos(w), sin(w));
    float2 h = cmul(a, e) + cmul(b, float2(e.x, -e.y)), i = float2(-h.y, h.x);
    float2 u = l > 0 ? k / l : float2(0);
    if (any(m == -int(N / 2))) {
        h = 0;
        i = 0;
    }
    float2 dx = -i * u.x, dz = -i * u.y; // Verschiebung zur Seite: spitze Kämme
    float2 lap = -h * l * l, sx = i * k.x, sz = i * k.y, dxx = h * k.x * u.x, dzz = h * k.y * u.y;
#define PACK(a, b) (a + float2(-(b).y, (b).x))
    RW[pc.src][id.xy] = float4(PACK(dx, dz), PACK(h, lap));
    RW[pc.dst][id.xy] = float4(PACK(sx, sz), PACK(dxx, dzz));
}
groupshared float4 ga[N];
groupshared float4 gb[N];
void butterfly(uint a, uint b, float2 t) {
    float4 x = ga[b], y = gb[b];
    x = float4(cmul(x.xy, t), cmul(x.zw, t));
    y = float4(cmul(y.xy, t), cmul(y.zw, t));
    float4 u = ga[a], v = gb[a];
    ga[a] = u + x;
    ga[b] = u - x;
    gb[a] = v + y;
    gb[b] = v - y;
}
[shader("compute")] [numthreads(128, 1, 1)]
void fft(uint3 g: SV_GroupID, uint i: SV_GroupIndex) {
    for (uint k = 0; k < 2; k++) {
        uint n = i * 2 + k, r = reversebits(n) >> 24;
        uint2 p = pc.dir == 0 ? uint2(n, g.x) : uint2(g.x, n);
        ga[r] = rw_load(pc.src, p);
        gb[r] = rw_load(pc.dst, p);
    }
    for (uint s = 1; s < N; s <<= 1) {
        GroupMemoryBarrierWithGroupSync();
        uint j = i & (s - 1), a = ((i & ~(s - 1)) << 1) | j;
        float w = PI * float(j) / float(s);
        butterfly(a, a + s, float2(cos(w), sin(w)));
    }
    GroupMemoryBarrierWithGroupSync();
    for (uint k = 0; k < 2; k++) {
        uint n = i * 2 + k;
        uint2 p = pc.dir == 0 ? uint2(n, g.x) : uint2(g.x, n);
        RW[pc.src][p] = ga[n];
        RW[pc.dst][p] = gb[n];
    }
}
