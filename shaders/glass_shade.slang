// Durchsichtiges ins Bild setzen: Weg, Spiegelbilder und Nebel für jeden Bildpunkt der gefundenen Kacheln.
#pragma once
#include "air_compose.slang"
#include "fog_beyond.slang"
#include "glass_find.slang"
#include "glass_path.slang"
#include "glass_share.slang"

/// Nebel bis zum Glas, wie in composite.slang, sonst stünde Glas in der Ferne vor dem Dunst. t: Entfernung, z: Tiefe
float4 fog_to(Frame* f, float2 uv, uint2 px, float3 d, float z, float t) {
    float4 c = fog_within(f, pc.s->fog, uv, px, z);
    if (t > f->fog_far) {
        float4 a = (f->air->on & AIR_SKY) != 0 ? far_air(f, uv, t) : float4(0, 0, 0, 1);
        float4 b = fog_between(f, d, f->fog_far, t);
        c = float4((a.rgb * b.a + b.rgb) * c.a + c.rgb, a.a * b.a * c.a);
        if ((f->air->on & AIR_SKY) == 0) {
            float k = exp(-max(min(t, 900) - f->fog_far, 0) * f->fog_density * .30);
            c.rgb = lerp(sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8, c.rgb, k);
            c.a *= k;
        }
    }
    return float4(c.rgb, max(c.a, .03));
}
/// Eine zufällige Richtung: ringsum in der Schwebe (n = 0), sonst über einer matten Fläche. Dorthin geht ein Strahl
/// für das Licht der Umgebung. Der Himmel allein ließe Trübes im Dunkel einer Kapelle leuchten
float3 around(float3 n, float2 u) {
    if (dot(n, n) > .5) return cosine_dir(n, u);
    float z = u.x * 2 - 1, r = sqrt(1 - z * z);
    return float3(r * cos(6.2832 * u.y), z, r * sin(6.2832 * u.y));
}
/// Ein Spiegelbild holen
float3 mirrored(Frame* f, Later m, float2 u, inout uint s) {
    float3 d = m.d;
    if (m.rough > .02) {
        float3 t, b;
        basis(d, t, b);
        float a = sq(m.rough) * sqrt(u.x), w = 6.2832 * u.y;
        d = normalize(d + (t * cos(w) + b * sin(w)) * a);
    }
    Hit h;
    // Ein schwaches Spiegelbild braucht keine scharfen Schatten: Dort genügt der Lichtspeicher
    bool sharp = !m.dim && lum(m.w) > .15;
    float3 c = limit(trace_lit(f, m.o, d, 160, .003 + sq(m.rough) * .3, 1, sharp, s, h), f, m.dim ? 12 : 40);
    if (h.sky) c = m.dim ? sky_map(f, d, 4) : sky_full(f, d, false);
    // Was nah im letzten Bild steht, zeigt schon das Glas davor. Bei einem schwachen Spiegelbild genügt das
    if (saves(f, T_GLASS_MIRROR) && (m.dim || lum(m.w) < .1) && !FRESH && !h.sky && h.t < 6) return m.w * c;
    return m.w * behind_glass(f, m.o, d, h.sky ? 160 : h.t, 1, c);
}
/// Der zweite Strahl: noch ein Spiegelbild oder das Licht ringsum für Trübes und Staub, dem hier auch Sonne und
/// Lampen begegnen. Schwaches Trübes wird seltener gefragt und zählt dann mehr
float3 second(Frame* f, Sight r, float2 u, inout uint s) {
    Ask a = r.ask;
    float3 c = 0;
    float often = saturate(a.sum / .15), turn = lum(r.mirror[1].w) > .0015 ? often * .5 : often;
    if (a.sum > 1e-4 && rnd(s) < often) c = a.w * a.sum / often * light_in(f, a.p, a.d, a.n, s);
    Later m = r.mirror[1];
    if (rnd(s) < turn) {
        Later y = { a.p, around(a.n, float2(rnd(s), rnd(s))), a.w * a.sum / turn, 0, true };
        m = y;
    } else
        m.w /= max(1 - turn, .5);
    return lum(m.w) > .0015 ? c + mirrored(f, m, u, s) : c;
}
/// Wohin die Fläche seit dem letzten Bild gewandert ist
float2 motion_of(Frame* f, float2 uv, float3 prev) {
    float4 q = mul(f->vp_prev, float4(prev, 1));
    return (q.xy / q.w - (uv * 2 - 1 - f->jitter * 2 * f->res_inv)) * .5;
}

