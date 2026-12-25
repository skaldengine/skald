// Haut, Zähne, Augen und Haare: was die Texturen, die Mimik und die Nässe aus der Fläche machen.
#pragma once
#include "material_layers.slang"
#include "material_skin.slang"

/// Aus dem Tangentenraum in die Welt
float3 raised(Work w, float3 n) { return normalize(w.t * n.x + w.b * n.y + w.n * n.z); }

Surf fetch_uv(Layer l, VOut v, Work w) { return fetch(l, v.uv * l.tile, w.ux * l.tile, w.uy * l.tile); }

/// Falten, die nur unter Spannung entstehen. b und c: base = Masken von je vier Gruppen, norm und orm = die Falten.
/// Liefert, wo sie liegen (x), wo Tränen laufen (y) und wo es rot wird (z)
float3 fold_maps(inout Surf s, Work w, VOut v, View<Face> fc) {
    float r = smoothstep(.508, .492, v.uv.x); // Die linke Seite des Gesichts liegt rechts in der Textur
    float4 a = fc.folds[0], b = fc.folds[1], c = fc.folds[2], d = fc.folds[3];
    float4 g0 = lerp(float4(a.xz, b.xz), float4(a.yw, b.yw), r);
    float4 g1 = lerp(float4(c.xz, d.xz), float4(c.yw, d.yw), r);
    Surf p = fetch_uv(w.m.b, v, w), q = fetch_uv(w.m.c, v, w);
    float kp = saturate(dot(float4(p.base, p.height), g0)), kq = saturate(dot(float4(q.base, q.height), g1));
    s.n = normalize(float3(s.n.xy + p.n.xy * kp + q.n.xy * kq, s.n.z));
    float tief = lerp(1, p.ao, kp) * lerp(1, q.ao, kq);
    s.ao *= tief;
    // In der Falte staut sich Blut, der Grat daneben wird blass
    s.base *= lerp(float3(.96, .84, .80), float3(1.02, 1.03, 1.03), tief);
    s.rough = saturate(s.rough + (kp + kq) * .03);
    return float3(max(kp, kq), p.mask, q.mask);
}

/// Schweiß und Regen: ein Film, darin einzelne Perlen
void film(inout Surf s, VOut v, float wet, float dist) {
    s.base *= lerp(1, .88, wet);
    s.rough = lerp(s.rough, .22, wet * .85);
    s.n = normalize(float3(s.n.xy * lerp(1, .6, wet), s.n.z));
    if (dist > 2.5) return;
    float3 p = v.local * 330, c = floor(p);
    float3 o = c + .3 + .4 * float3(hash31(c), hash31(c + 3.7), hash31(c + 9.1));
    float3 d = p - o;
    float r = lerp(.12, .30, hash31(c + 5.3)) * step(1 - wet * .42, hash31(c + 1.9));
    float l = length(d);
    if (l >= r) return;
    float3 t = normalize(v.rest_t), b = cross(normalize(v.rest), t) * v.tangent.w;
    float k = l / max(r, 1e-3);
    s.n = normalize(float3(float2(dot(d, t), dot(d, b)) / max(l, 1e-3) * k * .9, 1));
    s.rough = .06;
    s.base *= lerp(.92, 1.06, k);
}

void skin_kind(inout Work w, VOut v) {
    Surf s = fetch_uv(w.m.a, v, w);
    View<Face> fc = view(w.i.face);
    float wet = 0;
    if (RICH) {
        Skin k = skin_of(w.m.glass);
        if (k.on) skin_detail(s, k, v);
        wet = k.sweat;
    }
    float3 where = float3(0, 0, 1);
    if (given(w.i.face)) {
        wet = max(wet, saturate(fc.wet));
        if ((w.m.flags & M_FOLD_MAPS) != 0) where = fold_maps(s, w, v, fc);
        float f = fc.flush * where.z;
        s.base = f > 0 ? lerp(s.base, s.base * float3(1.10, .66, .64), saturate(f))
                       : lerp(s.base, lerp(s.base, float3(lum(s.base)), .5) * float3(1.04, 1.02, 1), saturate(-f));
    }
    if (wet > .01) film(s, v, wet, w.dist);
    if (given(w.i.face)) {
        // Tränenspur: where.y läuft vom Lid (1) bis zum Bart (0)
        float t = smoothstep(0, .05, where.y - (1 - fc.tears)) * step(.02, where.y);
        s.rough = lerp(s.rough, .05, t);
        s.base *= lerp(1, .93, t);
    }
    w.s = s;
    w.s.n = raised(w, s.n);
    w.s.ao *= v.color.r;
    w.s.base *= lerp(float3(1), w.i.tint.rgb, w.i.tint.a);
    w.s.metal = saturate(w.m.sss * .5);
    w.sss = (w.m.flags & M_TEETH) != 0 ? 0 : s.mask;
    w.special = K_SKIN * 4;
    w.geo = w.n;
}

