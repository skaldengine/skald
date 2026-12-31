#pragma once
#include "math.slang"
#include "noise.slang"
#include "sun_glow.slang"

float3 sky_map(Scene f, float3 d, float mip) {
    float2 uv = float2(azimuth(d) / (2 * PI) + .5, saturate(acos(clamp(d.y, -1, 1)) / PI));
    return map(f.sky_tex).SampleLevel(S_REPEAT, uv, mip).rgb;
}
float3 sky_photo(Scene f, float3 d, float mip) {
    float2 uv =
        float2(azimuth(d) / (2 * PI) + .5 + f.sky_turn, clamp(acos(clamp(d.y, -1, 1)) / PI, .0005, .9995));
    return map(f.sky_img).SampleLevel(S_REPEAT, uv, mip).rgb * f.sky_intensity;
}
float3 sky_paint(Scene f, float3 d) {
    float h = saturate(d.y), g = pow(1 - h, 4.5);
    float3 c = lerp(f.sky_zenith, f.sky_horizon, g);
    float s = saturate(dot(d, f.sun_dir) * .5 + .5);
    c += f.sun_color * (.012 * pow(s, 8) + .035 * pow(s, 64)) * (1 - f.moon * .8);
    return c * f.sky_intensity;
}
float3 sky_base(Scene f, float3 d) {
    if (f.sky_img != NONE || (view(f.air).on & (AIR_SKY | AIR_CLOUDS)) != 0) return sky_map(f, d, 3.5);
    return sky_paint(f, d);
}
float3 photo_disc(Scene f, float3 d) {
    if (f.sky_img == NONE || f.moon >= .5) return 0;
    return f.sun_color * f.sun_disc * 6 * smoothstep(.99994, .99998, saturate(dot(d, f.sun_dir)));
}
float painted_through(Scene f, float n, float up) {
    float thick = max(n + .28 - (1 - f.cloud), 0);
    return exp(-5 * sq(thick) * smoothstep(0, .16, up));
}
float3 sky_open(Scene f, float3 d, bool stars, out float through) {
    through = 1;
    if (f.sky_img != NONE) {
        float3 c = sky_photo(f, d, stars ? 0 : 2);
        float s = saturate(dot(d, f.sun_dir));
        if (stars && f.moon < .5)
            c += photo_disc(f, d) + f.sun_color * f.sun_disc
                * (.50 * pow(s, 6000) + .11 * pow(s, 700) + .030 * pow(s, 60));
        return c;
    }
    float3 c = sky_paint(f, d);
    if (d.y > .01) {
        float2 p = d.xz / (d.y + .12);
        float t = f.time;
        if (f.aurora > 0) {
            float3 au = 0;
            [unroll] for (int i = 0; i < 10; i++) {
                float hh = 1.1 + i * .11;
                float2 q = d.xz / (d.y + .10) * hh * .55;
                float w = fbm3(float3(q * .8, t * .025), 3) * 2.2;
                float b = abs(sin(q.x * 1.35 + w * 2.6 + q.y * .45 + t * .02));
                float cur = pow(saturate(1 - b * 1.9), 3) * (.35 + .65 * vnoise(float3(q * 7 + w * 3, t * .22)));
                au += cur * lerp(float3(.05, 1.0, .48), float3(.42, .16, .95), saturate(i / 9.0)) * exp(-i * .16);
            }
            c += au * f.aurora * .19 * smoothstep(.03, .30, d.y) * smoothstep(1.0, .55, d.y);
        }
        float n = fbm3(float3(p * 1.1 + t * .006, t * .004), 5);
        float cl = smoothstep(1 - f.cloud, 1.25 - f.cloud, n + .28) * smoothstep(.0, .16, d.y);
        float night = smoothstep(.09, .03, lum(f.sky_zenith));
        if (stars && night > 0) {
            float3 q = d * 210;
            float3 i = floor(q);
            float r = hash31(i);
            float s = r > .9965
                ? smoothstep(.42, .0, length(frac(q) - .5)) * (.35 + .65 * sin(t * (2 + 5 * r) + r * 900))
                : 0;
            c +=
                max(s, 0) * (1 - cl) * float3(.75, .85, 1) * f.sky_intensity * smoothstep(.02, .25, d.y) * 1.1 * night;
        }
        float lit = saturate(n - fbm3(float3((p + f.sun_dir.xz * .16) * 1.1 + t * .006, t * .004), 3) + .28);
        float3 cc = lerp(f.sky_zenith * .55 + f.sky_horizon * .30,
                        f.sky_horizon * .9 + f.sun_color * .055 * (1 - f.moon * .7), lit)
            * f.sky_intensity;
        through = painted_through(f, n, d.y);
        c = lerp(c, cc, cl * .85);
    }
    if (d.y < 0) c = lerp(c, f.sky_horizon * f.sky_intensity * .35, saturate(-d.y * 4));
    return c;
}
float3 sky_open(Scene f, float3 d, bool stars) {
    float through;
    return sky_open(f, d, stars, through);
}
float3 sky_full(Scene f, float3 d, bool stars) {
    if (!stars && (view(f.air).on & AIR_SKY) != 0) return sky_map(f, d, 0);
    return sky_open(f, d, stars);
}
float painted_far(Scene f, float3 d) { return length(d - f.sun_dir) / .034; }
float3 painted_bright(Scene f) { return f.sun_color * (f.moon != 0 ? .85 : 14) * f.sun_disc; }
float3 painted_disc(Scene f, float3 d) {
    float s = dot(d, f.sun_dir);
    if (s <= .9994 || f.sun_disc <= 0) return 0;
    float r = saturate((s - .9994) / .0006);
    float cr = f.moon != 0 ? lerp(.22, 1, smoothstep(.34, .60, fbm3(d * 70, 5))) : 1;
    return painted_bright(f) * smoothstep(0, .10, r) * cr;
}
float3 sky_in_view(Scene f, float3 d) {
    float through;
    float3 c = sky_open(f, d, true, through) * f.sky_look, disc = painted_disc(f, d);
    if (through < 1 && f.moon == 0 && (air(f).on & AIR_CLOUDS) == 0)
        disc = sun_spread(disc, painted_bright(f), painted_far(f, d), through);
    return c + disc;
}
