// Weitere Lagen eines Materials, jede dort, wo ihre Bedingungen zutreffen. Eine Schleife für alle Materialien: Beim
// Ändern wird nichts übersetzt. Gegenstück: crates/skald-render/src/res/stack.rs
#pragma once
#include "contact_map.slang"
#include "material_layers.slang"

struct Term {
    uint by;
    float from, scale, size;
};
/// Eine Zeile der Materialtabelle, anders gelesen
struct StackLayer {
    Layer a;
    float sharp, amount, coat;
    uint flags; // 1 = UV, 2 = Stoff
    uint terms;
    Term term[4];
};

float term_value(Term t, Work w, VOut v, float height) {
    switch (t.by) {
    case 0: return height;
    case 1: return lerp(w.n.y, w.s.n.y, .5);
    case 2: return 1 - v.color.r * w.s.ao;
    case 3: return v.color.b;
    case 4: return fbm3(v.local * t.size + w.i->variation * 37, 4) / .94;
    case 5: return v.color.r;
    case 6: return v.color.g;
    case 7: return v.color.b;
    case 8: return v.color.a;
    case 9: return w.s.mask;
    case 10: return w.s.height;
    case 11: return max(w.f->air->wet, frac(w.i->wet.x));
    case 12: return max(w.i->snow, saturate(w.f->air->snow_depth * 20));
    default: return w.i->variation;
    }
}
void stack(inout Work w, VOut v) {
    float height = v.local.y * length(float3(w.i->m0.y, w.i->m1.y, w.i->m2.y));
    if (w.f->contact != nullptr && w.i->skinned == nullptr) {
        float2 h = contact_height(w.f, v.world.xz);
        if (h.x > NO_GROUND) height = v.world.y - h.x;
    }
    for (uint i = 0; i < w.m.stack_n; i++) {
        StackLayer* o = (StackLayer*)(w.f->materials + w.m.stack + i);
        float k = 1;
        for (uint j = 0; j < o->terms && k > .004; j++) {
            Term t = o->term[j]; // nie den ganzen Satz laden: Ein Feld im Register mag nicht jeder Treiber
            k *= saturate((term_value(t, w, v, height) - t.from) * t.scale);
        }
        if (k <= .004) continue;
        Layer a = o->a;
        Surf q;
        if ((o->flags & 1) != 0) {
            q = fetch(a, v.uv * a.tile, w.ux * a.tile, w.uy * a.tile);
            q.n = normalize(w.t * q.n.x + w.b * q.n.y + w.n * q.n.z);
        } else
            q = project(a, 0, v, w);
        k = height_blend(w.s.height, q.height, k, o->sharp) * o->amount;
        w.s = mix_surf(w.s, q, k);
        float coat = o->coat * k;
        w.s.rough = lerp(w.s.rough, .07, coat);
        w.s.n = normalize(lerp(w.s.n, w.n, coat * .8));
        if ((o->flags & 2) != 0 && k > .5) w.special = 1;
    }
}
