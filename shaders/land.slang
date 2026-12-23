// Boden einer Landschaft, je Bildpunkt einmal: Dreieck suchen, die stärksten Böden mischen, Spuren, Ferne, Wetter.
// Eigener Einstieg neben resolve(), damit Spiele ohne Landschaft nichts davon merken und kein Shader zu groß wird.
#include "geometry_corner.slang"
#include "geometry_lists.slang"
#include "land_ground.slang"
#include "material_weather.slang"
#include "material_wet.slang"

/// Was die Ecken über diese Stelle sagen
struct Spot {
    float w[8];
    float light, moist, wood, water;
};

/// Dreieck und Stelle darin. Wie resolve() in geometry_resolve.slang, nur ohne alles, was der Boden nicht braucht
void find(uint2 id, uint n, uint2 c, out VOut v, out Spot s) {
    Frame* f = pc.f;
    Instance* i = f->instances + c.x;
    Mesh* m = f->meshes + i->mesh;
    Cluster* cl = m->clusters + c.y;
    uint q = m->ctris[cl->tri_off + (n - 1 & 127)];
    Vertex* a = m->verts + m->cverts[cl->vert_off + (q & 255)];
    Vertex* b = m->verts + m->cverts[cl->vert_off + (q >> 8 & 255)];
    Vertex* d = m->verts + m->cverts[cl->vert_off + (q >> 16 & 255)];
    float3 p0, p1, p2, q0, q1, q2;
    corner(f, i, a, 0, f->time, p0, q0);
    corner(f, i, b, 0, f->time, p1, q1);
    corner(f, i, d, 0, f->time, p2, q2);
    v = {};
    v.pixel = float2(id) + .5;
    float2 uv = v.pixel * f->res_inv;
    float4 h0 = mul(f->inv_vp, float4(uv * 2 - 1, 1e-3, 1));
    float iw = 1 / h0.w;
    float3 d0 = h0.xyz * iw - f->cam;
    float3 dx = mul(f->inv_vp, float4(2 * f->res_inv.x, 0, 0, 0)).xyz * iw;
    float3 dy = mul(f->inv_vp, float4(0, 2 * f->res_inv.y, 0, 0)).xyz * iw;
    float3 e1 = p1 - p0, e2 = p2 - p0, g = cross(e1, e2);
    float gg = max(dot(g, g), 1e-24), nd = dot(g, d0);
    nd = abs(nd) < 1e-14 ? 1e-14 : nd;
    float t = dot(g, p0 - f->cam) / nd;
    float3 P = d0 * t + f->cam - p0;
    v.dwx = t * (dx - d0 * (dot(g, dx) / nd));
    v.dwy = t * (dy - d0 * (dot(g, dy) / nd));
    float b1 = saturate(dot(cross(e2, g) / gg, P)), b2 = saturate(dot(cross(g, e1) / gg, P));
    if (b1 + b2 > 1) {
        float k = 1 / (b1 + b2);
        b1 *= k;
        b2 *= k;
    }
    float3 w = float3(1 - b1 - b2, b1, b2);
    v.world = p0 + e1 * b1 + e2 * b2;
    v.shift = (q0 - p0) * w.x + (q1 - p1) * w.y + (q2 - p2) * w.z;
    v.geo = g / sqrt(gg) * (nd < 0 ? 1 : -1);
    float k = land_morph(i, distance(v.world, f->cam));
    float3 fine = unpack_n(a->normal) * w.x + unpack_n(b->normal) * w.y + unpack_n(d->normal) * w.z;
    float3 wide = land_coarse_n(a->uv.y) * w.x + land_coarse_n(b->uv.y) * w.y + land_coarse_n(d->uv.y) * w.z;
    v.normal = normalize(lerp(fine, wide, k));
    for (uint n = 0; n < 8; n++)
        s.w[n] = land_part(a->color, n) * w.x + land_part(b->color, n) * w.y + land_part(d->color, n) * w.z;
    float4 e = unpack_u8(a->tangent) * w.x + unpack_u8(b->tangent) * w.y + unpack_u8(d->tangent) * w.z;
    s.light = e.x;
    s.moist = e.y;
    s.wood = e.z;
    s.water = e.w;
}
/// Spuren von Füßen, Körpern und Rädern: ihre Wände und ihr festgetretener Grund
void tracks(inout Work w, VOut v) {
    float2 p = v.world.xz, tr = trail(w.f, p);
    if (tr.y <= .004 && abs(tr.x) <= .001) return;
    float e = .035;
    float2 g = float2(trail(w.f, p + float2(e, 0)).x - trail(w.f, p - float2(e, 0)).x,
                   trail(w.f, p + float2(0, e)).x - trail(w.f, p - float2(0, e)).x)
        / (2 * e);
    w.s.n = normalize(w.s.n + float3(g.x, 0, g.y));
    bool snow = w.m.sparkle > 0;
    w.s.base *= lerp(1, snow ? .86 : .62, tr.y);
    w.s.rough = lerp(w.s.rough, snow ? .5 : min(w.s.rough, .62), tr.y * .7);
    w.s.ao *= 1 - saturate(tr.x * 2.5) * .35;
    w.sparkle *= 1 - tr.y * .8;
}
/// Was weit weg niemand mehr einzeln zeichnet: Baumkronen und Wasser
void beyond(inout Work w, VOut v, LandLook* l, Spot s) {
    float far = smoothstep(.75, 1.25, w.dist / l->wood_from) * smoothstep(.12, .5, s.wood);
    if (far > .01) {
        float3 p = v.place;
        float big = vnoise(float3(p.xz * .021, 3)), one = vnoise(float3(p.xz * .19, 5));
        float gap = smoothstep(.25, .55, s.wood + (one - .5) * .7 * smoothstep(5000, 1200, w.dist));
        far *= gap;
        w.s.base = lerp(w.s.base, l->wood * lerp(.62, 1.45, big * .55 + one * .45), far);
        w.s.rough = lerp(w.s.rough, 1, far);
        w.s.ao = lerp(w.s.ao, lerp(.5, 1, one), far);
        float2 n = float2(vnoise(float3(p.xz * .23, 8)), vnoise(float3(p.xz * .23, 11))) - .5;
        w.s.n = normalize(lerp(w.s.n, normalize(w.n + float3(n.x, .25, n.y) * 1.5), far * .75));
        w.sss = lerp(w.sss, .25, far);
        w.sparkle *= 1 - far;
    }
    float wet = smoothstep(.45, .55, s.water) * smoothstep(.9, 1.1, w.dist / l->water_from);
    if (wet > .01) {
        w.s.base = lerp(w.s.base, l->water, wet);
        w.s.rough = lerp(w.s.rough, .12, wet);
        w.s.n = normalize(lerp(w.s.n, float3(0, 1, 0), wet));
        w.s.ao = lerp(w.s.ao, 1, wet);
        w.sparkle *= 1 - wet;
        w.sss *= 1 - wet;
    }
}

