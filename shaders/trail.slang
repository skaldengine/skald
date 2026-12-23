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

struct Push {
    Stamp* s;
    uint count;
    uint src;
    uint dst;
    uint n;
    float2 center;
    float2 shift;
    float size;
    float heal;
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void trails(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.n)) return;
    // Die Karte rückt immer um ganze Zellen: So verwischt nichts, auch wenn sie es in jedem Bild tut
    int2 at = int2(id.xy) + int2(round(pc.shift * pc.n));
    float2 v = all(at >= 0) && all(at < int(pc.n)) ? T2[pc.src].Load(int3(at, 0)).xy : float2(0);
    v = max(v - float2(pc.heal, pc.heal * .5), 0);
    float2 p = pc.center + ((float2(id.xy) + .5) / pc.n - .5) * pc.size;
    for (uint k = 0; k < pc.count; k++) {
        Stamp s = pc.s[k];
        float2 d = p - s.pos;
        float2 q = float2(dot(d, s.dir), dot(d, float2(-s.dir.y, s.dir.x)));
        float r = length(q / float2(s.len, s.width));
        if (r > 2.4) continue;
        float rough = vnoise(float3(p * 38, 1)) * .22 + vnoise(float3(p * 90, 5)) * .10;
        float in_ = smoothstep(1.12, .78, r + rough - .1);
        // Aufgeworfener Rand
        float rim = exp(-sq((r - 1.35) / .28)) * -.20 * s.depth * (.6 + rough * 2);
        v.x = max(v.x, s.depth * in_);
        if (v.x < s.depth * .3) v.x = min(v.x, max(rim, -1));
        v.y = max(v.y, max(in_ * s.pack, smoothstep(1.7, 1.2, r) * .35 * s.pack));
    }
    RW[pc.dst][id.xy] = float4(v, 0, 0);
}
