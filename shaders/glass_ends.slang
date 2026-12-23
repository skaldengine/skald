// Wo ein Blick durch Glas endet: im fertigen Bild, an etwas Festem, im Himmel. Dazu der Glanz der vordersten Fläche.
#pragma once
#include "brdf.slang"
#include "glass_body.slang"
#include "view.slang"

/// Nebel zwischen Kamera und Glas, vom Einstieg gesetzt
static float4 HAZE;
/// Bild ohne Glas, vom Nebel davor befreit. blur: Radius in Bildpunkten
float3 behind(Frame* f, float2 uv, float blur) {
    float k = clamp(log2(max(blur, 1)), 0, pc.s->back_mips - 1);
    float2 e = .5 * f->res_inv * exp2(k);
    // In groben Stufen vier versetzte Proben, sonst sieht man ihre Kästchen
    uv = clamp(uv, e, 1 - e);
    if (k < .5) return max(T2[pc.s->back].SampleLevel(S_LINEAR, uv, k).rgb - HAZE.rgb, 0) / HAZE.a;
    float2 r = e * .8;
    float3 c = .25
        * (T2[pc.s->back].SampleLevel(S_LINEAR, uv + r, k).rgb + T2[pc.s->back].SampleLevel(S_LINEAR, uv - r, k).rgb
            + T2[pc.s->back].SampleLevel(S_LINEAR, uv + float2(r.x, -r.y), k).rgb
            + T2[pc.s->back].SampleLevel(S_LINEAR, uv - float2(r.x, -r.y), k).rgb);
    return max(c - HAZE.rgb, 0) / HAZE.a;
}
/// Farbe eines Undurchsichtigen am Ende des Wegs: am besten aus dem Bild, sonst nachgerechnet
float3 end_at(Frame* f, Next h, float3 o, float3 d, float cone, inout uint s) {
    float3 p = o + d * h.t;
    float4 q = mul(f->vp, float4(p, 1));
    if (q.w > f->near) {
        float2 uv = q.xy / q.w * .5 + .5;
        if (all(uv > 0) && all(uv < 1)) {
            float z = T2[pc.s->depth].SampleLevel(S_POINT, uv, 0).x;
            float near = abs(f->near / max(z, 1e-7) - q.w) - q.w * .012;
            // Unscharf darf nur werden, was ringsum gleich weit weg ist: Sonst franst die Figur im Eis aus
            float b = cone * h.t * f->res.y * .8 / q.w;
            if (b > 1.5) {
                float4 e = float4(f->res_inv * b, 0, 0), y;
                y.x = T2[pc.s->depth].SampleLevel(S_POINT, uv + e.xz, 0).x;
                y.y = T2[pc.s->depth].SampleLevel(S_POINT, uv - e.xz, 0).x;
                y.z = T2[pc.s->depth].SampleLevel(S_POINT, uv + e.zy, 0).x;
                y.w = T2[pc.s->depth].SampleLevel(S_POINT, uv - e.zy, 0).x;
                y = abs(f->near / max(y, 1e-7) - q.w);
                near = max(near, max(max(y.x, y.y), max(y.z, y.w)) - q.w * .08);
            }
            if (near < .008)
                return behind(f, uv, cone * h.t * f->res.y * .8 / q.w);
        }
    }
    return shade(f, hit_at(f, h.id, h.prim, h.bc, o, d, h.t, .003 + cone), d, s);
}
/// Licht ringsum an einem Punkt in der Schwebe (n = 0) oder auf einer matten Fläche: ein Strahl in eine zufällige
/// Richtung. Der Himmel allein ließe Trübes im Dunkel einer Kapelle leuchten
float3 around(Frame* f, float3 p, float3 n, inout uint s) {
    float2 u = float2(rnd(s), rnd(s));
    float3 d;
    if (dot(n, n) > .5) d = cosine_dir(n, u);
    else {
        float z = u.x * 2 - 1, r = sqrt(1 - z * z);
        d = float3(r * cos(6.2832 * u.y), z, r * sin(6.2832 * u.y));
    }
    Next h = next(f, p, d, .002, 60, 1);
    return h.any ? limit(end_at(f, h, p, d, .3, s), f, 12) : sky_map(f, d, 4);
}
/// Schwaches wird seltener gefragt und zählt dann mehr: Dünner Staub auf hundert Scheiben kostet sonst wie dichter Nebel
float3 answer(Frame* f, Ask a, float3 d, inout uint s) {
    float often = saturate(a.sum / .15);
    if (a.sum <= 1e-4 || rnd(s) > often) return 0;
    return a.w * a.sum / often * (light_in(f, a.p, d, a.n, s) + around(f, a.p, a.n, s));
}
/// Himmel am Ende des Wegs, mit der Sonne darin: Sie macht Kristalle funkeln
float3 sky_end(Frame* f, float3 d, float cone) {
    float3 c = cone > .1 ? sky_map(f, d, log2(1 + cone * 40)) : sky_full(f, d, false);
    float w = .012 + cone, k = saturate((dot(d, f->sun_dir) - 1) / (w * w * .5) + 1);
    return c + f->sun_color * k * k * min(.02 / (w * w), 40);
}
/// Lampen, an denen der Blick nach der Brechung vorbeizieht
float3 lamps(Frame* f, float3 o, float3 d, float tmax, float cone) {
    float3 c = 0;
    Cell cell = cell_at(f, o);
    for (uint k = 0; k < min(cell.n, 12u); k++) {
        Light l = f->lights[f->lamps->entries[cell.at + k].light & 0xffff];
        float3 q = l.pos - o;
        float t = dot(q, d);
        if (l.kind > L_SPOT || t < .05 || t > tmax + l.radius) continue;
        float w = max(l.radius * 1.3, .02) + cone * t, x = dot(q, q) - t * t;
        if (x < w * w) c += l.color * beam(l, -d, .1) * sq(1 - x / (w * w)) / (PI * sq(w) + .02) * .35;
    }
    return c;
}
/// Die vorderste Fläche, auf der Sonne und Lampen glänzen
struct Shine {
    float3 p, n, v, w;
    float rough, f0;
};
/// Glanz von Sonne und Lampen darauf
float3 glints(Frame* f, Shine y, inout uint s) {
    float a = clamp(sq(y.rough), .0035, .5) + f->sun_radius * .3, nv = max(dot(y.n, y.v), .03);
    // 0: Sonne, dann eine der Lampen, nach Stärke
    float3 e[2] = { float3(0), float3(0) }, dir[2] = { f->sun_dir, float3(0, 1, 0) };
    float far[2] = { 300, 0 }, sum = 0, w = 1;
    Draw lots = Draw(cell_at(f, y.p), 8, rnd(s));
    uint id = 0;
    bool sun = true;
    do {
        Light l = f->lights[id];
        float3 q = f->sun_dir, col = f->sun_color * w;
        float t = 300, al = a;
        if (!sun) {
            Ray2Lamp r = to_lamp(l, y.p, any_centre(l));
            float size = l.kind <= L_SPOT ? l.radius : l.size.x;
            q = r.dir;
            al = saturate(a + size / (2.5 * r.dist));
            col = r.e * w * sq(a / al);
            t = free_way(l, r.dist);
        }
        float nl = dot(y.n, q);
        if (nl > 0) {
            float3 h = normalize(y.v + q);
            col *= nl * d_ggx(saturate(dot(y.n, h)), al) * v_smith(nv, nl, al)
                * (y.f0 + (1 - y.f0) * pow(1 - saturate(dot(y.v, h)), 5));
            float g = lum(col);
            if (sun) e[0] = col;
            else if (g > 1e-5) {
                sum += g;
                if (rnd(s) * sum < g) {
                    e[1] = col / g;
                    dir[1] = q;
                    far[1] = t;
                }
            }
        }
        sun = false;
    } while (lots.next(f->lamps, id, w));
    e[1] *= sum;
    float3 c = 0;
    [loop] for (uint i = 0; i < 2; i++)
        if (lum(e[i]) > .001 && !shadowed(f, y.p, dir[i], .002, far[i], 1)) c += e[i] * through(f, y.p, dir[i], far[i]);
    return y.w * limit(c, f, 60);
}
