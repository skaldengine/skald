// Volumennebel: Dichte und Licht je Zelle vor der Kamera, dann aufsummiert bis zu jeder Tiefe. Jede Lampe wirft
// Lichtkegel mit Schatten: Je Zelle und Bild prüft ein Strahl eine Lampe, gewählt nach dem, was sie dort beiträgt.
#pragma once
#include "ambient.slang"
#include "brdf.slang"
#include "cloud_density.slang"
#include "cloud_shade.slang"
#include "composite_types.slang"
#include "glass_light.slang"
#include "lights.slang"
#include "mist_shape.slang"
#include "noise.slang"
#include "rays.slang"
#include "view.slang"

/// Streuung nach vorn (Henyey-Greenstein), c: Kosinus zum Licht
float hg(float c, float g) {
    float g2 = g * g;
    return (1 - g2) / (4 * PI * pow(max(1 + g2 - 2 * g * c, 1e-3), 1.5));
}
/// Farbe mal Dichte an einer Stelle, dahinter die Dichte: Bodennebel mit Schwaden, dazu Dunst aus der Szene
float4 fog_at(Frame* f, float3 p) {
    float h = exp(-max(p.y, 0) / f->fog_height);
    float3 o = p - f->origin;
    float n = fbm3(o * float3(.22, .5, .22) - float3(f->air->drift.x, 0, f->air->drift.y) * .0625, 3);
    float4 den = f->fog_density * (h * lerp(.35, 2.1, n) + .10);
    for (uint k = 0; k < f->mists_n; k++) {
        Mist m = f->mists[k];
        den += float4(m.color, 1) * mist_at(f, m, p, o);
    }
    if (f->air->bank > 0) den += bank_at(f, p);
    return den;
}
bool blocked(float3 o, float3 d, float t) { return shadowed(pc.f, o, d, .01, t, 1); }

/// Licht einer Lampe, das eine Zelle in Richtung Kamera streut, noch ohne Schatten
/// cell: ihre halbe Größe. Nahe einer Lampe zählt das Mittel über die Zelle, sonst rauscht dort ein heller Fleck
float3 scattered(Light l, float3 p, float3 d, float cell, float2 u, out Ray2Lamp r) {
    r = to_lamp(l, p, u);
    r.e *= sq(r.dist) / (sq(r.dist) + sq(cell) / 3);
    return r.e * l.fog * (hg(dot(d, r.dir), .45) + .03);
}
/// Licht aller Lampen in einer Zelle. fresh: wie sehr es sich gerade ändert
float3 lamps_in(Frame* f, float3 p, float3 d, float cell, float2 u, inout uint s, out float fresh) {
    fresh = 0;
    Draw lots = Draw(cell_at(f, p), 16, u.x);
    float3 all = 0, won = 0;
    float sum = 0, w;
    Light best = {};
    Ray2Lamp way = {};
    uint id;
    while (lots.next(f->lamps, id, w)) {
        Light l = f->lights[id];
        Ray2Lamp r;
        float3 c = scattered(l, p, d, cell, float2(rnd(s), rnd(s)), r) * w;
        float g = lum(c);
        if (g <= 0) continue;
        all += c;
        sum += g;
        fresh += g * l.fresh;
        if (rnd(s) * sum < g) {
            won = c / g;
            best = l;
            way = r;
        }
    }
    if (sum <= 0) return 0;
    fresh /= sum;
    // Ein Achtel bleibt im Schatten: Licht, das im Nebel mehrfach gestreut wurde
    float free = free_way(best, way.dist);
    bool dark = free > .05 && blocked(p, way.dir, free);
    return all * .12 + (dark ? float3(0) : won * sum * .88);
}
/// Liegt die Zelle ganz hinter dem, was zu sehen ist?
bool behind(Frame* f, uint3 id) {
    if (id.z < 3) return false;
    float2 uv = (float2(id.xy) + .5) / float2(pc.fog_size.xy);
    float z = 1;
    // Der ferne Rand der Umgebung: Das Tiefenpyramidenbild enthält je Punkt den fernsten Wert
    for (int k = 0; k < 9; k++) {
        float2 q = uv + float2(k % 3 - 1, k / 3 - 1) / float2(pc.fog_size.xy);
        z = min(z, T2[pc.hzb].SampleLevel(S_POINT, saturate(q), pc.hzb_level).x);
    }
    return z > 0 && slice_z(float(id.z - 2) / pc.fog_size.z) > f->near / z;
}

