// Haare zeichnen: schmale Bänder, die immer zur Kamera zeigen. Ins Bild kommt nur, welches Stück eines Haars vorn ist,
// wie bei Dreiecken in geometry_draw.slang. Von der Sonne aus gesehen summieren sie sich zu einem Schattenbild.
#include "hair_types.slang"

/// Breite in Bildpunkten entlang des Haars
struct Wire {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
    [[vk::location(1)]] float cover: COVER;
    [[vk::location(2)]] nointerpolation float salt: SALT;
};
/// Dicke in Metern. Die letzten Haare der Liste werden schmaler, damit beim Zurückgehen keines plötzlich fehlt
float width_at(Hair* h, uint strand, float t) {
    float last = saturate(float(h->count - strand) / max(h->count * .12, 1));
    return h->g.width * h->wider * h->scale * (1 - h->g.taper * t * t) * last;
}
/// Haare dieser Gruppe: erstes und wie viele
uint2 batch(Hair* h, uint3 g) {
    uint per = per_group(h->segs), first = (g.y * ACROSS + g.x) * per, all = h->args[0];
    return uint2(first, first >= all ? 0 : min(per, all - first));
}
/// Die erste Ecke eines Dreiecks gibt ihm seine Nummer. Beide beginnen deshalb am Anfang ihres Stücks
uint3 band(uint q, uint segs) {
    uint s = q / (segs * 2), k = q % (segs * 2), a = s * (segs + 1) * 2 + (k >> 1) * 2;
    return (k & 1) == 0 ? uint3(a, a + 1, a + 2) : uint3(a + 1, a + 3, a + 2);
}

[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms_hair(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Wire, 64> verts,
    out OutputIndices<uint3, 48> tris) {
    Hair* h = pc.all + pc.n;
    Frame* f = pc.f;
    uint2 b = batch(h, g);
    uint segs = h->segs, per = (segs + 1) * 2, nv = b.y * per, nt = b.y * segs * 2;
    SetMeshOutputCounts(nv, nt);
    if (t < nv) {
        uint s = b.x + t / per, j = t % per >> 1, at = s * (segs + 1) + j;
        Bead p = h->beads[at];
        // Richtung auf dem Schirm: vom Punkt davor zum Punkt danach
        float4 q = mul(f->vp, float4(p.pos, 1));
        float4 q0 = mul(f->vp, float4(h->beads[at - (j > 0 ? 1u : 0u)].pos, 1));
        float4 q1 = mul(f->vp, float4(h->beads[at + (j < segs ? 1u : 0u)].pos, 1));
        float2 d = (q1.xy / max(q1.w, f->near) - q0.xy / max(q0.w, f->near)) * f->res;
        float l = length(d);
        d = l > 1e-5 ? d / l : float2(0, 1);
        float wide = width_at(h, p.strand, float(j) / segs) * h->focal / max(q.w, f->near);
        float side = (t & 1) != 0 ? 1 : -1;
        q.xy += float2(-d.y, d.x) * side * max(wide, 1) * f->res_inv * q.w;
        verts[t].pos = q;
        verts[t].id = at;
        verts[t].cover = min(wide, 1);
        verts[t].salt = frac(p.strand * .6180339);
    }
    if (t < nt) tris[t] = band(t, segs);
}
/// Ins Bild: oben die Fläche, unten der erste Punkt des Stücks
[shader("fragment")]
uint fs_hair(Wire v): SV_Target0 {
    // Schmaler als ein Bildpunkt: Dann steht es nur in so vielen Bildern da. Jedes Haar würfelt für sich, sonst deckten
    // zehn hintereinander nicht mehr als eines
    bool weg = frac(blue2(pc.f, uint2(v.pos.xy), 7).x + v.salt) >= v.cover;
    if (weg) discard;
    return v.id + 1 | pc.n << 24;
}

struct Ray {
    float4 pos: SV_Position;
    [[vk::location(0)]] float depth: DEPTH;
    [[vk::location(1)]] float thick: THICK;
    [[vk::location(2)]] float2 at: AT;
};
/// Kante des Schattenbildes und einer Kachel darin. Gegenstück: crates/skald-render/src/frame/hair/shade.rs
static const float MAP = 1024, TILE = 512;

[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms_sun(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Ray, 64> verts,
    out OutputIndices<uint3, 48> tris) {
    Hair* h = pc.all + pc.n;
    uint2 b = batch(h, g);
    uint segs = h->segs, per = (segs + 1) * 2, nv = b.y * per, nt = b.y * segs * 2;
    SetMeshOutputCounts(nv, nt);
    if (t < nv) {
        uint s = b.x + t / per, j = t % per >> 1, at = s * (segs + 1) + j;
        float3 x, y, p = h->beads[at].pos - h->mid;
        basis(pc.f->sun_dir, x, y);
        float3 q = h->beads[at + (j < segs ? 1u : 0u)].pos - h->beads[at - (j > 0 ? 1u : 0u)].pos;
        float2 d = float2(dot(q, x), dot(q, y));
        float l = length(d);
        d = l > 1e-6 ? d / l : float2(0, 1);
        // Mindestens einen Punkt breit, dafür dünner
        float grain = 2 * h->reach / TILE, wide = width_at(h, h->beads[at].strand, float(j) / segs);
        float2 o = float2(dot(p, x), dot(p, y)) + float2(-d.y, d.x) * ((t & 1) != 0 ? .5 : -.5) * max(wide, grain);
        o /= h->reach;
        float2 corner = float2(h->sun & 1, h->sun >> 1) * TILE + (o * .5 + .5) * TILE;
        verts[t].pos = float4(corner / MAP * 2 - 1, .5, 1);
        verts[t].depth = -dot(p, pc.f->sun_dir) / h->reach;
        verts[t].thick = wide / max(wide, grain);
        verts[t].at = o;
    }
    if (t < nt) tris[t] = band(t, segs);
}
/// Summe der Dicke, dazu ihre mittlere Tiefe und deren Streuung: Daraus wird ein Fell mit Anfang und Ende
[shader("fragment")]
float4 fs_sun(Ray v): SV_Target0 {
    float k = all(abs(v.at) < 1) ? v.thick : 0;
    return float4(k, k * v.depth, k * v.depth * v.depth, 0);
}
