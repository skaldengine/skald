// Lichtbündel hinter Gläsern, Linsen und Kristallen: Ein Gitter aus Strahlen geht von der Lampe durch das Glas. Wo es
// zusammenläuft, wird es hell. Jedes Ding hat sein Gitter und behält es, bis es wieder an der Reihe ist.
#pragma once
#include "glass_path.slang"

static const uint BEAM = 97; // Strahlen je Kante

[shader("compute")] [numthreads(8, 8, 1)]
void trace_beams(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= BEAM)) return;
    Frame* f = pc.f;
    Beam* out_ = pc.beams + id.y * BEAM + id.x;
    out_->area = 0;
    out_->pos = 0;
    out_->light = 0;
    bool lamp = pc.size < 0;
    float size = abs(pc.size);
    float2 u = (float2(id.xy) / (BEAM - 1) * 2 - 1) * size;
    float3 axis = lamp ? normalize(pc.mid - pc.from) : -pc.from, t, b;
    basis(axis, t, b);
    float3 at = pc.mid + t * u.x + b * u.y, d = lamp ? normalize(at - pc.from) : axis;
    float3 o = at - d * size * 1.2;
    float far = lamp ? length(o - pc.from) - .03 : 300;
    if (lamp && dot(o - pc.from, d) <= .03) return;
    float3 thr = 1;
    Media in_ = {};
    bool own = false;
    for (int k = 0; k < 14; k++) {
        Next h = next(f, o, d, 0, k == 0 ? size * 2.4 : pc.reach, 129);
        uint m = in_.top(f);
        if (m != 0) {
            Glass g = f->materials[in_.e[m - 1].x - 1].glass;
            thr *= exp(-(g.absorb + g.haze) * h.t);
        }
        if (!h.any) return;
        if (k == 0 && h.id != pc.id) return;
        if (!h.clear) {
            if (!own || shadowed(f, at - d * size * 1.2, -d, .001, far, 1)) return;
            out_->pos = o + d * h.t;
            out_->light = pc.light * thr * through(f, at - d * size * 1.2, -d, far);
            out_->area = sq(2 * size / (BEAM - 1));
            return;
        }
        Side a = face_at(f, h, o, d, .002);
        float3 past = a.p + d * 1e-4;
        if (a.g.kind != G_SOLID) {
            thr *= a.g.kind == G_VEIL ? 1 - a.g.opacity * .5
                                      : exp(-a.g.absorb * a.g.thick) * a.col * (1 - a.lead) * .92;
            o = past;
            continue;
        }
        own = true;
        uint2 me = uint2(a.mat + 1, h.id);
        float n1 = m != 0 ? f->materials[in_.e[m - 1].x - 1].glass.ior : 1, n2 = a.g.ior;
        bool real;
        if (a.front) {
            real = n2 > n1;
            in_.add(me);
        } else {
            in_.drop(me);
            uint v = in_.top(f);
            n2 = v != 0 ? f->materials[in_.e[v - 1].x - 1].glass.ior : 1;
            real = a.g.ior > n2;
        }
        thr *= a.col * saturate(1 - a.rough * 3) * (1 - a.dirt.x * .7) * a.keep;
        if (max(thr.r, max(thr.g, thr.b)) < .01) return;
        o = past;
        if (!real) continue;
        float F = fresnel(saturate(-dot(d, a.n)), n1 / n2);
        if (F >= 1) {
            d = reflect(d, a.n);
            o = a.p - d * 1e-4;
            if (a.front) in_.drop(me);
            else in_.add(me);
        } else {
            thr *= 1 - F;
            d = normalize(refract(d, a.n, n1 / n2));
        }
    }
}

struct BOut {
    float4 pos: SV_Position;
    [[vk::location(0)]] float3 world: WORLD;
    [[vk::location(1)]] float3 light: LIGHT;
};
static const uint2 BQ[6] = { uint2(0, 0), uint2(1, 0), uint2(1, 1), uint2(0, 0), uint2(1, 1), uint2(0, 1) };
/// Wie dicht das Gitter an einer Ecke liegt: Querschnitt vorher durch Fläche nachher
float dense(uint2 c) {
    Beam* g = pc.beams;
    uint2 a = max(c, 1u) - 1, b = min(c + 1, BEAM - 1);
    Beam l = g[c.y * BEAM + a.x], r = g[c.y * BEAM + b.x], o = g[a.y * BEAM + c.x], u = g[b.y * BEAM + c.x];
    if (min(min(l.area, r.area), min(o.area, u.area)) <= 0) return 0;
    float after = length(cross(r.pos - l.pos, u.pos - o.pos)) / float((b.x - a.x) * (b.y - a.y));
    return l.area / max(after, l.area * .02);
}
[shader("vertex")]
BOut beams_vs(uint vi: SV_VertexID) {
    uint q = vi / 6;
    uint2 c = uint2(q % (BEAM - 1), q / (BEAM - 1));
    BOut o;
    o.pos = float4(0, 0, -1, 1);
    o.world = 0;
    o.light = 0;
    Beam* g = pc.beams + c.y * BEAM + c.x;
    Beam a = g[0], b = g[1], d = g[BEAM], e = g[BEAM + 1];
    if (min(min(a.area, b.area), min(d.area, e.area)) <= 0) return o;
    // Zerrissen: Nachbarn gingen verschiedene Wege
    float far = max(length(a.pos - b.pos), length(a.pos - d.pos));
    far = max(far, max(length(e.pos - b.pos), length(e.pos - d.pos)));
    if (far > sqrt(a.area) * 14) return o;
    uint2 k = c + BQ[vi % 6];
    Beam v = pc.beams[k.y * BEAM + k.x];
    o.world = v.pos;
    o.light = v.light * dense(k);
    o.pos = mul(pc.f->vp, float4(v.pos, 1));
    return o;
}
[shader("fragment")]
float4 beams_fs(BOut v): SV_Target {
    Frame* f = pc.f;
    int3 px = int3(v.pos.xy, 0);
    float z = T2[pc.s->depth].Load(px).x;
    float2 uv = v.pos.xy * f->res_inv;
    float3 p = world_of(f, uv, z);
    float near = 1 - smoothstep(.01, .03 + abs(pc.size) * .1, length(p - v.world));
    float4 m = T2[pc.s->material].Load(px);
    float3 alb = T2[pc.s->albedo].Load(px).rgb * (1 - m.y);
    float at = pow(saturate(f->near / max(z, 1e-7) / f->fog_far), 1 / 2.2);
    float fog = T3[pc.s->fog].SampleLevel(S_LINEAR, float3(uv, at), 0).a;
    float3 c = limit(alb * v.light / PI, f, 30) * near * fog;
    if (z <= 0) c = 0;
    return float4(select(isfinite(c), c, float3(0)), 0);
}