/// Licht je Zelle, über die Zeit gesammelt. hist: Bild davor
[shader("compute")] [numthreads(4, 4, 4)]
void fog_light(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(id >= pc.fog_size)) return;
    if (behind(f, id)) {
        RW3[pc.out_fog][id] = 0;
        return;
    }
    uint seed = seed_of(id.xy + id.z * 131, f->number, 5);
    float2 j = blue2(f, id.xy + id.z * 11, 5);
    float s = (float(id.z) + j.x) / pc.fog_size.z, dz = slice_z(s);
    // Auch quer streuen, sonst bekämen Lichtkegel Treppen
    float2 uv = (float2(id.xy) + float2(j.y, rnd(seed))) / float2(pc.fog_size.xy);
    float3 d = ray_dir(f, uv);
    float3 fw = -float3(f->view[2].xyz);
    float3 p = f->cam + d * (dz / max(dot(d, fw), .1));
    float4 den = max(fog_at(f, p), 2e-5);
    // Vorherigen Frame an derselben Stelle der Welt nutzen
    float2 mid = (float2(id.xy) + .5) / float2(pc.fog_size.xy);
    float3 dm = ray_dir(f, mid);
    float3 pc0 = f->cam + dm * (slice_z((float(id.z) + .5) / pc.fog_size.z) / max(dot(dm, fw), .1));
    float4 h = mul(f->vp_prev, float4(pc0, 1)), old = 0;
    float seen = 0; // so viel taugt er
    if (f->reset != 1 && h.w > 0) {
        float3 u = float3(h.xy / h.w * .5 + .5, z_slice(h.w));
        if (all(u > 0) && all(u < 1)) {
            old = T3[pc.hist].SampleLevel(S_LINEAR, u, 0);
            // Eben noch verdeckt: Dort wurde nichts gerechnet
            seen = smoothstep(.2, .6, old.a / den.a);
        }
    }
    // Zellen wechseln sich ab, wie die Felder eines Schachbretts. Dafür zählt ein neuer Wert anderthalbmal so viel
    bool rest = saves(f, T_FOG_REST);
    if (rest && seen >= 1 && ((id.x + id.y + id.z + f->number) & 1) != 0) {
        RW3[pc.out_fog][id] = old;
        return;
    }
    float3 c = 0;
    float3 vis = cloud_shade(f, p);
    if (!sunny(f, vis.x) || blocked(p, f->sun_dir, (f->air->on & AIR_SKY) != 0 ? 4000 : 120)) vis = 0;
    if (vis.x > 0 && f->glass_n > 0) vis *= way(f, p, f->sun_dir, 120, 64, 7).t;
    c += f->sun_color * vis * (hg(dot(d, f->sun_dir), .65) * .8 + .02);
    c += ambient_fog(f, p);
    float fresh = 0;
    float cell = max(slice_z(s + .5 / pc.fog_size.z) - dz, dz / pc.fog_size.x);
    if (f->lamps->count > 0) c += lamps_in(f, p, d, cell, j, seed, fresh);
    // Sand schluckt Blau
    c *= lerp(float3(1), f->air->sand_color, saturate(f->air->sand * 1.5));
    float4 r = float4(c * den.rgb, den.a);
    float share = lerp(.06, .35, fresh);
    if (rest) share = 1 - pow(1 - share, 1.5);
    r = lerp(old, r, lerp(1, share, seen));
    // Aus dem Verlauf ginge ein kaputter Wert nie wieder weg und liefe durch den ganzen Nebel
    RW3[pc.out_fog][id] = min(select(isfinite(r), r, float4(0, 0, 0, 2e-5)), F16_MOST);
}
/// Von vorn nach hinten aufsummieren. hist: Licht je Zelle
[shader("compute")] [numthreads(8, 8, 1)]
void fog_sum(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.fog_size.xy)) return;
    float3 c = 0;
    float t = 1, last = 0;
    for (uint z = 0; z < pc.fog_size.z; z++) {
        float4 v = T3[pc.hist].Load(int4(int3(id.xy, z), 0));
        float e = slice_z(float(z + 1) / pc.fog_size.z), dz = e - last;
        last = e;
        float tr = exp(-v.a * dz);
        c += t * v.rgb * (1 - tr) / max(v.a, 1e-6);
        t *= tr;
        RW3[pc.out_fog][uint3(id.xy, z)] = float4(c, t);
    }
}
