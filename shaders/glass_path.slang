// Der Weg eines Blicks durch alles Durchsichtige: Schicht um Schicht in der Reihenfolge, in der er sie trifft.
#pragma once
#include "brdf.slang"
#include "glass_body.slang"
#include "view.slang"

/// Körper, in denen der Weg gerade steckt. Der dichteste gilt: So darf Wein in der Wand der Flasche beginnen
struct Media {
    uint2 e[4]; // Material + 1, Ding
    uint top(Frame* f) {
        uint b = 0;
        float ior = 1;
        for (uint k = 0; k < 4; k++) {
            if (e[k].x == 0) continue;
            float i = f->materials[e[k].x - 1].glass.ior;
            if (i > ior || b == 0) {
                b = k + 1;
                ior = i;
            }
        }
        return b;
    }
    [mutating]
    void add(uint2 v) {
        for (uint k = 0; k < 4; k++)
            if (e[k].x == 0) {
                e[k] = v;
                return;
            }
    }
    [mutating]
    bool drop(uint2 v) {
        for (uint k = 0; k < 4; k++)
            if (all(e[k] == v)) {
                e[k] = 0;
                return true;
            }
        return false;
    }
};
/// Spiegelbild, das nach dem Weg noch zu holen ist
struct Later {
    float3 o, d, w;
    float rough;
};
struct Sight {
    float3 c; // Farbe
    float3 keep; // was vom geraden Blick dahinter bleibt
    bool bent; // der Blick wurde gebrochen
    Later mirror[2];
    Face first;
    bool any;
};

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
            if (abs(f->near / max(z, 1e-7) - q.w) < q.w * .012 + .008)
                return behind(f, uv, cone * h.t * f->res.y * .8 / q.w);
        }
    }
    return shade(f, hit_at(f, h.id, h.prim, h.bc, o, d, h.t, .003 + cone), d, s);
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
    for (uint k = 0; k < min(f->light_count, 12u); k++) {
        Light l = f->lights[k];
        float3 q = l.pos - o;
        float t = dot(q, d);
        if (t < .05 || t > tmax + l.radius) continue;
        float w = max(l.radius * 1.3, .02) + cone * t, x = dot(q, q) - t * t;
        if (x < w * w) c += l.color * sq(1 - x / (w * w)) / (PI * sq(w) + .02) * .35;
    }
    return c;
}
/// Glanz von Sonne und Lampen auf der vordersten Fläche
float3 glints(Frame* f, float3 p, float3 n, float3 v, float rough, float f0, inout uint s) {
    float a = clamp(sq(rough), .0035, .5) + f->sun_radius * .3, nv = max(dot(n, v), .03);
    float3 c = 0, h = normalize(v + f->sun_dir);
    float nl = dot(n, f->sun_dir);
    if (nl > 0) {
        float w = nl * d_ggx(saturate(dot(n, h)), a) * v_smith(nv, nl, a) * (f0 + (1 - f0) * pow(1 - dot(v, h), 5));
        if (w > .002 && !shadowed(f, p, f->sun_dir, .002, 300, 1))
            c += f->sun_color * w * through(f, p, f->sun_dir, 300);
    }
    float3 best = 0, dir = 0;
    float di = 0, sum = 0;
    for (uint k = 0; k < f->light_count; k++) {
        Light l = f->lights[k];
        float3 q = l.pos - p;
        float d2 = dot(q, q);
        if (d2 > l.range * l.range) continue;
        float t = sqrt(d2), al = saturate(a + l.radius / (2.5 * t));
        q /= t;
        nl = dot(n, q);
        if (nl <= 0) continue;
        h = normalize(v + q);
        float w = nl * d_ggx(saturate(dot(n, h)), al) * v_smith(nv, nl, al) * sq(a / al)
            * (f0 + (1 - f0) * pow(1 - dot(v, h), 5)) * sq(saturate(1 - sq(d2 / (l.range * l.range))))
            / (d2 + sq(l.radius));
        if (l.cone > 0) w *= smoothstep(l.cone, lerp(l.cone, 1, .35), dot(-q, l.dir));
        float g = lum(l.color) * w;
        if (g <= 1e-5) continue;
        sum += g;
        if (rnd(s) * sum < g) {
            best = l.color * w / g;
            dir = q;
            di = t - max(.03, l.radius * 1.2);
        }
    }
    if (sum > 0 && !shadowed(f, p, dir, .002, di, 1)) c += best * sum * through(f, p, dir, di);
    return limit(c, f, 60);
}

