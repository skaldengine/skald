// Haare pflanzen, einmal je Figur und Material: erst jedem seine Wurzel, dann in Stücken seine drei Führungen.
#include "hair_types.slang"

/// Erstes Dreieck, bis zu dem mehr als so viel Fläche liegt
uint tri_at(Hair* h, float want) {
    uint lo = 0, hi = h->tris - 1;
    while (lo < hi) {
        uint mid = (lo + hi) >> 1;
        if (h->sums[mid] > want) hi = mid;
        else lo = mid + 1;
    }
    return lo;
}
/// Weg zur Mitte der nächsten Strähne. Die Mitten liegen zufällig versetzt in einem Raster
float3 lock_of(float3 p, float3 n, float size) {
    float3 c = p / size, cell = floor(c), best = 0;
    float near = 1e9;
    for (int k = 0; k < 27; k++) {
        float3 q = cell + float3(k % 3, k / 3 % 3, k / 9) - 1;
        float3 d = q + float3(hash31(q), hash31(q + 17.3), hash31(q + 41.9)) - c;
        float far = dot(d, d);
        if (far < near) {
            near = far;
            best = d;
        }
    }
    best -= n * dot(best, n);
    return best * size;
}

[shader("compute")] [numthreads(64, 1, 1)]
void hair_seed(uint3 id: SV_DispatchThreadID) {
    Hair* h = pc.all + pc.n;
    uint i = id.x;
    if (i >= h->grown) return;
    // Goldener Schnitt: Jeder Anfang der Liste verteilt sich gleichmäßig über die Fläche
    float u = float(i * 2654435769u >> 8) / 16777216.0;
    Strand s = {};
    s.tri = tri_at(h, u * h->sums[h->tris - 1]);
    uint r = pcg(i * 2);
    float a = sqrt(rnd(r)), b = rnd(r);
    float2 w = float2(a * (1 - b), a * b);
    s.bary = uint(w.x * 65535 + .5) | uint(w.y * 65535 + .5) << 16;
    Plot t = plot_of(h, s);
    float3 n = rest_normal(h, t);
    float3 pull = lock_of(t.p, n, h->g.clump_size);
    s.far = length(pull);
    s.pull = pack_n(s.far > 1e-7 ? pull / s.far : n);
    float4 color = unpack_u8(h->verts[t.v.x].color) * t.w.x + unpack_u8(h->verts[t.v.y].color) * t.w.y
        + unpack_u8(h->verts[t.v.z].color) * t.w.z;
    float4 pick = float4(h->g.mask == 1, h->g.mask == 2, h->g.mask == 3, h->g.mask == 4);
    float grows = h->g.mask == 0 ? 1 : saturate(dot(color, pick));
    grows *= spots_at(h->g.spots, h->g.soft, t.p);
    s.shares = uint(grows * 255 + .5) << 16 | uint(saturate(color.r) * 255 + .5) << 24 | 255;
    h->strands[i] = s;
    if (i < h->guides) h->spots[i] = float4(t.p, asfloat(pack_n(n)));
}

/// Die drei nächsten Führungen. Die vierte bestimmt, wo ihr Einfluss endet: So springt nirgends etwas
[shader("compute")] [numthreads(64, 1, 1)]
void hair_bind(uint3 id: SV_DispatchThreadID) {
    Hair* h = pc.all + pc.n;
    uint i = pc.first + id.x;
    if (i >= min(pc.first + pc.count, h->grown)) return;
    Strand s = h->strands[i];
    Plot t = plot_of(h, s);
    float3 n = rest_normal(h, t);
    float4 far = 1e9;
    uint3 who = 0;
    [loop]
    for (uint k = 0; k < h->guides; k++) {
        float4 g = h->spots[k];
        float3 d = g.xyz - t.p;
        // Was auf der anderen Seite eines Ohrs wächst, zählt als weit weg
        float l = dot(d, d) * (3 - 2 * dot(n, unpack_n(asuint(g.w))));
        if (l < far.x) {
            far = float4(l, far.xyz);
            who = uint3(k, who.xy);
        } else if (l < far.y) {
            far = float4(far.x, l, far.yz);
            who = uint3(who.x, k, who.y);
        } else if (l < far.z) {
            far = float4(far.xy, l, far.z);
            who.z = k;
        } else if (l < far.w)
            far.w = l;
    }
    float4 near = 1 / (sqrt(max(far, 0)) + 1e-5);
    float3 w = max(near.xyz - near.w, 1e-6);
    w /= w.x + w.y + w.z;
    uint a = uint(w.x * 255 + .5), b = min(uint(w.y * 255 + .5), 255 - a);
    s.guides = who.x | who.y << 10 | who.z << 20;
    s.shares = (s.shares & 0xffff0000) | a | b << 8;
    h->strands[i] = s;
}
