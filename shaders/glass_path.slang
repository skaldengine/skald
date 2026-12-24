// Der Weg eines Blicks durch alles Durchsichtige: Schicht um Schicht in der Reihenfolge, in der er sie trifft.
#pragma once
#include "glass_ends.slang"
#include "glass_media.slang"
#include "glass_screen.slang"
#include "glass_sight.slang"

/// Ein Blick unterwegs
struct Walk {
    Frame* f;
    float2 uv, off;
    float3 o, d, thr;
    Media in_;
    float tmax, gone, cone, sum, px, zap;
    uint left, band, s;
    bool done;
    float3 fan[2]; // wohin Rot und Blau den letzten Körper verlassen haben
    bool fanned;
    Sight r;

    /// Rot und Blau dort holen, wohin sie gebrochen wurden. Der Weg davor war derselbe. c: was der Blick selbst sieht
    float3 colours(float3 c, float t, bool sky) {
        for (uint k = 0; k < 2; k++) {
            float3 e = fan[k], x;
            if (sky) x = sky_end(f, e, cone);
            else {
                Spot p = pictured(f, o, e, t, .012 + cone, false);
                if (p.any && p.t < SKYWARD) x = behind(f, p.at, cone * p.t * f->res.y * .8 / p.w);
                else if (!last_seen(f, o + e * t, x)) continue;
            }
            x = limit(x, f, 60) + lamps(f, o, e, t, cone);
            if (k == 0) c.r = x.r;
            else c.b = x.b;
        }
        return c;
    }
    /// Der gebrochene Blick ist am Ziel. c: was dort steht, t: Strecke
    [mutating]
    void arrive(float3 c, float t, bool sky) {
        c = limit(c, f, 60) + lamps(f, o, d, t, cone);
        r.c += thr * (fanned ? colours(c, t, sky) : c);
        done = true;
    }
    /// Hier ist Schluss: Festes, Himmel oder das Bild dahinter
    [mutating]
    void end(Next h) {
        if (r.bent) {
            arrive(h.any ? end_at(f, h, o, d, cone, s) : sky_end(f, d, cone), h.any ? h.t : 300, !h.any);
            return;
        }
        r.keep = thr;
        r.off = off;
        r.blur = cone * max(tmax - gone, 0) / max(tmax, .05) * f->res.y * .8;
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
        fanned = false;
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
        fanned = false;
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
            float3 din = d;
            d = normalize(refract(din, a.n, e));
            if (band == 3 && !a.front && a.g.dispersion > 0 && saves(f, T_GLASS_COLOURS)) {
                // Beide Farben gehen erst hier auseinander, dafür so weit, wie es Eintritt und Austritt zusammen täten
                float w = a.g.dispersion * 1.5;
                float3 x = refract(din, a.n, (n1 - w) / n2), y = refract(din, a.n, (n1 + w) / n2);
                fan[0] = dot(x, x) > .5 ? normalize(x) : d;
                fan[1] = dot(y, y) > .5 ? normalize(y) : d;
                fanned = true;
            }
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
    /// first: Ende der kurzen Strecke, auf der find die erste Fläche gemessen hat, 0 = unbekannt
    [mutating]
    void step(float tmin, float first) {
        uint m = in_.top(f);
        // Aus dem letzten Körper heraus: Das Tiefenbild weiß meist, wo der Blick endet. Ist er schon unscharf, genügt
        // das. Sonst sagt die kleine Welt, ob noch etwas Durchsichtiges davor steht
        bool dull = cone > .03 && saves(f, T_GLASS_ROUGH);
        Spot p = {};
        if (r.bent && m == 0 && (dull || saves(f, T_GLASS_SCREEN)))
            p = pictured(f, o, d, max(tmax - gone, .1), dull ? .012 + cone : .012, !dull);
        Next h = {};
        if (first > 0) h = next(f, o, d, tmin, first, false);
        if (!h.any && !(p.any && dull)) {
            float far = p.any ? min(p.t * .999, 300) : r.bent ? 300 : max(tmax - gone, 0);
            h = next(f, o, d, tmin, far, r.bent && !p.any);
        }
        if (m != 0) {
            uint2 e = in_.e[m - 1];
            r.c += body(f, e.x - 1, e.y, o, d, h.any ? h.t : 4, thr, r.ask, s);
        }
        if (p.any && !h.any) {
            bool sky = p.t >= SKYWARD;
            float3 c = sky ? sky_end(f, d, cone) : behind(f, p.at, cone * p.t * f->res.y * .8 / p.w);
            arrive(c, min(p.t, 300), sky);
            return;
        }
        if (!h.any || !h.clear) {
            end(h);
            return;
        }
        gone += h.t;
        // Feines nur auf der vordersten Fläche und durch Scheiben: Gebrochen erkennt es niemand
        Side a = face_at(f, h, o, d, gone * px, !(r.any && r.bent && saves(f, T_GLASS_DETAIL)));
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

/// tmin, tmax: Bereich des geraden Blicks, tmin dicht vor der ersten Fläche, first dicht dahinter. band: 0 bis 2 nur
/// eine Farbe, 3 alle
Sight sight(Frame* f, float2 uv, float3 d, float tmin, float first, float tmax, uint band, float zap, inout uint s) {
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
    if (!saves(f, T_GLASS_FIRST)) first = 0;
    bool early = saves(f, T_GLASS_WEIGHT);
    [loop] for (int k = 0; k < 16 && !w.done && w.left > 0; k++) {
        w.r.ask.now = w.d;
        w.step(k == 0 ? tmin : 0, k == 0 ? first : 0);
        // Wo kaum noch etwas durchkommt, genügt für den Rest ein verschwommenes Bild
        float least = early ? min(.02 + .006 * k, .08) : .008;
        if (!w.done && max(w.thr.r, max(w.thr.g, w.thr.b)) < least) {
            if (early) w.r.c += w.thr * behind(f, uv, 48);
            w.done = true;
        }
    }
    s = w.s;
    w.r.mirror[1].w *= w.sum;
    // Zu viele Schichten: der Rest verschwimmt
    if (!w.done) w.r.c += w.thr * behind(f, uv, 48);
    return w.r;
}
