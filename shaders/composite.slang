// Zusammenführen: Licht × Material, Himmel, Feuer, Nebel. Dazu Himmelskarte und Volumennebel.
#include "common.slang"

struct Push {
    Frame* f; uint depth, albedo, normal, material, emissive, diff, spec, sun, fog, out_hdr; uint hist; uint out_fog; uint3 fog_size; uint sky_out; uint2 sky_size;
};
[[vk::push_constant]] Push pc;

// ---------------------------------------------------------------- Himmelskarte
[shader("compute")] [numthreads(8, 8, 1)]
void sky(uint3 id: SV_DispatchThreadID) {
    float2 uv = (float2(id.xy) + .5) / float2(pc.sky_size); float a = (uv.x - .5) * 2 * PI, t = uv.y * PI;
    RW[pc.sky_out][id.xy] = float4(sky_full(pc.f, float3(sin(t) * cos(a), cos(t), sin(t) * sin(a)), false), 1);
}

// ---------------------------------------------------------------- Volumennebel
#define FOG_FAR (pc.f->fog_far)
float slice_z(float s) { return FOG_FAR * pow(s, 2.2); }
float z_slice(float z) { return pow(saturate(z / FOG_FAR), 1 / 2.2); }
float hg(float c, float g) { float g2 = g * g; return (1 - g2) / (4 * PI * pow(max(1 + g2 - 2 * g * c, 1e-3), 1.5)); }
float fog_at(Frame* f, float3 p) {
    float h = exp(-max(p.y, 0) / f->fog_height);
    float n = fbm3(p * float3(.22, .5, .22) + float3(f->time * .10, 0, f->time * .04) * f->wind, 3);
    float den = f->fog_density * (h * lerp(.35, 2.1, n) + .10);
    for (uint k = 0; k < f->mists_n; k++) {
        Mist m = f->mists[k]; float3 q = (p - m.pos) / m.size; float r = dot(q, q); if (r >= 1) continue;
        float w = fbm3(p * float3(.55, .42, .55) - float3(f->time * .25 * f->wind, f->time * m.rise, 0), 3);
        den += m.density * sq(1 - r) * smoothstep(.22, .72, w) * 2;
    }
    return den;
}
bool blocked(float3 o, float3 d, float t) { return shadowed(pc.f, o, d, .01, t, 1); }
[shader("compute")] [numthreads(4, 4, 4)]
void fog_light(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f; if (any(id >= pc.fog_size)) return;
    float2 j = blue2(f, id.xy + id.z * 11, 5); float s = (float(id.z) + j.x) / pc.fog_size.z, dz = slice_z(s);
    float2 uv = (float2(id.xy) + .5) / float2(pc.fog_size.xy); float3 d = ray_dir(f, uv); float3 fw = -float3(f->view[2].xyz);
    float3 p = f->cam + d * (dz / max(dot(d, fw), .1)); float den = fog_at(f, p); float3 c = 0;
    if (((id.x + id.y + id.z + f->number) & 1) == 0 || f->reset != 0) {}
    float vis = blocked(p, f->sun_dir, 120) ? 0 : 1;
    c += f->sun_color * vis * (hg(dot(d, f->sun_dir), .65) * .8 + .02); c += f->ambient * .5 / PI + f->sky_horizon * f->sky_intensity * .12;
    for (uint k = 0; k < f->light_count; k++) {
        Light l = f->lights[k]; float3 q = l.pos - p; float d2 = dot(q, q); if (d2 > l.range * l.range) continue; float di = sqrt(d2);
        float at = sq(saturate(1 - sq(d2 / (l.range * l.range)))) / (d2 + l.radius * l.radius + .05);
        if (k == 0 && di > .3 && blocked(p, q / di, di - .25)) at *= .12;
        c += l.color * at * (hg(dot(d, q / di), .45) + .03);
    }
    float4 r = float4(c * den, den);
    // Vorherigen Frame an derselben Stelle der Welt nutzen
    float3 pc0 = f->cam + d * (slice_z((float(id.z) + .5) / pc.fog_size.z) / max(dot(d, fw), .1)); float4 h = mul(f->vp_prev, float4(pc0, 1));
    if (f->reset != 1 && h.w > 0) { float3 u = float3(h.xy / h.w * .5 + .5, z_slice(h.w)); if (all(u > 0) && all(u < 1)) r = lerp(T3[pc.hist].SampleLevel(S_LINEAR, u, 0), r, .08); }
    RW3[pc.out_fog][id] = r;
}
[shader("compute")] [numthreads(8, 8, 1)]
void fog_sum(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.fog_size.xy)) return;
    float3 c = 0; float t = 1, last = 0;
    for (uint z = 0; z < pc.fog_size.z; z++) {
        float4 v = T3[pc.hist].Load(int4(int3(id.xy, z), 0)); float e = slice_z(float(z + 1) / pc.fog_size.z), dz = e - last; last = e;
        float tr = exp(-v.a * dz); c += t * v.rgb * (1 - tr) / max(v.a, 1e-6); t *= tr; RW3[pc.out_fog][uint3(id.xy, z)] = float4(c, t);
    }
}

