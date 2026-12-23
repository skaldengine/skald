// Durchsichtiges ins Bild setzen: Weg, Spiegelbilder und Nebel für jeden Bildpunkt der gefundenen Kacheln.
#pragma once
#include "glass_find.slang"
#include "glass_path.slang"

/// Nebel bis zur Tiefe z
float4 fog_to(Frame* f, float2 uv, uint2 px, float z) {
    float2 j = blue2(f, px, 6) - .5;
    float4 c = T3[pc.s->fog].SampleLevel(
        S_LINEAR, float3(uv + j / float2(160, 90) * .8, pow(saturate(z / f->fog_far), 1 / 2.2) - .5 / 72), 0);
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
    Hit h = trace(f, m.o, d, 160, .003 + sq(m.rough) * .3);
    float3 c = !h.sky ? limit(shade(f, h, d, s), f, m.dim ? 12 : 40) : m.dim ? sky_map(f, d, 4) : sky_full(f, d, false);
    return m.w * behind_glass(f, m.o, d, h.sky ? 160 : h.t, 1, c);
}
/// Wohin die Fläche seit dem letzten Bild gewandert ist
float2 motion_of(Frame* f, float2 uv, float3 prev) {
    float4 q = mul(f->vp_prev, float4(prev, 1));
    return (q.xy / q.w - (uv * 2 - 1 - f->jitter * 2 * f->res_inv)) * .5;
}

/// Das verrauschte Licht über viele Bilder mitteln. Gemerkt wird es ohne seinen Anteil: So bleiben Scheiben scharf
float3 calm(Frame* f, int2 px, float2 uv, float2 motion, float3 glow, float3 share) {
    float3 now = min(glow / max(share, 1e-4), 60 / f->exposure);
    float2 at = uv + motion, j = blue2(f, px, 17);
    float n = 0, w = 0;
    float3 old = 0;
    if (f->reset != 1 && all(at > 0) && all(at < 1)) {
        n = T2[pc.s->glow_old].SampleLevel(S_POINT, at, 0).a;
        float r = lerp(7, 1.2, saturate(n / 12)), a0 = 6.2832 * j.x;
        [unroll] for (int k = 0; k < 5; k++) {
            float a = a0 + k * 1.2566;
            float2 o = float2(cos(a), sin(a)) * r * f->res_inv;
            float4 c = T2[pc.s->glow_old].SampleLevel(S_POINT, at + o, 0);
            if (c.a > 0) {
                old += c.rgb;
                w += 1;
            }
        }
    }
    n = w > 0 ? min(n, 23) : 0;
    float3 c = w > 0 ? lerp(old / w, now, 1 / (n + 1)) : now;
    c = select(isfinite(c), c, float3(0));
    RW[pc.s->glow_out][px] = float4(c, n + 1);
    return c * share;
}

[shader("compute")] [numthreads(8, 8, 1)]
void shade_glass(uint3 g: SV_GroupID, uint3 l: SV_GroupThreadID) {
    Frame* f = pc.f;
    uint t = (&pc.s->tiles->list[0])[g.x];
    int2 px = int2(uint2(t & 0xffff, t >> 16) * 8 + l.xy);
    if (any(float2(px) >= f->res)) return;
    float z = T2[pc.s->near].Load(int3(px, 0)).x;
    // Was keinen Wert bekommt, vergisst sein Licht
    if (pc.behind == 0) RW[pc.s->glow_out][px] = 0;
    if (z <= 0) return;
    PREV_HDR = pc.s->prev_hdr;
    PREV_DEPTH = pc.s->prev_depth;
    float2 uv = (float2(px) + .5) * f->res_inv;
    float3 d = ray_dir(f, uv);
    float lo, hi;
    if (!span(f, px, uv, d, lo, hi)) return;
    HAZE = fog_to(f, uv, px, z);
    uint s = seed_of(px, f->number, 11);
    float zap = blue2(f, px, 13).x;
    // Was Farben trennt, wird für Rot und Blau noch einmal verfolgt
    Sight r = {};
    [loop] for (uint k = 0; k < 3; k++) {
        Sight w = sight(f, uv, d, lo, hi, k == 0 ? 3 : k * 2 - 2, zap, s);
        if (k == 0) r = w;
        else if (k == 1) r.c.r = w.c.r;
        else r.c.b = w.c.b;
        if (!r.any || !r.bent || r.first.g.dispersion <= 0) break;
    }
    if (!r.any) return;
    if (lum(r.shine.w) > .001) r.c += glints(f, r.shine, s);
    float2 u = blue2(f, px, 14);
    // Schwaches wird seltener gefragt und zählt dann mehr: Dünner Staub auf hundert Scheiben kostet sonst so viel
    // wie dichter Nebel
    Ask ask = r.ask;
    float3 glow = 0, more = 0;
    float often = saturate(ask.sum / .15), rare = saturate(lum(r.mirror[1].w) / .06);
    if (ask.sum > 1e-4 && rnd(s) < often) {
        more = ask.w * ask.sum / often;
        glow = more * light_in(f, ask.p, ask.d, ask.n, s);
    }
    r.mirror[1].w = rnd(s) < rare ? r.mirror[1].w / rare : float3(0);
    Later rays[3] = { r.mirror[0], r.mirror[1], { ask.p, around(ask.n, float2(rnd(s), rnd(s))), more, 0, true } };
    [loop] for (uint k = 0; k < 3; k++) {
        if (lum(rays[k].w) <= .0015) continue;
        float3 c = mirrored(f, rays[k], u, s);
        if (k == 2) glow += c;
        else r.c += min(c, k == 0 ? 1e3 : 10 / f->exposure);
    }
    float own = r.bent ? 1 : 1 - lum(r.keep);
    float2 way = motion_of(f, uv, r.first.prev);
    if (lum(ask.all) > 1e-4) r.c += pc.behind == 0 ? calm(f, px, uv, way, glow, ask.all) : glow;
    float3 c = r.c * HAZE.a + HAZE.rgb;
    float far = max(min(z, 900) - f->fog_far, 0);
    c = lerp(c, sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8, 1 - exp(-far * f->fog_density * .30));
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
    // Wer mehr vom Glas sieht als vom Dahinter, folgt dem Glas
    if (own > .5) RW[pc.s->motion_out][px] = float4(way, 0, 0);
    float m = saturate(own * (r.first.g.kind == G_VEIL ? .8 : .5));
    RW[pc.s->mask_out][px] = m;
    float4 k = RW[pc.s->react_out][px];
    RW[pc.s->react_out][px] = float4(max(k.x, m), k.yzw);
}