/// Verrauschtes Licht aus den letzten Bildern, ohne seinen Anteil am Bild: So bleiben Scheiben scharf. n: wie viele
struct Old {
    float3 c;
    float n;
};
Old recall(Frame* f, int2 px, float2 uv, float2 motion, float most) {
    Old o = {};
    float2 at = uv + motion, j = blue2(f, px, 17);
    if (f->reset != 0 || any(at <= 0) || any(at >= 1)) return o;
    float n = T2[pc.s->glow_old].SampleLevel(S_POINT, at, 0).a, w = 0;
    float r = lerp(7, 1.2, saturate(n / 12)), a0 = 6.2832 * j.x;
    [unroll] for (int k = 0; k < 5; k++) {
        float a = a0 + k * 1.2566;
        float4 c = T2[pc.s->glow_old].SampleLevel(S_POINT, at + float2(cos(a), sin(a)) * r * f->res_inv, 0);
        if (c.a > 0) {
            o.c += c.rgb;
            w += 1;
        }
    }
    if (w == 0) return {};
    o.c /= w;
    o.n = min(n, most);
    return o;
}

/// Einen Punkt verfolgen. z: Tiefe der vordersten Fläche
Cast look(Frame* f, int2 px, float z) {
    Cast o = {};
    float2 uv = (float2(px) + .5) * f->res_inv;
    float3 d = ray_dir(f, uv);
    float lo, hi, t = z / dot(d, ahead(f));
    if (!span(f, px, uv, d, lo, hi)) return o;
    // Wo die erste Fläche steht, hat find schon gemessen
    lo = max(lo, t * .9999 - .0001);
    HAZE = fog_to(f, uv, px, d, z, t);
    uint s = seed_of(px, f->number, 11);
    float zap = blue2(f, px, 13).x;
    // Was Farben trennt, wird für Rot und Blau noch einmal verfolgt, wenn sie sich nicht erst am Austritt trennen
    Sight r = {};
    [loop] for (uint k = 0; k < 3; k++) {
        Sight w = sight(f, uv, d, lo, t * 1.0001 + .0002, hi, k == 0 ? 3 : k * 2 - 2, zap, s);
        if (k == 0) r = w;
        else if (k == 1) r.c.r = w.c.r;
        else r.c.b = w.c.b;
        if (!r.any || !r.bent || r.first.g.dispersion <= 0 || saves(f, T_GLASS_COLOURS)) break;
    }
    if (!r.any) return o;
    if (lum(r.shine.w) > .001) r.c += glints(f, r.shine, s);
    float2 u = blue2(f, px, 14), way = motion_of(f, uv, r.first.prev);
    if (lum(r.mirror[0].w) > .0015) r.c += mirrored(f, r.mirror[0], u, s);
    float3 share = r.ask.all + r.mirror[1].w;
    if (lum(share) > 1e-4) {
        // Alles Weitere mittelt sich über Bilder. Wer schon einige hat, fragt nur jedes zweite Mal, kachelweise:
        // Einzelne Punkte auszulassen spart nichts, die Karte rechnet immer sechzehn zusammen. Hat es sich beruhigt,
        // genügt jedes vierte Mal, und damit es nicht länger nachhängt als sonst, zählen dann weniger alte Bilder
        bool rare = saves(f, T_GLASS_REST);
        float most = lerp(9, 23, saturate(r.ask.sum / lum(share)));
        if (rare) most = max(most * .6, 6);
        Old old = {};
        if (pc.behind == 0) old = recall(f, px, uv, way, most);
        uint2 tile = uint2(px) >> 3;
        bool now = old.n < 4 || (rare && old.n > 5.5 ? ((tile.x + tile.y * 2 + f->number) & 3) == 0
                                                     : ((tile.x + tile.y + f->number) & 1) == 0);
        float3 c = old.c;
        if (now) {
            c = lerp(c, min(second(f, r, u, s) / max(share, 1e-4), 60 / f->exposure), 1 / (old.n + 1));
            c = select(isfinite(c), c, float3(0));
        }
        o.glow = float4(c, old.n + (now ? 1 : 0));
        r.c += c * share;
    }
    o.c = select(isfinite(r.c), max(r.c, 0), float3(0));
    o.keep = r.keep;
    o.off = r.off;
    o.blur = r.blur;
    o.way = way;
    o.kind = (r.first.mat + 1) | (r.bent ? BENT : 0u);
    o.mask = r.first.g.kind == G_VEIL ? .8 : .5;
    return o;
}
/// Ins Bild damit. HAZE gilt für diesen Punkt
void finish(Frame* f, int2 px, Cast o) {
    float3 c = o.c;
    if (any(o.keep > 0)) c += o.keep * behind(f, (float2(px) + .5) * f->res_inv + o.off, o.blur);
    c = c * HAZE.a + HAZE.rgb;
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
    if (pc.behind == 0) RW[pc.s->glow_out][px] = o.glow;
    // Wer mehr vom Glas sieht als vom Dahinter, folgt dem Glas
    float own = 1 - lum(o.keep), m = saturate(own * o.mask);
    if (own > .5) RW[pc.s->motion_out][px] = float4(o.way, 0, 0);
    RW[pc.s->mask_out][px] = m;
    float4 k = RW[pc.s->react_out][px];
    RW[pc.s->react_out][px] = float4(max(k.x, m), k.yzw);
}

