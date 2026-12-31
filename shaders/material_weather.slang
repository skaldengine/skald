#pragma once
#include "face.slang"
#include "ground_maps.slang"
#include "material_drops.slang"
#include "material_snow.slang"
#include "material_wet.slang"
#include "rings.slang"
#include "road_dry.slang"
#include "roof.slang"

float2 soil_at(Scene f, float2 xz) {
    AirView a = view(f.air);
    float2 u = (xz - a.soil_corner) * a.soil_scale;
    if ((a.on & AIR_SOIL) == 0 || any(u < .002) || any(u > .998)) return float2(-1e4, .35);
    return map(a.soil).SampleLevel(S_LINEAR, u, 0).xy;
}

float facing_rain(AirView a, float3 n) { return smoothstep(-.45, .20, n.y - dot(n.xz, a.rain_dir.xz) * 1.4); }

void soak(inout Work w, float wetness) {
    float pores = saturate((w.s.rough - .38) / .42) * (1 - w.s.metal);
    float fibre = smoothstep(.70, .90, w.s.rough) * (1 - w.s.metal);
    float3 rich = w.s.base * lerp(float3(1), w.s.base / max(lum(w.s.base), .02), lerp(.22, .34, fibre));
    w.s.base = lerp(w.s.base, rich * lerp(lerp(.86, .44, pores), .66, fibre), wetness);
    float distant = smoothstep(40, 400, w.dist);
    float blank = w.s.rough * lerp(lerp(.46, .84, fibre), .84, distant);
    w.s.rough = lerp(w.s.rough, min(w.s.rough, max(blank, lerp(.09, .5, distant))), wetness * .92);
    w.sparkle *= 1 - wetness;
}
void trickles(inout Work w, VOut v, float wetness) {
    float3 n = w.n;
    float steep = smoothstep(.86, .55, abs(n.y));
    float k = wetness * steep * view(w.f.air).rain * smoothstep(22, 9, w.dist);
    if (k <= .02) return;
    float3 sideways = normalize(cross(n, float3(0, 1, 0)));
    float x = dot(v.place, sideways), y = v.place.y;
    x += (w.s.height - .5) * .10 + (vnoise(v.place * 2.3) - .5) * .35;
    float t = w.f.time;
    float streak = smoothstep(.56, .74, vnoise(float3(x * 7.5, y * .55, 3)));
    float wobble = vnoise(float3(x * 24, y * 5.5 + t * 4.2, t * .6)) - .5;
    float f = streak * (.55 + .45 * smoothstep(-.2, .2, wobble));
    w.s.n = normalize(w.s.n + (sideways * wobble * .55 + float3(0, wobble * .3, 0)) * f * k);
    w.s.rough = lerp(w.s.rough, .06, f * k * .9);
    w.s.base *= 1 - .22 * f * k;
}
float puddle(inout Work w, VOut v, float open) {
    AirView a = view(w.f.air);
    if (a.pool <= .01 || w.n.y < .90) return 0;
    float2 s = soil_at(w.f, v.world.xz);
    float hollow = abs(v.world.y - s.x) < .6 ? s.y : .28;
    if ((w.m.flags & M_TERRAIN) != 0) hollow *= lerp(.55, 1, v.color.g);
    float px = foot_of(w.wx, w.wy), patch = fbm_seen(float3(v.place.xz * .42, 4), 4, px * .42);
    float deep = hollow * .75 + (patch - .5) * .95 + (.5 - w.s.height) * .30 + smoothstep(.96, 1, w.n.y) * .18;
    float full = deep - (1.02 - a.pool * .72);
    float k = smoothstep(0, .07, full) * smoothstep(.05, .5, open) * w.m.rain;
    if (k <= .003) return 0;
    float3 trueb = float3(.060, .052, .040);
    w.s.base = lerp(w.s.base, lerp(w.s.base * .55, trueb, smoothstep(.02, .34, full)), k);
    w.s.rough = lerp(w.s.rough, .035, k);
    w.s.metal *= 1 - k;
    w.s.ao = lerp(w.s.ao, 1, k);
    w.sss *= 1 - k;
    float2 ring = a.rain > .01 ? rain_rings(v.place.xz, w.f.time, saturate(a.rain * 1.3), w.dist) * open * .16 : 0;
    float2 q = v.place.xz * 7 - a.drift * .35;
    float2 ripple = float2(vnoise_seen(float3(q, 1), px * 7), vnoise_seen(float3(q, 9), px * 7)) - .5;
    ring += ripple * .018 * length(a.wind);
    w.s.n = normalize(lerp(w.s.n, normalize(float3(ring.x, 1, ring.y)), k));
    if (w.special == K_PAINT * 4)
        hide(w, k, k, K_POOL * 4);
    else
        w.special = k * 3 > DITHER ? K_POOL * 4 : 0;
    return k;
}