// ---------------------------------------------------------------- Feuer: aufgezeichnete Strömung als Volumen
float2 flame(Frame* f, float3 q, float fr) {
    if (any(q <= 0) || any(q >= 1)) return 0;
    uint a = uint(fr) % f->fire_count, b = (a + 1) % f->fire_count;
    return lerp(T3[NonUniformResourceIndex(f->fire_first + a)].SampleLevel(S_LINEAR, q, 0).xy, T3[NonUniformResourceIndex(f->fire_first + b)].SampleLevel(S_LINEAR, q, 0).xy, frac(fr));
}
float3 fire_color(float t, float3 tint) {
    // Rußflamme: dunkelrot außen, orange, hellgelber Kern
    float3 c = lerp(float3(1, .10, .008), float3(1, .30, .035), smoothstep(.05, .40, t)); c = lerp(c, float3(1, .55, .16), smoothstep(.40, .95, t));
    if (any(tint != 1)) c = lerp(tint * c.r, float3(1), smoothstep(.55, 1.1, t) * .6);
    return c * (t * t * 26 + t * 5);
}
void fire(Frame* f, uint k, float3 o, float3 d, float tmax, float j, inout float3 c) {
    Fire v = f->fires[k];
    // Maße des Volumens aus art/fire_export.py
    float3 e = float3(.278, .556, .278) * v.scale, lo = v.pos + float3(-.2566, -.015, -.2794) * v.scale, hi = lo + e * 2;
    float3 a = (lo - o) / d, b = (hi - o) / d; float t0 = max(max(min(a.x, b.x), min(a.y, b.y)), max(min(a.z, b.z), 0)), t1 = min(min(max(a.x, b.x), max(a.y, b.y)), min(max(a.z, b.z), tmax));
    if (t1 <= t0) return;
    // Weit weg reichen wenige Schritte
    int n = int(lerp(44, 12, saturate((t0 / v.scale - 6) / 30))); float st = (e.y * 2.6) / n; float3 em = 0; float tr = 1, fr = frac(f->time * 24 / max(f->fire_count, 1u) + k * .37) * f->fire_count;
    for (float t = t0 + j * st; t < t1 && tr > .02; t += st) {
        float3 p = o + d * t, q = (p - lo) / (hi - lo); float2 s = flame(f, q, fr); if (s.x + s.y < .004) continue;
        // Feine Zungen, die das grobe Volumen nicht auflöst
        float nz = vnoise(p * 34 / v.scale - float3(0, f->time * 9, 0)) * .6 + vnoise(p * 71 / v.scale - float3(0, f->time * 15, 0)) * .4;
        float g = saturate(s.x * (1.25 * nz + .42) * v.heat - .035); em += tr * fire_color(g, v.tint) * st / v.scale * 7.0; tr *= exp(-(s.y * .9 + g * .8) * st / v.scale * 3);
    }
    c = c * tr + em * select(any(v.tint != 1), float3(1), float3(1, .95, .85)) / max(f->exposure, .01) * .62;
}

