#pragma once
#include "contact_map.slang"
#include "material_layers.slang"

struct Term {
    uint by;
    float from, scale, size;
};
struct StackLayer {
    Layer a;
    float sharp, amount, coat;
    uint flags;
    uint terms;
    float lip, far;
    Term t0, t1, t2, t3;
};

float term_value(uint b, float size, Work w, VOut v, float height) {
    if (b == 4) {
        float3 k = stretch(w);
        float foot = max(length(w.lx * k), length(w.ly * k)) * size;
        return fbm_seen(v.local * k * size + w.i.variation * 37, 4, foot) / .94;
    }
    float x = w.i.variation;
    if (b == 0) x = height;
    if (b == 1) x = lerp(w.n.y, w.s.n.y, .5);
    if (b == 2) x = 1 - v.color.r * w.s.ao;
    if (b == 3) x = saturate(v.bend / w.i.scale * .02 / size);
    if (b == 7) x = v.color.b;
    if (b == 5) x = v.color.r;
    if (b == 6) x = v.color.g;
    if (b == 8) x = v.color.a;
    if (b == 9) x = w.s.mask;
    if (b == 10) x = w.s.height;
    if (b == 11) x = max(view(w.f.air).wet, frac(w.i.wet.x));
    if (b == 12) x = max(w.i.snow, saturate(view(w.f.air).snow_depth * 20));
    return x;
}
float term(Term t, Work w, VOut v, float height) {
    return saturate((term_value(t.by, t.size, w, v, height) - t.from) * t.scale);
}
void stack(inout Work w, VOut v) {
    float height = v.local.y * length(float3(w.i.m0.y, w.i.m1.y, w.i.m2.y));
    if (given(w.f.contact) && !given(w.i.skinned)) {
        float2 h = contact_height(w.f, v.world.xz);
        float k = contact_share(w.f, v.world.xz, view(w.f.contact).size.y);
        if (h.x > NO_GROUND) height = lerp(height, v.world.y - h.x, k);
    }
    float seen = sight(w.f, w.dist);
    for (uint i = 0; i < w.m.stack_n; i++) {
        StackLayer o = row_as<StackLayer, Material>(w.f.materials, w.m.stack + i);
        if (o.far > 0) o.amount *= smoothstep(o.far, o.far * .8, seen);
        if (o.far > 0 && o.amount <= 0) continue;
        float k = 1;
        if (o.terms > 0) k = term(o.t0, w, v, height);
        if (o.terms > 1 && k > .004) k *= term(o.t1, w, v, height);
        if (o.terms > 2 && k > .004) k *= term(o.t2, w, v, height);
        if (o.terms > 3 && k > .004) k *= term(o.t3, w, v, height);
        if (k <= .004) continue;
        Layer a = o.a;
        Surf q;
        bool out_ = peeks(w.s.height, k, o.sharp);
        if (!out_)
            q = w.s;
        else if ((o.flags & 1) != 0) {
            q = fetch(a, v.uv * a.tile, w.ux * a.tile, w.uy * a.tile);
            q.n = normalize(w.t * q.n.x + w.b * q.n.y + w.n * q.n.z);
        } else
            q = project(a, 0, v, w);
        float edge = o.lip * smoothstep(0, .5, k);
        k = out_ ? height_blend(w.s.height, q.height, k, o.sharp) : 0;
        edge *= (1 - k) * o.amount;
        w.s.ao *= 1 - .55 * edge;
        w.s.base *= 1 - .3 * edge;
        k *= o.amount;
        w.s = mix_surf(w.s, q, k);
        float coat = o.coat * k;
        w.s.rough = lerp(w.s.rough, .07, coat);
        w.s.n = normalize(lerp(w.s.n, w.n, coat * .8));
        hide(w, k, k, (o.flags & 2) != 0 ? 1 : 0);
    }
}