// Auge in Millimetern: Die Textur zeigt es von vorn, 36 mm im Quadrat
static const float EYE_SIZE = 36, LIMBUS = 5.9, CORNEA = 9.5, PUPIL = 1.9;

/// Hornhaut bricht den Blick, dahinter liegt die Iris als flache Schale. Im Ruhezustand schaut das Auge nach −z.
void eye_kind(inout Work w, VOut v) {
    float3 r = normalize(v.rest), rt = normalize(v.rest_t - r * dot(r, v.rest_t)), rb = cross(r, rt) * v.tangent.w;
    float2 p = (v.uv - .5) * float2(EYE_SIZE, -EYE_SIZE);
    float l = length(p), iris = smoothstep(LIMBUS + .15, LIMBUS - .55, l);
    float2 uv = v.uv;
    float3 nd = r;
    View<Face> fc = view(w.i.face);
    if (iris > 0) {
        float3 view = rt * dot(w.view, w.t) + rb * dot(w.view, w.b) + r * dot(w.view, w.n);
        float h = sqrt(sq(CORNEA) - sq(min(l, LIMBUS))) - sqrt(sq(CORNEA) - sq(LIMBUS)) + .22;
        float3 d = refract(-view, r, 1 / 1.336);
        float2 q = p + d.xy * h / max(d.z, .25);
        float rq = length(q), g = clamp(given(w.i.face) ? fc.pupil : 1, .5, 2) * PUPIL;
        float to = rq < g ? rq * PUPIL / g : lerp(PUPIL, LIMBUS, saturate((rq - g) / (LIMBUS - g)));
        q *= to / max(rq, 1e-4);
        uv = lerp(v.uv, .5 + q * float2(1, -1) / EYE_SIZE, iris);
        nd = normalize(lerp(r, normalize(float3(-q / LIMBUS * .62, -1)), iris));
    }
    w.s = fetch(w.m.a, uv, w.ux, w.uy);
    float3 e = w.s.n;
    if (given(w.i.face)) {
        // Verweinte und wütende Augen röten sich
        float red = saturate(fc.tears * .55 + max(fc.flush, 0) * .25) * (1 - iris);
        w.s.base *= lerp(float3(1), float3(1.02, .72, .68), red);
    }
    float3x3 rest = float3x3(w.t, w.b, w.n);
    float3 k = mul(float3(dot(nd, rt), dot(nd, rb), dot(nd, r)), rest);
    w.geo = normalize(k + (w.t * e.x + w.b * e.y) * (.4 + iris));
    // Außen liegt überall der Tränenfilm, auf dem Weißen leicht wellig
    w.s.n = normalize(w.n + (w.t * e.x + w.b * e.y) * .35 * (1 - iris));
    w.s.rough = lerp(w.s.rough, .04, iris);
    w.s.metal = iris;
    w.s.ao *= v.color.r;
    w.sss = .35;
    w.special = K_EYE * 4;
}

/// Haarkarten: Die Haare laufen in der Textur von oben nach unten
void hair_kind(inout Work w, VOut v) {
    w.n = normalize(v.normal);
    w.s = fetch_uv(w.m.a, v, w);
    float e = w.s.n.x;
    w.s.n = normalize(w.n + w.t * e * .5);
    w.geo = normalize(w.b + w.t * e * .12);
    w.s.ao *= v.color.r;
    w.s.base *= lerp(.72, 1.22, v.color.b) * lerp(float3(1), w.i.tint.rgb, w.i.tint.a);
    w.s.metal = v.color.b;
    w.sss = .5;
    w.special = K_HAIR * 4;
}

void body(inout Work w, VOut v) {
    if ((w.m.flags & M_HAIR) != 0)
        hair_kind(w, v);
    else if ((w.m.flags & M_EYE) != 0)
        eye_kind(w, v);
    else
        skin_kind(w, v);
}