static const float SNOW_LEAST = .0008;
void snowed_ground(inout Work w, VOut v, float open) {
    AirView a = view(w.f.air);
    float depth = a.snow_depth * open * open;
    if (SNOWY) depth *= KEEPS.x;
    if (depth <= SNOW_LEAST || w.m.sparkle > 0) return;
    float waft = fbm_seen(float3(v.place.xz * float2(.35, .9), 2), 4, foot_of(w.wx, w.wy) * .9) - .5;
    float k = saturate(depth * 26 + waft * 1.3 * smoothstep(.10, .02, depth) - (w.s.height - .4) * .9 - .12);
    float2 tr = trail(w.f, v.world.xz);
    k *= 1 - saturate(tr.x * 14 - depth * 40);
    k *= smoothstep(.46, .74, w.n.y + waft * .3);
    if (SNOWY) k *= KEEPS.y;
    if (k <= .003 || !peeks(w.s.height, k, 3.5)) return;
    float2 p = v.place.xz;
    Layer sl = snow_layer(w.f.snow_base, w.f.snow_norm, w.f.snow_orm, .8);
    Surf q = fetch(sl, p * sl.tile, w.wx.xz * sl.tile, w.wy.xz * sl.tile);
    float2 wd = normalize(a.wind + 1e-3);
    float ph = dot(p, wd) * 17 + fbm3(float3(p * 1.1, 4), 3) * 12;
    q.n.xy += wd * sin(ph + .7 * sin(ph)) * .16 * smoothstep(30, 8, w.dist) * smoothstep(.05, .15, depth);
    q.n = normalize(w.n + float3(q.n.x, 0, q.n.y) * .8);
    k = height_blend(w.s.height, q.height, k, 3.5);
    w.s = mix_surf(w.s, q, k);
    w.s.base = lerp(w.s.base, w.s.base * float3(.80, .86, .92), tr.y * k);
    w.sparkle = max(w.sparkle * (1 - k), q.mask * k * .9);
    w.sss = max(w.sss * (1 - k), .55 * k);
    if (SNOWY) w.emissive *= 1 - k;
    if (k > .5) w.special = 0;
}

void autumn_leaves(inout Work w, VOut v) {
    float h = view(w.f.air).autumn;
    if (h <= 0 || (w.i.flags & I_WIND) == 0 || (w.m.flags & M_EVERGREEN) != 0) return;
    float green = saturate((w.s.base.g - max(w.s.base.r * .92, w.s.base.b)) / max(w.s.base.g, .01) * 3.5);
    float own = frac(w.i.variation * 7.3 + vnoise(v.place * .11) * .6);
    float t = saturate(h * 1.9 - own * .8 + (vnoise(v.place * 1.7) - .5) * .3) * green;
    float3 tone = lerp(float3(1.45, .98, .16), own > .55 ? float3(1.5, .42, .10) : float3(1.15, .66, .24),
        saturate(h * 1.5 - .4 + (own - .5) * .5));
    w.s.base = lerp(w.s.base, max(lum(w.s.base), .015) * 1.12 * tone, t);
}

void weathered(inout Work w, VOut v) {
    Scene f = w.f;
    AirView a = view(f.air);
    if ((a.on & AIR_WEATHER) == 0) return;
    autumn_leaves(w, v);
    bool terrain = SNOWY || !ON_LAND && (w.m.flags & M_TERRAIN) != 0;
    if (a.wet <= .004 && rained(w.i) <= .004 && a.pool <= .01 && !(terrain && a.snow_depth > SNOW_LEAST)) return;
    if (w.m.rain < 1 && w.m.rain <= DITHER && w.special == 0) w.special = K_STAY * 4;
    if (w.m.rain <= 0 && !terrain) return;
    bool figure = given(w.i.skinned);
    float px = foot_of(w.wx, w.wy), hit = figure ? 0 : a.wet * facing_rain(a, w.n), open = 1;
    if (!SPARE_DRY || terrain || hit > 0 || (!figure && a.pool > .01 && w.n.y >= .90)) {
        float3 q = v.place * 3.1, rim;
        rim.x = vnoise_seen(q, px * 3.1) - .5;
        rim.y = vnoise_seen(q + 9, px * 3.1) - .5;
        rim.z = vnoise_seen(q + 21, px * 3.1) - .5;
        open = open_sky_once(f, v.world + w.n * .04 + rim * .45);
    }
    if (terrain) snowed_ground(w, v, open);
    float wetness = figure ? rained(w.i) : hit * open;
    if ((w.m.flags & M_ROAD) != 0) {
        float dry = driven_dry(f, v.uv);
        wetness *= 1 - dry;
        open *= 1 - dry;
    }
    if (SPARE_DRY && wetness <= 0 && w.s.height >= .5) {
        if (!figure) puddle(w, v, open);
        return;
    }
    float patch = vnoise_seen(v.place * 1.9, px * 1.9) * .6 + vnoise_seen(v.place * 7, px * 7) * .4;
    wetness = saturate(wetness * 1.55 - (1 - wetness) * (patch * .8 + (w.s.height - .5) * .5)) * (is_soft(w) ? .35 : 1);
    wetness *= w.m.rain;
    if (wetness > .01) {
        soak(w, wetness);
        if (RICH && (w.m.flags & M_PAINT) != 0)
            drops(w, v, wetness);
        else if (w.dist < 22)
            trickles(w, v, wetness);
    }
    if (!figure) puddle(w, v, open);
}
