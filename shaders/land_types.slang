// Kacheln einer Landschaft. Ihre Ecken tragen statt Farbe, UV und Tangente: acht Böden zu je 4 Bit, die Gestalt auf dem
// doppelt so groben Gitter, und offenen Himmel, Nässe, Wald und Wasser. Geschrieben von crates/skald-render/src/land.
#pragma once
#include "common.slang"
#include "math.slang"

/// Steht dort, wo andere Dinge ihre Materialliste haben
struct LandLook {
    uint ids[8];
    float4 ground[8]; // Übergang, Nässe, von allen Seiten, mittlere Sichtweite des Grases
    float3 wood; // Farbe ferner Wälder
    float wood_from;
    float3 water;
    float water_from;
    float4 turf[8]; // Farbe des Grases auf jedem Boden und wie viel Fläche es je Quadratmeter hat, 0 = keines
    float turf_end; // bis zu diesem Teil seiner Sichtweite steht in diesem Bild etwas
    float3 pad;
};

/// Wie weit eine Ecke schon die Gestalt der gröberen Kachel hat. `tint`: Anfang und Ende in Metern, und wie jung die
/// Kachel ist
float land_morph(Instance* i, float d) {
    return max(saturate((d - i->tint.x) / (i->tint.y - i->tint.x)), i->tint.z);
}
/// `coarse`: Höhe der Ecke in der gröberen Gestalt
void land_corner(Frame* f, Instance* i, float coarse, inout float3 p, inout float3 pp) {
    float3 now = float3(i->m0.w, i->m1.w, i->m2.w) + p, old = float3(i->p0.w, i->p1.w, i->p2.w) + pp;
    p.y = lerp(p.y, coarse, land_morph(i, distance(now, f->cam)));
    pp.y = lerp(pp.y, coarse, land_morph(i, distance(old, f->cam_prev)));
}
/// Ecken je Kante einer Kachel, siehe `SIDE` in crates/skald-land/src/tile
static const uint LAND_SIDE = 57;
/// Zwischen welchen beiden Ecken der gröberen Kachel diese Ecke liegt, siehe `between` dort. Eine, die es auch in ihr
/// gibt, liegt zwischen sich und sich, und der Saum bleibt, wie er ist
uint2 land_even(uint at) {
    uint2 p = uint2(at % LAND_SIDE, at / LAND_SIDE);
    if (p.y >= LAND_SIDE) return at;
    uint2 a = p & ~1u, b = p + 1 & ~1u;
    return uint2(a.y * LAND_SIDE + a.x, b.y * LAND_SIDE + b.x);
}
/// Normale der groben Gestalt, zweimal 12 Bit in einer Zahl
float3 land_coarse_n(float c) {
    float x = floor(c / 4096);
    return oct_dec(float2(x, c - x * 4096) / 4095 * 2 - 1);
}
float land_part(uint c, uint k) { return float(c >> (k * 4) & 15) / 15; }
/// Der Boden mit dem größten Anteil
uint land_first(uint c) {
    uint best = 0, most = 0;
    for (uint k = 0; k < 8; k++) {
        uint n = c >> (k * 4) & 15;
        if (n > most) {
            most = n;
            best = k;
        }
    }
    return best;
}
