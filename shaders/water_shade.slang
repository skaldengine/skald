// Aussehen des Wassers: setzt Relief, Schaum, Licht, Fall und Dunst für jeden Bildpunkt zusammen.
#pragma once
#include "air_compose.slang"
#include "fog_beyond.slang"
#include "roof.slang"
#include "water_fall.slang"
#include "water_foam.slang"
#include "water_lace.slang"
#include "water_light.slang"
#ifdef OWN_WATER
#include "water_own.slang"
#endif
#include "water_relief.slang"
#include "water_under.slang"

/// Nebel zwischen Kamera und Oberfläche, in der Ferne die Farbe des Himmels
float3 haze(Frame* f, Spot s, float3 c) {
    through_air(f, s.uv, s.d, s.dist, c);
    fog_beyond(f, s.d, f->fog_far, s.dist, c);
    float4 fg = fog_within(f, pc.s->fog, s.uv, uint2(s.px), f->near / s.z);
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

/// Bildpunkt ohne Oberfläche, während die Kamera unter oder halb unter Wasser ist
void drown(Frame* f, int2 px, float2 uv, float3 d) {
    float h = dip(f, d);
    float3 c = T2[pc.s->hdr_in].Load(int3(px, 0)).rgb;
    if (h > 0) {
        Water* w = pc.w + pc.s->above;
        float z = T2[pc.s->depth].Load(int3(px, 0)).x;
        float3 p = z <= 0 ? f->cam + d * 60 : world_of(f, uv, z);
        Spot s = {};
        s.p = p;
        s.pxm = length(p - f->cam) * pixel_size(f) * 2.2; // gewollt weich: Das Lichtnetz bekommt keine Glättung
        s.fine = pc.s->tide != nullptr && pc.s->above == pc.s->tide->main && covers(pc.s->tide, p.xz);
        float deep = pc.s->eye_level - p.y;
        if (z > 0 && deep > .02) c *= caustics_live(f, s, p, deep, uv, w->waves) * exp(-w->absorb * deep * .7);
        c = murky(f, w, c, d, length(p - f->cam), px, z <= 0);
    }
    c = meniscus(f, c, h);
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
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
        if (pc.s->under > 0) drown(f, px, uv, d);
        return;
    }
    Spot s = spot_at(f, px, uv, d, wz);
    Water* w = pc.w + (uint(s.id + .5) - 1);
    float3 v = -d;
    float fall = smoothstep(.42, .75, s.steep);

    // Dauerregen aus der Szene oder was das Wetter bis hierher fallen lässt
    float rain = w->rain, falls = saturate(f->air->rain * 1.2);
    if (falls > rain && s.dist < 60) rain = max(rain, falls * open_sky(f, s.p));
    Relief re = relief_at(s, w->waves, rain);
    float3 n = normalize(s.n + float3(-re.slope.x, 0, -re.slope.y) * (1 - s.steep * .7));
    Dress look = dress_of(w);
#ifdef OWN_WATER
    float2 wash = own_water(f, s, w, re, fall, n, look);
#endif
    bool back = dot(s.n, v) < 0 && s.steep < .5; // Blick von unten gegen die Oberfläche
    if (back) n = -n;
    if (dot(n, v) < .03) n = normalize(n + v * (.03 - dot(n, v)));
    Foam foam;
#ifdef OWN_WATER
    if (s.live)
        foam = lace_foam(s, n, wash, 1, f->time);
    else
        foam = foam_at(s, n, wash.x, f->time);
#else
    if (s.live) {
        float2 kamm = float2(re.crest * .9 + saturate(re.ring * 1.2 - .3), re.crest);
        foam = lace_foam(s, n, s.wash + kamm + re.wash, w->foam, f->time);
    } else {
        foam = foam_at(s, n, foam_amount(s, re, w->foam, f->time), f->time);
    }
#endif
    // In der Ferne zählt nur noch, wie viel davon in einem Bildpunkt liegt
    if (re.far > 0) foam.cover = lerp(foam.cover, saturate(re.far * w->foam), smoothstep(.3, 1.5, s.pxm));
    if ((f->tests & T_FOAM) != 0) foam = foam_at(s, n, 0, f->time);

    float3 o = s.p + n * (.01 + s.dist * .001);
    float2 bl = (f->tests & T_SPREAD) != 0 ? float2(.5) : blue2(f, id.xy, 9);
    float3 sun = f->sun_color * sun_on_water(f, s, o, fall, bl);
    uint r = seed_of(id.xy, f->number, 3);

    Below under = refraction(f, s, n, w->waves);
    float3 c = body(f, s, look, under, foam, sun);
    if (re.lift > 0) c += crest_light(f, d, n, re.lift, look.color, sun);
    float nv = saturate(dot(n, v));
    float F = shiny(look, ocean_shine(nv, re.rough));
    if (back) {
        F = inside(nv);
        c = F < 1 ? through(f, s.p, s.d, n, .01, r) : float3(0);
    }
    if (foam.cover < .92 && F > .015)
        c = lerp(c, mirror(f, s, o, n, w->waves, re.rough, back, r, bl), F);
    else
        c = lerp(c, ambient_mean(f, s.p), F);
    if (fall < 1 && !back) {
        float breit = .045 + .10 * smoothstep(5, 120, s.dist);
        if (re.rough > 0) breit = max(breit * .5, ocean_glint(re.rough));
        float glanz = ggx_sun(n, v, f->sun_dir, breit);
        c += shiny(look, (1 - fall) * limit(sun * glanz, f, 45) * (1 - foam.cover));
    }
    c = aglow(look, c, 1);
    if (foam.cover > .003)
        c = lerp(c, dyed(look, light_on_foam(f, s, foam, n, sun, r, bl)), saturate(foam.cover) * .88);
    if (s.steep < .4 && !back) c = lerp(under.c, c, smoothstep(0, .035, s.thick)); // Rand läuft weich aus
    if (fall > 0) c = aglow(look, falling_water(f, s, w, c, under.c, sun, look, fall, r, bl), fall);

    float h = pc.s->under > 0 ? dip(f, d) : -1;
    if (h > 0)
        c = murky(f, w, c, d, s.dist, id.xy, false);
    else
        c = haze(f, s, c);
    if (abs(h) < .1) c = meniscus(f, c, h);
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
    RW[pc.s->motion_out][px] = float4(motion_of(f, s, foam.cover, fall), 0, 0);
    // Spiegelung und Grund wandern anders als die Fläche, fallendes Wasser wechselt sein Muster
    RW[pc.s->mask_out][px] = float4(0, lerp(.35 * (1 - foam.cover), .6, fall), 0, 0);
}