[shader("compute")] [numthreads(8, 8, 1)]
void shade_glass(uint3 g: SV_GroupID, uint k: SV_GroupIndex) {
    Frame* f = pc.f;
    PREV_HDR = pc.s->prev_hdr;
    PREV_DEPTH = pc.s->prev_depth;
    uint t = (&pc.s->tiles->list[0])[g.x];
    int2 base = int2(t & 0xffff, t >> 16) * 8, at = int2(k & 7, k >> 3), px = base + at;
    bool here = all(float2(px) < f->res), every2 = saves(f, T_GLASS_HALF), pack = saves(f, T_GLASS_PACK);
    float z = here ? T2[pc.s->near].Load(int3(px, 0)).x : 0;
    // Was keinen Wert bekommt, vergisst sein Licht
    if (here && z <= 0 && pc.behind == 0) RW[pc.s->glow_out][px] = 0;
    NEAR[k] = z;
    CAST[k].kind = 0;
    [loop] for (uint turn = 0; turn < (every2 ? 2u : 1u); turn++) {
        bool want = z > 0 && (!every2 || ((at.x + at.y + f->number) & 1) == turn);
        LIST[k] = NOBODY;
        if (k == 0) COUNT = 0;
        GroupMemoryBarrierWithGroupSync();
        Cast o;
        if (want && turn == 1 && borrow(f, at, o)) {
            float2 uv = (float2(px) + .5) * f->res_inv;
            float3 d = ray_dir(f, uv);
            HAZE = fog_to(f, uv, px, d, z, z / dot(d, ahead(f)));
            finish(f, px, o);
            want = false;
        }
        if (want) enlist(k, pack);
        GroupMemoryBarrierWithGroupSync();
        uint i = LIST[k];
        if (i != NOBODY) {
            int2 q = base + int2(i & 7, i >> 3);
            o = look(f, q, NEAR[i]);
            CAST[i] = o;
            if (o.kind != 0) finish(f, q, o);
            else if (pc.behind == 0) RW[pc.s->glow_out][q] = 0;
        }
        GroupMemoryBarrierWithGroupSync();
    }
}
