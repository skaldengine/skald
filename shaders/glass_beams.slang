// Lichtbündel hinter Gläsern, Linsen und Kristallen: Ein Gitter aus Strahlen geht von der Lampe durch das Glas. Wo es
// zusammenläuft, wird es hell. Jedes Ding hat sein Gitter und behält es, bis es wieder an der Reihe ist.
#pragma once
#include "glass_path.slang"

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
        Next h = next(f, o, d, 0, k == 0 ? size * 2.4 : pc.reach, true);
        uint m = in_.top(f);
        if (m != 0) {
            Glass g = f->materials[in_.e[m - 1].x - 1].glass;
            thr *= exp(-(g.absorb + g.haze) * h.t);
        }
        if (!h.any) return;
        if (k == 0 && h.body != pc.id) return;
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
        uint2 me = uint2(a.mat + 1, h.body);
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