// ---------------------------------------------------------------- Alles zusammen
[shader("compute")] [numthreads(8, 8, 1)]
void composite(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f; int2 px = int2(id.xy); if (any(float2(px) >= f->res)) return;
    float2 uv = (float2(px) + .5) * f->res_inv; float z = T2[pc.depth].Load(int3(px, 0)).x; float3 d = ray_dir(f, uv); float3 c; float t;
    if (z <= 0) {
        c = sky_full(f, d, true); t = 1e4;
        // Sonnen- oder Mondscheibe
        float s = dot(d, f->sun_dir); if (s > .9994) { float r = saturate((s - .9994) / .0006); float cr = f->moon != 0 ? lerp(.22, 1, smoothstep(.34, .60, fbm3(d * 70, 5))) : 1; c += f->sun_color * smoothstep(0, .10, r) * cr * (f->moon != 0 ? .85 : 14); }
    } else {
        float3 p = world_of(f, uv, z); t = length(p - f->cam); float3 v = -d;
        float4 al = T2[pc.albedo].Load(int3(px, 0)), nn = T2[pc.normal].Load(int3(px, 0)), m = T2[pc.material].Load(int3(px, 0)); float3 n = oct_dec(nn.xy * 2 - 1);
        float3 di = T2[pc.diff].Load(int3(px, 0)).rgb, sp = T2[pc.spec].Load(int3(px, 0)).rgb; float su = T2[pc.sun].Load(int3(px, 0)).x;
        float nv = max(dot(n, v), .02), nl = dot(n, f->sun_dir), a = max(m.x * m.x, .002); float3 f0 = lerp(float3(.04), al.rgb, m.y); float3 alb = al.rgb * (1 - m.y);
        float ao = al.a; float3 aoc = lerp(float3(ao), float3(1), al.rgb * .45 * (1 - ao));   // helle Flächen verdecken weicher
        // Vertiefungen der Textur liegen bei flachem Licht im Schatten
        float3 sun = f->sun_color * su * saturate(abs(nl) * 1.35 + 2.1 * ao * ao - 1);
        if (abs(m.w - LEAF) < .02) {
            // Blatt: Vorderseite matt, von hinten leuchtet es gelbgrün durch
            float3 durch = al.rgb * float3(1.55, 1.30, .42) + al.g * float3(.03, .03, 0); c = (alb * .8 * saturate(nl) + durch * (saturate(-nl) * .62 + .08) * (1 + .8 * pow(saturate(dot(d, f->sun_dir)), 6))) * f->sun_color * su * (.35 + .65 * ao) / PI;
        } else if (m.z > 0) {
            // Schnee streut Licht in sich: weicherer Übergang, bläuliche Schatten, durchleuchtete Kanten
            float w = m.z * .45; float3 wr = saturate((nl + w * float3(.75, .95, 1.2)) / sq(1 + w)); c = alb * (sun * wr / PI);
            c += alb * f->sun_color * su * pow(saturate(dot(d, f->sun_dir)), 5) * m.z * float3(.30, .36, .42) * .35;
            di *= lerp(float3(1), float3(.94, 1.0, 1.08), m.z);
        } else c = alb * sun * saturate(nl) / PI;
        c += alb * di * aoc;
        float sh = m.w > .1 && m.w < .4 ? 1 : 0; if (sh > 0) c += (di + sun * saturate(nl + .3) / PI) * lerp(al.rgb, float3(1), .25) * pow(1 - nv, 3.5) * .55;
        float so = saturate(pow(nv + ao, exp2(-16 * m.x - 1)) - 1 + ao); c += sp * env_brdf(f0, m.x, nv) * so;
        if (nl > 0) { float3 h = normalize(v + f->sun_dir); float as = max(a, .012); c += sun * (abs(m.w - LEAF) < .02 ? .3 : 1) * nl * d_ggx(saturate(dot(n, h)), as) * v_smith(nv, nl, as) * f_schlick(f0, dot(v, h)); }
        if (m.w > .5) {
            // Eiskristalle: jeder hat eine eigene Neigung und blitzt nur aus einem Winkel
            float3 q = floor(p * 520); float r1 = hash31(q), r2 = hash31(q + 7.7); float3 cn = normalize(n + (float3(r1, hash31(q + 3.1), r2) - .5) * 1.5);
            float3 ls = f->light_count > 0 ? normalize(f->lights[0].pos - p) : f->sun_dir; float g = pow(saturate(dot(cn, normalize(v + f->sun_dir))), 420), gl = pow(saturate(dot(cn, normalize(v + ls))), 420);
            c += (m.w - .5) * 2 * (sun * g * 9 + di * gl * 60);
        }
        c += T2[pc.emissive].Load(int3(px, 0)).rgb;
    }
    float2 j = blue2(f, id.xy, 6);
    if (f->fire_count > 0) for (uint k = 0; k < f->fires_n; k++) fire(f, k, f->cam, d, t, j.x, c);
    float3 fw = -float3(f->view[2].xyz); float vz = z <= 0 ? FOG_FAR : f->near / z;
    float4 fg = T3[pc.fog].SampleLevel(S_LINEAR, float3(uv + (j - .5) / float2(pc.fog_size.xy) * .8, z_slice(vz) - .5 / pc.fog_size.z), 0);
    c = c * fg.a + fg.rgb;
    // Jenseits des Volumens: Luftperspektive
    float far = max(min(t, 900) - FOG_FAR, 0); float k = z <= 0 ? 0 : 1 - exp(-far * f->fog_density * .30); c = lerp(c, sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8, k);
    if (f->debug > 0) {
        // Kontrollansichten für 'look --debug n'
        float4 al = T2[pc.albedo].Load(int3(px, 0)), m = T2[pc.material].Load(int3(px, 0)); c = 0;
        if (z > 0) switch (f->debug) {
            case 1: c = al.rgb; break;
            case 2: c = oct_dec(T2[pc.normal].Load(int3(px, 0)).xy * 2 - 1) * .5 + .5; c *= c; break;
            case 3: c = float3(m.x, m.y, m.z); break;
            case 4: c = (T2[pc.diff].Load(int3(px, 0)).rgb * al.a + f->sun_color * T2[pc.sun].Load(int3(px, 0)).x * saturate(dot(oct_dec(T2[pc.normal].Load(int3(px, 0)).xy * 2 - 1), f->sun_dir)) / PI) * f->exposure * .3; break;
            case 5: c = al.aaa * al.a; break;
            case 7: c = al.rgb * al.rgb * (.25 + .75 * saturate(dot(oct_dec(T2[pc.normal].Load(int3(px, 0)).zw * 2 - 1), -d))); break;
            default: c = exp(-t / 40); c *= c; break;
        }
    }
    RW[pc.out_hdr][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
}
