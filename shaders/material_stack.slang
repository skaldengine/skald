// Weitere Lagen eines Materials, jede dort, wo ihre Bedingungen zutreffen. Eine Schleife für alle Materialien: Beim
// Ändern wird nichts übersetzt. Gegenstück: crates/skald-render/src/res/stack.rs
// Der Übersetzer von Intel (igc 32.0.101.9150) stürzt ab, wenn hier ein Feld über einen Zeiger mit laufender Nummer
// gelesen wird. Deshalb stehen die vier Bedingungen einzeln da.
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
    float lip;
    Term t0, t1, t2, t3;
};

float term_value(uint b, float size, Work w, VOut v, float height) {
    if (b == 4) {
        float foot = max(length(w.lx), length(w.ly)) * size;
        return fbm_seen(v.local * size + w.i->variation * 37, 4, foot) / .94;
    }
    float x = w.i->variation;
    if (b == 0) x = height;
    if (b == 1) x = lerp(w.n.y, w.s.n.y, .5);
    if (b == 2) x = 1 - v.color.r * w.s.ao;
    if (b == 3) x = saturate(v.bend / w.i->scale * .02 / size);
    if (b == 7) x = v.color.b;
    if (b == 5) x = v.color.r;
    if (b == 6) x = v.color.g;
    if (b == 8) x = v.color.a;
    if (b == 9) x = w.s.mask;
    if (b == 10) x = w.s.height;
    if (b == 11) x = max(w.f->air->wet, frac(w.i->wet.x));
    if (b == 12) x = max(w.i->snow, saturate(w.f->air->snow_depth * 20));
    return x;
}
/// Wie sehr eine Bedingung zutrifft
float term(Term t, Work w, VOut v, float height) {
    return saturate((term_value(t.by, t.size, w, v, height) - t.from) * t.scale);
}
void stack(inout Work w, VOut v) {
    float height = v.local.y * length(float3(w.i->m0.y, w.i->m1.y, w.i->m2.y));
    if (w.f->contact != nullptr && w.i->skinned == nullptr) {
        float2 h = contact_height(w.f, v.world.xz);
        float k = contact_share(w.f, v.world.xz, w.f->contact->size.y);
        if (h.x > NO_GROUND) height = lerp(height, v.world.y - h.x, k);
    }
    for (uint i = 0; i < w.m.stack_n; i++) {
        StackLayer o = *(StackLayer*)(uint64_t(w.f->materials) + (w.m.stack + i) * sizeof(Material));
        float k = 1;
        if (o.terms > 0) k = term(o.t0, w, v, height);
        if (o.terms > 1) k *= term(o.t1, w, v, height);
        if (o.terms > 2) k *= term(o.t2, w, v, height);
        if (o.terms > 3) k *= term(o.t3, w, v, height);
        if (k <= .004) continue;
        Layer a = o.a;
        Surf q;
        bool out_ = peeks(w.s.height, k, o.sharp);
        if (!out_)
            q = w.s; // nur ihr Schatten fällt noch hierher
        else if ((o.flags & 1) != 0) {
            q = fetch(a, v.uv * a.tile, w.ux * a.tile, w.uy * a.tile);
            q.n = normalize(w.t * q.n.x + w.b * q.n.y + w.n * q.n.z);
        } else
            q = project(a, 0, v, w);
        float edge = o.lip * smoothstep(0, .5, k);
        k = out_ ? height_blend(w.s.height, q.height, k, o.sharp) : 0;
        // Die Lage ist dick: Was dicht an ihrem Rand darunter liegt, hat Schatten
        edge *= (1 - k) * o.amount;
        w.s.ao *= 1 - .55 * edge;
        w.s.base *= 1 - .3 * edge;
        k *= o.amount;
        w.s = mix_surf(w.s, q, k);
        float coat = o.coat * k;
        w.s.rough = lerp(w.s.rough, .07, coat);
        w.s.n = normalize(lerp(w.s.n, w.n, coat * .8));
        // Stoff, oder gewöhnlich: Wo eine Lage den Lack verdeckt, glänzt er nicht mehr
        if (k > .5) w.special = (o.flags & 2) != 0 ? 1 : 0;
    }
}
