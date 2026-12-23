// Volumennebel: Dichte und Licht je Zelle vor der Kamera, dann aufsummiert bis zu jeder Tiefe.
#pragma once
#include "brdf.slang"
#include "cloud_density.slang"
#include "cloud_shade.slang"
#include "composite_types.slang"
#include "glass_light.slang"
#include "noise.slang"
#include "rays.slang"
#include "view.slang"

/// Streuung nach vorn (Henyey-Greenstein), c: Kosinus zum Licht
float hg(float c, float g) {
    float g2 = g * g;
    return (1 - g2) / (4 * PI * pow(max(1 + g2 - 2 * g * c, 1e-3), 1.5));
}
/// Dichte an einer Stelle: Bodennebel mit Schwaden, dazu Dunst aus der Szene
float fog_at(Frame* f, float3 p) {
    float h = exp(-max(p.y, 0) / f->fog_height);
    float3 o = p - f->origin;
    float n = fbm3(o * float3(.22, .5, .22) + float3(f->air->drift.x, 0, f->air->drift.y) * .0625, 3);
    float den = f->fog_density * (h * lerp(.35, 2.1, n) + .10);
    for (uint k = 0; k < f->mists_n; k++) {
        Mist m = f->mists[k];
        float3 q = (p - m.pos) / m.size;
        float r = dot(q, q);
        if (r >= 1) continue;
        float w = fbm3(o * float3(.55, .42, .55) - float3(f->time * .25 * f->wind, f->time * m.rise, 0), 3);
        den += m.density * sq(1 - r) * smoothstep(.22, .72, w) * 2;
    }
    if (f->air->bank > 0) den += bank_at(f, p);
    return den;
}
bool blocked(float3 o, float3 d, float t) { return shadowed(pc.f, o, d, .01, t, 1); }
/// Licht je Zelle, über die Zeit gesammelt. hist: Bild davor
[shader("compute")] [numthreads(4, 4, 4)]
void fog_light(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(id >= pc.fog_size)) return;
    float2 j = blue2(f, id.xy + id.z * 11, 5);
    float s = (float(id.z) + j.x) / pc.fog_size.z, dz = slice_z(s);
    float2 uv = (float2(id.xy) + .5) / float2(pc.fog_size.xy);
    float3 d = ray_dir(f, uv);
    float3 fw = -float3(f->view[2].xyz);
    float3 p = f->cam + d * (dz / max(dot(d, fw), .1));
    float den = fog_at(f, p);
    float3 c = 0;
    float3 vis = blocked(p, f->sun_dir, (f->air->on & AIR_SKY) != 0 ? 4000 : 120) ? 0 : 1;
    if (vis.x > 0) vis = cloud_shade(f, p);
    if (vis.x > 0 && f->glass_n > 0) vis *= way(f, p, f->sun_dir, 120, 64, 7).t;
    c += f->sun_color * vis * (hg(dot(d, f->sun_dir), .65) * .8 + .02);
    c += f->ambient * .5 / PI + f->sky_horizon * f->sky_intensity * .12;
    for (uint k = 0; k < f->light_count; k++) {
        Light l = f->lights[k];
        float3 q = l.pos - p;
        float d2 = dot(q, q);
        if (d2 > l.range * l.range) continue;
        float di = sqrt(d2);
        float at = sq(saturate(1 - sq(d2 / (l.range * l.range)))) / (d2 + l.radius * l.radius + .05);
        if (k == 0 && di > .3 && blocked(p, q / di, di - .25)) at *= .12;
        c += l.color * at * (hg(dot(d, q / di), .45) + .03);
    }
    // Sand schluckt Blau
    c *= lerp(float3(1), f->air->sand_color, saturate(f->air->sand * 1.5));
    float4 r = float4(c * den, den);
    // Vorherigen Frame an derselben Stelle der Welt nutzen
    float3 pc0 = f->cam + d * (slice_z((float(id.z) + .5) / pc.fog_size.z) / max(dot(d, fw), .1));
    float4 h = mul(f->vp_prev, float4(pc0, 1));
    if (f->reset != 1 && h.w > 0) {
        float3 u = float3(h.xy / h.w * .5 + .5, z_slice(h.w));
        if (all(u > 0) && all(u < 1)) r = lerp(T3[pc.hist].SampleLevel(S_LINEAR, u, 0), r, .08);
    }
    RW3[pc.out_fog][id] = r;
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
