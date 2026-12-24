// Spuren im Schnee: Abdrücke einstempeln, langsam wieder zuschneien lassen. Nur in den Kacheln, in denen sich etwas
// ändert, siehe crates/skald-render/src/frame/tracks/map.rs.
#include "ground_maps.slang"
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
struct Tile {
    uint nr; // zeilenweise gezählt
    float heal; // so viel schneit hier zu, in Metern
    uint from; // ihre Abdrücke: von hier bis vor `to`
    uint to;
};

struct Push {
    Stamp* s;
    Tile* tiles;
    uint img;
    uint pad;
    int2 at; // dort in der Karte liegt ihre Ecke
    int2 way; // Zellen, die die Kamera seit dem letzten Bild ging
    float2 center;
    float size;
    uint more;
};
[[vk::push_constant]] Push pc;
static const uint TILE = 32;

/// x zählt durch alle Kacheln, je TILE Zellen
[shader("compute")] [numthreads(8, 8, 1)]
void trails(uint3 id: SV_DispatchThreadID) {
    Tile t = pc.tiles[id.x / TILE];
    uint row = TRAIL_N / TILE;
    int2 px = int2(uint2(t.nr % row, t.nr / row) * TILE + uint2(id.x % TILE, id.y));
    // Von der Ecke aus gezählt. Was eben erst in die Karte kam, ist noch leer
    int2 cell = (px - pc.at) & int(TRAIL_N - 1), old = cell + pc.way;
    bool known = all(old >= 0) && all(old < int(TRAIL_N));
    float2 v = known ? RW[pc.img][uint2(px)].xy : float2(0);
    v = max(v - float2(t.heal, t.heal * .5), 0);
    float2 p = pc.center + ((float2(cell) + .5) / float(TRAIL_N) - .5) * pc.size;
    for (uint k = t.from; k < t.to; k++) {
        Stamp s = pc.s[k];
        // Negativ: von früher, und gilt nur, wo die Karte eben erst hinkam
        if (s.pack < 0 && known) continue;
        float dense = abs(s.pack);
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
        v.y = max(v.y, max(in_ * dense, smoothstep(1.7, 1.2, r) * .35 * dense));
    }
    RW[pc.img][uint2(px)] = float4(v, 0, 0);
}
