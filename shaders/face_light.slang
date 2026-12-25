// Licht auf Haut und Haar. Lampen werden hier ohne Rauschen gerechnet, Strahlen liefern nur ihren Schatten:
// So bleiben Poren und einzelne Haare im Glanz scharf.
#pragma once
#include "brdf.slang"
#include "common.slang"
#include "lamp_cell.slang"
#include "lamp_shape.slang"
#include "math.slang"

/// Licht einer Lampe auf eine Fläche, die ihr zugewandt ist, gemessen an ihrer Mitte. at: Eintrag im Lichtgitter,
/// wide: wie groß sie von dort aussieht
float3 lamp(Frame* f, uint at, float3 p, out float3 d, out float wide) {
    Entry e = f->lamps->entries[at];
    Light l = f->lights[e.light & 0xffff];
    d = 0;
    wide = 0;
    if ((l.flags & (1 | LF_KEYED)) == 0) return 0; // Haut und Haar hören auf den ersten Lichtkanal
    if ((l.flags & LF_KEYED) != 0 && distance(p, l.side) > distance(l.pos, l.side) - l.gap) return 0;
    Ray2Lamp r = to_lamp(l, p, any_centre(l));
    d = r.dir;
    wide = (l.kind == L_RECT || l.kind == L_DISC ? l.size.x * .8 : l.radius) / max(r.dist, .05);
    return r.e * e.weight;
}
/// Gewicht einer Lampe bei der Auswahl. Haut: von vorn, Haar: von überall
float share(float3 n, float3 d, float wrap) { return saturate((dot(n, d) + wrap) / (1 + wrap)); }
static const float WRAP_SKIN = .15, WRAP_HAIR = 1;

/// Welcher Anteil des Lampenlichts ankommt. `lit` kommt aus rt_face.slang und ist entrauscht
float3 arrives(Frame* f, float3 p, float3 n, float wrap, float3 lit) {
    float3 all = 0, d;
    float di;
    Cell c = cell_at(f, p);
    for (uint k = 0; k < c.n; k++) {
        float3 e = lamp(f, c.at + k, p, d, di);
        all += e * share(n, d, wrap);
    }
    return saturate(lit / max(all, 1e-6));
}

/// Gestreutes Licht auf der Haut, bevor es sich in ihr verteilt. n: mit Poren, ng: glatt
float3 on_skin(Frame* f, float3 p, float3 n, float3 ng, float ao, float3 diff, float3 lit, float sun) {
    float3 c = diff * pow(max(ao, .02), float3(.55, .85, 1));
    float3 got = arrives(f, p, ng, WRAP_SKIN, lit), sum = 0, d;
    float di;
    Cell near = cell_at(f, p);
    for (uint k = 0; k < near.n; k++) {
        float3 e = lamp(f, near.at + k, p, d, di);
        sum += e * saturate(dot(n, d));
    }
    c += sum * got / PI;
    // Sonne: von hinten steht im Bild, wie viel Rot durchkommt
    float nl = dot(ng, f->sun_dir);
    float3 sunny = nl > 0 ? float3(sun * saturate(dot(n, f->sun_dir))) : through_red(sun) * saturate(.3 - nl);
    c += f->sun_color * sunny / PI;
    return c;
}

/// Zwei Glanzkeulen: die breite der Hornschicht und die schmale des Fettfilms
float3 skin_gloss(float3 n, float3 v, float3 l, float rough, float wide, float f0) {
    float nl = saturate(dot(n, l)), nv = max(dot(n, v), .02);
    if (nl <= 0) return 0;
    float3 h = normalize(v + l);
    float nh = saturate(dot(n, h)), a = max(sq(rough * .72), .003), b = max(sq(min(rough * 1.28, 1)), .003);
    float aw = saturate(a + wide), bw = saturate(b + wide);
    float g = .35 * d_ggx(nh, aw) * v_smith(nv, nl, aw) + .65 * d_ggx(nh, bw) * v_smith(nv, nl, bw);
    return nl * g * (f0 + (1 - f0) * pow(1 - saturate(dot(v, h)), 5));
}

float bell(float b, float x) { return exp(-.5 * x * x / (b * b)) / (sqrt(2 * PI) * b); }
float hair_mirror(float c) { return .0465 + .9535 * pow(1 - saturate(c), 5); }

/// Ein Haar nach Marschner, in der Näherung von Karis (2016): Spiegelung außen, Durchgang und Spiegelung innen.
/// t: Richtung zur Spitze, `wide`: Größe der Lampe, `open`: wie frei der Blick durch das Haar ist
float3 strand(float3 t, float3 v, float3 l, float3 col, float rough, float wide, float open) {
    float vl = dot(v, l), sl = dot(t, l), sv = dot(t, v);
    float cd = cos(.5 * abs(asin(clamp(sv, -1, 1)) - asin(clamp(sl, -1, 1))));
    float3 lp = l - t * sl, vp = v - t * sv;
    float cp = dot(lp, vp) * rsqrt(dot(lp, lp) * dot(vp, vp) + 1e-4), half = sqrt(saturate(.5 + .5 * cp));
    float r2 = sq(rough);
    float3 b = wide + r2 * float3(1, .5, 2);
    const float tilt = .035;
    float sa = sin(-tilt * 2), ca = cos(-tilt * 2);
    float shift = 2 * sa * (ca * half * sqrt(max(1 - sv * sv, 0)) + sa * sv);
    float mirror = hair_mirror(sqrt(saturate(.5 + .5 * vl)));
    float3 c = bell(b.x * 1.4142 * max(half, .1), sl + sv - shift) * .25 * half * mirror
        * lerp(1, open, saturate(-vl));
    // Durch das Haar hindurch: weiße Haare leuchten im Gegenlicht
    float n1 = 1 / (1.19 / cd + .36 * cd), h = half * (1 + n1 * (.6 - .8 * cp));
    float f = hair_mirror(cd * sqrt(saturate(1 - h * h)));
    c += bell(b.y, sl + sv - tilt) * exp(-3.65 * cp - 3.98) * sq(1 - f)
        * pow(max(col, 1e-3), .5 * sqrt(saturate(1 - sq(h * n1))) / cd) * open;
    f = hair_mirror(cd * .5);
    c += bell(b.z, sl + sv - tilt * 4) * exp(17 * cp - 16.78) * sq(1 - f) * f * pow(max(col, 1e-3), .8 / cd);
    return c;
}
/// Licht, das zwischen den Haaren mehrmals gestreut wurde
float3 strand_glow(float3 t, float3 n, float3 v, float3 l, float3 col, float got) {
    float3 q = normalize(normalize(v - t * dot(v, t)) + n);
    float nl = saturate((dot(q, l) + 1) * .25), kajiya = sqrt(max(1 - sq(dot(t, l)), 0));
    float3 tint = pow(max(col / max(lum(col), 1e-3), 1e-3), 1 - got);
    return sqrt(max(col, 0)) * tint * lerp(nl, kajiya * .5, .33) / PI;
}