/// tmin, tmax: Bereich des geraden Blicks. band: 0 bis 2 nur eine Farbe, 3 alle
Sight sight(Frame* f, float2 uv, float3 d, float tmin, float tmax, uint band, float zap, inout uint s) {
    static const int STEPS = 16;
    Sight r = {};
    Media in_ = {};
    float3 o = f->cam, thr = 1;
    float2 off = 0;
    float gone = 0, cone = 0, sum = 0, from = tmin, px = 2 / (f->lod_px * 2.2);
    uint left = 8;
    bool done = false;
    for (int k = 0; k < STEPS && !done; k++) {
        Next h = next(f, o, d, k == 0 ? from : 0, r.bent ? 300 : max(tmax - gone, 0), r.bent ? 33 : 32);
        uint m = in_.top(f);
        if (m != 0) {
            uint2 e = in_.e[m - 1];
            float3 add = 0;
            body(f, f->materials[e.x - 1].glass, e.y, o, d, h.any ? h.t : 4, thr, add, s);
            r.c += add;
        }
        if (!h.any || !h.clear) {
            if (!r.bent) {
                r.keep = thr;
                r.c += thr * behind(f, uv + off, cone * max(tmax - gone, 0) / max(tmax, .05) * f->res.y * .8);
            } else
                r.c += thr
                    * (limit(h.any ? end_at(f, h, o, d, cone, s) : sky_end(f, d, cone), f, 60)
                        + lamps(f, o, d, h.any ? h.t : 300, cone));
            done = true;
            break;
        }
        gone += h.t;
        float3 din = d;
        Face a = face_at(f, h, o, d, gone * px);
        float3 past = a.p + d * (1e-4 + gone * 2e-6);
        if (a.keep < 1 && a.g.kind == G_SOLID && zap > a.keep) {
            o = past;
            continue;
        }
        bool head = !r.any;
        if (head) {
            r.first = a;
            r.any = true;
            left = a.g.bounces;
        }
        float c = saturate(-dot(d, a.n)), F = 0;
        float3 on = a.p - d * (2e-4 + gone * 1e-5);
        if (a.g.kind == G_VEIL) {
            Veil v = veil(f, a.g, a.lp, a.flat, abs(dot(a.flat, d)), a.seed);
            // Weich, wo Festes durch den Schleier ragt
            float room = r.bent ? 1 : saturate((tmax - gone) / a.g.soft);
            float w = v.a * smoothstep(0, 1, room) * a.keep, line = sq(1 - room) * a.g.edge * a.keep;
            r.c += thr * a.emissive * (w * v.y + line);
            if (a.g.add == 0) {
                r.c += thr * w * a.col * light_in(f, a.p, d, 0, s);
                thr *= 1 - w;
            }
            if (a.g.distort > 0) {
                float2 q = float2(v.x - .47, vnoise(a.lp / a.g.scale * 1.9 - a.g.flow * f->time * 2 + 9) - .5);
                off += q * a.g.distort * w / max(gone, 1);
            }
            o = past;
            continue;
        }
        // Staub und Blei liegen auf der Fläche und werden beleuchtet wie jede andere
        float cover = (1 - (1 - a.lead) * (1 - a.dirt.x * .8)) * a.keep;
        if (cover > .004) {
            float3 alb = lerp(float3(.42, .39, .34), a.lead_col, a.lead / max(a.lead + a.dirt.x, 1e-3));
            r.c += thr * cover * alb * light_in(f, on, d, a.n, s);
            thr *= 1 - cover;
        }
        r.c += thr * a.emissive * a.keep;
        cone += sq(a.rough) * .9;
        if (a.g.kind == G_PANE) {
            F = pane_fresnel(c, a.g.ior) * a.keep;
            float in_c = max(sqrt(1 - (1 - c * c) / sq(a.g.ior)), .2);
            float3 t = exp(-a.g.absorb * a.g.thick / in_c) * a.col;
            // Trübes Glas streut das Licht, das von hinten kommt
            float hz = 1 - exp(-a.g.haze * a.g.thick / in_c);
            if (hz > .002) r.c += thr * lerp(float3(1), t, .7) * hz * a.g.haze_color * light_in(f, past, d, 0, s);
            if (head) r.c += thr * glints(f, on, a.n, -d, a.rough, .06, s);
            thr = lerp(thr, thr * t * (1 - hz), a.keep);
            float3 tilt = a.n - (a.front ? a.flat : -a.flat);
            if (r.bent)
                d = normalize(d - tilt * (a.g.ior - 1) * .4);
            else
                off -= float2(dot(f->view[0].xyz, tilt), -dot(f->view[1].xyz, tilt)) * (a.g.ior - 1) * .22
                    * saturate((tmax - gone) / max(tmax, .1)) * a.keep;
            o = past;
        } else {
            uint2 me = uint2(a.mat + 1, h.id);
            float n1 = m != 0 ? f->materials[in_.e[m - 1].x - 1].glass.ior : 1, n2 = a.g.ior;
            bool real, mine = true;
            if (a.front) {
                real = n2 > n1;
                in_.add(me);
            } else {
                mine = in_.drop(me);
                if (!mine) n1 = n2; // der Blick begann darin
                uint u = in_.top(f);
                n2 = u != 0 ? f->materials[in_.e[u - 1].x - 1].glass.ior : 1;
                real = a.g.ior > n2;
            }
            r.bent = true;
            thr *= a.col;
            if (!real) {
                o = past;
                continue;
            }
            if (band < 3) {
                // Rot bricht am schwächsten, Blau am stärksten
                float w = (float(band) - 1) * a.g.dispersion;
                if (a.front) n2 += w;
                else n1 += w;
            }
            float e = n1 / n2;
            F = fresnel(c, e);
            if (head && F < 1) r.c += thr * glints(f, on, a.n, -d, a.rough, .04, s);
            if (F >= 1) {
                d = reflect(d, a.n);
                if (a.front) in_.drop(me);
                else if (mine) in_.add(me);
                o = on;
                if (--left == 0) thr *= .5;
            } else {
                d = normalize(refract(d, a.n, e));
                o = past - a.n * 1e-4;
            }
        }
        if (F < 1 && F > .004) {
            // Das vorderste Spiegelbild immer, von den übrigen eines nach Stärke
            Later y;
            y.o = on;
            y.d = reflect(din, a.n);
            y.w = thr * F;
            y.rough = a.rough;
            if (head) {
                r.mirror[0] = y;
            } else if (a.front || a.g.kind == G_PANE) {
                float g = lum(y.w);
                sum += g;
                if (g > .004 && rnd(s) * sum < g) {
                    y.w /= g;
                    r.mirror[1] = y;
                }
            }
            thr *= 1 - F;
        }
        if (max(thr.r, max(thr.g, thr.b)) < .008) done = true;
        if (left == 0) break;
    }
    r.mirror[1].w *= sum;
    // Zu viele Schichten: der Rest verschwimmt
    if (!done) r.c += thr * behind(f, uv, 48);
    return r;
}
