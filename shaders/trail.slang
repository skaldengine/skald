// Spuren im Schnee: Abdrücke einstempeln, langsam wieder zuschneien lassen.
#include "common.slang"
#include "math.slang"
#include "noise.slang"

struct Stamp {
    float2 pos;
    float2 dir;
    float len;
    float width;
    float depth;
    float pack;
};

/// Felder je Kante, wie `BINS` in frame/tracks.rs
static const uint BINS = 64;

struct Push {
    /// Nach Feldern geordnet, die eines Felds liegen von `bins[k]` bis vor `bins[k + 1]`
    Stamp* s;
    uint* bins;
    uint src;
    uint dst;
    float2 center;
    float2 shift;
    float size;
    float heal;
    uint n;
    uint count;
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void trails(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.n)) return;
    // Die Karte rückt immer um ganze Zellen: So verwischt nichts, auch wenn sie es in jedem Bild tut
    int2 at = int2(id.xy) + int2(round(pc.shift * pc.n));
    bool known = all(at >= 0) && all(at < int(pc.n));
    float2 v = known ? T2[pc.src].Load(int3(at, 0)).xy : float2(0);
    v = max(v - float2(pc.heal, pc.heal * .5), 0);
    if (pc.count > 0) {
        uint2 field = id.xy * BINS / pc.n;
        uint k = field.y * BINS + field.x;
        uint from = pc.bins[k], to = pc.bins[k + 1];
        if (from < to) v = pressed(v, id.xy, from, to, known);
    }
    RW[pc.dst][id.xy] = float4(v, 0, 0);
}
float2 pressed(float2 v, uint2 id, uint from, uint to, bool known) {
    float2 p = pc.center + ((float2(id) + .5) / pc.n - .5) * pc.size;
    float rough = vnoise(float3(p * 38, 1)) * .22 + vnoise(float3(p * 90, 5)) * .10;
    for (uint k = from; k < to; k++) {
        Stamp s = pc.s[k];
        // Negativ: von früher, und gilt nur, wo die Karte eben erst hinkam
        if (s.pack < 0 && known) continue;
        float dense = abs(s.pack);
        float2 d = p - s.pos;
        float2 q = float2(dot(d, s.dir), dot(d, float2(-s.dir.y, s.dir.x)));
        float r = length(q / float2(s.len, s.width));
        if (r > 2.4) continue;
        float in_ = smoothstep(1.12, .78, r + rough - .1);
        // Aufgeworfener Rand
        float rim = exp(-sq((r - 1.35) / .28)) * -.20 * s.depth * (.6 + rough * 2);
        v.x = max(v.x, s.depth * in_);
        if (v.x < s.depth * .3) v.x = min(v.x, max(rim, -1));
        v.y = max(v.y, max(in_ * dense, smoothstep(1.7, 1.2, r) * .35 * dense));
    }
    return v;
}
