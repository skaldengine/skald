// Der Weg eines Blicks durch alles Durchsichtige: Schicht um Schicht in der Reihenfolge, in der er sie trifft.
#pragma once
#include "glass_ends.slang"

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
    bool dim; // Licht ringsum für Trübes, kein Spiegelbild
};
struct Sight {
    float3 c; // Farbe
    Ask ask; // was in Trübem und auf Staub Licht braucht
    float3 keep; // was vom geraden Blick dahinter bleibt
    bool bent; // der Blick wurde gebrochen
    Later mirror[2];
    Shine shine;
    Side first;
    bool any;
};

/// Ein Blick unterwegs
struct Walk {
    Frame* f;
    float2 uv, off;
    float3 o, d, thr;
    Media in_;
    float tmax, gone, cone, sum, px, zap;
    uint left, band, s;
    bool done;
    Sight r;

    /// Hier ist Schluss: Festes, Himmel oder das Bild dahinter
    [mutating]
    void end(Next h) {
        if (!r.bent) {
            r.keep = thr;
            r.c += thr * behind(f, uv + off, cone * max(tmax - gone, 0) / max(tmax, .05) * f->res.y * .8);
        } else {
            float3 c = h.any ? end_at(f, h, o, d, cone, s) : sky_end(f, d, cone);
            r.c += thr * (limit(c, f, 60) + lamps(f, o, d, h.any ? h.t : 300, cone));
        }
        done = true;
    }
    /// Durch einen Schleier geht es geradeaus
    [mutating]
    void veiled(Side a, Next h) {
        Veil v = veil(f, a.g, a.lp, a.uv, a.flat, abs(dot(a.flat, d)), a.seed);
        float3 glow = a.emissive * v.y;
#ifdef OWN
        if ((f->materials[a.mat].flags & M_OWN) != 0) {
            Instance* i = f->instances + h.id;
            uint4 t = ray_tri(i, f->meshes + i->mesh, h.prim);
            own_veil(f, i, t, h.bc, a.p, d, gone * px, false, a.col, glow, v.a);
        }
#endif
        // Weich, wo Festes durch den Schleier ragt
        float room = r.bent ? 1 : saturate((tmax - gone) / a.g.soft);
        float w = v.a * smoothstep(0, 1, room) * a.keep, line = sq(1 - room) * a.g.edge * a.keep;
        r.c += thr * (glow * w + a.emissive * line);
        if (a.g.add == 0) {
            r.ask.add(f, thr * w * a.col, a.p, 0, s);
            thr *= 1 - w;
        }
        if (a.g.distort > 0) {
            float2 q = float2(v.x - .47, vnoise(a.lp / a.g.scale * 1.9 - a.g.flow * f->time * 2 + 9) - .5);
            off += q * a.g.distort * w / max(gone, 1);
        }
    }
    /// Glanz auf der vordersten Fläche, geholt wird er nach dem Weg
    [mutating]
    void shine(Side a, float3 on, float f0) {
        r.shine.p = on;
        r.shine.n = a.n;
        r.shine.v = -d;
        r.shine.w = thr;
        r.shine.rough = a.rough;
        r.shine.f0 = f0;
    }
    /// Durch eine Scheibe. Gibt zurück, wie viel sie spiegelt
    [mutating]
    float pane(Side a, float3 on, float3 past, float c, bool head) {
        float F = pane_fresnel(c, a.g.ior) * a.keep, in_c = max(sqrt(1 - (1 - c * c) / sq(a.g.ior)), .2);
        float3 t = exp(-a.g.absorb * a.g.thick / in_c) * a.col;
        // Trübes Glas streut das Licht, das von hinten kommt
        float hz = 1 - exp(-a.g.haze * a.g.thick / in_c);
        if (hz > .002) r.ask.add(f, thr * lerp(float3(1), t, .7) * hz * a.g.haze_color, past, 0, s);
        if (head) shine(a, on, .06);
        thr = lerp(thr, thr * t * (1 - hz), a.keep);
        // Wohin die Außenseite kippt. Der Blick knickt zum Dicken hin, egal von welcher Seite er kommt
        float3 tilt = (a.front ? a.n : -a.n) - a.flat;
        // Ein Tropfen ist eine Linse: Er zeigt die Welt auf dem Kopf, dafür reicht Verschieben nicht
        if (dot(tilt, tilt) > .03) r.bent = true;
        if (r.bent)
            d = normalize(d - tilt * (a.g.ior - 1) * 1.1);
        else
            off -= float2(dot(f->view[0].xyz, tilt), -dot(f->view[1].xyz, tilt)) * (a.g.ior - 1) * .22
                * saturate((tmax - gone) / max(tmax, .1)) * a.keep;
        o = past;
        return F;
    }
    /// Ein Tropfen zeigt winzig klein, was meist auch im Bild steht. Dort nachzusehen spart den langen Strahl und
    /// flimmert nicht. Falsch, wenn es neben dem Bild liegt oder dort etwas vor dem Glas steht
    [mutating]
    bool lens() {
        float4 q = mul(f->vp, float4(o + d * max(tmax - gone, .5), 1));
        if (q.w <= f->near) return false;
        float2 at = q.xy / q.w * .5 + .5;
        if (any(at <= .002) || any(at >= .998)) return false;
        float z = T2[pc.s->depth].SampleLevel(S_POINT, at, 0).x, glass = dot(o - f->cam, ahead(f));
        if (f->near / max(z, 1e-7) < glass * 1.05 + .05) return false;
        r.c += thr * behind(f, at, 3);
        done = true;
        return true;
    }
    /// In einen Körper hinein oder heraus. m: worin der Weg bisher steckt
    [mutating]
    float solid(Side a, float3 on, float3 past, float c, bool head, uint id, uint m) {
        uint2 me = uint2(a.mat + 1, id);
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
        o = past;
        if (!real) return 0;
        if (band < 3) {
            // Rot bricht am schwächsten, Blau am stärksten
            float w = (float(band) - 1) * a.g.dispersion;
            if (a.front) n2 += w;
            else n1 += w;
        }
        float e = n1 / n2, F = fresnel(c, e);
        if (head && F < 1) shine(a, on, .04);
        if (F < 1) {
            d = normalize(refract(d, a.n, e));
            o -= a.n * 1e-4;
            return F;
        }
        d = reflect(d, a.n);
        if (a.front) in_.drop(me);
        else if (mine) in_.add(me);
        o = on;
        if (--left == 0) thr *= .5;
        return 1;
    }
    /// Das vorderste Spiegelbild immer, von den übrigen eines nach Stärke
    [mutating]
    void mirror(Side a, float3 on, float3 din, float F, bool head) {
        if (F >= 1 || F <= .004) return;
        Later y = { on, reflect(din, a.n), thr * F, a.rough, false };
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
    [mutating]
    void step(float tmin) {
        Next h = next(f, o, d, tmin, r.bent ? 300 : max(tmax - gone, 0), r.bent);
        uint m = in_.top(f);
        if (m != 0) {
            uint2 e = in_.e[m - 1];
            r.c += body(f, e.x - 1, e.y, o, d, h.any ? h.t : 4, thr, r.ask, s);
        }
        if (!h.any || !h.clear) {
            end(h);
            return;
        }
        gone += h.t;
        Side a = face_at(f, h, o, d, gone * px);
        float3 din = d, past = a.p + d * (1e-4 + gone * 2e-6), on = a.p - d * (2e-4 + gone * 1e-5);
        if (a.keep < 1 && a.g.kind == G_SOLID && zap > a.keep) {
            o = past;
            return;
        }
        bool head = !r.any;
        if (head) {
            r.first = a;
            r.any = true;
            left = a.g.bounces;
        }
        if (a.g.kind == G_VEIL) {
            veiled(a, h);
            o = past;
            return;
        }
        // Staub und Blei liegen auf der Fläche und werden beleuchtet wie jede andere
        float cover = (1 - (1 - a.lead) * (1 - a.dirt.x * .8)) * a.keep, c = saturate(-dot(d, a.n));
        if (cover > .004) {
            float3 alb = lerp(float3(.42, .39, .34), a.lead_col, a.lead / max(a.lead + a.dirt.x, 1e-3));
            r.ask.add(f, thr * cover * alb, on, a.n, s);
            thr *= 1 - cover;
        }
        if (a.g.kind == G_PANE) r.c += thr * a.emissive * a.keep;
        cone += sq(a.rough) * .9;
        bool straight = !r.bent;
        float F = a.g.kind == G_PANE ? pane(a, on, past, c, head) : solid(a, on, past, c, head, h.body, m);
        mirror(a, on, din, F, head);
        if (a.g.kind == G_PANE && a.drop > .5 && straight && r.bent) lens();
    }
};

/// tmin, tmax: Bereich des geraden Blicks, tmin dicht vor der ersten Fläche. band: 0 bis 2 nur eine Farbe, 3 alle
Sight sight(Frame* f, float2 uv, float3 d, float tmin, float tmax, uint band, float zap, inout uint s) {
    Walk w = {};
    w.f = f;
    w.uv = uv;
    w.o = f->cam;
    w.d = d;
    w.thr = 1;
    w.tmax = tmax;
    w.px = 2 * pixel_size(f);
    w.zap = zap;
    w.band = band;
    w.left = 8;
    w.s = s;
    [loop] for (int k = 0; k < 16 && !w.done && w.left > 0; k++) {
        w.r.ask.now = w.d;
        w.step(k == 0 ? tmin : 0);
        if (max(w.thr.r, max(w.thr.g, w.thr.b)) < .008) w.done = true;
    }
    s = w.s;
    w.r.mirror[1].w *= w.sum;
    // Zu viele Schichten: der Rest verschwimmt
    if (!w.done) w.r.c += w.thr * behind(f, uv, 48);
    return w.r;
}
