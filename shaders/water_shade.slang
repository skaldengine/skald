// Aussehen des Wassers: setzt Relief, Schaum, Licht, Fall und Dunst für jeden Bildpunkt zusammen.
#pragma once
#include "air_compose.slang"
#include "fog_beyond.slang"
#include "water_fall.slang"
#include "water_foam.slang"
#include "water_light.slang"
#include "water_relief.slang"

/// Kamera unter Wasser: alles versinkt in der Farbe des Wassers
float3 sink(Frame* f, Water* w, float3 c, float way) {
    float3 tr = exp(-w->absorb * way);
    return c * tr + w->color * (ambient_mean(f, f->cam) + f->sun_color * .15) * (1 - exp(-w->murk * way));
}

/// Nebel zwischen Kamera und Oberfläche, in der Ferne die Farbe des Himmels
float3 haze(Frame* f, Spot s, float3 c) {
    through_air(f, s.uv, s.d, s.dist, c);
    fog_beyond(f, s.d, f->fog_far, s.dist, c);
    float2 j = blue2(f, uint2(s.px), 6) - .5;
    float vz = f->near / s.z;
    float4 fg = T3[pc.s->fog].SampleLevel(
        S_LINEAR, float3(s.uv + j / float2(160, 90) * .8, pow(saturate(vz / f->fog_far), 1 / 2.2) - .5 / 72), 0);
    c = c * fg.a + fg.rgb;
    if ((f->air->on & AIR_SKY) != 0) return c;
    float fern = max(min(s.dist, 900) - f->fog_far, 0);
    float3 himmel = sky_base(f, normalize(float3(s.d.x, max(s.d.y, .02), s.d.z))) * .8;
    return lerp(c, himmel, 1 - exp(-fern * f->fog_density * .30));
}

/// Die Kantenglättung soll der Oberfläche folgen, nicht dem Grund. Schaum wandert mit
float2 motion_of(Frame* f, Spot s, float foam, float fall) {
    float3 lauf = fall > .5 ? float3(0, -s.speed * .9, 0) : float3(s.flow.x, 0, s.flow.y) * saturate(foam * 1.5);
    float4 q = mul(f->vp_prev, float4(s.p - lauf * f->dt, 1));
    float2 ndc = s.uv * 2 - 1;
    return (q.xy / q.w - (ndc - f->jitter * 2 * f->res_inv)) * .5;
}

[shader("compute")] [numthreads(8, 8, 1)]
void shade_water(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    int2 px = int2(id.xy);
    if (any(float2(px) >= f->res)) return;
    PREV_HDR = pc.s->prev_hdr;
    PREV_DEPTH = pc.s->prev_depth;
    float wz = T2[pc.s->wdepth].Load(int3(px, 0)).x;
    float2 uv = (float2(px) + .5) * f->res_inv;
    float3 d = ray_dir(f, uv);
    if (wz <= 0) {
        if (pc.s->under > 0) {
            float z = T2[pc.s->depth].Load(int3(px, 0)).x;
            float way = z <= 0 ? 60 : length(world_of(f, uv, z) - f->cam);
            RW[pc.s->hdr_out][px] = float4(sink(f, pc.w, T2[pc.s->hdr_in].Load(int3(px, 0)).rgb, way), 1);
        }
        return;
    }
    Spot s = spot_at(f, px, uv, d, wz);
    Water* w = pc.w + (uint(s.id + .5) - 1);
    float3 v = -d;
    float fall = smoothstep(.42, .75, s.steep);

    Relief re = relief_at(s, w->waves);
    float3 n = normalize(s.n + float3(-re.slope.x, 0, -re.slope.y) * (1 - s.steep * .7));
    if (dot(n, v) < .03) n = normalize(n + v * (.03 - dot(n, v)));
    bool back = dot(s.n, v) < 0 && s.steep < .5; // Blick von unten gegen die Oberfläche
    if (back) n = -n;
    Foam foam = foam_at(s, n, foam_amount(s, re, w->foam, f->time), f->time);

    float3 o = s.p + n * (.01 + s.dist * .001);
    float2 bl = blue2(f, id.xy, 9);
    float3 sun = f->sun_color * sun_on_water(f, s, o, fall, bl);
    uint r = seed_of(id.xy, f->number, 3);

    Below under = refraction(f, s, n, w->waves);
    float3 c = body(f, s, w, under, foam, sun);
    float nv = saturate(dot(n, v));
    float F = .02 + .98 * pow(1 - nv, 5);
    if (back) F = nv < .66 ? 1 : F;
    if (foam.cover < .92 && F > .015)
        c = lerp(c, mirror(f, s, o, n, w->waves, back, r, bl), F);
    else
        c = lerp(c, ambient_mean(f, s.p), F);
    if (fall < 1) {
        float glanz = ggx_sun(n, v, f->sun_dir, .045 + .10 * smoothstep(5, 120, s.dist));
        c += (1 - fall) * limit(sun * glanz, f, 45) * (1 - foam.cover);
    }
    if (foam.cover > .003) c = lerp(c, light_on_foam(f, s, foam, n, sun, r, bl), saturate(foam.cover) * .88);
    if (s.steep < .4) c = lerp(under.c, c, smoothstep(0, .035, s.thick)); // Rand läuft weich aus
    if (fall > 0) c = falling_water(f, s, w, c, under.c, sun, fall, r, bl);

    c = haze(f, s, c);
    if (pc.s->under > 0) c = sink(f, w, c, s.dist);
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
    RW[pc.s->motion_out][px] = float4(motion_of(f, s, foam.cover, fall), 0, 0);
    // Spiegelung und Grund wandern anders als die Fläche, fallendes Wasser wechselt sein Muster
    RW[pc.s->mask_out][px] = float4(0, lerp(.35 * (1 - foam.cover), .6, fall), 0, 0);
}