[shader("compute")] [numthreads(8, 8, 1)]
void resolve_land(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    uint n = TU[pc.vis].Load(int3(id.xy, 0));
    if (n == 0) return;
    Frame* f = pc.f;
    uint2 c = pc.visible[(n - 1) >> 7];
    Instance* i = f->instances + c.x;
    if ((i->flags & I_LAND) == 0) return;
    VOut v;
    Spot s;
    find(id.xy, n, c, v, s);
    LandLook* l = (LandLook*)i->materials;
    Work w = {};
    w.f = f;
    w.i = i;
    v.place = v.world - f->origin;
    w.n = v.normal;
    w.view = f->cam - v.world;
    w.dist = length(w.view);
    w.view /= w.dist;
    w.geo = dot(v.geo, w.view) < 0 ? -v.geo : v.geo;
    w.bias = exp2(f->mip_bias);
    w.wx = v.dwx * w.bias;
    w.wy = v.dwy * w.bias;
    float wet = land_ground(w, v, l, s.w, s.moist);
    v.color = float4(1, wet, 0, 0);
    tracks(w, v);
    beyond(w, v, l, s);
    w.s.ao *= lerp(.4, 1, s.light);
    if (f->water_map != NONE) wet_shore(w, v);
    wet_falls(w, v);
    weathered(w, v);
    float nv = dot(w.s.n, w.view);
    if (nv < .02) w.s.n = normalize(w.s.n + w.view * (.02 - nv));
    if (w.sparkle > 0) w.sparkle *= smoothstep(16, 2, w.dist);
    float3 al = saturate(w.s.base);
    if (f->debug == 7) {
        uint h = pcg(c.y + pcg(c.x));
        al = float3(h & 255, h >> 8 & 255, h >> 16 & 255) / 255;
    }
    al = select(al <= .0031308, al * 12.92, 1.055 * pow(max(al, 1e-5), 1 / 2.4) - .055);
    RW[pc.dst[0]][id.xy] = float4(al, saturate(w.s.ao));
    RW[pc.dst[1]][id.xy] = float4(oct_enc(w.s.n) * .5 + .5, oct_enc(w.geo) * .5 + .5);
    RW[pc.dst[2]][id.xy] = float4(clamp(w.s.rough, .035, 1), saturate(w.s.metal), saturate(w.sss),
        w.sparkle > 0 ? .5 + .5 * saturate(w.sparkle) : w.special * .25);
    float2 ndc = v.pixel * f->res_inv * 2 - 1;
    float4 q = mul(f->vp_prev, float4(v.world + v.shift, 1));
    RW[pc.dst[3]][id.xy] = float4((q.xy / q.w - (ndc - f->jitter * 2 * f->res_inv)) * .5, 0, 0);
    RW[pc.dst[4]][id.xy] = float4(w.emissive, 0);
}
